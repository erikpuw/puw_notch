use windows::core::{BOOL, PCWSTR};
use windows::Win32::Foundation::{ERROR_INSUFFICIENT_BUFFER, ERROR_SUCCESS, LPARAM, POINT, RECT};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayDevicesW, EnumDisplayMonitors, GetMonitorInfoW, MonitorFromPoint, DISPLAY_DEVICEW, DISPLAY_DEVICE_ACTIVE,
    HDC, HMONITOR, MONITORINFO, MONITORINFOEXW, MONITOR_DEFAULTTOPRIMARY,
};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::{EDD_GET_DEVICE_INTERFACE_NAME, MONITORINFOF_PRIMARY};

use crate::i18n::tr;

const BASE_DPI: u32 = 96;
const GENERIC_NAMES: [&str; 2] = ["Generic PnP Monitor", "Generic Non-PnP Monitor"];

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub enum Choice {
    #[default]
    Primary,
    Id(String),
}

impl Choice {
    pub fn parse(raw: &str) -> Self {
        let raw = raw.trim();
        if raw.is_empty() || raw.eq_ignore_ascii_case("primary") {
            Choice::Primary
        } else {
            Choice::Id(raw.to_string())
        }
    }

    pub fn as_setting(&self) -> Option<&str> {
        match self {
            Choice::Primary => None,
            Choice::Id(id) => Some(id.as_str()),
        }
    }

    pub fn matches(&self, id: &str) -> bool {
        matches!(self, Choice::Id(saved) if saved.eq_ignore_ascii_case(id))
    }

    pub fn same(&self, other: &Self) -> bool {
        match other {
            Choice::Primary => *self == Choice::Primary,
            Choice::Id(id) => self.matches(id),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Monitor {
    pub id: String,
    pub device: String,
    pub name: String,
    pub rect: RECT,
    pub dpi: u32,
    pub primary: bool,
}

impl Monitor {
    pub fn width(&self) -> i32 {
        self.rect.right - self.rect.left
    }

    pub fn height(&self) -> i32 {
        self.rect.bottom - self.rect.top
    }

    pub fn scale(&self) -> f32 {
        dpi_scale(self.dpi)
    }

    pub fn scale_percent(&self) -> u32 {
        (self.scale() * 100.0).round() as u32
    }

    pub fn label(&self) -> String {
        format_label(self)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Resolved<'a> {
    pub monitor: &'a Monitor,
    pub fallback: bool,
}

fn dpi_scale(dpi: u32) -> f32 {
    if dpi == 0 { 1.0 } else { dpi as f32 / BASE_DPI as f32 }
}

pub fn resolve<'a>(monitors: &'a [Monitor], choice: &Choice) -> Option<Resolved<'a>> {
    let primary = monitors.iter().find(|m| m.primary).or(monitors.first())?;
    let chosen = monitors.iter().find(|m| choice.matches(&m.id));
    Some(Resolved { monitor: chosen.unwrap_or(primary), fallback: chosen.is_none() && *choice != Choice::Primary })
}

pub fn window_bounds(rect: RECT, dpi: u32, max_w: f32, max_h: f32) -> (f32, (i32, i32, i32, i32)) {
    let scale = dpi_scale(dpi);
    let w = (max_w * scale).ceil() as i32;
    let h = (max_h * scale).ceil() as i32;
    (scale, (rect.left + (rect.right - rect.left - w) / 2, rect.top, w, h))
}

pub fn sort_monitors(monitors: &mut [Monitor]) {
    monitors.sort_by(|a, b| (!a.primary, a.rect.left, a.rect.top, &a.id).cmp(&(!b.primary, b.rect.left, b.rect.top, &b.id)));
}

pub fn format_label(m: &Monitor) -> String {
    let name = match m.name.trim() {
        "" => tr("Màn hình", "Display"),
        name => name,
    };
    if m.primary {
        format!("{name} · {}×{} ({})", m.width(), m.height(), tr("chính", "primary"))
    } else {
        format!("{name} · {}×{}", m.width(), m.height())
    }
}

fn pick_name(ccd_friendly: Option<&str>, gdi_desc: &str, device: &str) -> String {
    let friendly = ccd_friendly.unwrap_or_default().trim();
    let described = gdi_desc.trim();
    let bare = device.strip_prefix(r"\\.\").unwrap_or(device);
    let specific = if GENERIC_NAMES.contains(&described) { "" } else { described };
    [friendly, specific, described, bare].into_iter().find(|name| !name.is_empty()).unwrap_or_else(|| tr("Màn hình", "Display")).to_string()
}

fn wide_text(raw: &[u16]) -> String {
    let end = raw.iter().position(|c| *c == 0).unwrap_or(raw.len());
    String::from_utf16_lossy(&raw[..end])
}

#[allow(dead_code)]
mod ccd {
    use windows::Win32::Foundation::LUID;

    pub const QDC_ONLY_ACTIVE_PATHS: u32 = 2;
    pub const GET_SOURCE_NAME: u32 = 1;
    pub const GET_TARGET_NAME: u32 = 2;

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct PathSourceInfo {
        pub adapter_id: LUID,
        pub id: u32,
        pub mode_info_idx: u32,
        pub status_flags: u32,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct PathTargetInfo {
        pub adapter_id: LUID,
        pub id: u32,
        pub mode_info_idx: u32,
        pub output_technology: u32,
        pub rotation: u32,
        pub scaling: u32,
        pub refresh_rate: [u32; 2],
        pub scan_line_ordering: u32,
        pub target_available: i32,
        pub status_flags: u32,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct PathInfo {
        pub source: PathSourceInfo,
        pub target: PathTargetInfo,
        pub flags: u32,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct ModeInfo {
        pub info_type: u32,
        pub id: u32,
        pub adapter_id: LUID,
        pub mode: [u64; 6],
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct DeviceInfoHeader {
        pub kind: u32,
        pub size: u32,
        pub adapter_id: LUID,
        pub id: u32,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct SourceDeviceName {
        pub header: DeviceInfoHeader,
        pub gdi_device_name: [u16; 32],
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct TargetDeviceName {
        pub header: DeviceInfoHeader,
        pub flags: u32,
        pub output_technology: u32,
        pub edid_manufacture_id: u16,
        pub edid_product_code_id: u16,
        pub connector_instance: u32,
        pub friendly_name: [u16; 64],
        pub device_path: [u16; 128],
    }

    #[link(name = "user32")]
    extern "system" {
        pub fn GetDisplayConfigBufferSizes(flags: u32, path_count: *mut u32, mode_count: *mut u32) -> u32;
        pub fn QueryDisplayConfig(flags: u32, path_count: *mut u32, paths: *mut PathInfo, mode_count: *mut u32, modes: *mut ModeInfo, topology: *mut u32) -> u32;
        pub fn DisplayConfigGetDeviceInfo(request: *mut DeviceInfoHeader) -> i32;
    }

    pub fn source_name(source: &PathSourceInfo) -> Option<SourceDeviceName> {
        let header = DeviceInfoHeader { kind: GET_SOURCE_NAME, size: size_of::<SourceDeviceName>() as u32, adapter_id: source.adapter_id, id: source.id };
        let mut request = SourceDeviceName { header, gdi_device_name: [0; 32] };
        (unsafe { DisplayConfigGetDeviceInfo((&raw mut request).cast()) } == 0).then_some(request)
    }

    pub fn target_name(target: &PathTargetInfo) -> Option<TargetDeviceName> {
        let header = DeviceInfoHeader { kind: GET_TARGET_NAME, size: size_of::<TargetDeviceName>() as u32, adapter_id: target.adapter_id, id: target.id };
        let mut request = TargetDeviceName {
            header,
            flags: 0,
            output_technology: 0,
            edid_manufacture_id: 0,
            edid_product_code_id: 0,
            connector_instance: 0,
            friendly_name: [0; 64],
            device_path: [0; 128],
        };
        (unsafe { DisplayConfigGetDeviceInfo((&raw mut request).cast()) } == 0).then_some(request)
    }
}

struct ConfiguredTarget {
    device: String,
    friendly: String,
    path: String,
}

const TOPOLOGY_RACE_TRIES: usize = 3;

fn active_paths() -> Vec<ccd::PathInfo> {
    for _ in 0..TOPOLOGY_RACE_TRIES {
        let (mut path_count, mut mode_count) = (0u32, 0u32);
        if unsafe { ccd::GetDisplayConfigBufferSizes(ccd::QDC_ONLY_ACTIVE_PATHS, &mut path_count, &mut mode_count) } != ERROR_SUCCESS.0 {
            break;
        }
        let mut paths = vec![ccd::PathInfo::default(); path_count as usize];
        let mut modes = vec![ccd::ModeInfo::default(); mode_count as usize];
        let answer = unsafe { ccd::QueryDisplayConfig(ccd::QDC_ONLY_ACTIVE_PATHS, &mut path_count, paths.as_mut_ptr(), &mut mode_count, modes.as_mut_ptr(), std::ptr::null_mut()) };
        if answer == ERROR_SUCCESS.0 {
            paths.truncate(path_count as usize);
            return paths;
        }
        if answer != ERROR_INSUFFICIENT_BUFFER.0 {
            break;
        }
    }
    Vec::new()
}

fn configured_targets() -> Vec<ConfiguredTarget> {
    active_paths()
        .iter()
        .filter_map(|path| {
            let source = ccd::source_name(&path.source)?;
            let target = ccd::target_name(&path.target)?;
            Some(ConfiguredTarget { device: wide_text(&source.gdi_device_name), friendly: wide_text(&target.friendly_name), path: wide_text(&target.device_path) })
        })
        .collect()
}

fn attached_display(device: &[u16; 32]) -> (String, String) {
    let mut first = None;
    for i in 0.. {
        let mut dd = DISPLAY_DEVICEW { cb: size_of::<DISPLAY_DEVICEW>() as u32, ..Default::default() };
        if !unsafe { EnumDisplayDevicesW(PCWSTR(device.as_ptr()), i, &mut dd, EDD_GET_DEVICE_INTERFACE_NAME) }.as_bool() {
            break;
        }
        let found = (wide_text(&dd.DeviceID), wide_text(&dd.DeviceString));
        if found.0.is_empty() {
            continue;
        }
        if (dd.StateFlags & DISPLAY_DEVICE_ACTIVE).0 != 0 {
            return found;
        }
        first.get_or_insert(found);
    }
    first.unwrap_or_default()
}

fn read_monitor(handle: HMONITOR, targets: &[ConfiguredTarget]) -> Option<Monitor> {
    let mut info = MONITORINFOEXW { monitorInfo: MONITORINFO { cbSize: size_of::<MONITORINFOEXW>() as u32, ..Default::default() }, ..Default::default() };
    if !unsafe { GetMonitorInfoW(handle, (&raw mut info).cast()) }.as_bool() {
        return None;
    }
    let (mut dpi, mut dpi_y) = (BASE_DPI, BASE_DPI);
    let _ = unsafe { GetDpiForMonitor(handle, MDT_EFFECTIVE_DPI, &mut dpi, &mut dpi_y) };
    let device = wide_text(&info.szDevice);
    let (interface, description) = attached_display(&info.szDevice);
    let target = targets
        .iter()
        .find(|t| !interface.is_empty() && t.path.eq_ignore_ascii_case(&interface))
        .or_else(|| targets.iter().find(|t| t.device.eq_ignore_ascii_case(&device)));
    let name = pick_name(target.map(|t| t.friendly.as_str()), &description, &device);
    let id = if interface.is_empty() { target.map_or_else(String::new, |t| t.path.clone()) } else { interface };
    Some(Monitor { id, device, name, rect: info.monitorInfo.rcMonitor, dpi, primary: info.monitorInfo.dwFlags & MONITORINFOF_PRIMARY != 0 })
}

unsafe extern "system" fn collect_handle(handle: HMONITOR, _: HDC, _: *mut RECT, handles: LPARAM) -> BOOL {
    (*(handles.0 as *mut Vec<HMONITOR>)).push(handle);
    true.into()
}

pub fn enumerate() -> Vec<Monitor> {
    let mut handles: Vec<HMONITOR> = Vec::new();
    let _ = unsafe { EnumDisplayMonitors(None, None, Some(collect_handle), LPARAM(&raw mut handles as isize)) };
    let targets = configured_targets();
    let mut monitors: Vec<Monitor> = handles.into_iter().filter_map(|h| read_monitor(h, &targets)).collect();
    sort_monitors(&mut monitors);
    monitors
}

pub fn primary_fallback() -> Monitor {
    let handle = unsafe { MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY) };
    read_monitor(handle, &[]).unwrap_or_else(|| Monitor { id: String::new(), device: String::new(), name: String::new(), rect: RECT::default(), dpi: BASE_DPI, primary: true })
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEFT_ID: &str = r"\\?\DISPLAY#ACR0B0E#5&1a2b3c&0&UID4352#{e6f07b5f-ee97-4a90-b076-33f57bf4eaa7}";
    const MAIN_ID: &str = r"\\?\DISPLAY#DELA1B2#5&9f8e7d&0&UID256#{e6f07b5f-ee97-4a90-b076-33f57bf4eaa7}";

    fn rect(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
        RECT { left, top, right, bottom }
    }

    fn main_monitor() -> Monitor {
        Monitor { id: MAIN_ID.into(), device: r"\\.\DISPLAY1".into(), name: "AW3225QF".into(), rect: rect(0, 0, 3840, 2160), dpi: 144, primary: true }
    }

    fn left_monitor() -> Monitor {
        Monitor { id: LEFT_ID.into(), device: r"\\.\DISPLAY5".into(), name: "XF273U W2".into(), rect: rect(-2560, 313, 0, 1753), dpi: 96, primary: false }
    }

    #[test]
    fn a_choice_is_primary_unless_it_names_a_monitor() {
        assert_eq!(Choice::default(), Choice::Primary);
        for raw in ["", "  ", "primary", " PRIMARY "] {
            assert_eq!(Choice::parse(raw), Choice::Primary, "{raw:?}");
        }
        assert_eq!(Choice::parse(&format!(" {LEFT_ID} ")), Choice::Id(LEFT_ID.into()));
        assert_eq!((Choice::Primary.as_setting(), Choice::Id(LEFT_ID.into()).as_setting()), (None, Some(LEFT_ID)));
        assert!(!Choice::Primary.matches(MAIN_ID), "following the primary never ticks one monitor");
    }

    #[test]
    fn the_same_choice_is_recognised_whatever_the_case_of_its_id() {
        let main = Choice::Id(MAIN_ID.into());
        assert!(Choice::Primary.same(&Choice::Primary));
        assert!(main.same(&main) && main.same(&Choice::Id(MAIN_ID.to_ascii_lowercase())));
        assert!(!main.same(&Choice::Id(LEFT_ID.into())));
        assert!(!main.same(&Choice::Primary) && !Choice::Primary.same(&main));
    }

    #[test]
    fn without_a_choice_the_notch_follows_the_primary_wherever_it_is_listed() {
        let monitors = [left_monitor(), main_monitor()];
        assert_eq!(resolve(&monitors, &Choice::Primary), Some(Resolved { monitor: &monitors[1], fallback: false }));
        let none_primary = [left_monitor()];
        assert_eq!(resolve(&none_primary, &Choice::Primary), Some(Resolved { monitor: &none_primary[0], fallback: false }), "no primary reported: the first one");
        assert_eq!(resolve(&[], &Choice::Primary), None);
        assert_eq!(resolve(&[], &Choice::Id(LEFT_ID.into())), None);
    }

    #[test]
    fn a_saved_monitor_is_found_whatever_the_letter_case() {
        let monitors = [main_monitor(), left_monitor()];
        for id in [LEFT_ID.to_string(), LEFT_ID.to_ascii_lowercase(), LEFT_ID.to_ascii_uppercase()] {
            assert_eq!(resolve(&monitors, &Choice::Id(id)), Some(Resolved { monitor: &monitors[1], fallback: false }));
        }
    }

    #[test]
    fn an_unplugged_monitor_falls_back_to_the_primary_and_is_used_again_once_it_returns() {
        let choice = Choice::Id(LEFT_ID.into());
        let unplugged = [main_monitor()];
        assert_eq!(resolve(&unplugged, &choice), Some(Resolved { monitor: &unplugged[0], fallback: true }));
        assert_eq!(choice, Choice::Id(LEFT_ID.into()), "the choice is kept");
        let mut returned = left_monitor();
        returned.device = r"\\.\DISPLAY9".into();
        let monitors = [main_monitor(), returned];
        assert_eq!(resolve(&monitors, &choice), Some(Resolved { monitor: &monitors[1], fallback: false }), "back under another display number");
    }

    #[test]
    fn the_window_is_centred_at_the_top_of_a_monitor_left_of_or_above_the_primary() {
        assert_eq!(window_bounds(rect(0, 0, 1920, 1080), 96, 640.0, 300.0), (1.0, (640, 0, 640, 300)));
        assert_eq!(window_bounds(rect(-2560, 313, 0, 1753), 96, 640.0, 300.0), (1.0, (-1600, 313, 640, 300)));
        assert_eq!(window_bounds(rect(-3200, 391, 0, 2191), 120, 640.0, 300.0), (1.25, (-2000, 391, 800, 375)));
        assert_eq!(window_bounds(rect(0, -1080, 1920, 0), 144, 640.0, 300.0), (1.5, (480, -1080, 960, 450)));
        assert_eq!(window_bounds(rect(0, 0, 1920, 1080), 0, 640.0, 300.0).0, 1.0, "unknown DPI");
        assert_eq!(window_bounds(rect(0, 0, 1920, 1080), 120, 640.1, 300.1).1, (559, 0, 801, 376), "sizes round up");
    }

    #[test]
    fn monitors_are_listed_primary_first_then_left_to_right_and_top_to_bottom() {
        let at = |id: &str, left: i32, top: i32, primary: bool| Monitor { id: id.into(), rect: rect(left, top, left + 100, top + 100), primary, ..left_monitor() };
        let mut monitors = vec![at("right", 1920, 0, false), at("b", -100, 50, false), at("main", 0, 0, true), at("a", -100, 50, false), at("above", -100, -50, false)];
        sort_monitors(&mut monitors);
        assert_eq!(monitors.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), ["main", "above", "a", "b", "right"]);
    }

    #[test]
    fn a_label_tells_the_name_the_size_and_which_one_is_primary() {
        assert_eq!(main_monitor().label(), "AW3225QF · 3840×2160 (chính)");
        assert_eq!(left_monitor().label(), "XF273U W2 · 2560×1440");
        assert_eq!(Monitor { name: "  ".into(), ..left_monitor() }.label(), "Màn hình · 2560×1440");
        assert_eq!((main_monitor().scale_percent(), left_monitor().scale_percent()), (150, 100));
        assert_eq!(Monitor { dpi: 0, ..left_monitor() }.scale(), 1.0);
    }

    #[test]
    fn the_name_from_the_monitor_itself_wins_over_generic_driver_names() {
        let device = r"\\.\DISPLAY5";
        assert_eq!(pick_name(Some(" XF273U W2 "), "Generic PnP Monitor", device), "XF273U W2");
        assert_eq!(pick_name(Some(" "), "Dell U2720Q", device), "Dell U2720Q");
        assert_eq!(pick_name(None, " Generic PnP Monitor ", device), "Generic PnP Monitor", "better than a display number");
        assert_eq!(pick_name(None, "Generic Non-PnP Monitor", device), "Generic Non-PnP Monitor");
        assert_eq!(pick_name(None, "", device), "DISPLAY5");
        assert_eq!(pick_name(None, "", ""), "Màn hình");
    }

    #[test]
    fn display_config_structs_have_the_sizes_windows_expects() {
        assert_eq!(size_of::<ccd::PathSourceInfo>(), 20);
        assert_eq!(size_of::<ccd::PathTargetInfo>(), 48);
        assert_eq!(size_of::<ccd::PathInfo>(), 72);
        assert_eq!((size_of::<ccd::ModeInfo>(), align_of::<ccd::ModeInfo>()), (64, 8));
        assert_eq!(size_of::<ccd::DeviceInfoHeader>(), 20);
        assert_eq!(size_of::<ccd::SourceDeviceName>(), 84);
        assert_eq!(size_of::<ccd::TargetDeviceName>(), 420);
        assert_eq!(std::mem::offset_of!(ccd::TargetDeviceName, friendly_name), 36);
        assert_eq!(std::mem::offset_of!(ccd::TargetDeviceName, device_path), 164);
    }

    #[test]
    fn this_pc_lists_its_monitors_with_ids_that_last() {
        let monitors = enumerate();
        assert!(!monitors.is_empty());
        for m in &monitors {
            println!("{} | {} | {} | {}% | {:?}", m.label(), m.device, m.id, m.scale_percent(), m.rect);
            assert!(!m.id.is_empty() && !m.id.starts_with(r"\\.\"), "{m:?}");
            assert!(m.width() > 0 && m.height() > 0 && m.dpi > 0, "{m:?}");
        }
        assert!(monitors[0].primary);
        assert_eq!(primary_fallback().rect, monitors[0].rect);
        assert_eq!(enumerate(), monitors, "asking again gives the same ids");
    }
}
