use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, TcpListener, TcpStream, UdpSocket};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use windows::core::{s, w, Interface, HSTRING, PCWSTR};
use windows::Data::Json::{IJsonValue, JsonObject};
use windows::Win32::Foundation::{GetLastError, HANDLE, HGLOBAL, HWND, LPARAM, WPARAM};
use windows::Win32::Networking::WinHttp::{
    WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest, WinHttpQueryHeaders,
    WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest, WinHttpSetOption,
    WinHttpSetStatusCallback, WinHttpSetTimeouts, WinHttpWriteData, WINHTTP_ACCESS_TYPE_NO_PROXY,
    WINHTTP_CALLBACK_FLAG_SECURE_FAILURE, WINHTTP_CALLBACK_STATUS_SECURE_FAILURE,
    WINHTTP_FLAG_SECURE, WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_2, WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_3,
    WINHTTP_OPEN_REQUEST_FLAGS, WINHTTP_OPTION_CLIENT_CERT_CONTEXT,
    WINHTTP_OPTION_SECURE_PROTOCOLS, WINHTTP_OPTION_SECURITY_FLAGS, WINHTTP_QUERY_FLAG_NUMBER,
    WINHTTP_QUERY_STATUS_CODE,
};
use windows_collections::{IIterable, IKeyValuePair};
use windows::Win32::Security::Cryptography::{
    CertCreateSelfSignCertificate, CertFreeCertificateContext, CertStrToNameW, CryptAcquireContextW,
    CryptDestroyKey, CryptGenKey, CryptReleaseContext, ALG_ID, AT_KEYEXCHANGE, CERT_CONTEXT,
    CERT_CREATE_SELFSIGN_FLAGS, CERT_X500_NAME_STR, CRYPT_ALGORITHM_IDENTIFIER,
    CRYPT_DELETEKEYSET, CRYPT_EXPORTABLE, CRYPT_INTEGER_BLOB, CRYPT_KEY_FLAGS, CRYPT_KEY_PROV_INFO,
    CRYPT_NEWKEYSET, CRYPT_SILENT, HCRYPTPROV_OR_NCRYPT_KEY_HANDLE, PROV_RSA_AES,
    X509_ASN_ENCODING,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_INPROC_SERVER,
    COINIT_APARTMENTTHREADED,
};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, SetClipboardData,
};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows::Win32::System::Ole::CF_UNICODETEXT;
use windows::Win32::UI::Shell::{
    FileOpenDialog, IFileOpenDialog, FOS_ALLOWMULTISELECT, FOS_FILEMUSTEXIST, FOS_FORCEFILESYSTEM,
    SIGDN_FILESYSPATH,
};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

use crate::i18n::tr;
use crate::system;

pub const WM_LOCALSEND: u32 = WM_APP + 17;

const MULTICAST_ADDR: Ipv4Addr = Ipv4Addr::new(224, 0, 0, 167);
const DEFAULT_PORT: u16 = 53317;
const PROTOCOL_VER: &str = "2.1";
const CHUNK_SIZE: usize = 64 * 1024;
const INCOMING_TIMEOUT: Duration = Duration::from_secs(60);
const DEVICE_TTL: Duration = Duration::from_secs(45);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DeviceType {
    Mobile,
    Desktop,
    Web,
    Headless,
}

impl DeviceType {
    fn from_str(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "mobile" => Self::Mobile,
            "web" => Self::Web,
            "headless" => Self::Headless,
            _ => Self::Desktop,
        }
    }

    pub fn glyph(self) -> &'static str {
        match self {
            Self::Mobile => "\u{E8EA}",
            Self::Desktop => "\u{E7F8}",
            Self::Web => "\u{E774}",
            Self::Headless => "\u{E977}",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Mobile => "Mobile",
            Self::Desktop => "Desktop",
            Self::Web => "Web",
            Self::Headless => "Server",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Device {
    pub id: String,
    pub alias: String,
    pub model: String,
    pub device_type: DeviceType,
    pub ip: String,
    pub port: u16,
    pub https: bool,
    pub last_seen: Instant,
}

#[derive(Clone, Debug)]
pub struct QueuedItem {
    pub name: String,
    pub size: u64,
    pub path: Option<PathBuf>,
    pub text: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Incoming {
    pub from_alias: String,
    pub from_type: DeviceType,
    pub file_count: usize,
    pub total_bytes: u64,
    pub text_preview: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Transfer {
    pub sending: bool,
    pub progress: f32,
    pub done: bool,
    pub error: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    pub devices: Vec<Device>,
    pub queued: Vec<QueuedItem>,
    pub incoming: Option<Incoming>,
    pub transfer: Option<Transfer>,
}

impl Snapshot {
    pub fn button_mask(&self) -> usize {
        (!self.queued.is_empty() as usize)
            | ((self.transfer.is_some() as usize) << 1)
            | ((self.incoming.is_some() as usize) << 2)
    }
}

struct PendingSession {
    files: HashMap<String, (String, String, u64)>, // file_id -> (token, file_name, size)
    total_bytes: u64,
    received_bytes: u64,
    completed_files: usize,
    peer_alias: String,
    saved_dir: Option<PathBuf>,
    cancelled: bool,
}

struct Inner {
    active: bool,
    page_open: bool,
    alias: String,
    fingerprint: String,
    port: u16,
    devices: Vec<Device>,
    queued: Vec<QueuedItem>,
    incoming: Option<Incoming>,
    incoming_tx: Option<Sender<bool>>,
    transfer: Option<Transfer>,
    sessions: HashMap<String, PendingSession>,
    cancel_flag: Arc<AtomicBool>,
    client_cert: Option<Arc<ClientCert>>,
    picked_ready: bool,
    done_banner: Option<(String, String, Option<PathBuf>)>,
}

pub struct LocalSend {
    hwnd: isize,
    inner: Arc<Mutex<Inner>>,
    stop_flag: Option<Arc<AtomicBool>>,
}

impl LocalSend {
    /// Initializes LocalSend strictly idle (no sockets opened, 0% CPU until page opens).
    pub fn new(hwnd: HWND) -> Self {
        let alias = std::env::var("COMPUTERNAME").unwrap_or_else(|_| "PUW-PC".into());
        let fingerprint = format!(
            "puw-{:x}-{}",
            std::process::id(),
            alias.bytes().fold(0u64, |a, b| a.wrapping_mul(131).wrapping_add(b as u64))
        );
        Self {
            hwnd: hwnd.0 as isize,
            inner: Arc::new(Mutex::new(Inner {
                active: false,
                page_open: false,
                alias,
                fingerprint,
                port: DEFAULT_PORT,
                devices: Vec::new(),
                queued: Vec::new(),
                incoming: None,
                incoming_tx: None,
                transfer: None,
                sessions: HashMap::new(),
                cancel_flag: Arc::new(AtomicBool::new(false)),
                client_cert: None,
                picked_ready: false,
                done_banner: None,
            })),
            stop_flag: None,
        }
    }

    pub fn set_page_open(&mut self, open: bool) {
        let should_start;
        let should_stop;
        {
            let mut g = self.inner.lock().unwrap();
            g.page_open = open;
            if open {
                should_start = !g.active;
                should_stop = false;
            } else {
                let busy = g.transfer.as_ref().is_some_and(|t| !t.done && t.error.is_none())
                    || g.incoming.is_some();
                should_start = false;
                should_stop = g.active && !busy;
            }
        }
        if should_start {
            self.start_worker();
        } else if should_stop {
            self.stop_worker();
        }
    }

    fn start_worker(&mut self) {
        if self.stop_flag.is_some() {
            return;
        }
        let stop = Arc::new(AtomicBool::new(false));
        self.stop_flag = Some(stop.clone());
        let inner = self.inner.clone();
        let hwnd = self.hwnd;
        {
            let mut g = inner.lock().unwrap();
            g.active = true;
            g.devices.clear();
        }
        system::spawn("localsend", move || run_worker(hwnd, inner, stop));
        notify_ui(hwnd);
    }

    fn stop_worker(&mut self) {
        if let Some(stop) = self.stop_flag.take() {
            stop.store(true, Ordering::Relaxed);
        }
        let mut g = self.inner.lock().unwrap();
        g.active = false;
        g.devices.clear();
        g.incoming = None;
        g.incoming_tx = None;
        g.sessions.clear();
        g.client_cert = None;
    }

    pub fn refresh(&mut self) {
        let (active, alias, fp, port) = {
            let g = self.inner.lock().unwrap();
            (g.active, g.alias.clone(), g.fingerprint.clone(), g.port)
        };
        if active {
            system::spawn("localsend-ping", move || {
                send_multicast_announce(&alias, &fp, port, true);
            });
        }
    }

    pub fn queue_files(&mut self, paths: Vec<PathBuf>) {
        let mut g = self.inner.lock().unwrap();
        for p in paths {
            if let Ok(meta) = fs::metadata(&p) {
                if meta.is_file() {
                    let name = p
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_else(|| "file".into());
                    g.queued.push(QueuedItem {
                        name,
                        size: meta.len(),
                        path: Some(p),
                        text: None,
                    });
                }
            }
        }
        g.transfer = None;
        notify_ui(self.hwnd);
    }

    pub fn queue_text(&mut self, text: String) {
        let trimmed = text.trim().to_string();
        if trimmed.is_empty() {
            return;
        }
        let mut g = self.inner.lock().unwrap();
        let bytes = trimmed.len() as u64;
        g.queued.clear();
        g.queued.push(QueuedItem {
            name: tr("Chữ từ Clipboard", "Clipboard text", "剪贴板文本").into(),
            size: bytes,
            path: None,
            text: Some(trimmed),
        });
        g.transfer = None;
        notify_ui(self.hwnd);
    }

    pub fn clear_queue(&mut self) {
        let mut g = self.inner.lock().unwrap();
        g.queued.clear();
        g.transfer = None;
        notify_ui(self.hwnd);
    }

    pub fn pick_files_async(&mut self) {
        let inner = self.inner.clone();
        let hwnd = self.hwnd;
        system::spawn("localsend-pick", move || {
            let paths = open_file_dialog();
            if !paths.is_empty() {
                let mut g = inner.lock().unwrap();
                for p in paths {
                    if let Ok(meta) = fs::metadata(&p) {
                        if meta.is_file() {
                            let name = p
                                .file_name()
                                .map(|n| n.to_string_lossy().into_owned())
                                .unwrap_or_else(|| "file".into());
                            g.queued.push(QueuedItem {
                                name,
                                size: meta.len(),
                                path: Some(p),
                                text: None,
                            });
                        }
                    }
                }
                g.transfer = None;
                g.picked_ready = true;
                notify_ui(hwnd);
            }
        });
    }

    pub fn take_picked_ready(&mut self) -> bool {
        let mut g = self.inner.lock().unwrap();
        let v = g.picked_ready;
        g.picked_ready = false;
        v
    }

    pub fn respond_incoming(&mut self, accept: bool) {
        let mut g = self.inner.lock().unwrap();
        if let Some(tx) = g.incoming_tx.take() {
            let _ = tx.send(accept);
        }
        if !accept {
            g.incoming = None;
            if !g.page_open {
                drop(g);
                self.stop_worker();
                return;
            }
        }
        notify_ui(self.hwnd);
    }

    pub fn send_to(&mut self, device_idx: usize) {
        let (device, items, alias, fp, port, cancel, cert) = {
            let mut g = self.inner.lock().unwrap();
            let Some(dev) = g.devices.get(device_idx).cloned() else { return };
            if g.queued.is_empty() {
                return;
            }
            if g.transfer.as_ref().is_some_and(|t| !t.done && t.error.is_none()) {
                return;
            }
            let cancel = Arc::new(AtomicBool::new(false));
            g.cancel_flag = cancel.clone();
            g.transfer = Some(Transfer {
                sending: true,
                progress: 0.0,
                done: false,
                error: None,
            });
            (dev, g.queued.clone(), g.alias.clone(), g.fingerprint.clone(), g.port, cancel, g.client_cert.clone())
        };
        let inner = self.inner.clone();
        let hwnd = self.hwnd;
        notify_ui(hwnd);
        system::spawn("localsend-send", move || {
            let res = perform_send(&device, &items, &alias, &fp, port, cert.as_deref(), &cancel, &inner, hwnd);
            let mut g = inner.lock().unwrap();
            match res {
                Ok(()) => {
                    g.transfer = Some(Transfer {
                        sending: true,
                        progress: 1.0,
                        done: true,
                        error: None,
                    });
                    g.queued.clear();
                    g.done_banner = Some((
                        "LocalSend".into(),
                        format!("{} {}", tr("Đã gửi xong sang", "Sent to", "已发送到"), device.alias),
                        None,
                    ));
                }
                Err(msg) => {
                    g.transfer = Some(Transfer {
                        sending: true,
                        progress: 0.0,
                        done: false,
                        error: Some(msg),
                    });
                }
            }
            notify_ui(hwnd);
        });
    }

    pub fn cancel_transfer(&mut self) {
        let should_stop;
        {
            let mut g = self.inner.lock().unwrap();
            g.cancel_flag.store(true, Ordering::Relaxed);
            g.transfer = None;
            should_stop = !g.page_open && g.incoming.is_none();
        }
        if should_stop {
            self.stop_worker();
        }
        notify_ui(self.hwnd);
    }

    pub fn take_done_banner(&mut self) -> Option<(String, String, Option<PathBuf>)> {
        let mut g = self.inner.lock().unwrap();
        let b = g.done_banner.take();
        let should_stop = !g.page_open
            && g.active
            && g.transfer.as_ref().is_none_or(|t| t.done || t.error.is_some())
            && g.incoming.is_none();
        drop(g);
        if should_stop {
            self.stop_worker();
        }
        b
    }

    pub fn bubble_progress(&self) -> Option<f32> {
        let g = self.inner.lock().unwrap();
        if g.page_open {
            return None;
        }
        g.transfer
            .as_ref()
            .filter(|t| !t.done && t.error.is_none())
            .map(|t| t.progress)
    }

    pub fn snapshot(&self) -> Snapshot {
        let mut g = self.inner.lock().unwrap();
        let now = Instant::now();
        g.devices.retain(|d| now.duration_since(d.last_seen) < DEVICE_TTL);
        Snapshot {
            devices: g.devices.clone(),
            queued: g.queued.clone(),
            incoming: g.incoming.clone(),
            transfer: g.transfer.clone(),
        }
    }

    #[cfg(test)]
    fn is_active(&self) -> bool {
        self.inner.lock().unwrap().active
    }
}

fn notify_ui(hwnd: isize) {
    if hwnd != 0 {
        unsafe {
            let _ = PostMessageW(Some(HWND(hwnd as _)), WM_LOCALSEND, WPARAM(0), LPARAM(0));
        }
    }
}

fn detect_lan_ip() -> Ipv4Addr {
    if let Ok(sock) = UdpSocket::bind("0.0.0.0:0") {
        if sock.connect("8.8.8.8:80").is_ok() {
            if let Ok(SocketAddr::V4(addr)) = sock.local_addr() {
                let ip = *addr.ip();
                if !ip.is_loopback() && !ip.is_unspecified() {
                    return ip;
                }
            }
        }
    }
    Ipv4Addr::UNSPECIFIED
}

fn device_info_json(alias: &str, fp: &str, port: u16, announce: Option<bool>) -> String {
    let ann = match announce {
        Some(v) => format!(",\"announce\":{v}"),
        None => String::new(),
    };
    format!(
        "{{\"alias\":\"{}\",\"version\":\"{}\",\"deviceModel\":\"Windows\",\"deviceType\":\"desktop\",\"fingerprint\":\"{}\",\"port\":{},\"protocol\":\"http\",\"download\":false{}}}",
        json_escape(alias),
        PROTOCOL_VER,
        json_escape(fp),
        port,
        ann
    )
}

fn send_multicast_announce(alias: &str, fp: &str, port: u16, announce: bool) {
    let lan_ip = detect_lan_ip();
    let bind_addr = SocketAddrV4::new(lan_ip, 0);
    let sock = UdpSocket::bind(bind_addr).or_else(|_| UdpSocket::bind("0.0.0.0:0"));
    if let Ok(sock) = sock {
        let payload = device_info_json(alias, fp, port, Some(announce));
        let _ = sock.send_to(payload.as_bytes(), SocketAddrV4::new(MULTICAST_ADDR, DEFAULT_PORT));
    }
}

/// Making the RSA key takes 50 ms or more, so it happens here and never on the thread that draws.
fn ensure_client_cert(inner: &Mutex<Inner>, stop: &AtomicBool) {
    if inner.lock().unwrap().client_cert.is_some() {
        return;
    }
    let Some(cert) = ClientCert::create() else { return };
    let mut g = inner.lock().unwrap();
    if !stop.load(Ordering::Relaxed) && g.client_cert.is_none() {
        g.fingerprint = cert.fingerprint.clone();
        g.client_cert = Some(Arc::new(cert));
    }
}

fn run_worker(hwnd: isize, inner: Arc<Mutex<Inner>>, stop: Arc<AtomicBool>) {
    ensure_client_cert(&inner, &stop);
    let lan_ip = detect_lan_ip();
    let listener = TcpListener::bind(("0.0.0.0", DEFAULT_PORT))
        .or_else(|_| TcpListener::bind(("0.0.0.0", 0)));
    let Ok(listener) = listener else {
        let mut g = inner.lock().unwrap();
        g.active = false;
        notify_ui(hwnd);
        return;
    };
    let port = listener.local_addr().map(|a| a.port()).unwrap_or(DEFAULT_PORT);
    let _ = listener.set_nonblocking(true);

    let udp = UdpSocket::bind(("0.0.0.0", DEFAULT_PORT))
        .or_else(|_| UdpSocket::bind(("0.0.0.0", 0)));
    if let Ok(ref sock) = udp {
        let _ = sock.set_read_timeout(Some(Duration::from_millis(60)));
        if sock.join_multicast_v4(&MULTICAST_ADDR, &lan_ip).is_err() {
            let _ = sock.join_multicast_v4(&MULTICAST_ADDR, &Ipv4Addr::UNSPECIFIED);
        }
    }

    let (alias, fp) = {
        let mut g = inner.lock().unwrap();
        g.port = port;
        (g.alias.clone(), g.fingerprint.clone())
    };
    send_multicast_announce(&alias, &fp, port, true);

    let mut buf = [0u8; 4096];
    let mut last_announce = Instant::now();

    while !stop.load(Ordering::Relaxed) {
        // Accept pending HTTP connections
        while let Ok((stream, addr)) = listener.accept() {
            if stop.load(Ordering::Relaxed) {
                break;
            }
            let inner_c = inner.clone();
            let peer_ip = match addr.ip() {
                std::net::IpAddr::V4(v4) => v4.to_string(),
                std::net::IpAddr::V6(v6) => v6.to_string(),
            };
            system::spawn("localsend-http", move || {
                handle_http(stream, &peer_ip, hwnd, &inner_c);
            });
        }

        // Poll UDP multicast discovery
        if let Ok(ref sock) = udp {
            if let Ok((n, src)) = sock.recv_from(&mut buf) {
                if let Ok(text) = std::str::from_utf8(&buf[..n]) {
                    if let Some((dev, want_reply)) = parse_peer_json(text, &src.ip().to_string(), &fp) {
                        upsert_device(&inner, dev, hwnd);
                        if want_reply {
                            let reply = device_info_json(&alias, &fp, port, Some(false));
                            let _ = sock.send_to(reply.as_bytes(), src);
                        }
                    }
                }
            }
        }

        if last_announce.elapsed() >= Duration::from_secs(6) {
            send_multicast_announce(&alias, &fp, port, true);
            last_announce = Instant::now();
        }

        std::thread::sleep(Duration::from_millis(35));
    }
}

fn upsert_device(inner: &Arc<Mutex<Inner>>, dev: Device, hwnd: isize) {
    let mut g = inner.lock().unwrap();
    if let Some(existing) = g.devices.iter_mut().find(|d| d.id == dev.id || d.ip == dev.ip) {
        *existing = dev;
    } else {
        g.devices.push(dev);
    }
    notify_ui(hwnd);
}

fn parse_peer_json(text: &str, ip: &str, self_fp: &str) -> Option<(Device, bool)> {
    let obj = JsonObject::Parse(&HSTRING::from(text)).ok()?;
    let fp = json_str(&obj, "fingerprint").unwrap_or_default();
    if fp.is_empty() || fp == self_fp {
        return None;
    }
    let alias = json_str(&obj, "alias").unwrap_or_else(|| ip.to_string());
    let model = json_str(&obj, "deviceModel").unwrap_or_default();
    let dtype = DeviceType::from_str(&json_str(&obj, "deviceType").unwrap_or_default());
    let port = obj.GetNamedNumber(&HSTRING::from("port")).ok().map(|v| v as u16).unwrap_or(DEFAULT_PORT);
    let https = json_str(&obj, "protocol").as_deref() == Some("https");
    let announce = obj.GetNamedBoolean(&HSTRING::from("announce")).unwrap_or(false);
    Some((
        Device {
            id: fp,
            alias,
            model,
            device_type: dtype,
            ip: ip.to_string(),
            port,
            https,
            last_seen: Instant::now(),
        },
        announce,
    ))
}

fn handle_http(stream: TcpStream, peer_ip: &str, hwnd: isize, inner: &Arc<Mutex<Inner>>) {
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(30)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(30)));

    let Ok(write_stream) = stream.try_clone() else { return };
    let mut reader = BufReader::new(stream);
    let mut req_line = String::new();
    if reader.read_line(&mut req_line).unwrap_or(0) == 0 {
        return;
    }
    let mut parts = req_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let target = parts.next().unwrap_or("");

    let mut content_len: usize = 0;
    let mut chunked = false;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 {
            break;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            break;
        }
        if let Some((k, v)) = trimmed.split_once(':') {
            if k.eq_ignore_ascii_case("content-length") {
                content_len = v.trim().parse().unwrap_or(0);
            } else if k.eq_ignore_ascii_case("transfer-encoding") && v.to_ascii_lowercase().contains("chunked") {
                chunked = true;
            }
        }
    }

    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    let mut writer = write_stream;

    if method == "GET" && path == "/api/localsend/v2/info" {
        let (alias, fp, port) = {
            let g = inner.lock().unwrap();
            (g.alias.clone(), g.fingerprint.clone(), g.port)
        };
        send_http_json(&mut writer, 200, &device_info_json(&alias, &fp, port, None));
        return;
    }

    if method == "POST" && path == "/api/localsend/v2/register" {
        let body = read_body_string(&mut reader, content_len, chunked, 64 * 1024);
        let self_fp = inner.lock().unwrap().fingerprint.clone();
        if let Some((dev, _)) = parse_peer_json(&body, peer_ip, &self_fp) {
            upsert_device(inner, dev, hwnd);
        }
        let (alias, fp, port) = {
            let g = inner.lock().unwrap();
            (g.alias.clone(), g.fingerprint.clone(), g.port)
        };
        send_http_json(&mut writer, 200, &device_info_json(&alias, &fp, port, None));
        return;
    }

    if method == "POST" && path == "/api/localsend/v2/prepare-upload" {
        let body = read_body_string(&mut reader, content_len, chunked, 512 * 1024);
        let Ok(root) = JsonObject::Parse(&HSTRING::from(&body)) else {
            send_http_status(&mut writer, 400, "Bad Request");
            return;
        };
        let (from_alias, from_type) = match root.GetNamedObject(&HSTRING::from("info")) {
            Ok(info) => (
                json_str(&info, "alias").unwrap_or_else(|| peer_ip.to_string()),
                DeviceType::from_str(&json_str(&info, "deviceType").unwrap_or_default()),
            ),
            Err(_) => (peer_ip.to_string(), DeviceType::Mobile),
        };
        let Ok(files_obj) = root.GetNamedObject(&HSTRING::from("files")) else {
            send_http_status(&mut writer, 400, "Bad Request");
            return;
        };

        let mut parsed_files: Vec<(String, String, u64, Option<String>)> = Vec::new();
        let mut total_bytes: u64 = 0;
        let mut text_only: Option<String> = None;

        if let Ok(iter) = files_obj.cast::<IIterable<IKeyValuePair<HSTRING, IJsonValue>>>() {
            for pair in iter {
                let Ok(k) = pair.Key() else { continue };
                let fid = k.to_string();
                if let Ok(fobj) = files_obj.GetNamedObject(&k) {
                    let fname = json_str(&fobj, "fileName").unwrap_or_else(|| "file".into());
                    let size = fobj.GetNamedNumber(&HSTRING::from("size")).unwrap_or(0.0) as u64;
                    let ftype = json_str(&fobj, "fileType").unwrap_or_default();
                    let preview = json_str(&fobj, "preview");
                    if parsed_files.is_empty() && ftype.starts_with("text/") {
                        text_only = preview.clone();
                    } else {
                        text_only = None;
                    }
                    total_bytes += size;
                    parsed_files.push((fid, sanitize_filename(&fname), size, preview));
                }
            }
        }

        if parsed_files.is_empty() {
            send_http_status(&mut writer, 400, "No files");
            return;
        }

        let session_id = format!("s-{}", Instant::now().elapsed().as_nanos() ^ (total_bytes as u128));
        let (tx, rx) = mpsc::channel::<bool>();
        {
            let mut g = inner.lock().unwrap();
            if g.incoming.is_some() {
                send_http_status(&mut writer, 409, "Busy");
                return;
            }
            g.incoming = Some(Incoming {
                from_alias: from_alias.clone(),
                from_type,
                file_count: parsed_files.len(),
                total_bytes,
                text_preview: text_only.clone(),
            });
            g.incoming_tx = Some(tx);
        }
        notify_ui(hwnd);

        let accepted = rx.recv_timeout(INCOMING_TIMEOUT).unwrap_or(false);
        {
            let mut g = inner.lock().unwrap();
            g.incoming = None;
            g.incoming_tx = None;
        }
        if !accepted {
            notify_ui(hwnd);
            send_http_status(&mut writer, 403, "Declined");
            return;
        }

        // Text-only transfer: copy to clipboard and respond 204 No Content (LocalSend v2 spec)
        if let Some(txt) = text_only {
            set_clipboard_text(&txt);
            {
                let mut g = inner.lock().unwrap();
                g.transfer = Some(Transfer {
                    sending: false,
                    progress: 1.0,
                    done: true,
                    error: None,
                });
                g.done_banner = Some((
                    "LocalSend".into(),
                    format!("{} {}", tr("Đã chép chữ từ", "Copied text from", "已复制文本，来自"), from_alias),
                    None,
                ));
            }
            notify_ui(hwnd);
            send_http_status(&mut writer, 204, "No Content");
            return;
        }

        let mut token_map = HashMap::new();
        let mut resp_files = Vec::new();
        for (idx, (fid, fname, size, _)) in parsed_files.into_iter().enumerate() {
            let tok = format!("tok-{idx}-{}", session_id);
            resp_files.push(format!("\"{}\":\"{}\"", json_escape(&fid), json_escape(&tok)));
            token_map.insert(fid, (tok, fname, size));
        }

        {
            let mut g = inner.lock().unwrap();
            g.cancel_flag = Arc::new(AtomicBool::new(false));
            g.sessions.insert(
                session_id.clone(),
                PendingSession {
                    files: token_map,
                    total_bytes,
                    received_bytes: 0,
                    completed_files: 0,
                    peer_alias: from_alias.clone(),
                    saved_dir: None,
                    cancelled: false,
                },
            );
            g.transfer = Some(Transfer {
                sending: false,
                progress: 0.0,
                done: false,
                error: None,
            });
        }
        notify_ui(hwnd);

        let json = format!(
            "{{\"sessionId\":\"{}\",\"files\":{{{}}}}}",
            json_escape(&session_id),
            resp_files.join(",")
        );
        send_http_json(&mut writer, 200, &json);
        return;
    }

    if method == "POST" && path == "/api/localsend/v2/upload" {
        let sid = query_param(query, "sessionId").unwrap_or_default();
        let fid = query_param(query, "fileId").unwrap_or_default();
        let tok = query_param(query, "token").unwrap_or_default();

        let (fname, cancel_flag) = {
            let g = inner.lock().unwrap();
            let Some(sess) = g.sessions.get(&sid) else {
                send_http_status(&mut writer, 403, "Invalid session");
                return;
            };
            if sess.cancelled {
                send_http_status(&mut writer, 409, "Cancelled");
                return;
            }
            let Some((expected_tok, fname, _)) = sess.files.get(&fid) else {
                send_http_status(&mut writer, 403, "Invalid file");
                return;
            };
            if expected_tok != &tok {
                send_http_status(&mut writer, 403, "Invalid token");
                return;
            }
            (fname.clone(), g.cancel_flag.clone())
        };

        let dir = downloads_dir();
        let _ = fs::create_dir_all(&dir);
        let dest = unique_path(&dir, &fname);
        let Ok(mut file) = File::create(&dest) else {
            send_http_status(&mut writer, 500, "Cannot create file");
            return;
        };

        let ok = stream_body_to_file(&mut reader, content_len, chunked, &mut file, &cancel_flag, |delta| {
            let mut g = inner.lock().unwrap();
            if let Some(sess) = g.sessions.get_mut(&sid) {
                sess.received_bytes += delta as u64;
                let prog = if sess.total_bytes > 0 {
                    (sess.received_bytes as f32 / sess.total_bytes as f32).clamp(0.0, 1.0)
                } else {
                    0.5
                };
                if let Some(ref mut t) = g.transfer {
                    t.progress = prog;
                }
            }
            notify_ui(hwnd);
        });

        drop(file);
        if !ok {
            let _ = fs::remove_file(&dest);
            send_http_status(&mut writer, 499, "Cancelled");
            return;
        }

        {
            let mut g = inner.lock().unwrap();
            if let Some(sess) = g.sessions.get_mut(&sid) {
                sess.completed_files += 1;
                sess.saved_dir = Some(dir.clone());
                if sess.completed_files >= sess.files.len() {
                    let peer = sess.peer_alias.clone();
                    let count = sess.files.len();
                    g.sessions.remove(&sid);
                    g.transfer = Some(Transfer {
                        sending: false,
                        progress: 1.0,
                        done: true,
                        error: None,
                    });
                    g.done_banner = Some((
                        "LocalSend".into(),
                        format!("{} {} {} ({peer})", tr("Đã nhận", "Received", "已接收"), count, tr("tệp vào Downloads", "files to Downloads", "个文件已存入下载文件夹")),
                        Some(dir),
                    ));
                }
            }
        }
        notify_ui(hwnd);
        send_http_status(&mut writer, 200, "OK");
        return;
    }

    if method == "POST" && path == "/api/localsend/v2/cancel" {
        let sid = query_param(query, "sessionId").unwrap_or_default();
        let mut g = inner.lock().unwrap();
        if let Some(sess) = g.sessions.get_mut(&sid) {
            sess.cancelled = true;
        }
        g.cancel_flag.store(true, Ordering::Relaxed);
        g.transfer = None;
        notify_ui(hwnd);
        send_http_status(&mut writer, 200, "OK");
        return;
    }

    send_http_status(&mut writer, 404, "Not Found");
}

fn send_http_status(w: &mut TcpStream, code: u16, msg: &str) {
    let resp = format!("HTTP/1.1 {code} {msg}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
    let _ = w.write_all(resp.as_bytes());
}

fn send_http_json(w: &mut TcpStream, code: u16, json: &str) {
    let resp = format!(
        "HTTP/1.1 {code} OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{json}",
        json.len()
    );
    let _ = w.write_all(resp.as_bytes());
}

fn read_body_string(reader: &mut BufReader<TcpStream>, content_len: usize, chunked: bool, max_bytes: usize) -> String {
    let mut out = Vec::new();
    let _ = stream_body(reader, content_len, chunked, &AtomicBool::new(false), |chunk| {
        let take = chunk.len().min(max_bytes.saturating_sub(out.len()));
        out.extend_from_slice(&chunk[..take]);
    });
    String::from_utf8_lossy(&out).into_owned()
}

fn stream_body_to_file(
    reader: &mut BufReader<TcpStream>,
    content_len: usize,
    chunked: bool,
    file: &mut File,
    cancel: &AtomicBool,
    mut on_bytes: impl FnMut(usize),
) -> bool {
    let mut write_err = false;
    let ok = stream_body(reader, content_len, chunked, cancel, |chunk| {
        if file.write_all(chunk).is_err() {
            write_err = true;
        } else {
            on_bytes(chunk.len());
        }
    });
    ok && !write_err
}

fn stream_body(
    reader: &mut BufReader<TcpStream>,
    content_len: usize,
    chunked: bool,
    cancel: &AtomicBool,
    mut on_chunk: impl FnMut(&[u8]),
) -> bool {
    let mut buf = [0u8; CHUNK_SIZE];
    if chunked {
        loop {
            if cancel.load(Ordering::Relaxed) {
                return false;
            }
            let mut size_line = String::new();
            if reader.read_line(&mut size_line).unwrap_or(0) == 0 {
                return false;
            }
            let hex = size_line.trim().split(';').next().unwrap_or("");
            let Ok(mut rem) = usize::from_str_radix(hex, 16) else { return false };
            if rem == 0 {
                let mut end = String::new();
                let _ = reader.read_line(&mut end);
                return true;
            }
            while rem > 0 {
                if cancel.load(Ordering::Relaxed) {
                    return false;
                }
                let want = rem.min(buf.len());
                let Ok(n) = reader.read(&mut buf[..want]) else { return false };
                if n == 0 {
                    return false;
                }
                on_chunk(&buf[..n]);
                rem -= n;
            }
            let mut crlf = [0u8; 2];
            let _ = reader.read_exact(&mut crlf);
        }
    } else {
        let mut rem = content_len;
        while rem > 0 {
            if cancel.load(Ordering::Relaxed) {
                return false;
            }
            let want = rem.min(buf.len());
            let Ok(n) = reader.read(&mut buf[..want]) else { return false };
            if n == 0 {
                return false;
            }
            on_chunk(&buf[..n]);
            rem -= n;
        }
        true
    }
}

fn perform_send(
    device: &Device,
    items: &[QueuedItem],
    alias: &str,
    fp: &str,
    port: u16,
    cert: Option<&ClientCert>,
    cancel: &AtomicBool,
    inner: &Arc<Mutex<Inner>>,
    hwnd: isize,
) -> Result<(), String> {
    let mut file_entries = Vec::new();
    let mut total_bytes: u64 = 0;

    for (idx, item) in items.iter().enumerate() {
        let fid = format!("f{idx}");
        if let Some(ref txt) = item.text {
            let size = txt.len() as u64;
            total_bytes += size;
            file_entries.push(format!(
                "\"{}\":{{\"id\":\"{}\",\"fileName\":\"message.txt\",\"size\":{},\"fileType\":\"text/plain\",\"preview\":\"{}\"}}",
                fid, fid, size, json_escape(txt)
            ));
        } else {
            total_bytes += item.size;
            file_entries.push(format!(
                "\"{}\":{{\"id\":\"{}\",\"fileName\":\"{}\",\"size\":{},\"fileType\":\"application/octet-stream\"}}",
                fid, fid, json_escape(&item.name), item.size
            ));
        }
    }

    let prep_body = format!(
        "{{\"info\":{},\"files\":{{{}}}}}",
        device_info_json(alias, fp, port, None),
        file_entries.join(",")
    );

    let (status, resp_body) = http_post_bytes(
        &device.ip,
        device.port,
        device.https,
        "/api/localsend/v2/prepare-upload",
        "application/json",
        prep_body.as_bytes(),
        cert,
    )?;

    if status == 204 {
        return Ok(());
    }
    if status == 403 {
        return Err(tr("Thiết bị từ chối", "Declined", "对方已拒绝").into());
    }
    if status != 200 {
        return Err(format!("HTTP {status}"));
    }

    let Ok(root) = JsonObject::Parse(&HSTRING::from(&resp_body)) else {
        return Err("Invalid response".into());
    };
    let sid = json_str(&root, "sessionId").ok_or_else(|| "Missing sessionId".to_string())?;
    let files_map = root.GetNamedObject(&HSTRING::from("files")).map_err(|_| "Missing files".to_string())?;

    let mut sent_bytes: u64 = 0;
    for (idx, item) in items.iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            return Err(tr("Đã hủy", "Cancelled", "已取消").into());
        }
        let fid = format!("f{idx}");
        let Some(tok) = json_str(&files_map, &fid) else { continue };
        let path_query = format!(
            "/api/localsend/v2/upload?sessionId={}&fileId={}&token={}",
            url_encode(&sid),
            url_encode(&fid),
            url_encode(&tok)
        );

        if let Some(ref txt) = item.text {
            let (st, _) = http_post_bytes(
                &device.ip,
                device.port,
                device.https,
                &path_query,
                "text/plain",
                txt.as_bytes(),
                cert,
            )?;
            if st != 200 {
                return Err(format!("Upload HTTP {st}"));
            }
            sent_bytes += txt.len() as u64;
        } else if let Some(ref p) = item.path {
            http_upload_file(
                &device.ip,
                device.port,
                device.https,
                &path_query,
                p,
                item.size,
                cert,
                cancel,
                |delta| {
                    sent_bytes += delta as u64;
                    let prog = if total_bytes > 0 {
                        (sent_bytes as f32 / total_bytes as f32).clamp(0.0, 1.0)
                    } else {
                        1.0
                    };
                    let mut g = inner.lock().unwrap();
                    if let Some(ref mut t) = g.transfer {
                        t.progress = prog;
                    }
                    notify_ui(hwnd);
                },
            )?;
        }
    }
    Ok(())
}

struct ClientCert {
    ctx_addr: usize,
    hprov: usize,
    container: Vec<u16>,
    fingerprint: String,
}

impl Drop for ClientCert {
    fn drop(&mut self) {
        unsafe {
            if self.ctx_addr != 0 {
                let _ = CertFreeCertificateContext(Some(self.ctx_addr as *const CERT_CONTEXT));
            }
            if self.hprov != 0 {
                let _ = CryptReleaseContext(self.hprov, 0);
            }
            let mut tmp: usize = 0;
            let _ = CryptAcquireContextW(
                &mut tmp,
                PCWSTR(self.container.as_ptr()),
                None,
                PROV_RSA_AES,
                CRYPT_DELETEKEYSET | CRYPT_SILENT,
            );
        }
    }
}

impl ClientCert {
    fn create() -> Option<Self> {
        let name = format!("puw-notch-ls-{}", std::process::id());
        let mut container: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
        unsafe {
            let mut hprov: usize = 0;
            let mut ok = CryptAcquireContextW(
                &mut hprov,
                PCWSTR(container.as_ptr()),
                None,
                PROV_RSA_AES,
                CRYPT_NEWKEYSET | CRYPT_SILENT,
            );
            if ok.is_err() {
                ok = CryptAcquireContextW(
                    &mut hprov,
                    PCWSTR(container.as_ptr()),
                    None,
                    PROV_RSA_AES,
                    CRYPT_SILENT,
                );
            }
            if ok.is_err() || hprov == 0 {
                return None;
            }
            let mut hkey = 0usize;
            if CryptGenKey(
                hprov,
                ALG_ID(AT_KEYEXCHANGE.0),
                CRYPT_KEY_FLAGS((2048 << 16) | CRYPT_EXPORTABLE.0),
                &mut hkey,
            )
            .is_err()
            {
                let _ = CryptReleaseContext(hprov, 0);
                return None;
            }
            let _ = CryptDestroyKey(hkey);

            let mut encoded_len = 0u32;
            let dn = w!("CN=LocalSend User");
            if CertStrToNameW(X509_ASN_ENCODING, dn, CERT_X500_NAME_STR, None, None, &mut encoded_len, None).is_err() || encoded_len == 0 {
                let _ = CryptReleaseContext(hprov, 0);
                return None;
            }
            let mut dn_buf = vec![0u8; encoded_len as usize];
            if CertStrToNameW(X509_ASN_ENCODING, dn, CERT_X500_NAME_STR, None, Some(dn_buf.as_mut_ptr()), &mut encoded_len, None).is_err() {
                let _ = CryptReleaseContext(hprov, 0);
                return None;
            }
            let subject = CRYPT_INTEGER_BLOB {
                cbData: encoded_len,
                pbData: dn_buf.as_mut_ptr(),
            };
            let kpi = CRYPT_KEY_PROV_INFO {
                pwszContainerName: windows::core::PWSTR(container.as_mut_ptr()),
                pwszProvName: windows::core::PWSTR::null(),
                dwProvType: PROV_RSA_AES,
                dwFlags: CRYPT_KEY_FLAGS(CRYPT_SILENT),
                cProvParam: 0,
                rgProvParam: std::ptr::null_mut(),
                dwKeySpec: AT_KEYEXCHANGE.0,
            };
            let sig_alg = CRYPT_ALGORITHM_IDENTIFIER {
                pszObjId: windows::core::PSTR(s!("1.2.840.113549.1.1.11").as_ptr() as _),
                Parameters: CRYPT_INTEGER_BLOB::default(),
            };
            let ctx = CertCreateSelfSignCertificate(
                Some(HCRYPTPROV_OR_NCRYPT_KEY_HANDLE(hprov)),
                &subject,
                CERT_CREATE_SELFSIGN_FLAGS(0),
                Some(&kpi),
                Some(&sig_alg),
                None,
                None,
                None,
            );
            if ctx.is_null() {
                let _ = CryptReleaseContext(hprov, 0);
                return None;
            }
            let der = std::slice::from_raw_parts((*ctx).pbCertEncoded, (*ctx).cbCertEncoded as usize);
            let fingerprint = sha256_hex(der);
            Some(Self {
                ctx_addr: ctx as usize,
                hprov,
                container,
                fingerprint,
            })
        }
    }

    unsafe fn set_on_request(&self, req: *mut std::ffi::c_void) {
        let bytes = std::slice::from_raw_parts(self.ctx_addr as *const u8, size_of::<CERT_CONTEXT>());
        let _ = WinHttpSetOption(Some(req), WINHTTP_OPTION_CLIENT_CERT_CONTEXT, Some(bytes));
    }
}

fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
        0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
        0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
        0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
        0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    let mut msg = data.to_vec();
    let bit_len = (data.len() as u64) * 8;
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes(chunk[i * 4..i * 4 + 4].try_into().unwrap());
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g; g = f; f = e; e = d.wrapping_add(t1);
            d = c; c = b; b = a; a = t1.wrapping_add(t2);
        }
        for (dst, v) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *dst = dst.wrapping_add(v);
        }
    }
    let mut out = String::with_capacity(64);
    for word in h {
        out.push_str(&format!("{word:08x}"));
    }
    out
}

unsafe extern "system" fn winhttp_status_cb(
    _h: *mut std::ffi::c_void,
    _ctx: usize,
    status: u32,
    info: *mut std::ffi::c_void,
    info_len: u32,
) {
    if status == WINHTTP_CALLBACK_STATUS_SECURE_FAILURE && !info.is_null() && info_len >= 4 {
        let flags = *(info as *const u32);
        system::log(&format!("localsend: tls secure_failure flags=0x{flags:08x}"));
    }
}

struct WinHttpHandle(*mut std::ffi::c_void);
impl Drop for WinHttpHandle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                let _ = WinHttpSetStatusCallback(self.0, None, 0, 0);
                let _ = WinHttpCloseHandle(self.0);
            }
        }
    }
}

unsafe fn winhttp_open_session(tls12_only: bool) -> Result<WinHttpHandle, String> {
    let session = WinHttpHandle(WinHttpOpen(
        w!("PUW-Notch/1.0"),
        WINHTTP_ACCESS_TYPE_NO_PROXY,
        PCWSTR::null(),
        PCWSTR::null(),
        0,
    ));
    if session.0.is_null() {
        return Err("WinHttpOpen failed".into());
    }
    let _ = WinHttpSetTimeouts(session.0, 10_000, 10_000, 30_000, 65_000);
    let protos = if tls12_only {
        WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_2
    } else {
        WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_2 | WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_3
    };
    if WinHttpSetOption(
        Some(session.0),
        WINHTTP_OPTION_SECURE_PROTOCOLS,
        Some(&protos.to_ne_bytes()),
    )
    .is_err()
        && !tls12_only
    {
        let tls12 = WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_2;
        let _ = WinHttpSetOption(
            Some(session.0),
            WINHTTP_OPTION_SECURE_PROTOCOLS,
            Some(&tls12.to_ne_bytes()),
        );
    }
    Ok(session)
}

unsafe fn winhttp_open_post(
    session: *mut std::ffi::c_void,
    host: &str,
    port: u16,
    https: bool,
    path: &str,
    cert: Option<&ClientCert>,
) -> Result<(WinHttpHandle, WinHttpHandle), String> {
    let host_w: Vec<u16> = host.encode_utf16().chain(Some(0)).collect();
    let conn = WinHttpHandle(WinHttpConnect(session, PCWSTR(host_w.as_ptr()), port, 0));
    if conn.0.is_null() {
        return Err("WinHttpConnect failed".into());
    }
    let path_w: Vec<u16> = path.encode_utf16().chain(Some(0)).collect();
    let flags = if https {
        WINHTTP_FLAG_SECURE
    } else {
        WINHTTP_OPEN_REQUEST_FLAGS(0)
    };
    let req = WinHttpHandle(WinHttpOpenRequest(
        conn.0,
        w!("POST"),
        PCWSTR(path_w.as_ptr()),
        PCWSTR::null(),
        PCWSTR::null(),
        std::ptr::null(),
        flags,
    ));
    if req.0.is_null() {
        return Err("WinHttpOpenRequest failed".into());
    }
    if https {
        let _ = WinHttpSetStatusCallback(
            req.0,
            Some(winhttp_status_cb),
            WINHTTP_CALLBACK_FLAG_SECURE_FAILURE,
            0,
        );
        // SECURITY_FLAG_IGNORE_ALL_CERT_ERRORS: UNKNOWN_CA (0x100) | WRONG_USAGE (0x200) | CN_INVALID (0x1000) | DATE_INVALID (0x2000)
        let sec_flags: u32 = 0x0000_3300;
        let _ = WinHttpSetOption(
            Some(req.0),
            WINHTTP_OPTION_SECURITY_FLAGS,
            Some(&sec_flags.to_ne_bytes()),
        );
        if let Some(c) = cert {
            c.set_on_request(req.0);
        } else {
            let _ = WinHttpSetOption(Some(req.0), WINHTTP_OPTION_CLIENT_CERT_CONTEXT, None);
        }
    }
    Ok((conn, req))
}

fn http_post_bytes(
    host: &str,
    port: u16,
    https: bool,
    path: &str,
    content_type: &str,
    body: &[u8],
    cert: Option<&ClientCert>,
) -> Result<(u32, String), String> {
    for tls12_only in [false, true] {
        let res = unsafe { http_post_bytes_once(host, port, https, path, content_type, body, cert, tls12_only) };
        match res {
            Ok(v) => return Ok(v),
            Err((12175, _)) if https && !tls12_only => continue,
            Err((_, msg)) => return Err(msg),
        }
    }
    unreachable!()
}

unsafe fn http_post_bytes_once(
    host: &str,
    port: u16,
    https: bool,
    path: &str,
    content_type: &str,
    body: &[u8],
    cert: Option<&ClientCert>,
    tls12_only: bool,
) -> Result<(u32, String), (u32, String)> {
    let session = winhttp_open_session(tls12_only).map_err(|m| (0, m))?;
    let (_conn, req) = winhttp_open_post(session.0, host, port, https, path, cert).map_err(|m| (0, m))?;
    let hdr = format!("Content-Type: {content_type}\r\n");
    let hdr_w: Vec<u16> = hdr.encode_utf16().collect();
    let mut send_ok = WinHttpSendRequest(
        req.0,
        Some(&hdr_w),
        Some(body.as_ptr().cast()),
        body.len() as u32,
        body.len() as u32,
        0,
    );
    if send_ok.is_err() && https && GetLastError().0 == 12044 {
        if let Some(c) = cert {
            c.set_on_request(req.0);
        } else {
            let _ = WinHttpSetOption(Some(req.0), WINHTTP_OPTION_CLIENT_CERT_CONTEXT, None);
        }
        send_ok = WinHttpSendRequest(
            req.0,
            Some(&hdr_w),
            Some(body.as_ptr().cast()),
            body.len() as u32,
            body.len() as u32,
            0,
        );
    }
    if send_ok.is_err() {
        let err = GetLastError().0;
        system::log(&format!("localsend: winhttp failed err={err} tls12={tls12_only} host={host}:{port} https={https} path={path}"));
        return Err((err, format!("{} ({err})", tr("Không kết nối được", "Connection failed", "连接失败"))));
    }
    if WinHttpReceiveResponse(req.0, std::ptr::null_mut()).is_err() {
        let err = GetLastError().0;
        system::log(&format!("localsend: winhttp recv failed err={err} tls12={tls12_only} host={host}:{port} https={https} path={path}"));
        return Err((err, format!("{} ({err})", tr("Không kết nối được", "Connection failed", "连接失败"))));
    }
    let status = query_winhttp_status(req.0);
    let text = read_winhttp_response(req.0);
    Ok((status, text))
}

fn http_upload_file(
    host: &str,
    port: u16,
    https: bool,
    path: &str,
    file_path: &Path,
    size: u64,
    cert: Option<&ClientCert>,
    cancel: &AtomicBool,
    mut on_chunk: impl FnMut(usize),
) -> Result<(), String> {
    let mut file = File::open(file_path).map_err(|_| tr("Không mở được tệp", "Cannot open file", "无法打开文件").to_string())?;
    unsafe {
        let session = winhttp_open_session(false)?;
        let (_conn, req) = winhttp_open_post(session.0, host, port, https, path, cert)?;
        let hdr: Vec<u16> = "Content-Type: application/octet-stream\r\n".encode_utf16().collect();
        let total_len = size.min(u32::MAX as u64) as u32;
        let mut send_ok = WinHttpSendRequest(req.0, Some(&hdr), None, 0, total_len, 0);
        if send_ok.is_err() && https && GetLastError().0 == 12044 {
            if let Some(c) = cert {
                c.set_on_request(req.0);
            } else {
                let _ = WinHttpSetOption(Some(req.0), WINHTTP_OPTION_CLIENT_CERT_CONTEXT, None);
            }
            send_ok = WinHttpSendRequest(req.0, Some(&hdr), None, 0, total_len, 0);
        }
        if send_ok.is_err() {
            let err = GetLastError().0;
            system::log(&format!("localsend: winhttp upload start err={err} host={host}:{port} https={https} path={path}"));
            return Err(format!("{} ({err})", tr("Gửi thất bại", "Send failed", "发送失败")));
        }

        let mut buf = [0u8; CHUNK_SIZE];
        loop {
            if cancel.load(Ordering::Relaxed) {
                return Err(tr("Đã hủy", "Cancelled", "已取消").into());
            }
            let n = file.read(&mut buf).map_err(|_| "Read error".to_string())?;
            if n == 0 {
                break;
            }
            let mut written = 0u32;
            if WinHttpWriteData(req.0, Some(buf.as_ptr().cast()), n as u32, &mut written).is_err() {
                let err = GetLastError().0;
                system::log(&format!("localsend: winhttp write err={err} host={host}:{port}"));
                return Err(format!("{} ({err})", tr("Mất kết nối", "Connection lost", "连接断开")));
            }
            on_chunk(written as usize);
        }
        if WinHttpReceiveResponse(req.0, std::ptr::null_mut()).is_err() {
            let err = GetLastError().0;
            system::log(&format!("localsend: winhttp upload end err={err} host={host}:{port}"));
            return Err(format!("{} ({err})", tr("Gửi thất bại", "Send failed", "发送失败")));
        }
        let status = query_winhttp_status(req.0);
        if status != 200 {
            return Err(format!("Upload HTTP {status}"));
        }
        Ok(())
    }
}

unsafe fn query_winhttp_status(req: *mut std::ffi::c_void) -> u32 {
    let mut code = 0u32;
    let mut len = size_of::<u32>() as u32;
    let ok = WinHttpQueryHeaders(
        req,
        WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
        PCWSTR::null(),
        Some((&mut code as *mut u32).cast()),
        &mut len,
        std::ptr::null_mut(),
    );
    if ok.is_ok() { code } else { 0 }
}

unsafe fn read_winhttp_response(req: *mut std::ffi::c_void) -> String {
    let mut out = Vec::new();
    let mut buf = [0u8; 4096];
    loop {
        let mut read = 0u32;
        if WinHttpReadData(req, buf.as_mut_ptr().cast(), buf.len() as u32, &mut read).is_err() || read == 0 {
            break;
        }
        out.extend_from_slice(&buf[..read as usize]);
        if out.len() > 256 * 1024 {
            break;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn open_file_dialog() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    unsafe {
        let com = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        if let Ok(dialog) = CoCreateInstance::<_, IFileOpenDialog>(&FileOpenDialog, None, CLSCTX_INPROC_SERVER) {
            if let Ok(opts) = dialog.GetOptions() {
                let _ = dialog.SetOptions(opts | FOS_ALLOWMULTISELECT | FOS_FORCEFILESYSTEM | FOS_FILEMUSTEXIST);
            }
            if dialog.Show(None).is_ok() {
                if let Ok(results) = dialog.GetResults() {
                    let count = results.GetCount().unwrap_or(0);
                    for i in 0..count {
                        if let Ok(item) = results.GetItemAt(i) {
                            if let Ok(pw) = item.GetDisplayName(SIGDN_FILESYSPATH) {
                                if let Ok(s) = pw.to_string() {
                                    paths.push(PathBuf::from(s));
                                }
                                CoTaskMemFree(Some(pw.0 as _));
                            }
                        }
                    }
                }
            }
        }
        if com {
            CoUninitialize();
        }
    }
    paths
}

pub fn read_clipboard_text() -> Option<String> {
    unsafe {
        if OpenClipboard(None).is_err() {
            return None;
        }
        let mut out = None;
        if let Ok(h) = GetClipboardData(CF_UNICODETEXT.0 as u32) {
            let ptr = GlobalLock(HGLOBAL(h.0));
            if !ptr.is_null() {
                let wptr = ptr as *const u16;
                let mut len = 0usize;
                while *wptr.add(len) != 0 && len < 65536 {
                    len += 1;
                }
                let slice = std::slice::from_raw_parts(wptr, len);
                out = Some(String::from_utf16_lossy(slice));
                let _ = GlobalUnlock(HGLOBAL(h.0));
            }
        }
        let _ = CloseClipboard();
        out
    }
}

fn set_clipboard_text(text: &str) {
    let wide: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
    let bytes = wide.len() * size_of::<u16>();
    unsafe {
        if OpenClipboard(None).is_err() {
            return;
        }
        let _ = EmptyClipboard();
        if let Ok(hmem) = GlobalAlloc(GMEM_MOVEABLE, bytes) {
            let ptr = GlobalLock(hmem);
            if !ptr.is_null() {
                std::ptr::copy_nonoverlapping(wide.as_ptr(), ptr as *mut u16, wide.len());
                let _ = GlobalUnlock(hmem);
                let _ = SetClipboardData(CF_UNICODETEXT.0 as u32, Some(HANDLE(hmem.0)));
            }
        }
        let _ = CloseClipboard();
    }
}

fn json_str(obj: &JsonObject, key: &str) -> Option<String> {
    obj.GetNamedString(&HSTRING::from(key)).ok().map(|s| s.to_string())
}

pub(crate) fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn url_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

pub(crate) fn query_param(query: &str, key: &str) -> Option<String> {
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            if k == key {
                return Some(url_decode(v));
            }
        }
    }
    None
}

fn url_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(b) = u8::from_str_radix(hex, 16) {
                    out.push(b);
                    i += 3;
                    continue;
                }
            }
        } else if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

pub(crate) fn sanitize_filename(raw: &str) -> String {
    let cleaned = raw.replace('\\', "/");
    let base = Path::new(&cleaned)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let base: String = base
        .chars()
        .map(|c| if matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') { '_' } else { c })
        .collect();
    if base.is_empty() || base == "." || base == ".." {
        "file".into()
    } else {
        base
    }
}

fn downloads_dir() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .map(|p| PathBuf::from(p).join("Downloads"))
        .unwrap_or_else(|| PathBuf::from("."))
}

pub(crate) fn unique_path(dir: &Path, name: &str) -> PathBuf {
    let candidate = dir.join(name);
    if !candidate.exists() {
        return candidate;
    }
    let stem = Path::new(name).file_stem().and_then(|s| s.to_str()).unwrap_or(name);
    let ext = Path::new(name).extension().and_then(|s| s.to_str());
    for i in 1..1000 {
        let next = match ext {
            Some(e) => format!("{stem} ({i}).{e}"),
            None => format!("{stem} ({i})"),
        };
        let p = dir.join(next);
        if !p.exists() {
            return p;
        }
    }
    dir.join(format!("{stem}-{}", Instant::now().elapsed().as_millis()))
}

pub fn format_bytes(bytes: u64) -> String {
    if bytes >= 1_048_576 {
        format!("{:.1} MB", bytes as f64 / 1_048_576.0)
    } else if bytes >= 1024 {
        format!("{} KB", (bytes / 1024).max(1))
    } else {
        format!("{bytes} B")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_strictly_idle_when_created() {
        let ls = LocalSend::new(HWND::default());
        let snap = ls.snapshot();
        assert!(!ls.is_active(), "LocalSend must not run when page is closed");
        assert!(snap.devices.is_empty());
        assert!(ls.bubble_progress().is_none());
    }

    #[test]
    fn sanitizes_traversal_and_illegal_chars() {
        assert_eq!(sanitize_filename("../../evil/secret.txt"), "secret.txt");
        assert_eq!(sanitize_filename("C:\\Users\\a\\photo:1.jpg"), "photo_1.jpg");
        assert_eq!(sanitize_filename(".."), "file");
    }

    #[test]
    fn parses_query_params_and_json_escape() {
        let q = "sessionId=abc&fileId=f%201&token=xyz";
        assert_eq!(query_param(q, "sessionId").as_deref(), Some("abc"));
        assert_eq!(query_param(q, "fileId").as_deref(), Some("f 1"));
        assert_eq!(query_param(q, "token").as_deref(), Some("xyz"));
        assert_eq!(json_escape("a\"b\\c\n"), "a\\\"b\\\\c\\n");
    }

    #[test]
    fn parses_peer_announcement_and_ignores_self() {
        let json = r#"{"alias":"iPhone","deviceModel":"iPhone 15","deviceType":"mobile","fingerprint":"peer-1","port":53317,"protocol":"https","announce":true}"#;
        let (dev, reply) = parse_peer_json(json, "192.168.1.20", "self-fp").unwrap();
        assert_eq!(dev.alias, "iPhone");
        assert_eq!(dev.device_type, DeviceType::Mobile);
        assert!(dev.https);
        assert!(reply);
        assert!(parse_peer_json(json, "192.168.1.20", "peer-1").is_none());
    }

    #[test]
    fn computes_sha256_hex_and_creates_self_signed_cert() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        let cert = ClientCert::create().expect("CryptoAPI self-signed cert should succeed");
        assert_eq!(cert.fingerprint.len(), 64);
    }
}
