use std::collections::HashMap;
use std::ffi::c_void;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows::core::{w, HSTRING, PCWSTR};
use windows::Data::Json::{JsonArray, JsonObject};
use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND, LPARAM, WPARAM};
use windows::Win32::Networking::WinInet::*;
use windows::Win32::System::Threading::{OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION};
use windows::Win32::System::WinRT::{RoInitialize, RO_INIT_MULTITHREADED};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

use crate::i18n::{fill, tr};

pub const WM_USAGE: u32 = WM_APP + 12;

const POLL: Duration = Duration::from_secs(60);
const POLL_OPEN: Duration = Duration::from_secs(5);
const AGY_CLI_POLL: Duration = Duration::from_secs(60);
const AGY_CLI_RETRY: Duration = Duration::from_secs(120);
const CODEX_TAIL: u64 = 512 * 1024;
const CODEX_FILES: usize = 6;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum App {
    Claude,
    Codex,
    Antigravity,
}

pub const APPS: [App; 3] = [App::Claude, App::Codex, App::Antigravity];

impl App {
    pub fn name(self) -> &'static str {
        match self {
            App::Claude => "Claude",
            App::Codex => "Codex",
            App::Antigravity => "Antigravity",
        }
    }

    pub fn counts_down(self) -> bool {
        self != App::Claude
    }

    pub fn stale_after(self) -> i64 {
        if self == App::Claude { 20 * 60 } else { 10 * 60 }
    }

    pub fn open_hint(self) -> &'static str {
        match self {
            App::Claude => tr("Mở khung giới hạn trong app Claude (hoặc dùng Claude Code ở terminal) để tính", "Open the usage popup in the Claude app (or use Claude Code in a terminal) to count"),
            App::Codex => tr("Mở Codex và dùng một lần để tính", "Open Codex and use it once to count"),
            App::Antigravity => tr("Mở Antigravity để tính", "Open Antigravity to count"),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Bar {
    pub label: String,
    pub weekly: bool,
    pub used: f32,
    pub resets_at: i64,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Snapshot {
    pub apps: [Option<Vec<Bar>>; 3],
    pub plans: [Option<String>; 3],
    pub updated: [Option<i64>; 3],
    pub present: [bool; 3],
}

impl Snapshot {
    pub fn plan(&self, app: App) -> Option<&str> {
        self.plans[app as usize].as_deref()
    }

    pub fn shown(&self, app: App) -> bool {
        self.present[app as usize] || self.apps[app as usize].is_some()
    }

    pub fn mask(&self) -> u8 {
        APPS.iter().enumerate().fold(0, |m, (i, app)| m | (u8::from(self.shown(*app)) << i))
    }

    pub fn updated(&self, app: App) -> Option<i64> {
        self.updated[app as usize]
    }

    pub fn get(&self, app: App) -> Option<&[Bar]> {
        self.apps[app as usize].as_deref()
    }
}

pub fn now_secs() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

pub fn in_words(at: i64, now: i64) -> String {
    let m = ((at - now).max(0) + 59) / 60;
    match m {
        0..=59 => fill(tr("{0} phút", "{0} min"), &[&m]),
        60..=2879 => fill(tr("{0} giờ", "{0} h"), &[&(m / 60)]),
        _ => fill(tr("{0} ngày", "{0} d"), &[&(m / 1440)]),
    }
}

fn key(k: &str) -> HSTRING {
    HSTRING::from(k)
}

fn obj(o: &JsonObject, k: &str) -> Option<JsonObject> {
    o.GetNamedObject(&key(k)).ok()
}

fn num(o: &JsonObject, k: &str) -> Option<f64> {
    o.GetNamedNumber(&key(k)).ok()
}

fn when(o: &JsonObject, k: &str) -> Option<i64> {
    num(o, k).map(|n| n as i64).or_else(|| iso_to_epoch(&o.GetNamedString(&key(k)).ok()?.to_string()))
}

fn iso_to_epoch(s: &str) -> Option<i64> {
    let n: Vec<i64> = s.split(|c: char| !c.is_ascii_digit()).filter(|p| !p.is_empty()).take(6).map(|p| p.parse().ok()).collect::<Option<_>>()?;
    let [y, m, d, hh, mm, ss] = <[i64; 6]>::try_from(n).ok()?;
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some((era * 146_097 + doe - 719_468) * 86_400 + hh * 3600 + mm * 60 + ss)
}

fn window_label(minutes: f64) -> (String, bool) {
    let m = minutes.round() as i64;
    let long = m >= 7 * 24 * 60 - 60;
    let label = if (m - 300).abs() < 30 {
        tr("5 giờ", "5 h").to_string()
    } else if (m - 7 * 24 * 60).abs() < 60 {
        tr("Tuần", "Week").to_string()
    } else if (m - 30 * 24 * 60).abs() < 24 * 60 {
        tr("30 ngày", "30 days").to_string()
    } else if m >= 24 * 60 && m % (24 * 60) == 0 {
        fill(tr("{0} ngày", "{0} days"), &[&(m / (24 * 60))])
    } else if m >= 60 && m % 60 == 0 {
        fill(tr("{0} giờ", "{0} h"), &[&(m / 60)])
    } else {
        fill(tr("{0} phút", "{0} min"), &[&m])
    };
    (label, long)
}

pub fn parse_claude(text: &str) -> Vec<Bar> {
    let Some(limits) = JsonObject::Parse(&key(text)).ok().and_then(|r| obj(&r, "rate_limits")) else { return Vec::new() };
    [("five_hour", false), ("seven_day", true)]
        .into_iter()
        .filter_map(|(k, weekly)| {
            let w = obj(&limits, k)?;
            let label = if weekly { tr("Tuần", "Week") } else { tr("5 giờ", "5 h") };
            Some(Bar { label: label.to_string(), weekly, used: num(&w, "used_percentage")? as f32, resets_at: when(&w, "resets_at").unwrap_or(0) })
        })
        .collect()
}

pub fn parse_codex_line(line: &str) -> Vec<Bar> {
    let Some(limits) = JsonObject::Parse(&key(line)).ok().and_then(|r| obj(&r, "payload")).and_then(|p| obj(&p, "rate_limits")) else { return Vec::new() };
    ["primary", "secondary"]
        .into_iter()
        .filter_map(|k| {
            let w = obj(&limits, k)?;
            let (label, weekly) = window_label(num(&w, "window_minutes")?);
            Some(Bar { label, weekly, used: num(&w, "used_percent")? as f32, resets_at: when(&w, "resets_at").unwrap_or(0) })
        })
        .collect()
}

fn parse_antigravity_groups(groups: &JsonArray, name_key: &str, rem_key: &str, reset_key: &str) -> Vec<Bar> {
    let mut out = Vec::new();
    let each = |a: &JsonArray| (0..a.Size().unwrap_or(0)).filter_map(|i| a.GetObjectAt(i).ok()).collect::<Vec<_>>();
    for g in each(groups) {
        let name = g.GetNamedString(&key(name_key)).map(|s| s.to_string()).unwrap_or_default();
        let lower = name.to_lowercase();
        let group = if lower.contains("argon") { "Argon".to_string() } else if lower.contains("claude") { "Claude · GPT".to_string() } else if lower.contains("gemini") { "Gemini".to_string() } else { name };
        let Ok(buckets) = g.GetNamedArray(&key("buckets")) else { continue };
        for b in each(&buckets) {
            let Some(remaining) = num(&b, rem_key) else { continue };
            let weekly = b.GetNamedString(&key("window")).is_ok_and(|s| s.to_string() == "weekly");
            let win = if weekly { tr("Tuần", "Week") } else { tr("5 giờ", "5 h") };
            out.push(Bar { label: format!("{group} · {win}"), weekly, used: ((1.0 - remaining) * 100.0).clamp(0.0, 100.0) as f32, resets_at: when(&b, reset_key).unwrap_or(0) });
        }
    }
    out
}

pub fn parse_antigravity(text: &str) -> Vec<Bar> {
    let Some(groups) = JsonObject::Parse(&key(text)).ok().and_then(|r| obj(&r, "response")).and_then(|r| r.GetNamedArray(&key("groups")).ok()) else { return Vec::new() };
    parse_antigravity_groups(&groups, "displayName", "remainingFraction", "resetTime")
}

pub fn parse_antigravity_cli(text: &str) -> Vec<Bar> {
    let Some(json) = text.find('{').map(|i| &text[i..]) else { return Vec::new() };
    let Some(groups) = JsonObject::Parse(&key(json))
        .ok()
        .and_then(|r| obj(&r, "command"))
        .and_then(|c| obj(&c, "data"))
        .and_then(|d| d.GetNamedArray(&key("groups")).ok())
    else {
        return Vec::new();
    };
    parse_antigravity_groups(&groups, "name", "remaining_fraction", "reset_time")
}

pub fn parse_claude_history(text: &str) -> Option<(i64, Vec<Bar>)> {
    let samples = JsonObject::Parse(&key(text)).ok()?.GetNamedArray(&key("samples")).ok()?;
    let last = samples.GetObjectAt(samples.Size().ok()?.checked_sub(1)?).ok()?;
    let used = obj(&last, "u")?;
    let bars: Vec<Bar> = [("fh", false), ("sd", true)]
        .into_iter()
        .filter_map(|(k, weekly)| {
            let label = if weekly { tr("Tuần", "Week") } else { tr("5 giờ", "5 h") };
            Some(Bar { label: label.to_string(), weekly, used: num(&used, k)? as f32, resets_at: 0 })
        })
        .collect();
    (!bars.is_empty()).then_some(((num(&last, "t")? / 1000.0) as i64, bars))
}

fn rolled(mut bars: Vec<Bar>, now: i64) -> Vec<Bar> {
    for b in &mut bars {
        if b.resets_at > 0 && b.resets_at <= now {
            b.used = 0.0;
        }
    }
    bars
}

fn some(bars: Vec<Bar>) -> Option<Vec<Bar>> {
    (!bars.is_empty()).then_some(bars)
}

const CLAUDE_SAMPLE_MAX_AGE: i64 = 7 * 24 * 3600;
const CLAUDE_FIVE_HOURS: i64 = 5 * 3600;

fn read_claude_status_line() -> Option<(i64, Vec<Bar>)> {
    let path = PathBuf::from(std::env::var_os("APPDATA")?).join("PuwNotch").join("claude-limits.json");
    let written = std::fs::metadata(&path).ok()?.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs() as i64;
    Some((written, some(parse_claude(&std::fs::read_to_string(path).ok()?))?))
}

fn claude_data_dirs() -> Vec<PathBuf> {
    static KEPT: Mutex<Option<(Instant, Vec<PathBuf>)>> = Mutex::new(None);
    let mut kept = KEPT.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, dirs)) = kept.as_ref().filter(|(at, _)| at.elapsed() < Duration::from_secs(600)) {
        return dirs.clone();
    }
    let dirs = find_claude_data_dirs();
    *kept = Some((Instant::now(), dirs.clone()));
    dirs
}

fn find_claude_data_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(local) = std::env::var_os("LOCALAPPDATA").map(PathBuf::from) {
        dirs.extend(children(&local.join("Claude-Data")));
        for package in children(&local.join("Packages")) {
            if package.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.to_lowercase().contains("claude")) {
                dirs.push(package.join("LocalCache").join("Roaming").join("Claude"));
            }
        }
    }
    dirs.extend(std::env::var_os("APPDATA").map(|r| PathBuf::from(r).join("Claude")));
    dirs
}

fn read_claude_app() -> Option<(i64, Vec<Bar>)> {
    let dirs = claude_data_dirs();
    let found = dirs.iter().filter_map(|d| parse_claude_history(&std::fs::read_to_string(d.join("plan-usage-history.json")).ok()?)).max_by_key(|(at, _)| *at);
    if found.is_none() {
        static SAID: AtomicBool = AtomicBool::new(false);
        if !SAID.swap(true, Ordering::Relaxed) {
            crate::system::log(&format!("usage: no plan-usage-history.json of the Claude app in {} data folders", dirs.len()));
        }
    }
    found
}

fn newest_claude(status_line: Option<(i64, Vec<Bar>)>, app: Option<(i64, Vec<Bar>)>, now: i64) -> Option<(Vec<Bar>, i64)> {
    let app = app.filter(|(at, _)| now - at <= CLAUDE_SAMPLE_MAX_AGE).map(|(at, mut bars)| {
        if now - at > CLAUDE_FIVE_HOURS {
            bars.retain(|b| b.weekly);
        }
        (at, bars)
    }).filter(|(_, bars)| !bars.is_empty());
    match (status_line, app) {
        (Some((written, bars)), None) => Some((rolled(bars, now), written)),
        (status_line, Some((at, mut bars))) => {
            for bar in &mut bars {
                if let Some(o) = status_line.iter().flat_map(|(_, b)| b).find(|o| o.label == bar.label && o.resets_at > now) {
                    (bar.resets_at, bar.used) = (o.resets_at, bar.used.max(o.used));
                }
            }
            Some((bars, at))
        }
        (None, None) => None,
    }
}

fn read_claude() -> Option<(Vec<Bar>, i64)> {
    newest_claude(read_claude_status_line(), read_claude_app(), now_secs())
}

fn children(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir).map(|d| d.flatten().map(|e| e.path()).collect()).unwrap_or_default();
    v.sort_by(|a, b| b.file_name().cmp(&a.file_name()));
    v
}

fn read_codex() -> Option<(Vec<Bar>, Option<String>, i64)> {
    let root = PathBuf::from(std::env::var_os("USERPROFILE")?).join(".codex").join("sessions");
    let mut files: Vec<(std::time::SystemTime, PathBuf)> = children(&root).into_iter().flat_map(|y| children(&y)).flat_map(|m| children(&m)).flat_map(|d| children(&d))
        .filter_map(|f| Some((std::fs::metadata(&f).ok()?.modified().ok()?, f)))
        .collect();
    files.sort_by(|a, b| b.0.cmp(&a.0));
    let (at, bars, plan) = files.into_iter().take(CODEX_FILES).filter_map(|(_, f)| last_limits(&f)).max_by_key(|(at, _, _)| *at)?;
    let signed_in = std::fs::metadata(root.parent()?.join("auth.json")).ok()?.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs() as i64;
    (signed_in <= at + 5).then_some((bars, plan, at))
}

fn codex_time(line: &str) -> Option<i64> {
    iso_to_epoch(&JsonObject::Parse(&key(line)).ok()?.GetNamedString(&key("timestamp")).ok()?.to_string())
}

fn codex_plan(line: &str) -> Option<String> {
    let limits = JsonObject::Parse(&key(line)).ok().and_then(|r| obj(&r, "payload")).and_then(|p| obj(&p, "rate_limits"))?;
    limits.GetNamedString(&key("plan_type")).ok().map(|s| s.to_string()).filter(|s| !s.is_empty())
}

fn last_limits(path: &Path) -> Option<(i64, Vec<Bar>, Option<String>)> {
    let mut file = std::fs::File::open(path).ok()?;
    let len = file.metadata().ok()?.len();
    file.seek(SeekFrom::Start(len.saturating_sub(CODEX_TAIL))).ok()?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).ok()?;
    String::from_utf8_lossy(&bytes).lines().rev().filter(|l| l.contains("\"used_percent\"")).find_map(|l| Some((codex_time(l).unwrap_or(0), some(parse_codex_line(l))?, codex_plan(l))))
}

struct Process(HANDLE);

impl Drop for Process {
    fn drop(&mut self) {
        unsafe { let _ = CloseHandle(self.0); }
    }
}

#[derive(Debug, PartialEq)]
struct Hub {
    pid: u32,
    port: u16,
    token: String,
}

fn parse_hub(text: &str) -> Option<Hub> {
    let o = JsonObject::Parse(&key(text)).ok()?;
    let token = o.GetNamedString(&key("csrfToken")).ok()?.to_string();
    let port = num(&o, "httpPort")? as u16;
    let pid = num(&o, "pid")? as u32;
    (!token.is_empty() && port > 0).then_some(Hub { pid, port, token })
}

fn is_antigravity_server(pid: u32) -> bool {
    let Ok(h) = (unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }) else { return false };
    let _process = Process(h);
    let mut buf = [0u16; 520];
    let mut n = buf.len() as u32;
    if unsafe { QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, windows::core::PWSTR(buf.as_mut_ptr()), &mut n) }.is_err() {
        return false;
    }
    let path = String::from_utf16_lossy(&buf[..n as usize]).to_lowercase();
    path.contains("antigravity") && Path::new(&path).file_name().is_some_and(|f| f.to_string_lossy().starts_with("language_server"))
}

fn find_hub() -> Result<Hub, &'static str> {
    let home = std::env::var_os("USERPROFILE").ok_or("no USERPROFILE")?;
    let dir = PathBuf::from(home).join(".gemini").join("antigravity").join("daemon");
    let mut files: Vec<(std::time::SystemTime, PathBuf)> = std::fs::read_dir(&dir)
        .map_err(|_| "no ~/.gemini/antigravity/daemon folder")?
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with("hub_"))
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .collect();
    files.sort_by(|a, b| b.0.cmp(&a.0));
    files
        .iter()
        .filter_map(|(_, p)| parse_hub(&std::fs::read_to_string(p).ok()?))
        .find(|hub| is_antigravity_server(hub.pid))
        .ok_or("no hub_*.json belongs to a running Antigravity language_server")
}

fn log_ag_err(msg: &str) {
    use std::sync::atomic::AtomicI64;
    static LAST: AtomicI64 = AtomicI64::new(0);
    let now = now_secs();
    if now - LAST.load(Ordering::Relaxed) >= 60 {
        LAST.store(now, Ordering::Relaxed);
        crate::system::log(&format!("antigravity: {msg}"));
    }
}

#[derive(Clone)]
pub struct LocalServer {
    port: u16,
    token: String,
}

impl LocalServer {
    pub fn call(&self, method: &str, body: &str) -> Option<String> {
        post_local(self.port, &format!("/exa.language_server_pb.LanguageServerService/{method}"), &self.token, body)
    }
}

pub fn antigravity_server() -> Option<LocalServer> {
    match find_hub() {
        Ok(hub) => Some(LocalServer { port: hub.port, token: hub.token }),
        Err(reason) => {
            log_ag_err(reason);
            None
        }
    }
}

fn agy_cli_path() -> Option<PathBuf> {
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        let default = PathBuf::from(local).join("agy").join("bin").join("agy.exe");
        if default.is_file() {
            return Some(default);
        }
    }
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        for name in ["agy.exe", "agy.cmd"] {
            let candidate = dir.join(name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

fn read_antigravity_cli(spawn_ok: bool) -> Option<Vec<Bar>> {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    static CACHE: Mutex<Option<(Instant, Option<Vec<Bar>>)>> = Mutex::new(None);
    if let Ok(cache) = CACHE.lock() {
        if let Some((at, ref bars)) = *cache {
            let ttl = if bars.is_some() { AGY_CLI_POLL } else { AGY_CLI_RETRY };
            if !spawn_ok || at.elapsed() < ttl {
                return bars.clone();
            }
        }
    }
    if !spawn_ok {
        return None;
    }

    let bars = agy_cli_path().and_then(|exe| {
        let out = Command::new(exe)
            .args(["-p", "/usage", "--output-format", "json", "--print-timeout", "15s"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        some(parse_antigravity_cli(&String::from_utf8_lossy(&out.stdout)))
    });
    if let Ok(mut cache) = CACHE.lock() {
        *cache = Some((Instant::now(), bars.clone()));
    }
    bars
}

fn read_antigravity(allow_cli: bool) -> Option<Vec<Bar>> {
    if let Some(server) = antigravity_server() {
        if let Some(raw) = server.call("RetrieveUserQuotaSummary", "{}") {
            let bars = some(parse_antigravity(&raw));
            if bars.is_some() {
                return bars;
            }
            log_ag_err("quota response parsed 0 bars");
        } else {
            log_ag_err(&format!("RetrieveUserQuotaSummary failed on port {}", server.port));
        }
    }
    read_antigravity_cli(allow_cli)
}

fn post_local(port: u16, path: &str, token: &str, body: &str) -> Option<String> {
    struct Handle(*mut c_void);
    impl Drop for Handle {
        fn drop(&mut self) {
            unsafe { let _ = InternetCloseHandle(self.0); }
        }
    }
    unsafe {
        let session = InternetOpenW(w!("PUW-Notch/1.0 (Windows)"), INTERNET_OPEN_TYPE_DIRECT.0, PCWSTR::null(), PCWSTR::null(), 0);
        if session.is_null() {
            return None;
        }
        let session = Handle(session);
        let timeout = 5_000u32.to_ne_bytes();
        for option in [INTERNET_OPTION_CONNECT_TIMEOUT, INTERNET_OPTION_RECEIVE_TIMEOUT, INTERNET_OPTION_SEND_TIMEOUT] {
            let _ = InternetSetOptionW(Some(session.0), option, Some(timeout.as_ptr() as *const c_void), timeout.len() as u32);
        }
        let connection = InternetConnectW(session.0, w!("127.0.0.1"), port, PCWSTR::null(), PCWSTR::null(), INTERNET_SERVICE_HTTP, 0, None);
        if connection.is_null() {
            return None;
        }
        let connection = Handle(connection);
        let path: Vec<u16> = path.encode_utf16().chain([0]).collect();
        let request = HttpOpenRequestW(connection.0, w!("POST"), PCWSTR(path.as_ptr()), PCWSTR::null(), PCWSTR::null(), None, INTERNET_FLAG_RELOAD | INTERNET_FLAG_NO_UI | INTERNET_FLAG_NO_COOKIES, None);
        if request.is_null() {
            return None;
        }
        let request = Handle(request);
        let headers: Vec<u16> = format!("Content-Type: application/json\r\nConnect-Protocol-Version: 1\r\nX-Codeium-Csrf-Token: {token}\r\n").encode_utf16().collect();
        HttpSendRequestW(request.0, Some(&headers), Some(body.as_ptr() as *const c_void), body.len() as u32).ok()?;
        let (mut status, mut size) = (0u32, 4u32);
        HttpQueryInfoW(request.0, HTTP_QUERY_STATUS_CODE | HTTP_QUERY_FLAG_NUMBER, Some(&mut status as *mut u32 as *mut c_void), &mut size, None).ok()?;
        if status != 200 {
            return None;
        }
        let mut answer = Vec::new();
        let mut chunk = [0u8; 8192];
        loop {
            let mut read = 0u32;
            InternetReadFile(request.0, chunk.as_mut_ptr() as *mut c_void, chunk.len() as u32, &mut read).ok()?;
            if read == 0 || answer.len() > 256 * 1024 {
                break;
            }
            answer.extend_from_slice(&chunk[..read as usize]);
        }
        String::from_utf8(answer).ok()
    }
}

pub fn installed(app: App) -> bool {
    let home = std::env::var_os("USERPROFILE").map(PathBuf::from);
    let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    let roaming = std::env::var_os("APPDATA").map(PathBuf::from);
    match app {
        App::Claude => claude_data_dirs().iter().any(|d| d.is_dir()) || home.is_some_and(|h| h.join(".claude").is_dir()),
        App::Codex => home.is_some_and(|h| h.join(".codex").is_dir()),
        App::Antigravity => {
            local.is_some_and(|l| l.join("Programs").join("antigravity").is_dir())
                || roaming.is_some_and(|r| r.join("Antigravity").is_dir())
                || home.is_some_and(|h| h.join(".gemini").join("antigravity-cli").is_dir())
                || agy_cli_path().is_some()
        }
    }
}

fn read_all(allow_cli: bool) -> Snapshot {
    let now = now_secs();
    let present = APPS.map(installed);
    let codex = if present[App::Codex as usize] { read_codex() } else { None };
    let claude = if present[App::Claude as usize] { read_claude() } else { None };
    Snapshot {
        apps: [claude.as_ref().map(|(bars, _)| bars.clone()), codex.as_ref().map(|(bars, _, _)| rolled(bars.clone(), now)), if present[App::Antigravity as usize] { read_antigravity(allow_cli) } else { None }],
        present,
        plans: [None, codex.as_ref().and_then(|(_, plan, _)| plan.clone()), None],
        updated: [claude.map(|(_, at)| at), codex.map(|(_, _, at)| at), None],
    }
}

pub struct Monitor {
    shared: Arc<Mutex<Snapshot>>,
    open: Arc<AtomicBool>,
    thread: std::thread::Thread,
}

impl Monitor {
    pub fn start(hwnd: HWND) -> Monitor {
        let shared = Arc::new(Mutex::new(Snapshot::default()));
        let open = Arc::new(AtomicBool::new(false));
        let (mine, target, watching) = (shared.clone(), hwnd.0 as isize, open.clone());
        let thread = crate::system::spawn("usage", move || {
            unsafe { let _ = RoInitialize(RO_INIT_MULTITHREADED); }
            loop {
                while !crate::render::page_shown(crate::render::Page::Usage) {
                    std::thread::park_timeout(Duration::from_secs(5));
                }
                let now = read_all(watching.load(Ordering::Relaxed));
                if let Ok(mut s) = mine.lock() {
                    if *s != now {
                        *s = now;
                        unsafe { let _ = PostMessageW(Some(HWND(target as _)), WM_USAGE, WPARAM(0), LPARAM(0)); }
                    }
                }
                let started = Instant::now();
                loop {
                    let limit = if watching.load(Ordering::Relaxed) { POLL_OPEN } else { POLL };
                    match limit.checked_sub(started.elapsed()) {
                        Some(left) if !left.is_zero() => std::thread::park_timeout(left),
                        _ => break,
                    }
                }
            }
        })
        .thread()
        .clone();
        Monitor { shared, open, thread }
    }

    pub fn set_page_open(&self, open: bool) {
        if self.open.swap(open, Ordering::Relaxed) != open {
            self.thread.unpark();
        }
    }

    pub fn snapshot(&self) -> Snapshot {
        self.shared.lock().map(|s| s.clone()).unwrap_or_default()
    }
}

const WARN_AT: f32 = 80.0;
const HIGH_AT: f32 = 95.0;
const DAY_JUMP: f32 = 25.0;

const SAID_WARN: u8 = 1;
const SAID_HIGH: u8 = 2;
const SAID_DAY: u8 = 4;

struct Seen {
    resets_at: i64,
    day: i64,
    base: f32,
    said: u8,
}

pub struct Alert {
    pub app: App,
    pub bar: Bar,
    pub reason: Reason,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Reason {
    Warn,
    High,
    Day(f32),
}

impl Alert {
    pub fn text(&self, now: i64) -> (String, String) {
        let title = format!("{} · {}%", self.app.name(), self.bar.used.round());
        let resets = fill(tr("Làm mới sau {0}", "Resets in {0}"), &[&in_words(self.bar.resets_at, now)]);
        let body = match self.reason {
            Reason::Day(by) => fill(tr("Hôm nay đã dùng {0}% hạn mức ({1})", "Used today: {0}% of the limit ({1})"), &[&by.round(), &self.bar.label]),
            Reason::Warn | Reason::High => format!("{} ({}) · {}", tr("Sắp hết hạn mức", "Limit almost used"), self.bar.label, resets),
        };
        (title, body)
    }
}

#[derive(Default)]
pub struct Watch {
    seen: HashMap<String, Seen>,
}

impl Watch {
    pub fn check(&mut self, snap: &Snapshot, day: i64) -> Vec<Alert> {
        let mut out = Vec::new();
        for app in APPS {
            for bar in snap.get(app).unwrap_or(&[]).iter().filter(|b| b.weekly) {
                let seen = self.seen.entry(format!("{}:{}", app.name(), bar.label)).or_insert(Seen { resets_at: bar.resets_at, day, base: bar.used, said: 0 });
                if (seen.resets_at - bar.resets_at).abs() > 3600 {
                    *seen = Seen { resets_at: bar.resets_at, day, base: bar.used, said: 0 };
                }
                if seen.day != day {
                    (seen.day, seen.base, seen.said) = (day, bar.used, seen.said & !SAID_DAY);
                }
                let reason = if bar.used >= HIGH_AT && seen.said & SAID_HIGH == 0 {
                    seen.said |= SAID_HIGH | SAID_WARN;
                    Some(Reason::High)
                } else if bar.used >= WARN_AT && seen.said & SAID_WARN == 0 {
                    seen.said |= SAID_WARN;
                    Some(Reason::Warn)
                } else if bar.used - seen.base >= DAY_JUMP && seen.said & SAID_DAY == 0 {
                    seen.said |= SAID_DAY;
                    Some(Reason::Day(bar.used - seen.base))
                } else {
                    None
                };
                if let Some(reason) = reason {
                    out.push(Alert { app, bar: bar.clone(), reason });
                }
            }
        }
        out.sort_by(|a, b| b.bar.used.total_cmp(&a.bar.used));
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn weekly(used: f32) -> Snapshot {
        let mut s = Snapshot::default();
        s.apps[App::Codex as usize] = Some(vec![Bar { label: "Tuần".into(), weekly: true, used, resets_at: 1_000_000 }]);
        s
    }

    #[test]
    fn iso_times() {
        assert_eq!(iso_to_epoch("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(iso_to_epoch("2026-11-06T20:12:50Z"), Some(1_793_995_970));
        assert_eq!(iso_to_epoch("x"), None);
    }

    #[test]
    fn apps_are_read_as_they_write_their_limits() {
        let codex = r#"{"timestamp":"t","type":"event_msg","payload":{"type":"token_count","info":null,"rate_limits":{"limit_id":"codex","primary":{"used_percent":99.0,"window_minutes":10080,"resets_at":1793911204},"secondary":null}}}"#;
        let bars = parse_codex_line(codex);
        assert_eq!(bars.len(), 1);
        assert!(bars[0].weekly && bars[0].used == 99.0 && bars[0].resets_at == 1_793_911_204);
        assert!(parse_codex_line(r#"{"payload":{"rate_limits":{"primary":null,"secondary":null}}}"#).is_empty());
        assert_eq!(codex_time(r#"{"timestamp":"2026-11-06T20:12:50.123Z","payload":{}}"#), Some(1_793_995_970));
        let free = parse_codex_line(r#"{"payload":{"rate_limits":{"primary":{"used_percent":0.0,"window_minutes":43200,"resets_at":1796059769},"secondary":null,"plan_type":"free"}}}"#);
        assert_eq!((free[0].label.as_str(), free[0].weekly), ("30 ngày", true));
        assert_eq!(codex_plan(r#"{"payload":{"rate_limits":{"primary":null,"plan_type":"free"}}}"#).as_deref(), Some("free"));

        let claude = r#"{"model":{},"rate_limits":{"five_hour":{"used_percentage":19,"resets_at":1793000000},"seven_day":{"used_percentage":3.5,"resets_at":1793500000}}}"#;
        let bars = parse_claude(claude);
        assert_eq!((bars.len(), bars[0].weekly, bars[1].weekly, bars[1].used), (2, false, true, 3.5));
        assert!(parse_claude(r#"{"model":{}}"#).is_empty());

        let antigravity = r#"{"response":{"groups":[{"displayName":"Claude and GPT models","buckets":[{"bucketId":"3p-weekly","window":"weekly","remainingFraction":0.25,"resetTime":"2026-11-07T15:17:04Z"}]}]}}"#;
        let bars = parse_antigravity(antigravity);
        assert_eq!(bars.len(), 1);
        assert!(bars[0].weekly && bars[0].label.starts_with("Claude · GPT") && (bars[0].used - 75.0).abs() < 1e-3);
    }

    #[test]
    #[ignore = "reads the apps open on this PC and prints what each shows"]
    fn reads_this_pc() {
        let snap = read_all(true);
        for app in APPS {
            println!("{}: {:?}", app.name(), snap.get(app));
        }
    }

    #[test]
    fn the_claude_app_keeps_a_history_of_its_usage() {
        let (at, bars) = parse_claude_history(r#"{"version":2,"samples":[{"t":1000000,"org":"o","u":{"fh":5,"sd":1}},{"t":1793000000000,"org":"o","u":{"fh":36,"sd":8,"so":2}}]}"#).unwrap();
        assert_eq!(at, 1_793_000_000);
        assert_eq!((bars.len(), bars[0].used, bars[1].used, bars[1].weekly), (2, 36.0, 8.0, true), "the last sample; other keys are left out");
        assert!(parse_claude_history(r#"{"version":2,"samples":[]}"#).is_none());
    }

    #[test]
    fn the_larger_claude_reading_wins_and_borrows_reset_times() {
        let bar = |label: &str, used, resets_at| Bar { label: label.into(), weekly: label == "Tuần", used, resets_at };
        let hook = Some((100, vec![bar("5 giờ", 10.0, 5000), bar("Tuần", 4.0, 9000)]));
        let app = Some((200, vec![bar("5 giờ", 30.0, 0), bar("Tuần", 8.0, 0)]));
        let both = newest_claude(hook.clone(), app.clone(), 300).unwrap().0;
        assert_eq!((both[0].used, both[0].resets_at, both[1].used, both[1].resets_at), (30.0, 5000, 8.0, 9000));
        let ahead = Some((250, vec![bar("5 giờ", 50.0, 5000), bar("Tuần", 4.0, 9000)]));
        assert_eq!(newest_claude(ahead, app.clone(), 300).unwrap().0[0].used, 50.0, "a terminal that used more is later in the window");
        let stale = Some((299, hook.clone().unwrap().1));
        assert_eq!(newest_claude(stale, app.clone(), 300).unwrap().0[0].used, 30.0);
        assert_eq!(newest_claude(None, app.clone(), 300).unwrap().0[0].resets_at, 0);
        let (hours, at) = newest_claude(None, app.clone(), 200 + CLAUDE_FIVE_HOURS + 1).map(|(b, at)| (b.len(), at)).unwrap();
        assert_eq!((hours, at), (1, 200), "only the weekly figure");
        assert!(newest_claude(None, app, 200 + CLAUDE_SAMPLE_MAX_AGE + 1).is_none(), "a week old is not shown");
        assert!(newest_claude(None, None, 300).is_none());
    }

    #[test]
    fn windows_are_named_by_their_length() {
        for (minutes, label, long) in [(300.0, "5 giờ", false), (10080.0, "Tuần", true), (43200.0, "30 ngày", true), (2880.0, "2 ngày", false), (120.0, "2 giờ", false), (45.0, "45 phút", false)] {
            assert_eq!(window_label(minutes), (label.to_string(), long), "{minutes} min");
        }
    }

    #[test]
    #[ignore = "timing: prints what one round of the background polls costs on this PC"]
    fn poll_costs() {
        use std::time::Instant;
        let t = Instant::now();
        for _ in 0..20 {
            let _ = antigravity_server();
        }
        println!("antigravity_server (every 2 s): {:.2} ms per call", t.elapsed().as_secs_f64() * 1000.0 / 20.0);
        for (name, f) in [("claude", (|| { read_claude(); }) as fn()), ("codex", || { read_codex(); }), ("antigravity", || { read_antigravity(true); })] {
            let t = Instant::now();
            for _ in 0..5 {
                f();
            }
            println!("{name} read (every 60 s): {:.2} ms per call", t.elapsed().as_secs_f64() * 1000.0 / 5.0);
        }
    }

    #[test]
    fn a_passed_reset_reads_zero() {
        let bar = |at| Bar { label: String::new(), weekly: true, used: 80.0, resets_at: at };
        assert_eq!(rolled(vec![bar(100)], 200)[0].used, 0.0);
        assert_eq!(rolled(vec![bar(300)], 200)[0].used, 80.0);
    }

    #[test]
    fn alerts_speak_once_per_threshold_and_per_day() {
        let mut watch = Watch::default();
        assert!(watch.check(&weekly(10.0), 1).is_empty(), "first sight is only the baseline");
        assert_eq!(watch.check(&weekly(40.0), 1)[0].reason, Reason::Day(30.0));
        assert!(watch.check(&weekly(45.0), 1).is_empty(), "the daily jump speaks once a day");
        assert_eq!(watch.check(&weekly(81.0), 1)[0].reason, Reason::Warn);
        assert_eq!(watch.check(&weekly(96.0), 1)[0].reason, Reason::High);
        assert!(watch.check(&weekly(99.0), 1).is_empty());
        let mut next = weekly(5.0);
        next.apps[App::Codex as usize].as_mut().unwrap()[0].resets_at = 2_000_000;
        assert!(watch.check(&next, 2).is_empty());
        assert_eq!(watch.check(&weekly(85.0), 2)[0].reason, Reason::Warn);
    }

    #[test]
    fn parse_antigravity_cli_output() {
        let raw = r#"{"status":"SUCCESS","command":{"name":"usage","data":{"groups":[{"name":"Gemini Models","buckets":[{"id":"gemini-weekly","window":"weekly","remaining_fraction":0.95,"reset_time":"2027-01-04T12:53:44Z"},{"id":"gemini-5h","window":"5h","remaining_fraction":0.85,"reset_time":"2026-12-29T11:07:39Z"}]},{"name":"Claude and GPT models","buckets":[{"id":"3p-weekly","window":"weekly","remaining_fraction":1,"reset_time":"1970-01-01T00:00:00Z"}]}]}}}"#;
        let bars = parse_antigravity_cli(raw);
        assert_eq!(bars.len(), 3);
        assert!(bars[0].weekly && bars[0].label.starts_with("Gemini") && (bars[0].used - 5.0).abs() < 1e-2);
        assert!(!bars[1].weekly && bars[1].label.starts_with("Gemini") && (bars[1].used - 15.0).abs() < 1e-2);
        assert!(bars[2].weekly && bars[2].label.starts_with("Claude · GPT") && bars[2].used == 0.0);
        assert_eq!(bars[2].resets_at, 0);

        let with_prefix = format!("Fetching usage...\n{raw}");
        assert_eq!(parse_antigravity_cli(&with_prefix).len(), 3);
        assert!(parse_antigravity_cli("no json here").is_empty());
        assert!(parse_antigravity_cli(r#"{"status":"ERROR"}"#).is_empty());
    }

    #[test]
    fn antigravity_hub_file_gives_port_and_token() {
        let hub = r#"{"pid":16184,"httpsPort":50924,"httpPort":50925,"lsVersion":"2.34.0","csrfToken":"tok-42"}"#;
        assert_eq!(parse_hub(hub), Some(Hub { pid: 16184, port: 50925, token: "tok-42".into() }));
        assert_eq!(parse_hub(r#"{"pid":1,"httpPort":50925,"csrfToken":""}"#), None);
        assert_eq!(parse_hub(r#"{"pid":1,"csrfToken":"x"}"#), None);
        assert!(!is_antigravity_server(std::process::id()));
    }
}
