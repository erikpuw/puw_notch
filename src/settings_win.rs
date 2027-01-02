use std::time::{Duration, Instant};

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND, RECT};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT};
use windows::Win32::UI::WindowsAndMessaging::{
    BringWindowToTop, CreateWindowExW, DestroyWindow, KillTimer, SetForegroundWindow, SetTimer,
    SetWindowPos, ShowWindow, HWND_NOTOPMOST, HWND_TOPMOST, SWP_NOMOVE, SWP_NOSIZE, SW_SHOW,
    WS_EX_APPWINDOW, WS_EX_NOREDIRECTIONBITMAP, WS_POPUP,
};

use crate::i18n::{fill, tr, Lang};
use crate::hooks::Hook;
use crate::monitor;
use crate::notch::{GlassStyle, Style, Theme};
use crate::render::{Page, Renderer, SettingsView, PAGES};

pub const CLASS: PCWSTR = w!("PuwNotchSettings");
pub const WIDTH: f32 = 760.0;
pub const HEIGHT: f32 = 560.0;
pub const NAV_W: f32 = 212.0;
pub const NAV_TOP: f32 = 78.0;
pub const NAV_H: f32 = 36.0;
pub const NAV_GAP: f32 = 2.0;
pub const DRAG_H: f32 = 44.0;
pub const CX: f32 = NAV_W + 30.0;
pub const CW: f32 = WIDTH - CX - 30.0;
pub const TITLE_H: f32 = 66.0;
pub const ITEMS_TOP: f32 = DRAG_H + TITLE_H;
pub const BOTTOM_PAD: f32 = 26.0;
pub const CLOSE: Rect = Rect { x: WIDTH - 38.0, y: 9.0, w: 26.0, h: 26.0 };
pub const STAGE_H: f32 = 150.0;
pub const ROW_H: f32 = 46.0;
pub const ROW_NOTE_H: f32 = 54.0;
pub const SEG_W: f32 = 96.0;
pub const SEG_H: f32 = 30.0;
const MENU_BUTTON_W: f32 = 156.0;
const MENU_ROW_H: f32 = 32.0;
const MENU_PAD: f32 = 4.0;
const MENU_VISIBLE: usize = 6;
pub const BUTTON_H: f32 = 34.0;
pub const PRIMARY_W: f32 = 130.0;
pub const SECONDARY_W: f32 = 150.0;
const HEAD_H: f32 = 34.0;
const OPTION_H: f32 = 118.0;
const TILE_H: f32 = 84.0;
const HERO_H: f32 = 112.0;
const STAT_H: f32 = 51.0;
const GAP: f32 = 10.0;
const ABOUT_H: f32 = 376.0;
const NOTICE_H: f32 = 58.0;
const HINT_H: f32 = 40.0;
pub const DONATE_W: f32 = 150.0;
pub const ABOUT_BUTTONS_TOP: f32 = 330.0;
pub const ABOUT_LINES_TOP: f32 = 164.0;
pub const ABOUT_LINE_H: f32 = 21.0;
const WHEEL_STEP: f32 = 48.0;
const FLIP: Duration = Duration::from_millis(250);
const PANE: Duration = Duration::from_millis(300);
const TIMER: usize = 1;
const FRAME_MS: u32 = 16;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Section {
    Home,
    Look,
    Pages,
    Features,
    System,
    About,
}

pub const SECTIONS: [Section; 6] = [Section::Home, Section::Look, Section::Pages, Section::Features, Section::System, Section::About];

impl Section {
    pub fn title(self) -> &'static str {
        match self {
            Section::Home => tr("Tổng quan", "Overview"),
            Section::Look => tr("Giao diện", "Look"),
            Section::Pages => tr("Trang hiển thị", "Pages"),
            Section::Features => tr("Tính năng", "Features"),
            Section::System => tr("Hệ thống", "System"),
            Section::About => tr("Giới thiệu", "About"),
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Section::Home => "\u{E80F}",
            Section::Look => "\u{E790}",
            Section::Pages => "\u{E71D}",
            Section::Features => "\u{EA80}",
            Section::System => "\u{E713}",
            Section::About => "\u{E946}",
        }
    }

    pub fn hint(self) -> String {
        match self {
            Section::Home => tr("Tình trạng hiện tại của notch. Bấm một thẻ để chỉnh phần đó.", "How the notch is set up now. Click a card to change that part.").into(),
            Section::Look => tr("Hình dạng notch và hiệu ứng kính mờ. Xem thay đổi ngay bên dưới.", "The notch shape and frosted glass effect. See the change right below.").into(),
            Section::Pages => tr("Chọn các trang xuất hiện khi mở notch. Luôn giữ lại ít nhất một trang.", "Pick the pages that show when the notch opens. At least one always stays.").into(),
            Section::Features => tr("Những việc chạy thêm ngoài các trang.", "Extras that run outside the pages.").into(),
            Section::System => tr("Cách PUW Notch chạy trên máy.", "How PUW Notch runs on this PC.").into(),
            Section::About => String::new(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Go(Section),
    Close,
    Minimal,
    Robot,
    Glass,
    GlassStyle(GlassStyle),
    Theme(Theme),
    GlassTint(u8),
    GlassBlur(u8),
    Connect(Hook),
    NotchStyle(Style),
    Page(Page),
    Approve,
    VolumeKeys,
    Activity,
    Autostart,
    MonitorPrimary,
    Monitor(usize),
    LangMenu,
    Lang(Lang),
    OpenRepo,
    Donate,
    Quit,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SliderKind {
    Tint,
    Blur,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MonitorItem {
    pub id: String,
    pub label: String,
    pub note: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Model {
    pub minimal: bool,
    pub robot: bool,
    pub glass: bool,
    pub glass_style: GlassStyle,
    pub theme: Theme,
    pub glass_tint: u8,
    pub glass_blur: u8,
    pub glass_alpha: f32,
    pub style: Style,
    pub pages: u16,
    pub approve: bool,
    pub volume_keys: bool,
    pub activity: bool,
    pub autostart: bool,
    pub lang: Lang,
    pub hooks: [bool; 3],
    pub hook_error: Option<String>,
    pub monitor: monitor::Choice,
    pub monitors: Vec<MonitorItem>,
    pub monitor_missing: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Thumb {
    pub pill: bool,
    pub glass_style: GlassStyle,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    Heading { text: &'static str, aside: Option<String> },
    Stage { pill: bool, glass_style: GlassStyle, glass: bool, veil: f32 },
    Option { title: &'static str, note: &'static str, thumb: Thumb, cols: usize, on: bool, action: Action },
    Tile { label: &'static str, glyph: &'static str, on: bool, action: Action },
    Hero { title: &'static str, value: String, note: String, go: Section },
    Stat { title: &'static str, value: String, go: Section },
    Switch { label: &'static str, note: Option<&'static str>, glyph: Option<&'static str>, on: bool, action: Action },
    Pick { label: String, note: Option<String>, glyph: Option<&'static str>, on: bool, action: Action },
    Choice { label: &'static str, options: Vec<(&'static str, bool, Action)> },
    Menu { label: &'static str, note: &'static str, value: &'static str },
    Slider { kind: SliderKind, label: &'static str, value: u8 },
    Notice { text: String, error: bool },
    About { version: String },
}

impl Item {
    pub fn is_row(&self) -> bool {
        matches!(self, Item::Switch { .. } | Item::Pick { .. } | Item::Choice { .. } | Item::Menu { .. } | Item::Slider { .. })
    }
}

pub const SLIDER_W: f32 = 216.0;
pub const SLIDER_PCT_W: f32 = 40.0;

pub fn slider_track(row: Rect) -> Rect {
    let right = row.x + row.w - 14.0 - SLIDER_PCT_W;
    Rect { x: right - SLIDER_W, y: row.y + (row.h - 24.0) / 2.0, w: SLIDER_W, h: 24.0 }
}

pub fn slider_value_at(track: Rect, x: f32) -> u8 {
    let t = ((x - track.x) / track.w).clamp(0.0, 1.0);
    (t * 100.0).round() as u8
}

#[derive(Clone, Debug, PartialEq)]
pub struct Placed {
    pub item: Item,
    pub rect: Rect,
    pub targets: Vec<(Rect, Action)>,
}

pub fn toggled_pages(mask: u16, page: Page) -> u16 {
    if mask == page.bit() { mask } else { mask ^ page.bit() }
}

pub fn nav_rects() -> Vec<(Section, Rect)> {
    SECTIONS
        .iter()
        .enumerate()
        .map(|(i, &s)| (s, Rect { x: 10.0, y: NAV_TOP + i as f32 * (NAV_H + NAV_GAP), w: NAV_W - 20.0, h: NAV_H }))
        .collect()
}

pub fn page_glyph(page: Page) -> &'static str {
    match page {
        Page::Music => "\u{E8D6}",
        Page::Todo => "\u{E8A5}",
        Page::Notify => "\u{EA8F}",
        Page::Health => "\u{EB51}",
        Page::Weather => "\u{E706}",
        Page::Calendar => "\u{E787}",
        Page::Task => "\u{E73A}",
        Page::Focus => "\u{E916}",
        Page::Usage => "\u{E9D2}",
        Page::LocalSend => "\u{E72D}",
    }
}

fn style_name(style: Style) -> &'static str {
    match style {
        Style::Ears => tr("Tai thỏ", "Ears"),
        Style::Pill => tr("Viên thuốc", "Pill"),
    }
}

fn glass_note(m: &Model) -> String {
    if !m.glass {
        return tr("Kính tắt", "Glass off").into();
    }
    match m.glass_style {
        GlassStyle::Raised => tr("Kính nổi, đang bật", "Raised glass, on").into(),
        GlassStyle::Flat => tr("Kính phẳng, đang bật", "Flat glass, on").into(),
        GlassStyle::Liquid => tr("Liquid Glass, đang bật", "Liquid Glass, on").into(),
    }
}

fn count_text(shown: usize) -> String {
    fill(tr("{0} trên {1}", "{0} of {1}"), &[&shown, &PAGES.len()])
}

fn quick(m: &Model, notes: bool) -> Vec<Item> {
    let note = |vi: &'static str, en: &'static str| notes.then_some(tr(vi, en));
    vec![
        Item::Switch { label: tr("Hiệu ứng kính mờ", "Frosted glass effect"), note: note("Tắt để quay về nền đen đặc", "Turn off for solid black"), glyph: None, on: m.glass, action: Action::Glass },
        Item::Switch { label: tr("Notch tối giản", "Minimal notch"), note: note("Chỉ một vạch mảnh khi nghỉ", "Just a thin line at rest"), glyph: None, on: m.minimal, action: Action::Minimal },
        Item::Switch { label: tr("Robot khi để yên", "Idle robot"), note: note("Robot hiện trên viên thuốc khi không có gì", "A robot shows on the pill when nothing is going on"), glyph: None, on: m.robot, action: Action::Robot },
    ]
}

fn home(m: &Model) -> Vec<Item> {
    let shown = PAGES.iter().filter(|p| m.pages & p.bit() != 0).count();
    let mut items = vec![
        Item::Hero { title: tr("Giao diện", "Look"), value: style_name(m.style).into(), note: glass_note(m), go: Section::Look },
        Item::Stat { title: tr("Trang hiển thị", "Pages shown"), value: count_text(shown), go: Section::Pages },
        Item::Stat { title: tr("Ngôn ngữ", "Language"), value: m.lang.name().into(), go: Section::System },
        Item::Heading { text: tr("Bật nhanh", "Quick switches"), aside: None },
    ];
    items.extend(quick(m, false));
    items
}

fn look(m: &Model) -> Vec<Item> {
    let option = |title, note, pill: bool, glass_style: GlassStyle, cols: usize, on: bool, action| Item::Option {
        title,
        note,
        thumb: Thumb { pill, glass_style },
        cols,
        on,
        action,
    };
    let mut items = vec![
        Item::Stage { pill: m.style == Style::Pill, glass_style: m.glass_style, glass: m.glass, veil: m.glass_alpha },
        Item::Heading { text: tr("Kiểu notch", "Notch style"), aside: None },
        option(style_name(Style::Ears), tr("Dính mép trên màn hình", "Flush with the top edge"), false, GlassStyle::Raised, 2, m.style == Style::Ears, Action::NotchStyle(Style::Ears)),
        option(style_name(Style::Pill), tr("Nổi cách mép trên", "Floats below the top edge"), true, GlassStyle::Raised, 2, m.style == Style::Pill, Action::NotchStyle(Style::Pill)),
        Item::Heading { text: tr("Kiểu kính", "Glass style"), aside: None },
        option(tr("Kính nổi", "Raised"), tr("Viền và ánh sáng ở mép", "Rim and edge light"), m.style == Style::Pill, GlassStyle::Raised, 3, m.glass_style == GlassStyle::Raised, Action::GlassStyle(GlassStyle::Raised)),
        option(tr("Kính phẳng", "Flat"), tr("Không viền, chỉ nền mờ", "No rim, blurred only"), m.style == Style::Pill, GlassStyle::Flat, 3, m.glass_style == GlassStyle::Flat, Action::GlassStyle(GlassStyle::Flat)),
        option(tr("Liquid Glass", "Liquid Glass"), tr("Thấu kính viền mỏng", "Thin prism lens glass"), m.style == Style::Pill, GlassStyle::Liquid, 3, m.glass_style == GlassStyle::Liquid, Action::GlassStyle(GlassStyle::Liquid)),
        Item::Heading { text: tr("Màu kính", "Glass tone"), aside: None },
        Item::Choice {
            label: tr("Chế độ màu", "Color mode"),
            options: vec![
                (tr("Theo Windows", "Windows"), m.theme == Theme::System, Action::Theme(Theme::System)),
                (tr("Sáng", "Light"), m.theme == Theme::Light, Action::Theme(Theme::Light)),
                (tr("Tối", "Dark"), m.theme == Theme::Dark, Action::Theme(Theme::Dark)),
            ],
        },
        Item::Slider { kind: SliderKind::Tint, label: tr("Độ tối lớp phủ", "Dark veil"), value: m.glass_tint },
        Item::Slider { kind: SliderKind::Blur, label: tr("Độ mờ kính", "Glass blur"), value: m.glass_blur },
        Item::Heading { text: tr("Hiệu ứng", "Effects"), aside: None },
    ];
    items.extend(quick(m, true));
    items
}

fn pages(m: &Model) -> Vec<Item> {
    let shown = PAGES.iter().filter(|p| m.pages & p.bit() != 0).count();
    let mut items = vec![Item::Heading { text: tr("Đang bật", "Shown"), aside: Some(count_text(shown)) }];
    items.extend(PAGES.iter().map(|&p| Item::Tile { label: p.name(), glyph: page_glyph(p), on: m.pages & p.bit() != 0, action: Action::Page(p) }));
    items
}

fn features(m: &Model) -> Vec<Item> {
    let mut items = vec![
        Item::Switch { label: tr("Duyệt ngay trên notch", "Approve on the notch"), note: Some(tr("Trả lời yêu cầu của Claude, Codex và Antigravity ở banner", "Answer Claude, Codex and Antigravity requests on the banner")), glyph: Some("\u{E73E}"), on: m.approve, action: Action::Approve },
        Item::Switch { label: tr("Ẩn bảng âm lượng của Windows", "Hide Windows volume popup"), note: Some(tr("Chỉ hiện banner âm lượng của notch", "Only the notch shows the volume banner")), glyph: Some("\u{E767}"), on: m.volume_keys, action: Action::VolumeKeys },
        Item::Switch { label: tr("Tác vụ nền trực tiếp", "Live activities"), note: Some(tr("Tải file, sao chép và các việc đang chạy", "File downloads, copies and other running jobs")), glyph: Some("\u{E896}"), on: m.activity, action: Action::Activity },
    ];
    items.extend([
        Item::Heading { text: tr("Kết nối với app AI", "Connect AI apps"), aside: None },
        connect(m, Hook::ClaudeApprove, tr("Claude Code / Desktop: duyệt lệnh", "Claude Code / Desktop: approvals"), tr("Thêm hook vào ~/.claude/settings.json", "Adds a hook to ~/.claude/settings.json")),
        connect(m, Hook::Codex, tr("Codex: duyệt lệnh", "Codex: approvals"), tr("Bật xong, gõ /hooks trong Codex để tin cậy", "After turning on, type /hooks in Codex to trust it")),
        connect(m, Hook::Antigravity, tr("Antigravity: duyệt lệnh", "Antigravity: approvals"), tr("Thêm hook vào ~/.gemini/config/hooks.json", "Adds a hook to ~/.gemini/config/hooks.json")),
    ]);
    items.push(Item::Notice { text: tr("Hạn mức của app Claude, Codex và Antigravity tự đọc được, không cần bật gì", "Limits from the Claude app, Codex and Antigravity are read on their own, nothing to turn on").into(), error: false });
    if let Some(error) = &m.hook_error {
        items.push(Item::Notice { text: error.clone(), error: true });
    }
    items
}

fn connect(m: &Model, hook: Hook, label: &'static str, note: &'static str) -> Item {
    let index = crate::hooks::ALL.iter().position(|h| *h == hook).unwrap_or(0);
    Item::Switch { label, note: Some(note), glyph: None, on: m.hooks[index], action: Action::Connect(hook) }
}

const ICON_DISPLAY: &str = "\u{E7F4}";

fn system(m: &Model) -> Vec<Item> {
    let mut items = vec![
        Item::Switch { label: tr("Khởi động cùng Windows", "Start with Windows"), note: Some(tr("Tự mở khi đăng nhập", "Opens when you sign in")), glyph: None, on: m.autostart, action: Action::Autostart },
        Item::Menu { label: tr("Ngôn ngữ", "Language"), note: tr("Áp dụng ngay cho toàn bộ giao diện", "Applies to the whole interface right away"), value: m.lang.name() },
        Item::Heading { text: tr("Màn hình", "Display"), aside: None },
        Item::Pick {
            label: tr("Màn hình chính", "Primary").into(),
            note: Some(tr("Luôn theo màn hình chính của Windows", "Follows the Windows primary display").into()),
            glyph: Some(ICON_DISPLAY),
            on: m.monitor == monitor::Choice::Primary,
            action: Action::MonitorPrimary,
        },
    ];
    if m.monitors.len() > 1 || m.monitor != monitor::Choice::Primary || m.monitor_missing {
        items.extend(m.monitors.iter().enumerate().map(|(i, mon)| Item::Pick {
            label: mon.label.clone(),
            note: mon.note.clone(),
            glyph: Some(ICON_DISPLAY),
            on: m.monitor.matches(&mon.id),
            action: Action::Monitor(i),
        }));
    }
    if m.monitor_missing {
        items.push(Item::Notice { text: tr("Màn hình đã chọn đang ngắt kết nối. Tạm hiện ở màn hình chính cho đến khi kết nối lại.", "Saved monitor is disconnected. Showing on the primary display until it returns.").into(), error: false });
    }
    items
}

pub fn about_lines() -> [&'static str; 6] {
    [
        tr("Notch hiện giờ, pin, nhạc và banner thông báo", "A notch with the time, battery, music and alert banners"),
        tr("Chín trang: nhạc, ghi chú, task, thời tiết, lịch, giới hạn AI", "Nine pages: music, notes, tasks, weather, calendar, AI limits"),
        tr("Duyệt lệnh Claude Code, Codex, Antigravity ngay trên notch", "Approve Claude Code, Codex and Antigravity right on the notch"),
        tr("Banner cho sao chép, tải file và build đang chạy", "Banners for copies, downloads and builds in progress"),
        tr("Kính mờ nổi hoặc phẳng, sáng hoặc tối theo Windows", "Raised or flat glass, light or dark with Windows"),
        tr("Nhẹ, viết bằng Rust, không WebView", "Light, written in Rust, no WebView"),
    ]
}

pub fn section_items(section: Section, m: &Model) -> Vec<Item> {
    match section {
        Section::Home => home(m),
        Section::Look => look(m),
        Section::Pages => pages(m),
        Section::Features => features(m),
        Section::System => system(m),
        Section::About => vec![Item::About { version: env!("CARGO_PKG_VERSION").into() }],
    }
}

fn height(item: &Item) -> f32 {
    match item {
        Item::Heading { .. } => HEAD_H,
        Item::Stage { .. } => STAGE_H,
        Item::Option { .. } => OPTION_H,
        Item::Tile { .. } => TILE_H,
        Item::Hero { .. } => HERO_H,
        Item::Stat { .. } => STAT_H,
        Item::Switch { note: Some(_), .. } | Item::Pick { note: Some(_), .. } | Item::Menu { .. } => ROW_NOTE_H,
        Item::Switch { .. } | Item::Pick { .. } | Item::Choice { .. } | Item::Slider { .. } => ROW_H,
        Item::Notice { error: true, .. } => NOTICE_H,
        Item::Notice { .. } => HINT_H,
        Item::About { .. } => ABOUT_H,
    }
}

pub fn place(items: Vec<Item>) -> Vec<Placed> {
    let mut out = Vec::with_capacity(items.len());
    let mut y = ITEMS_TOP;
    let (mut kind, mut count, mut start) = (0u8, 0usize, ITEMS_TOP);
    let hero_w = (CW - GAP) * 1.4 / 2.4;
    for item in items {
        let h = height(&item);
        let rect = match &item {
            Item::Option { .. } | Item::Tile { .. } => {
                let (k, cols) = match &item {
                    Item::Option { cols, .. } => (if *cols == 3 { 4 } else { 1 }, *cols),
                    _ => (2, 3),
                };
                if k != kind {
                    (kind, count, start) = (k, 0, y);
                }
                let cell = (CW - (cols - 1) as f32 * GAP) / cols as f32;
                let (row, col) = (count / cols, count % cols);
                count += 1;
                let rect = Rect { x: CX + col as f32 * (cell + GAP), y: start + row as f32 * (h + GAP), w: cell, h };
                y = rect.y + h;
                rect
            }
            Item::Hero { .. } => {
                (kind, count, start) = (3, 0, y);
                y = start + HERO_H;
                Rect { x: CX, y: start, w: hero_w, h }
            }
            Item::Stat { .. } => {
                let idx = count;
                count += 1;
                Rect { x: CX + hero_w + GAP, y: start + idx as f32 * (STAT_H + GAP), w: CW - hero_w - GAP, h }
            }
            _ => {
                (kind, count) = (0, 0);
                let rect = Rect { x: CX, y, w: CW, h };
                y += h;
                rect
            }
        };
        let targets = match &item {
            Item::Hero { go, .. } | Item::Stat { go, .. } => vec![(rect, Action::Go(*go))],
            Item::Option { action, .. } | Item::Tile { action, .. } | Item::Switch { action, .. } | Item::Pick { action, .. } => vec![(rect, *action)],
            Item::Heading { .. } | Item::Stage { .. } | Item::Notice { .. } => Vec::new(),
            Item::Choice { options, .. } => {
                let total = options.len() as f32 * SEG_W + 4.0;
                let left = rect.x + rect.w - 14.0 - total + 2.0;
                let top = rect.y + (rect.h - SEG_H) / 2.0 + 2.0;
                options.iter().enumerate().map(|(i, (_, _, a))| (Rect { x: left + i as f32 * SEG_W, y: top, w: SEG_W, h: SEG_H - 4.0 }, *a)).collect()
            }
            Item::Menu { .. } => vec![(Rect { x: rect.x + rect.w - 14.0 - MENU_BUTTON_W, y: rect.y + (rect.h - BUTTON_H) / 2.0, w: MENU_BUTTON_W, h: BUTTON_H }, Action::LangMenu)],
            Item::Slider { kind, value, .. } => {
                let action = match kind {
                    SliderKind::Tint => Action::GlassTint(*value),
                    SliderKind::Blur => Action::GlassBlur(*value),
                };
                vec![(slider_track(rect), action)]
            }
            Item::About { .. } => {
                let total = PRIMARY_W + DONATE_W + SECONDARY_W + 2.0 * GAP;
                let left = rect.x + (rect.w - total) / 2.0;
                let top = rect.y + ABOUT_BUTTONS_TOP;
                vec![
                    (Rect { x: left, y: top, w: PRIMARY_W, h: BUTTON_H }, Action::OpenRepo),
                    (Rect { x: left + PRIMARY_W + GAP, y: top, w: DONATE_W, h: BUTTON_H }, Action::Donate),
                    (Rect { x: left + PRIMARY_W + DONATE_W + 2.0 * GAP, y: top, w: SECONDARY_W, h: BUTTON_H }, Action::Quit),
                ]
            }
        };
        out.push(Placed { item, rect, targets });
    }
    out
}

pub struct LangMenu {
    button: Rect,
    pub frame: Rect,
    pub rows: [(Rect, Lang); Lang::MENU.len()],
    pub scroll: f32,
    pub max_scroll: f32,
}

pub fn menu_max_scroll() -> f32 {
    Lang::MENU.len().saturating_sub(MENU_VISIBLE) as f32 * MENU_ROW_H
}

pub fn lang_menu(placed: &[Placed], scroll: f32) -> Option<LangMenu> {
    let button = placed.iter().flat_map(|p| &p.targets).find(|(_, a)| *a == Action::LangMenu)?.0;
    let visible = Lang::MENU.len().min(MENU_VISIBLE);
    let max_scroll = menu_max_scroll();
    let scroll = scroll.clamp(0.0, max_scroll);
    let frame = Rect {
        x: button.x,
        y: button.y + button.h + 4.0,
        w: button.w,
        h: visible as f32 * MENU_ROW_H + 2.0 * MENU_PAD,
    };
    let bar_room = if max_scroll > 0.0 { 6.0 } else { 0.0 };
    let row_w = frame.w - 2.0 * MENU_PAD - bar_room;
    let mut i = 0;
    let rows = Lang::MENU.map(|l| {
        let y = frame.y + MENU_PAD + i as f32 * MENU_ROW_H - scroll;
        i += 1;
        (Rect { x: frame.x + MENU_PAD, y, w: row_w, h: MENU_ROW_H }, l)
    });
    Some(LangMenu { button, frame, rows, scroll, max_scroll })
}

pub fn max_scroll(placed: &[Placed]) -> f32 {
    let bottom = placed.iter().map(|p| p.rect.y + p.rect.h).fold(ITEMS_TOP, f32::max);
    (bottom + BOTTOM_PAD - HEIGHT).max(0.0)
}

pub fn view_parts(section: Section, m: &Model) -> (Vec<Placed>, f32) {
    let placed = place(section_items(section, m));
    let max = max_scroll(&placed);
    (placed, max)
}

pub fn hit_at(section: Section, m: &Model, x: f32, y: f32, scroll: f32, menu_open: bool, menu_scroll: f32) -> Option<Action> {
    if CLOSE.contains(x, y) {
        return Some(Action::Close);
    }
    if let Some((s, _)) = nav_rects().into_iter().find(|(_, r)| r.contains(x, y)) {
        return Some(Action::Go(s));
    }
    if x < NAV_W || y < DRAG_H {
        return None;
    }
    let placed = place(section_items(section, m));
    if let Some(menu) = lang_menu(&placed, menu_scroll).filter(|_| menu_open) {
        let inner = Rect { x: menu.frame.x, y: menu.frame.y + MENU_PAD, w: menu.frame.w, h: menu.frame.h - 2.0 * MENU_PAD };
        let row = inner
            .contains(x, y + scroll)
            .then(|| menu.rows.into_iter().find(|(r, _)| r.contains(x, y + scroll)).map(|(_, l)| Action::Lang(l)))
            .flatten();
        return row.or(menu.button.contains(x, y + scroll).then_some(Action::LangMenu));
    }
    placed.into_iter().flat_map(|p| p.targets).find(|(r, _)| r.contains(x, y + scroll)).map(|(_, a)| a)
}

pub fn caption_at(x: f32, y: f32) -> bool {
    (0.0..WIDTH).contains(&x) && (0.0..DRAG_H).contains(&y) && !CLOSE.contains(x, y)
}

fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

pub struct SettingsWin {
    pub hwnd: HWND,
    renderer: Renderer,
    size: (i32, i32),
    scale: f32,
    pub section: Section,
    pub hovered: Option<Action>,
    pub model: Model,
    pub scroll: f32,
    pub dragging_slider: Option<SliderKind>,
    pub menu_open: bool,
    pub menu_scroll: f32,
    pane_since: Instant,
    flips: Vec<(Action, Instant)>,
    tracking: bool,
    timer: bool,
}

impl SettingsWin {
    pub fn open(monitor: RECT, scale: f32, model: Model) -> Option<Self> {
        let scale = scale.max(1.0);
        let size = ((WIDTH * scale).round() as i32, (HEIGHT * scale).round() as i32);
        let x = monitor.left + (monitor.right - monitor.left - size.0) / 2;
        let y = monitor.top + (monitor.bottom - monitor.top - size.1) / 2;
        unsafe {
            let instance: Option<HINSTANCE> = GetModuleHandleW(None).ok().map(Into::into);
            let hwnd = match CreateWindowExW(
                WS_EX_NOREDIRECTIONBITMAP | WS_EX_APPWINDOW,
                CLASS,
                w!("PUW Notch settings"),
                WS_POPUP,
                x,
                y,
                size.0,
                size.1,
                None,
                None,
                instance,
                None,
            ) {
                Ok(h) => h,
                Err(e) => {
                    crate::system::log(&format!("settings: CreateWindowExW failed: {e}"));
                    return None;
                }
            };
            let renderer = match Renderer::new() {
                Ok(r) => r,
                Err(e) => {
                    crate::system::log(&format!("settings: Renderer::new failed: {e}"));
                    let _ = DestroyWindow(hwnd);
                    return None;
                }
            };
            let _ = ShowWindow(hwnd, SW_SHOW);
            let _ = SetWindowPos(hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE);
            let _ = SetWindowPos(hwnd, Some(HWND_NOTOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE);
            let _ = BringWindowToTop(hwnd);
            let _ = SetForegroundWindow(hwnd);
            let mut win = SettingsWin { hwnd, renderer, size, scale, section: Section::Home, hovered: None, model, scroll: 0.0, dragging_slider: None, menu_open: false, menu_scroll: 0.0, pane_since: Instant::now(), flips: Vec::new(), tracking: false, timer: false };
            win.draw();
            Some(win)
        }
    }

    pub fn go(&mut self, section: Section) {
        self.section = section;
        self.hovered = None;
        self.menu_open = false;
        self.menu_scroll = 0.0;
        self.scroll = 0.0;
        self.pane_since = Instant::now();
    }

    pub fn flipped(&mut self, action: Action) {
        self.flips.retain(|(_, at)| at.elapsed() < FLIP);
        self.flips.push((action, Instant::now()));
    }

    pub fn wheel(&mut self, notches: f32) {
        if self.menu_open {
            self.menu_scroll = (self.menu_scroll - notches * MENU_ROW_H).clamp(0.0, menu_max_scroll());
        } else {
            let (_, max) = view_parts(self.section, &self.model);
            self.scroll = (self.scroll - notches * WHEEL_STEP).clamp(0.0, max);
        }
    }

    pub fn draw(&mut self) {
        let (placed, max) = view_parts(self.section, &self.model);
        self.scroll = self.scroll.clamp(0.0, max);
        self.flips.retain(|(_, at)| at.elapsed() < FLIP);
        let flips: Vec<(Action, f32)> = self.flips.iter().map(|(a, at)| (*a, ease_out(at.elapsed().as_secs_f32() / FLIP.as_secs_f32()))).collect();
        let pane_raw = self.pane_since.elapsed().as_secs_f32() / PANE.as_secs_f32();
        let animating = !flips.is_empty() || pane_raw < 1.0;
        let version = env!("CARGO_PKG_VERSION");
        let menu = lang_menu(&placed, self.menu_scroll).filter(|_| self.menu_open);
        let (title, hint) = (self.section.title(), self.section.hint());
        let view = SettingsView { section: self.section, placed: &placed, scroll: self.scroll, max_scroll: max, hovered: self.hovered, title, hint: &hint, version, pane: ease_out(pane_raw), flips: &flips, menu: menu.as_ref() };
        if let Err(e) = self.renderer.present_settings(self.hwnd, self.size.0, self.size.1, self.scale, &view) {
            crate::system::log(&format!("settings: present_settings failed: {e}"));
        }
        self.set_timer(animating);
    }

    fn set_timer(&mut self, on: bool) {
        if on != self.timer {
            self.timer = on;
            unsafe {
                if on {
                    SetTimer(Some(self.hwnd), TIMER, FRAME_MS, None);
                } else {
                    let _ = KillTimer(Some(self.hwnd), TIMER);
                }
            }
        }
    }

    pub fn is_timer(&self, id: usize) -> bool {
        id == TIMER
    }

    pub fn hit(&self, px: f32, py: f32) -> Option<Action> {
        hit_at(self.section, &self.model, px / self.scale, py / self.scale, self.scroll, self.menu_open, self.menu_scroll)
    }

    pub fn slider_hit(&self, px: f32, py: f32) -> Option<(SliderKind, u8)> {
        let (x, y) = (px / self.scale, py / self.scale + self.scroll);
        if x < NAV_W || py / self.scale < DRAG_H {
            return None;
        }
        place(section_items(self.section, &self.model))
            .into_iter()
            .find_map(|p| match p.item {
                Item::Slider { kind, .. } => {
                    let track = slider_track(p.rect);
                    let pad = Rect { x: track.x - 10.0, y: p.rect.y, w: track.w + 20.0, h: p.rect.h };
                    pad.contains(x, y).then(|| (kind, slider_value_at(track, x)))
                }
                _ => None,
            })
    }

    pub fn slider_drag(&self, kind: SliderKind, px: f32) -> Option<u8> {
        let x = px / self.scale;
        place(section_items(self.section, &self.model))
            .into_iter()
            .find(|p| matches!(p.item, Item::Slider { kind: k, .. } if k == kind))
            .map(|p| slider_value_at(slider_track(p.rect), x))
    }

    pub fn caption(&self, px: f32, py: f32) -> bool {
        !self.menu_open && caption_at(px / self.scale, py / self.scale)
    }

    pub fn track_leave(&mut self) {
        if !self.tracking {
            self.tracking = true;
            let mut event = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: self.hwnd, dwHoverTime: 0 };
            unsafe {
                let _ = TrackMouseEvent(&mut event);
            }
        }
    }

    pub fn left(&mut self) {
        self.tracking = false;
        self.hovered = None;
    }
}

impl Drop for SettingsWin {
    fn drop(&mut self) {
        unsafe {
            let _ = KillTimer(Some(self.hwnd), TIMER);
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAIN_ID: &str = r"\\?\DISPLAY#DELA1B2#5&9f8e7d&0&UID256#{e6f07b5f-ee97-4a90-b076-33f57bf4eaa7}";
    const SIDE_ID: &str = r"\\?\DISPLAY#ACR0B0E#5&1a2b3c&0&UID4352#{e6f07b5f-ee97-4a90-b076-33f57bf4eaa7}";

    fn model() -> Model {
        Model { minimal: false, robot: true, glass: true, glass_style: GlassStyle::Raised, theme: Theme::System, glass_tint: 50, glass_blur: 50, glass_alpha: 0.41, style: Style::Ears, pages: 0x3FF & !Page::Usage.bit(), approve: true, volume_keys: false, activity: false, autostart: true, lang: Lang::Vi, hooks: [false; 3], hook_error: None, monitor: monitor::Choice::Primary, monitors: two_monitors(), monitor_missing: false }
    }

    fn two_monitors() -> Vec<MonitorItem> {
        vec![
            MonitorItem { id: MAIN_ID.into(), label: "AW3225QF · 3840×2160 (chính)".into(), note: Some("150%".into()) },
            MonitorItem { id: SIDE_ID.into(), label: "XF273U W2 · 2560×1440".into(), note: None },
        ]
    }

    fn picks(m: &Model) -> Vec<(String, bool, Action)> {
        section_items(Section::System, m).into_iter().filter_map(|i| match i { Item::Pick { label, on, action, .. } => Some((label, on, action)), _ => None }).collect()
    }

    #[test]
    fn the_system_page_offers_the_primary_and_every_connected_monitor() {
        let mut m = model();
        assert_eq!(picks(&m), [
            ("Màn hình chính".to_string(), true, Action::MonitorPrimary),
            ("AW3225QF · 3840×2160 (chính)".to_string(), false, Action::Monitor(0)),
            ("XF273U W2 · 2560×1440".to_string(), false, Action::Monitor(1)),
        ]);
        m.monitor = monitor::Choice::Id(SIDE_ID.to_ascii_lowercase());
        assert_eq!(picks(&m).iter().map(|p| p.1).collect::<Vec<_>>(), [false, false, true]);
        assert!(!section_items(Section::System, &m).iter().any(|i| matches!(i, Item::Notice { .. })));
    }

    #[test]
    fn a_click_on_a_monitor_row_picks_that_monitor() {
        let m = model();
        let placed = place(section_items(Section::System, &m));
        let rows: Vec<&Placed> = placed.iter().filter(|p| matches!(p.item, Item::Pick { .. })).collect();
        assert_eq!(rows.iter().map(|p| p.rect.h).collect::<Vec<_>>(), [ROW_NOTE_H, ROW_NOTE_H, ROW_H]);
        for (row, action) in rows.iter().zip([Action::MonitorPrimary, Action::Monitor(0), Action::Monitor(1)]) {
            assert!(row.item.is_row());
            assert_eq!(hit_at(Section::System, &m, row.rect.x + 20.0, row.rect.y + 10.0, 0.0, false, 0.0), Some(action));
        }
    }

    #[test]
    fn a_disconnected_saved_monitor_is_told_and_primary_is_not_ticked_for_it() {
        let mut m = model();
        m.monitor = monitor::Choice::Id("gone".into());
        m.monitor_missing = true;
        assert!(picks(&m).iter().all(|p| !p.1), "the choice is still the missing one");
        let items = section_items(Section::System, &m);
        assert!(matches!(items.last(), Some(Item::Notice { text, error: false }) if text.contains("ngắt kết nối")));
    }

    #[test]
    fn a_single_monitor_shows_only_primary_until_another_is_connected() {
        let mut m = model();
        m.monitors = vec![two_monitors()[0].clone()];
        assert_eq!(picks(&m), [("Màn hình chính".to_string(), true, Action::MonitorPrimary)]);
        m.monitor = monitor::Choice::Id("gone".into());
        m.monitor_missing = true;
        assert_eq!(picks(&m).len(), 2);
    }

    #[test]
    fn the_overview_shows_a_hero_two_stats_and_three_quick_switches() {
        let items = section_items(Section::Home, &model());
        assert!(matches!(&items[0], Item::Hero { value, note, .. } if value == "Tai thỏ" && note == "Kính nổi, đang bật"));
        assert!(matches!(&items[1], Item::Stat { value, .. } if value == "9 trên 10"));
        assert!(matches!(&items[2], Item::Stat { value, .. } if value == "Tiếng Việt"));
        assert_eq!(items.iter().filter(|i| i.is_row()).count(), 3);
        let placed = place(items);
        let (hero, a, b) = (&placed[0].rect, &placed[1].rect, &placed[2].rect);
        assert_eq!(hero.y, a.y);
        assert!(a.x > hero.x + hero.w && a.x == b.x && b.y > a.y, "stats sit in a column right of the hero");
        assert!((b.y + b.h - (hero.y + hero.h)).abs() < 0.01, "the two stats end level with the hero");
    }

    #[test]
    fn a_click_on_a_row_a_card_or_a_segment_gives_its_action_even_when_scrolled() {
        let m = model();
        let placed = place(section_items(Section::Look, &m));
        let row = placed.iter().find(|p| matches!(&p.item, Item::Switch { action: Action::Glass, .. })).unwrap();
        assert_eq!(hit_at(Section::Look, &m, row.rect.x + 40.0, row.rect.y + 10.0, 0.0, false, 0.0), Some(Action::Glass));
        let scroll = 60.0;
        assert_eq!(hit_at(Section::Look, &m, row.rect.x + 40.0, row.rect.y + 10.0 - scroll, scroll, false, 0.0), Some(Action::Glass), "the click is measured after the scroll offset");
        let card = placed.iter().find(|p| matches!(&p.item, Item::Option { action: Action::GlassStyle(GlassStyle::Flat), .. })).unwrap();
        assert_eq!(hit_at(Section::Look, &m, card.rect.x + 8.0, card.rect.y + 8.0, 0.0, false, 0.0), Some(Action::GlassStyle(GlassStyle::Flat)));
        let liquid = placed.iter().find(|p| matches!(&p.item, Item::Option { action: Action::GlassStyle(GlassStyle::Liquid), .. })).unwrap();
        assert_eq!(hit_at(Section::Look, &m, liquid.rect.x + 8.0, liquid.rect.y + 8.0, 0.0, false, 0.0), Some(Action::GlassStyle(GlassStyle::Liquid)));
        let slider = placed.iter().find(|p| matches!(&p.item, Item::Slider { .. })).expect("Look has dark veil slider");
        let track = slider_track(slider.rect);
        assert_eq!(slider_value_at(track, track.x - 10.0), 0);
        assert_eq!(slider_value_at(track, track.x + track.w / 2.0), 50);
        assert_eq!(slider_value_at(track, track.x + track.w + 10.0), 100);
        assert_eq!(hit_at(Section::Look, &m, NAV_W + 2.0, HEIGHT - 2.0, 0.0, false, 0.0), None, "empty corner");
    }

    #[test]
    fn the_language_menu_opens_under_its_button_and_takes_the_clicks() {
        let m = model();
        let placed = place(section_items(Section::System, &m));
        let button = placed.iter().flat_map(|p| &p.targets).find(|t| t.1 == Action::LangMenu).unwrap().0;
        let menu = lang_menu(&placed, 0.0).unwrap();
        let hit = |r: Rect, open: bool, ms: f32| hit_at(Section::System, &m, r.x + 5.0, r.y + 5.0, 0.0, open, ms);
        assert_eq!((hit(button, false, 0.0), hit(button, true, 0.0)), (Some(Action::LangMenu), Some(Action::LangMenu)));
        assert_eq!((menu.frame.x, menu.frame.w), (button.x, button.w), "single column directly under button");
        for (r, l) in menu.rows.iter().take(MENU_VISIBLE) {
            assert_eq!(hit(*r, true, 0.0), Some(Action::Lang(*l)), "{}", l.tag());
            assert!(!matches!(hit(*r, false, 0.0), Some(Action::Lang(_))), "{}: a closed menu takes no click", l.tag());
        }
        let scrolled = lang_menu(&placed, menu_max_scroll()).unwrap();
        for (r, l) in scrolled.rows.iter().rev().take(MENU_VISIBLE) {
            assert_eq!(hit(*r, true, menu_max_scroll()), Some(Action::Lang(*l)), "{}", l.tag());
        }
        assert!(!matches!(hit(scrolled.rows[0].0, true, menu_max_scroll()), Some(Action::Lang(_))), "scrolled-out row takes no click");
        assert!(menu.frame.y >= button.y + button.h && menu.frame.y + menu.frame.h <= HEIGHT - BOTTOM_PAD);
        assert_eq!(hit(placed[0].rect, true, 0.0), None, "the row behind an open menu does not react");
        assert_eq!(hit(CLOSE, true, 0.0), Some(Action::Close));
        assert!(lang_menu(&place(section_items(Section::Look, &m)), 0.0).is_none());
    }

    #[test]
    fn the_sidebar_the_close_button_and_the_drag_strip() {
        let m = model();
        for (s, r) in nav_rects() {
            assert_eq!(hit_at(Section::Home, &m, r.x + r.w / 2.0, r.y + r.h / 2.0, 0.0, false, 0.0), Some(Action::Go(s)));
        }
        assert_eq!(hit_at(Section::Pages, &m, CLOSE.x + 4.0, CLOSE.y + 4.0, 0.0, false, 0.0), Some(Action::Close));
        assert!(caption_at(400.0, 20.0) && !caption_at(CLOSE.x + 4.0, CLOSE.y + 4.0) && !caption_at(400.0, 200.0), "only the top strip drags the window");
        assert_eq!(hit_at(Section::Look, &m, CX + 20.0, DRAG_H - 4.0, 80.0, false, 0.0), None, "content scrolled under the drag strip is not clickable");
    }

    #[test]
    fn every_section_stays_inside_the_window_sideways_and_scrolls_when_long() {
        let m = model();
        for s in SECTIONS {
            let (placed, max) = view_parts(s, &m);
            for p in &placed {
                assert!(p.rect.x >= CX - 0.01 && p.rect.x + p.rect.w <= CX + CW + 0.01, "{s:?} item sticks out sideways: {:?}", p.rect);
            }
            let bottom = placed.iter().map(|p| p.rect.y + p.rect.h).fold(0.0, f32::max);
            assert!(bottom - max <= HEIGHT - BOTTOM_PAD + 0.01, "{s:?} last item must be reachable by scrolling");
        }
        assert!(view_parts(Section::Look, &m).1 > 0.0, "the Look page is longer than the window");
        assert_eq!(view_parts(Section::About, &m).1, 0.0);
    }

    #[test]
    fn the_ten_page_tiles_form_a_grid_of_three_columns() {
        let placed = place(section_items(Section::Pages, &model()));
        let tiles: Vec<&Placed> = placed.iter().filter(|p| matches!(p.item, Item::Tile { .. })).collect();
        assert_eq!(tiles.len(), PAGES.len());
        assert_eq!(tiles[0].rect.x, tiles[3].rect.x);
        assert!(tiles[0].rect.x < tiles[1].rect.x && tiles[1].rect.x < tiles[2].rect.x);
        assert!(tiles[3].rect.y > tiles[0].rect.y && tiles[0].rect.y == tiles[2].rect.y);
    }

    #[test]
    fn the_glass_style_cards_follow_the_notch_shape() {
        let mut m = model();
        m.style = Style::Pill;
        let items = section_items(Section::Look, &m);
        assert!(matches!(&items[0], Item::Stage { pill: true, glass_style: GlassStyle::Raised, glass: true, .. }));
        let thumbs: Vec<Thumb> = items.iter().filter_map(|i| match i { Item::Option { thumb, .. } => Some(*thumb), _ => None }).collect();
        assert_eq!(thumbs.len(), 5);
        assert!(!thumbs[0].pill && thumbs[1].pill, "the notch cards show both shapes");
        assert!(thumbs[2].pill && thumbs[3].pill && thumbs[4].pill);
        assert_eq!(thumbs[2].glass_style, GlassStyle::Raised);
        assert_eq!(thumbs[3].glass_style, GlassStyle::Flat);
        assert_eq!(thumbs[4].glass_style, GlassStyle::Liquid);
    }

    #[test]
    fn the_about_page_lists_the_features_and_offers_github_donate_and_quit() {
        let m = model();
        let placed = place(section_items(Section::About, &m));
        let about = placed.iter().find(|p| matches!(p.item, Item::About { .. })).unwrap();
        let actions: Vec<Action> = about.targets.iter().map(|t| t.1).collect();
        assert_eq!(actions, vec![Action::OpenRepo, Action::Donate, Action::Quit]);
        assert!(about_lines().iter().all(|l| !l.is_empty() && l.chars().count() <= 64), "short lines that fit the page");
        let buttons_bottom = about.targets.iter().map(|t| t.0.y + t.0.h).fold(0.0, f32::max);
        assert!(buttons_bottom <= about.rect.y + about.rect.h, "the buttons stay inside the About block");
    }

    #[test]
    fn the_last_page_cannot_be_switched_off() {
        assert_eq!(toggled_pages(Page::Music.bit(), Page::Music), Page::Music.bit());
        assert_eq!(toggled_pages(Page::Music.bit() | Page::Todo.bit(), Page::Todo), Page::Music.bit());
        assert_eq!(toggled_pages(Page::Music.bit(), Page::Todo), Page::Music.bit() | Page::Todo.bit());
    }

    #[test]
    #[ignore = "shows a real window for a moment"]
    fn the_settings_window_opens_draws_scrolls_and_closes() {
        use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
        use windows::Win32::UI::WindowsAndMessaging::{DefWindowProcW, IsWindow, RegisterClassExW, WNDCLASSEXW};
        unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        unsafe {
            let wc = WNDCLASSEXW { cbSize: size_of::<WNDCLASSEXW>() as u32, lpfnWndProc: Some(proc), lpszClassName: CLASS, ..Default::default() };
            assert_ne!(RegisterClassExW(&wc), 0);
            let mut win = SettingsWin::open(RECT { left: 0, top: 0, right: 1920, bottom: 1080 }, 1.0, model()).expect("the window opens");
            let hwnd = win.hwnd;
            win.go(Section::Look);
            win.wheel(-3.0);
            assert!(win.scroll > 0.0, "scrolled down");
            win.flipped(Action::Glass);
            win.hovered = win.hit(CX + 20.0, DRAG_H + 120.0);
            win.draw();
            assert!(IsWindow(Some(hwnd)).as_bool());
            assert!(win.caption(300.0, 20.0) && !win.caption(300.0, 200.0));
            drop(win);
            assert!(!IsWindow(Some(hwnd)).as_bool(), "dropping the window destroys it");
        }
    }
}
