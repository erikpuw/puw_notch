use std::collections::{HashSet, VecDeque};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use windows::core::{w, PCWSTR, PWSTR};
use windows::Data::Json::JsonObject;
use windows::Win32::Foundation::{CloseHandle, GetLastError, ERROR_PIPE_CONNECTED, HANDLE, HWND, INVALID_HANDLE_VALUE, LPARAM, WPARAM};
use windows::Win32::Security::Authorization::{ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1};
use windows::Win32::Security::{GetTokenInformation, TokenUser, PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES, TOKEN_QUERY, TOKEN_USER};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows::Win32::Storage::FileSystem::{FlushFileBuffers, ReadFile, WriteFile, PIPE_ACCESS_DUPLEX};
use windows::Win32::System::Pipes::{ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe, PIPE_READMODE_BYTE, PIPE_REJECT_REMOTE_CLIENTS, PIPE_TYPE_BYTE, PIPE_UNLIMITED_INSTANCES, PIPE_WAIT};
use windows::Win32::System::WinRT::{RoInitialize, RO_INIT_MULTITHREADED};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

use crate::i18n::tr;

pub const WM_APPROVE: u32 = WM_APP + 13;

pub const TIMEOUT: Duration = Duration::from_secs(50);

pub const BANNER: Duration = Duration::from_secs(20);

const MAX_REQUEST: usize = 8 * 1024;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Answer {
    Allow,
    Deny,
    Choice(usize),
    Ask,
    Busy,
}

impl Answer {
    fn line(self) -> Vec<u8> {
        match self {
            Answer::Allow => b"allow\n".to_vec(),
            Answer::Deny => b"deny\n".to_vec(),
            Answer::Choice(i) => format!("choice:{i}\n").into_bytes(),
            Answer::Ask | Answer::Busy => b"ask\n".to_vec(),
        }
    }
}

pub struct Pending {
    pub id: u64,
    pub app: String,
    pub title: String,
    pub detail: String,
    pub options: Vec<String>,
    reply: Sender<Answer>,
}

impl Pending {
    pub fn answer(self, answer: Answer) {
        let _ = self.reply.send(answer);
    }
}

pub struct Server {
    queue: Arc<Mutex<VecDeque<Pending>>>,
    cancelled: Arc<Mutex<HashSet<u64>>>,
    enabled: Arc<AtomicBool>,
}

fn pipe_sddl(user_sid: &str) -> String {
    format!("D:(A;;GA;;;SY)(A;;GA;;;BA)(A;;GRGW;;;{user_sid})")
}

fn user_sid() -> Option<String> {
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).ok()?;
        let mut buf = [0u64; 32];
        let mut len = 0;
        let got = GetTokenInformation(token, TokenUser, Some(buf.as_mut_ptr().cast()), (buf.len() * 8) as u32, &mut len);
        let _ = CloseHandle(token);
        got.ok()?;
        let mut text = PWSTR::null();
        ConvertSidToStringSidW((*(buf.as_ptr() as *const TOKEN_USER)).User.Sid, &mut text).ok()?;
        text.to_string().ok()
    }
}

fn pipe_security() -> Option<SECURITY_ATTRIBUTES> {
    let sddl: Vec<u16> = pipe_sddl(&user_sid()?).encode_utf16().chain([0]).collect();
    let mut descriptor = PSECURITY_DESCRIPTOR::default();
    unsafe { ConvertStringSecurityDescriptorToSecurityDescriptorW(PCWSTR(sddl.as_ptr()), SDDL_REVISION_1, &mut descriptor, None) }.ok()?;
    Some(SECURITY_ATTRIBUTES { nLength: size_of::<SECURITY_ATTRIBUTES>() as u32, lpSecurityDescriptor: descriptor.0, bInheritHandle: false.into() })
}

impl Server {
    pub fn start(hwnd: HWND) -> Server {
        let queue = Arc::new(Mutex::new(VecDeque::new()));
        let (shared, target) = (queue.clone(), hwnd.0 as isize);
        crate::system::spawn("approve-accept", move || {
            let security = pipe_security();
            loop {
                let pipe = unsafe {
                    CreateNamedPipeW(w!("\\\\.\\pipe\\puw-notch-approve"), PIPE_ACCESS_DUPLEX, PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
                        PIPE_UNLIMITED_INSTANCES, 4096, 4096, 0, security.as_ref().map(|s| s as *const SECURITY_ATTRIBUTES))
                };
                if pipe == INVALID_HANDLE_VALUE {
                    std::thread::sleep(Duration::from_secs(5));
                    continue;
                }
                let connected = unsafe { ConnectNamedPipe(pipe, None).is_ok() || GetLastError() == ERROR_PIPE_CONNECTED };
                if !connected {
                    unsafe { let _ = CloseHandle(pipe); }
                    continue;
                }
                let (shared, pipe) = (shared.clone(), pipe.0 as isize);
                crate::system::spawn("approve-serve", move || serve(HANDLE(pipe as _), &shared, target));
            }
        });
        Server { queue, cancelled: Arc::default(), enabled: Arc::new(AtomicBool::new(true)) }
    }

    pub fn cancelled(&self) -> Arc<Mutex<HashSet<u64>>> {
        self.cancelled.clone()
    }

    pub fn enabled(&self) -> Arc<AtomicBool> {
        self.enabled.clone()
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled.load(Ordering::Relaxed)
    }

    pub fn set_enabled(&self, on: bool) {
        self.enabled.store(on, Ordering::Relaxed);
    }

    pub fn take_cancelled(&self, id: u64) -> bool {
        self.cancelled.lock().is_ok_and(|mut c| c.remove(&id))
    }

    pub fn queue(&self) -> Arc<Mutex<VecDeque<Pending>>> {
        self.queue.clone()
    }

    pub fn next(&self) -> Option<Pending> {
        self.queue.lock().ok()?.pop_front()
    }
}

pub fn enqueue(queue: &Mutex<VecDeque<Pending>>, target: isize, app: String, title: String, detail: String, options: Vec<String>) -> (u64, Receiver<Answer>) {
    static NEXT_ID: AtomicU64 = AtomicU64::new(1);
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    let (reply, rx) = channel();
    if let Ok(mut q) = queue.lock() {
        q.push_back(Pending { id, app, title, detail, options, reply });
    }
    unsafe { let _ = PostMessageW(Some(HWND(target as _)), WM_APPROVE, WPARAM(0), LPARAM(0)); }
    (id, rx)
}

pub fn cancel(cancelled: &Mutex<HashSet<u64>>, target: isize, id: u64) {
    if let Ok(mut c) = cancelled.lock() {
        c.insert(id);
    }
    unsafe { let _ = PostMessageW(Some(HWND(target as _)), WM_APPROVE, WPARAM(0), LPARAM(0)); }
}

fn serve(pipe: HANDLE, queue: &Mutex<VecDeque<Pending>>, target: isize) {
    unsafe { let _ = RoInitialize(RO_INIT_MULTITHREADED); }
    let answer = read_request(pipe).map_or(Answer::Ask, |(app, title, detail, options)| {
        enqueue(queue, target, app, title, detail, options).1.recv_timeout(TIMEOUT + Duration::from_secs(2)).unwrap_or(Answer::Ask)
    });
    unsafe {
        let mut written = 0u32;
        let _ = WriteFile(pipe, Some(&answer.line()), Some(&mut written), None);
        let _ = FlushFileBuffers(pipe);
        let _ = DisconnectNamedPipe(pipe);
        let _ = CloseHandle(pipe);
    }
}

fn read_request(pipe: HANDLE) -> Option<(String, String, String, Vec<String>)> {
    let mut bytes = Vec::new();
    let mut chunk = [0u8; 1024];
    while !bytes.contains(&b'\n') && bytes.len() < MAX_REQUEST {
        let mut read = 0u32;
        unsafe { ReadFile(pipe, Some(&mut chunk), Some(&mut read), None).ok()? };
        if read == 0 {
            break;
        }
        bytes.extend_from_slice(&chunk[..read as usize]);
    }
    parse_request(&String::from_utf8_lossy(&bytes))
}

pub fn parse_request(text: &str) -> Option<(String, String, String, Vec<String>)> {
    let json = JsonObject::Parse(&text.trim().into()).ok()?;
    let field = |k: &str| json.GetNamedString(&k.into()).map(|s| s.to_string()).unwrap_or_default();
    let (app, title, detail) = (field("app"), field("title"), field("detail"));
    let options = json.GetNamedArray(&"options".into()).map(|a| (0..a.Size().unwrap_or(0)).filter_map(|i| a.GetStringAt(i).ok()).map(|s| s.to_string()).collect()).unwrap_or_default();
    (!app.is_empty()).then_some((app, title, detail, options))
}

fn clean_detail(text: &str) -> String {
    let collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.chars().count() > 220 {
        let mut out: String = collapsed.chars().take(217).collect();
        out.push_str("...");
        out
    } else {
        collapsed
    }
}

fn preview_cmd(s: &str, max: usize) -> String {
    let trimmed = s.split_whitespace().collect::<Vec<_>>().join(" ");
    let clean = trimmed.trim_matches(|c| c == '"' || c == '\'');
    if clean.chars().count() > max {
        let mut out: String = clean.chars().take(max.saturating_sub(3)).collect();
        out.push_str("...");
        out
    } else {
        clean.to_string()
    }
}

fn strip_ps_flags(rest: &str) -> String {
    let mut out = Vec::new();
    let mut skip_next = false;
    for tok in rest.split_whitespace() {
        if skip_next {
            skip_next = false;
            continue;
        }
        let low = tok.to_ascii_lowercase();
        if matches!(low.as_str(), "-executionpolicy" | "-windowstyle") {
            skip_next = true;
            continue;
        }
        if matches!(low.as_str(), "-noprofile" | "-noninteractive" | "-nologo" | "-command" | "-c" | "-file" | "-f") {
            continue;
        }
        out.push(tok);
    }
    out.join(" ")
}

fn summarize_command(detail: &str) -> String {
    let trimmed = detail.trim();
    if trimmed.is_empty() {
        return tr("Cho phép chạy lệnh này?", "Allow running this command?", "允许运行此命令吗？").to_string();
    }
    let without_rtk = if trimmed.get(..4).is_some_and(|p| p.eq_ignore_ascii_case("rtk ")) {
        trimmed[4..].trim_start()
    } else {
        trimmed
    };
    let mut parts = without_rtk.split_whitespace();
    let raw_cmd = parts.next().unwrap_or("");
    let cmd_clean = raw_cmd.trim_matches(|c| c == '"' || c == '\'');
    let cmd_base = cmd_clean.rsplit(['/', '\\']).next().unwrap_or(cmd_clean);
    let cmd = cmd_base.strip_suffix(".exe").or_else(|| cmd_base.strip_suffix(".EXE")).unwrap_or(cmd_base).to_ascii_lowercase();
    let rest_vec: Vec<&str> = parts.collect();
    let sub = rest_vec.first().copied().unwrap_or("").trim_matches(|c| c == '"' || c == '\'').to_ascii_lowercase();
    let rest = rest_vec.join(" ");
    let full_prev = preview_cmd(without_rtk, 65);
    let labeled = |vi: &'static str, en: &'static str, zh: &'static str, prev: String| format!("{}: {prev}", tr(vi, en, zh));

    match cmd.as_str() {
        "git" => match sub.as_str() {
            "status" => labeled("Kiểm tra git", "Git status", "Git 状态", full_prev),
            "diff" => labeled("Xem diff", "Git diff", "Git 差异", full_prev),
            "log" => labeled("Lịch sử git", "Git log", "Git 日志", full_prev),
            "add" => labeled("Stage git", "Git add", "Git 暂存", full_prev),
            "commit" => labeled("Commit git", "Git commit", "Git 提交", full_prev),
            "push" => labeled("Đẩy git", "Git push", "Git 推送", full_prev),
            "pull" | "fetch" => labeled("Cập nhật git", "Git update", "Git 更新", full_prev),
            "checkout" | "switch" | "branch" => labeled("Nhánh git", "Git branch", "Git 分支", full_prev),
            "tag" => labeled("Tag git", "Git tag", "Git 标签", full_prev),
            _ => labeled("Lệnh git", "Git", "Git", full_prev),
        },
        "cargo" => match sub.as_str() {
            "test" => labeled("Chạy test", "Run tests", "运行测试", full_prev),
            "build" => labeled("Build Rust", "Build Rust", "构建 Rust", full_prev),
            "check" | "clippy" => labeled("Kiểm tra Rust", "Check Rust", "检查 Rust", full_prev),
            "run" => labeled("Chạy Rust", "Run Rust", "运行 Rust", full_prev),
            _ => format!("Cargo: {full_prev}"),
        },
        "npm" | "pnpm" | "yarn" | "bun" => match sub.as_str() {
            "install" | "add" | "i" => labeled("Cài gói", "Install", "安装", full_prev),
            "build" | "run" => labeled("Chạy script", "Run script", "运行脚本", full_prev),
            "test" => labeled("Chạy test", "Run tests", "运行测试", full_prev),
            _ => labeled("Chạy lệnh", "Run", "运行", full_prev),
        },
        "rm" | "del" | "remove-item" | "rmdir" => labeled("Xóa tệp", "Delete", "删除", full_prev),
        "mv" | "move-item" | "ren" | "rename-item" => labeled("Di chuyển", "Move", "移动", full_prev),
        "cp" | "copy-item" => labeled("Sao chép", "Copy", "复制", full_prev),
        "mkdir" | "new-item" => labeled("Tạo thư mục", "Create", "新建文件夹", full_prev),
        "python" | "python3" | "py" => {
            let p = if rest.is_empty() { cmd.clone() } else { preview_cmd(&rest, 60) };
            labeled("Chạy Python", "Python", "Python", p)
        }
        "node" | "npx" | "tsx" => {
            let p = if rest.is_empty() { cmd.clone() } else { preview_cmd(&rest, 60) };
            labeled("Chạy Node", "Node", "Node", p)
        }
        "powershell" | "pwsh" => {
            let stripped = strip_ps_flags(&rest);
            let p = if stripped.is_empty() { cmd.clone() } else { preview_cmd(&stripped, 60) };
            labeled("Chạy PowerShell", "PowerShell", "PowerShell", p)
        }
        "pip" | "pip3" | "uv" => labeled("Gói Python", "Python pkg", "Python 包", full_prev),
        "curl" | "wget" | "invoke-webrequest" | "invoke-restmethod" => labeled("Yêu cầu mạng", "Network", "网络", full_prev),
        "get-childitem" | "ls" | "dir" | "select-string" | "findstr" | "rg" => labeled("Tìm/liệt kê", "Search/list", "搜索/列出", full_prev),
        _ => {
            let is_raw = trimmed.contains('|')
                || trimmed.contains("&&")
                || trimmed.contains("||")
                || trimmed.contains(';')
                || trimmed.contains("$(")
                || trimmed.contains("--")
                || trimmed.contains('\\')
                || trimmed.contains('{')
                || trimmed.contains('}')
                || trimmed.contains('"');
            if is_raw {
                labeled("Chạy lệnh", "Run command", "运行命令", full_prev)
            } else {
                trimmed.to_string()
            }
        }
    }
}

pub fn format_banner(title: &str, detail: &str, has_options: bool) -> (String, String) {
    let raw_title = title.trim();
    let detail = clean_detail(detail);
    if has_options {
        let heading = if raw_title.is_empty() { tr("Câu hỏi", "Question", "提问").to_string() } else { raw_title.to_string() };
        return (heading, detail);
    }
    let key = raw_title.to_ascii_lowercase();
    let (detail_outside, clean) = match detail.strip_prefix("outside:") {
        Some(rest) => (true, rest.trim()),
        None => (false, detail.as_str()),
    };
    let outside = detail_outside || key.contains("outside") || key.contains("external");
    let with_detail = |prefix_vi: &'static str, prefix_en: &'static str, prefix_zh: &'static str, empty_vi: &'static str, empty_en: &'static str, empty_zh: &'static str| {
        if clean.is_empty() { tr(empty_vi, empty_en, empty_zh).to_string() } else { format!("{}: {clean}", tr(prefix_vi, prefix_en, prefix_zh)) }
    };

    if matches!(key.as_str(), "mcp" | "call_mcp_tool" | "list_resources" | "read_resource") {
        let body = if let Some((server, tool)) = clean.split_once('/').filter(|_| !clean.contains(' ')) {
            format!("{} {tool} {} {server}?", tr("Cho phép gọi công cụ", "Allow calling", "允许调用"), tr("của", "from", "来自"))
        } else {
            with_detail("Gọi công cụ", "Call tool", "调用工具", "Cho phép gọi công cụ MCP?", "Allow calling this MCP tool?", "允许调用此 MCP 工具吗？")
        };
        return (tr("Duyệt công cụ MCP", "Approve MCP tool", "批准 MCP 工具").to_string(), body);
    }
    if key.starts_with("mcp__") {
        let parts: Vec<&str> = raw_title.split("__").collect();
        let (server, tool) = if parts.len() >= 3 {
            (parts[1], parts[2..].join("__"))
        } else if parts.len() == 2 {
            (parts[1], parts[1].to_string())
        } else {
            ("mcp", raw_title.to_string())
        };
        let body = if clean.is_empty() {
            format!("{} {tool} {} {server}?", tr("Cho phép gọi công cụ", "Allow calling", "允许调用"), tr("của", "from", "来自"))
        } else {
            format!("{} {tool} ({server}): {clean}", tr("Gọi", "Call", "调用"))
        };
        return (tr("Duyệt công cụ MCP", "Approve MCP tool", "批准 MCP 工具").to_string(), body);
    }
    if matches!(key.as_str(), "webfetch" | "web_fetch" | "websearch" | "web_search" | "search_web" | "read_url_content" | "browser" | "browser_action" | "open_browser" | "open_url" | "navigate" | "fetch" | "http" | "network")
        || key.contains("browser") || key.contains("web") || key.contains("url") || key.contains("network") || key.contains("http")
    {
        return (
            tr("Duyệt truy cập web", "Approve web access", "批准网络访问").to_string(),
            with_detail("Truy cập", "Access", "访问", "Cho phép truy cập web?", "Allow web access?", "允许访问网络吗？"),
        );
    }
    if matches!(key.as_str(), "bash" | "run_command" | "exec_command" | "shell" | "shell_command" | "terminal" | "powershell" | "cmd" | "command" | "send_command_input" | "bypass_sandbox")
        || key.contains("command") || key.contains("shell") || key.contains("sandbox")
    {
        let heading = if key.contains("sandbox") {
            tr("Duyệt chạy ngoài sandbox", "Approve unsandboxed run", "批准沙箱外运行")
        } else {
            tr("Duyệt chạy lệnh", "Approve command", "批准命令")
        };
        return (heading.to_string(), summarize_command(clean));
    }
    if matches!(key.as_str(), "delete_file" | "remove_file" | "file_delete") || key.contains("delete") || key.contains("remove") {
        return if outside {
            (
                tr("Duyệt xóa tệp ngoài dự án", "Approve external file delete", "批准删除项目外文件").to_string(),
                with_detail("Xóa ngoài dự án", "Delete outside project", "删除项目外文件", "Cho phép xóa tệp ngoài dự án?", "Allow deleting external file?", "允许删除项目外的文件吗？"),
            )
        } else {
            (
                tr("Duyệt xóa tệp", "Approve file delete", "批准删除文件").to_string(),
                with_detail("Xóa tệp", "Delete file", "删除文件", "Cho phép xóa tệp này?", "Allow deleting this file?", "允许删除此文件吗？"),
            )
        };
    }
    if matches!(key.as_str(), "move_file" | "rename_file") || key.contains("move") || key.contains("rename") {
        let heading = if outside {
            tr("Duyệt đổi/chuyển tệp ngoài dự án", "Approve external file move", "批准移动项目外文件")
        } else {
            tr("Duyệt di chuyển tệp", "Approve file move", "批准移动文件")
        };
        return (
            heading.to_string(),
            with_detail("Di chuyển tệp", "Move file", "移动文件", "Cho phép di chuyển tệp này?", "Allow moving this file?", "允许移动此文件吗？"),
        );
    }
    if matches!(key.as_str(), "edit" | "multiedit" | "edit_file" | "file_edit" | "replace_file_content" | "multi_replace_file_content" | "apply_patch" | "notebookedit" | "patch")
        || key.contains("edit") || key.contains("patch") || key.contains("replace")
    {
        return if outside {
            (
                tr("Duyệt sửa tệp ngoài dự án", "Approve external file edit", "批准编辑项目外文件").to_string(),
                with_detail("Sửa ngoài dự án", "Edit outside project", "编辑项目外文件", "Cho phép sửa tệp ngoài dự án?", "Allow editing external file?", "允许编辑项目外的文件吗？"),
            )
        } else {
            (
                tr("Duyệt sửa tệp", "Approve file edit", "批准编辑文件").to_string(),
                with_detail("Sửa tệp", "Edit file", "编辑文件", "Cho phép sửa tệp này?", "Allow editing this file?", "允许编辑此文件吗？"),
            )
        };
    }
    if matches!(key.as_str(), "write" | "write_file" | "write_to_file" | "create_file" | "file_write" | "fs_write" | "write_outside_workspace" | "external_write")
        || key.contains("write") || key.contains("create")
    {
        return if outside {
            (
                tr("Duyệt ghi tệp ngoài dự án", "Approve external file write", "批准写入项目外文件").to_string(),
                with_detail("Ghi ngoài dự án", "Write outside project", "写入项目外文件", "Cho phép ghi tệp ngoài dự án?", "Allow writing external file?", "允许写入项目外的文件吗？"),
            )
        } else {
            (
                tr("Duyệt ghi tệp", "Approve file write", "批准写入文件").to_string(),
                with_detail("Ghi tệp", "Write file", "写入文件", "Cho phép ghi tệp này?", "Allow writing this file?", "允许写入此文件吗？"),
            )
        };
    }
    if matches!(key.as_str(), "read" | "read_file" | "view_file" | "view_file_outline" | "view_code_item" | "file_read" | "fs_read" | "read_outside_workspace" | "external_read" | "outside_workspace" | "file_access" | "directory_access" | "filesystem" | "glob" | "grep" | "ls" | "list_dir" | "list_directory" | "find_by_name" | "find_files" | "grep_search" | "search_files" | "ripgrep" | "notebookread")
        || key.contains("read") || key.contains("view") || key.contains("list_dir") || key.contains("search") || key.contains("find") || key.contains("filesystem") || key.contains("directory") || outside
    {
        return if outside {
            (
                tr("Duyệt đọc tệp ngoài dự án", "Approve external file read", "批准读取项目外文件").to_string(),
                with_detail("Đọc ngoài dự án", "Read outside project", "读取项目外文件", "Cho phép đọc tệp ngoài dự án?", "Allow reading external file?", "允许读取项目外的文件吗？"),
            )
        } else {
            (
                tr("Duyệt đọc tệp", "Approve file read", "批准读取文件").to_string(),
                with_detail("Đọc tệp", "Read file", "读取文件", "Cho phép đọc tệp này?", "Allow reading this file?", "允许读取此文件吗？"),
            )
        };
    }
    if matches!(key.as_str(), "agent" | "task" | "subagent" | "invoke_subagent" | "skill" | "run_workflow")
        || key.contains("agent") || key.contains("skill") || key.contains("workflow")
    {
        return (
            tr("Duyệt chạy tác vụ AI", "Approve AI task", "批准 AI 任务").to_string(),
            with_detail("Chạy tác vụ", "Run task", "运行任务", "Cho phép chạy tác vụ này?", "Allow running this task?", "允许运行此任务吗？"),
        );
    }
    if matches!(key.as_str(), "ask_custom_permission" | "custom_permission" | "permission") || key.contains("permission") {
        return (
            tr("Duyệt cấp quyền", "Approve permission", "批准权限请求").to_string(),
            with_detail("Cấp quyền", "Grant permission", "授予权限", "Cho phép cấp quyền này?", "Allow granting this permission?", "允许授予此权限吗？"),
        );
    }

    let heading = if raw_title.is_empty() {
        tr("Duyệt yêu cầu", "Approve request", "批准请求").to_string()
    } else if ["Duyệt", "Approve", "Cho phép", "Allow"].iter().any(|p| raw_title.starts_with(p)) {
        raw_title.to_string()
    } else {
        format!("{} {raw_title}", tr("Duyệt", "Approve", "批准"))
    };
    let body = if clean.is_empty() {
        if raw_title.is_empty() {
            tr("Cho phép thực hiện yêu cầu này?", "Allow this request?", "允许此请求吗？").to_string()
        } else {
            format!("{} {raw_title}?", tr("Cho phép chạy", "Allow running", "允许运行"))
        }
    } else {
        clean.to_string()
    };
    (heading, body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pipe_is_open_to_the_user_who_runs_the_notch_elevated_or_not() {
        assert_eq!(pipe_sddl("S-1-5-21-1-2-3-1001"), "D:(A;;GA;;;SY)(A;;GA;;;BA)(A;;GRGW;;;S-1-5-21-1-2-3-1001)");
        assert!(user_sid().is_some_and(|s| s.starts_with("S-1-5-")), "the SID of this user");
        let security = pipe_security().expect("the descriptor is made");
        assert!(!security.lpSecurityDescriptor.is_null());
    }

    #[test]
    fn a_request_is_one_line_of_json() {
        let r = parse_request("{\"app\":\"Claude\",\"title\":\"Bash\",\"detail\":\"rtk git status\"}\n");
        assert_eq!(r, Some(("Claude".into(), "Bash".into(), "rtk git status".into(), Vec::new())));
        let q = parse_request("{\"app\":\"Claude\",\"title\":\"Q\",\"detail\":\"?\",\"options\":[\"Yes\",\"No\"]}");
        assert_eq!(q.map(|r| r.3), Some(vec!["Yes".to_string(), "No".to_string()]));
        assert_eq!(Answer::Choice(2).line(), b"choice:2\n".to_vec());
        assert_eq!(parse_request("not json"), None);
        assert_eq!(parse_request("{\"title\":\"x\"}"), None, "no app, no banner");
    }

    #[test]
    fn banner_formatting_explains_actions_in_vi_and_en() {
        crate::i18n::set(crate::i18n::Lang::Vi);
        assert_eq!(
            format_banner("Bash", "Kiểm tra trạng thái kho mã nguồn (git status -s)", false),
            ("Duyệt chạy lệnh".into(), "Kiểm tra trạng thái kho mã nguồn (git status -s)".into())
        );
        assert_eq!(
            format_banner("Bash", "rtk git status -s", false),
            ("Duyệt chạy lệnh".into(), "Kiểm tra git: git status -s".into())
        );
        assert_eq!(
            format_banner("Bash", "cargo test -- approve::", false),
            ("Duyệt chạy lệnh".into(), "Chạy test: cargo test -- approve::".into())
        );
        assert_eq!(
            format_banner("Bash", "powershell -NoProfile -ExecutionPolicy Bypass -Command \"Get-ChildItem | Select-Object\"", false),
            ("Duyệt chạy lệnh".into(), "Chạy PowerShell: Get-ChildItem | Select-Object".into())
        );
        assert_eq!(
            format_banner("Bash", "npm install axios", false),
            ("Duyệt chạy lệnh".into(), "Cài gói: npm install axios".into())
        );
        assert_eq!(
            format_banner("Bash", "rm -rf dist", false),
            ("Duyệt chạy lệnh".into(), "Xóa tệp: rm -rf dist".into())
        );
        assert_eq!(
            format_banner("Bash", "mytool --flag=1 | grep foo", false),
            ("Duyệt chạy lệnh".into(), "Chạy lệnh: mytool --flag=1 | grep foo".into())
        );
        assert_eq!(
            format_banner("run_command", "", false),
            ("Duyệt chạy lệnh".into(), "Cho phép chạy lệnh này?".into())
        );
        assert_eq!(
            format_banner("Edit", "src/main.rs", false),
            ("Duyệt sửa tệp".into(), "Sửa tệp: src/main.rs".into())
        );
        assert_eq!(
            format_banner("write_file", "README.md", false),
            ("Duyệt ghi tệp".into(), "Ghi tệp: README.md".into())
        );
        assert_eq!(
            format_banner("Read", "outside:C:/.../.gemini/MEMORY.md", false),
            ("Duyệt đọc tệp ngoài dự án".into(), "Đọc ngoài dự án: C:/.../.gemini/MEMORY.md".into())
        );
        assert_eq!(
            format_banner("read_outside_workspace", "C:/Users/demo/.ssh/config", false),
            ("Duyệt đọc tệp ngoài dự án".into(), "Đọc ngoài dự án: C:/Users/demo/.ssh/config".into())
        );
        assert_eq!(
            format_banner("Write", "outside:C:/Users/demo/notes.txt", false),
            ("Duyệt ghi tệp ngoài dự án".into(), "Ghi ngoài dự án: C:/Users/demo/notes.txt".into())
        );
        assert_eq!(
            format_banner("delete_file", "temp/old.log", false),
            ("Duyệt xóa tệp".into(), "Xóa tệp: temp/old.log".into())
        );
        assert_eq!(
            format_banner("browser_action", "https://example.com", false),
            ("Duyệt truy cập web".into(), "Truy cập: https://example.com".into())
        );
        assert_eq!(
            format_banner("invoke_subagent", "Codebase Researcher", false),
            ("Duyệt chạy tác vụ AI".into(), "Chạy tác vụ: Codebase Researcher".into())
        );
        assert_eq!(
            format_banner("ask_custom_permission", "clipboard:read", false),
            ("Duyệt cấp quyền".into(), "Cấp quyền: clipboard:read".into())
        );
        assert_eq!(
            format_banner("mcp__context-mode__ctx_execute", "", false),
            ("Duyệt công cụ MCP".into(), "Cho phép gọi công cụ ctx_execute của context-mode?".into())
        );
        assert_eq!(
            format_banner("mcp", "codebase-memory-mcp/list_projects", false),
            ("Duyệt công cụ MCP".into(), "Cho phép gọi công cụ list_projects của codebase-memory-mcp?".into())
        );
        assert_eq!(
            format_banner("Lựa chọn", "  Dùng   cách   nào?  ", true),
            ("Lựa chọn".into(), "Dùng cách nào?".into())
        );

        crate::i18n::set(crate::i18n::Lang::En);
        assert_eq!(
            format_banner("Bash", "git status", false),
            ("Approve command".into(), "Git status: git status".into())
        );
        assert_eq!(
            format_banner("Read", "outside:C:/.../.gemini/MEMORY.md", false),
            ("Approve external file read".into(), "Read outside project: C:/.../.gemini/MEMORY.md".into())
        );
        assert_eq!(
            format_banner("mcp__gitnexus__impact", "", false),
            ("Approve MCP tool".into(), "Allow calling impact from gitnexus?".into())
        );
        assert_eq!(
            format_banner("mcp", "codebase-memory-mcp/list_projects", false),
            ("Approve MCP tool".into(), "Allow calling list_projects from codebase-memory-mcp?".into())
        );
        assert_eq!(
            format_banner("CustomTool", "foo", false),
            ("Approve CustomTool".into(), "foo".into())
        );
        crate::i18n::set(crate::i18n::Lang::Vi);
    }
}
