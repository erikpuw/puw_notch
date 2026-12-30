use windows::core::{w, Interface, Result, HSTRING, PCWSTR};
use windows::Win32::UI::Shell::{IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_BIGGERSIZEOK, SIIGBF_ICONONLY};
use windows::Win32::Foundation::{CloseHandle, D2DERR_RECREATE_TARGET, GENERIC_READ, HANDLE, HMODULE, HWND, RECT, SIZE};
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::Direct3D::{D3D_DRIVER_TYPE, D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP};
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::DirectComposition::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_numerics::{Matrix3x2, Vector2};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU16, AtomicU64, AtomicU8, Ordering};
use std::time::Instant;

use crate::anim::{self, ease_out, ease_out_back, PageMorph};
use crate::approve;
use crate::connectivity::DeviceKind;
use crate::icons::{self, Seg};
use crate::lyrics;
use crate::music::{Repeat, Track};
use crate::notch::{self, target, Mode, LYRICS_EXTRA_W};
use crate::notify::{BannerKind, Note, Row, RowState, Toast};
use crate::system::Battery;

mod alert;
mod aurora;
mod battery;
mod calendar_page;
mod focus_page;
mod health_page;
mod weather_page;
mod notify_page;
mod todo_page;
mod music_page;
mod pill;
mod bubble;
mod banner;
mod glass;
mod liquid;
pub(crate) use glass::{glass_alpha, DEFAULT_GLASS_BLUR, DEFAULT_GLASS_TINT};
mod header;
mod localsend_page;
mod nav;
mod pages;
mod sun_path;
mod halo;
mod halo_pass;
use halo::{Halo, HaloCap};
mod task_page;
mod usage_page;
mod settings_page;
pub use task_page::picked;
pub use bubble::{Bubble, BubbleKind};
pub use alert::{alert_buttons, AlertView};
pub use settings_page::SettingsView;

pub const WM_ICONS: u32 = WM_APP + 10;

const THICK_FROM: f32 = 60.0;

fn glass_thickness(owner: Owner, height: f32) -> f32 {
    if owner != Owner::Panel {
        return 0.0;
    }
    ((height - THICK_FROM) / (target(Mode::Expanded, false)[1] - THICK_FROM)).clamp(0.0, 1.0)
}

const PAGE_FADE_FROM: f32 = 110.0;
const PAGE_FADE_SPAN: f32 = 50.0;

fn drawn_page(v: &View, owner: Owner) -> Option<Page> {
    let fading_out = owner == Owner::Panel && v.mode != Mode::Alert && v.size[1] > PAGE_FADE_FROM;
    visible_page(v.mode, false, v.page).or(fading_out.then_some(v.page))
}

pub fn visible_page(mode: Mode, hidden: bool, page: Page) -> Option<Page> {
    (mode == Mode::Expanded && !hidden).then_some(page)
}
use crate::focus::{self, Focus};
use crate::health::{self, Health, Setting};
use crate::i18n::{day_month, fill, tr, Lang};
use crate::robot::{curious_eyes, Eyes, Face, EYE_H};
use crate::todo::{self, Item};
use crate::weather;

pub struct View<'a> {
    pub mode: Mode,
    pub size: [f32; 3],
    pub time: &'a str,
    pub date: &'a str,
    pub battery: Option<Battery>,
    pub banner: Option<&'a Toast>,
    pub music: Option<&'a Track>,
    pub live: bool,
    pub robot: Option<Eyes>,
    pub phase: f32,
    pub banner_age: f32,
    pub lyrics: bool,
    pub hovered: Option<Button>,
    pub page: Page,
    pub morph: Option<PageMorph<Page>>,
    pub list: ListView<'a>,
    pub todos: &'a [Item],
    pub notes: &'a [Note],
    pub health: HealthView<'a>,
    pub focus: &'a Focus,
    pub weather: &'a weather::State,
    pub page_age: f32,
    pub chart_age: f32,
    pub unit: weather::Unit,
    pub sun_view: bool,
    pub cal: crate::calendar::CalView,
    pub task: TaskView<'a>,
    pub bubble: Option<Bubble>,
}

#[derive(Clone, Copy, Default)]
pub struct TaskView<'a> {
    pub tasks: Option<&'a crate::task::Tasks>,
    pub now: u64,
    pub sel: Option<usize>,
    pub pick: Option<(i32, u32)>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Page {
    Music,
    Todo,
    Focus,
    Notify,
    Health,
    Weather,
    Calendar,
    Usage,
    Task,
    LocalSend,
}

pub const PAGES: [Page; 10] = [Page::Music, Page::Todo, Page::Task, Page::Focus, Page::Notify, Page::Health, Page::Weather, Page::Calendar, Page::Usage, Page::LocalSend];

static PAGES_ON: AtomicU16 = AtomicU16::new(ALL_PAGES);
const ALL_PAGES: u16 = ((1u32 << PAGES.len()) - 1) as u16;

pub fn set_pages_on(mask: u16) {
    let mask = mask & ALL_PAGES;
    PAGES_ON.store(if mask == 0 { ALL_PAGES } else { mask }, Ordering::Relaxed);
}

pub fn pages_on() -> u16 {
    PAGES_ON.load(Ordering::Relaxed)
}

pub fn page_shown(page: Page) -> bool {
    pages_on() & page.bit() != 0
}

impl Page {
    pub fn bit(self) -> u16 {
        1 << match self {
            Page::Music => 0,
            Page::Todo => 1,
            Page::Notify => 2,
            Page::Health => 3,
            Page::Weather => 4,
            Page::Usage => 5,
            Page::Focus => 6,
            Page::Calendar => 7,
            Page::Task => 8,
            Page::LocalSend => 9,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Page::Music => tr("Nhạc", "Music"),
            Page::Todo => tr("Ghi chú", "Notes"),
            Page::Focus => tr("Tập trung", "Focus"),
            Page::Notify => tr("Thông báo", "Notifications"),
            Page::Health => tr("Sức khỏe", "Health"),
            Page::Weather => tr("Thời tiết", "Weather"),
            Page::Usage => tr("Giới hạn", "Limits"),
            Page::Calendar => tr("Lịch", "Calendar"),
            Page::Task => tr("Task", "Task"),
            Page::LocalSend => "LocalSend",
        }
    }
}

pub struct ListView<'a> {
    pub counts: (usize, usize),
    pub remind_before: u32,
    pub now: u64,
    pub draft: &'a str,
    pub editing: bool,
    pub edit_item: Option<usize>,
    pub caret: bool,
    pub scroll: usize,
    pub note_pos: f32,
}

pub struct HealthView<'a> {
    pub h: &'a Health,
    pub now: i64,
    pub minute_of_day: u32,
    pub settings: Option<Card>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Card {
    Water,
    Sit,
    Tasks,
    TaskEdit,
    TaskDate,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Button {
    Previous,
    PlayPause,
    Next,
    Shuffle,
    Repeat,
    Seek,
    Lyrics,
    PagePrev,
    PageNext,
    Dots,
    GoPage(Page),
    ListInput,
    ListToggle(usize),
    ListEdit(usize),
    ListDelete(usize),
    NoteOpen(usize),
    Unit(weather::Unit),
    UsageTab(usize),
    CityOff,
    ListClear,
    NotesClear,
    Gear(Card),
    Drink,
    Snooze,
    Stood,
    Step(Setting, i32),
    RemindStep(i32),
    Toggle(Setting),
    FocusPlay,
    FocusReset,
    FocusSkip,
    FocusMode(focus::Kind),
    FocusSeg(usize),
    SunToggle,
    CalPrev,
    CalNext,
    CalCell(usize),
    CalMode(bool),
    TaskEdit,
    TaskSwitch,
    TaskRow(usize),
    TaskBack,
    TaskPick(usize),
    TaskName,
    TaskRepeat(crate::task::Repeat),
    TaskDueOpen,
    TaskPickMonth(i32),
    TaskPickDay(usize),
    TaskPickClose,
    TaskHour(i32),
    TaskSlot(u8),
    TaskSnooze(i32),
    TaskDelete,
    LsPick,
    LsPaste,
    LsClear,
    LsRefresh,
    LsSend(usize),
    LsAccept,
    LsDecline,
    LsCancel,
    LsAppStore,
    LsPlayStore,
}

impl Button {
    fn label(self) -> &'static str {
        match self {
            Self::Previous => tr("Bài trước", "Previous"), Self::PlayPause => tr("Phát / Tạm dừng", "Play / Pause"),
            Self::Next => tr("Bài tiếp theo", "Next"), Self::Seek => tr("Bấm để tua", "Click to seek"),
            Self::Lyrics => tr("Lời bài hát", "Lyrics"),
            Self::Shuffle => tr("Trộn bài", "Shuffle"), Self::Repeat => tr("Lặp lại", "Repeat"),
            Self::FocusPlay => tr("Bắt đầu / Tạm dừng", "Start / Pause"), Self::FocusReset => tr("Đặt lại đoạn này", "Restart this segment"),
            Self::FocusSkip => tr("Sang đoạn kế", "Next segment"),
            Self::SunToggle => tr("Đường đi của mặt trời", "The sun's path"),
            _ => "",
        }
    }
    pub fn enabled(self, track: Option<&Track>) -> bool {
        match self {
            Self::Previous => track.is_some_and(|t| t.can_previous),
            Self::PlayPause => track.is_some_and(|t| t.can_toggle),
            Self::Next => track.is_some_and(|t| t.can_next),
            Self::Seek => track.is_some_and(|t| t.can_seek && t.duration_ms > 0),
            Self::Lyrics => track.is_some_and(|t| !t.lyrics.is_empty()),
            Self::Shuffle => track.is_some_and(|t| t.can_shuffle),
            Self::Repeat => track.is_some_and(|t| t.can_repeat),
            _ => true,
        }
    }
}

const PAD: f32 = 24.0;
const COVER: f32 = 120.0;
const COVER_TOP: f32 = 40.0;
const COVER_GAP: f32 = 16.0;
const PLAY_BTN: f32 = 36.0;
const SKIP_BTN: f32 = 28.0;
const LYRICS_BTN: f32 = 28.0;
const SKIP_GAP: f32 = 40.0;
const CONTROLS_Y: f32 = 148.0;
const BAR_Y: f32 = 108.0;
const SIDE: f32 = 36.0;
const FOCUS_CHIP_Y: f32 = 92.0;
const FOCUS_CHIP_H: f32 = 22.0;
const FOCUS_STRIP_Y: f32 = 128.0;
const FOCUS_STRIP_H: f32 = 5.0;
const FOCUS_SEG_GAP: f32 = 3.0;
const FOCUS_PLAY: f32 = 44.0;
const FOCUS_SMALL: f32 = 28.0;

fn line_box(format: &IDWriteTextFormat, b: D2D_RECT_F) -> D2D_RECT_F {
    if crate::i18n::lang() != crate::i18n::Lang::Th {
        return b;
    }
    let (centred, size) = unsafe { (format.GetParagraphAlignment() == DWRITE_PARAGRAPH_ALIGNMENT_CENTER, format.GetFontSize()) };
    let room = if centred { (size * THAI_MARK_ROOM).round() } else { 0.0 };
    rect(b.left, b.top - room, b.right, b.bottom + room)
}

fn letter_widths(label: &str) -> f32 {
    label
        .chars()
        .map(|c| match c {
            '\u{0E31}' | '\u{0E34}'..='\u{0E3A}' | '\u{0E47}'..='\u{0E4E}' => 0.0,
            '\u{2E80}'..='\u{9FFF}' | '\u{AC00}'..='\u{D7A3}' | '\u{FF00}'..='\u{FF60}' => 1.9,
            _ => 1.0,
        })
        .sum()
}

fn focus_chip_w(label: &str) -> f32 {
    22.0 + 6.6 * letter_widths(label)
}

fn focus_chip_label(kind: focus::Kind) -> &'static str {
    match kind {
        focus::Kind::Focus => tr("Tập trung", "Focus"),
        focus::Kind::Short => tr("Nghỉ ngắn", "Short break"),
        focus::Kind::Long => tr("Nghỉ dài", "Long break"),
    }
}

fn focus_segments(width: f32) -> Vec<(f32, f32)> {
    let total: f32 = focus::CYCLE.iter().map(|k| k.minutes() as f32).sum();
    let room = width - FOCUS_SEG_GAP * (focus::CYCLE.len() - 1) as f32;
    let mut x = 0.0;
    focus::CYCLE.iter().map(|k| {
        let w = room * k.minutes() as f32 / total;
        let seg = (x, x + w);
        x += w + FOCUS_SEG_GAP;
        seg
    }).collect()
}
const ARROW: f32 = 18.0;
const ARROW_INSET: f32 = 6.0;
const ARROW_GLYPH: f32 = 0.75;
const PAGE_CLIP: f32 = 28.0;
const THAI_MARK_ROOM: f32 = 0.35;
fn arrow_y(h: f32) -> f32 {
    h / 2.0 - 10.0
}

fn dots_y(h: f32) -> f32 {
    h - 12.0
}

const DOT: f32 = 6.0;
const DOT_WIDE: f32 = 18.0;
const DOT_GAP: f32 = 6.0;
const DOTS_HIT_PAD: f32 = 10.0;

fn dots_width() -> f32 {
    let kept = PAGES.iter().filter(|p| page_shown(**p)).count();
    DOT_WIDE + (kept as f32 - 1.0).max(0.0) * (DOT + DOT_GAP)
}

fn dots_zone(cx: f32, scale: f32, ph: f32) -> D2D_RECT_F {
    let half = (dots_width() / 2.0 + DOTS_HIT_PAD) * scale;
    rect(cx - half, (dots_y(ph) - 2.0) * scale, cx + half, (dots_y(ph) + 12.0) * scale)
}

const CLOSED_MARGIN_BELOW: f32 = 2.0;
const RIM_SHADOW: f32 = 2.0;

/// The window over the region, kept inside the canvas, and how far its left edge is from the canvas's.
fn window_over(canvas: (i32, i32, i32, i32), region: (i32, i32, i32, i32)) -> (i32, (i32, i32, i32, i32)) {
    let (x, y, w, h) = region_on_screen(canvas, region);
    (x - canvas.0, (x, y, w, h))
}

fn region_union(a: (i32, i32, i32, i32), b: (i32, i32, i32, i32)) -> (i32, i32, i32, i32) {
    (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3))
}

/// The region in screen coordinates, kept inside the canvas.
fn region_on_screen(canvas: (i32, i32, i32, i32), region: (i32, i32, i32, i32)) -> (i32, i32, i32, i32) {
    let left = region.0.clamp(0, (canvas.2 - 1).max(0));
    let width = (region.2.min(canvas.2) - left).max(1);
    (canvas.0 + left, canvas.1, width, region.3.min(canvas.3).max(1))
}

fn dots_reached(notch_h: f32, h: f32) -> f32 {
    ((notch_h - (dots_y(h) + 6.0)) / 6.0).clamp(0.0, 1.0)
}

pub fn panel_size(page: Page) -> [f32; 2] {
    let [w, h, _] = target(Mode::Expanded, false);
    match page {
        _ => [w, h],
    }
}
const INPUT_Y: f32 = 36.0;
const INPUT_H: f32 = 24.0;
const HERO_W: f32 = 92.0;
const LIST_X: f32 = HERO_W + 6.0;
const ROW_Y: f32 = 66.0;
const ROW_H: f32 = 26.0;
pub const LIST_ROWS: usize = 4;
const CITY_Y: f32 = 34.0;
const CHIPS_R: f32 = 20.0;
const ICON_Y: f32 = 58.0;
const WX_ICON: f32 = 68.0;
const TEMP_X: f32 = 84.0;
const HOURS_X: f32 = 184.0;
const HOURS_Y: f32 = 56.0;
const CURVE_TOP: f32 = 98.0;
const CURVE_BOTTOM: f32 = 122.0;
const HOUR_ICON: f32 = 16.0;
const HOUR_ICON_Y: f32 = 134.0;
const RAIN_Y: f32 = 152.0;
const FIG_ROW_Y: f32 = 134.0;
const FIG_ROW_H: f32 = 16.0;
const FIG_COL: f32 = 108.0;
const SUN_WAIT_Y: f32 = 108.0;
const UNIT_W: f32 = 28.0;
const UNIT_H: f32 = 18.0;
const SUN_W: f32 = 28.0;
const SUN_GAP: f32 = 6.0;

const NOTE_X: f32 = 72.0;
const NOTE_Y: f32 = 36.0;
const NOTE_H: f32 = 33.0;
pub const NOTE_ROWS: usize = 4;
const CLEAR_W: f32 = 64.0;
const CLEAR_H: f32 = 18.0;
const CLEAR_Y: f32 = 118.0;
const CARD_TOP: f32 = 34.0;
const CARD_GAP: f32 = 8.0;
fn card_bottom(panel_h: f32) -> f32 {
    panel_h - 28.0
}
static NAV_OPEN: AtomicBool = AtomicBool::new(false);
pub const NAV_EXTRA: f32 = 15.0;

pub fn set_nav_open(open: bool) {
    NAV_OPEN.store(open, Ordering::Relaxed);
}

pub fn nav_open() -> bool {
    NAV_OPEN.load(Ordering::Relaxed)
}

fn nav_icon(page: Page) -> &'static str {
    match page {
        Page::Music => "\u{E8D6}",
        Page::Todo => "\u{E9D5}",
        Page::Focus => "\u{E916}",
        Page::Notify => ICON_BELL,
        Page::Health => "\u{E95E}",
        Page::Weather => "\u{E706}",
        Page::Usage => "\u{E9D9}",
        Page::Calendar => "\u{E787}",
        Page::Task => "\u{E8C0}",
        Page::LocalSend => "\u{E72D}",
    }
}

const NAV_PITCH: f32 = 34.0;
const NAV_GAP: f32 = 4.0;
const NAV_ROW_W: f32 = 392.0;

fn nav_pitch(pages: usize) -> f32 {
    NAV_PITCH.min(NAV_ROW_W / pages.max(1) as f32)
}

fn nav_cells(cx: f32, scale: f32, ph: f32) -> Vec<(Page, D2D_RECT_F)> {
    let shown: Vec<Page> = PAGES.into_iter().filter(|p| page_shown(*p)).collect();
    let (n, pitch) = (shown.len() as f32, nav_pitch(shown.len()));
    let half = (pitch - NAV_GAP) / 2.0;
    shown.into_iter().enumerate().map(|(i, p)| {
        let x = cx + (i as f32 - (n - 1.0) / 2.0) * pitch * scale;
        (p, rect(x - half * scale, dots_y(ph) * scale, x + half * scale, (dots_y(ph) + 22.0) * scale))
    }).collect()
}

pub fn in_nav_zone(cx: f32, scale: f32, ph: f32, x: f32, y: f32) -> bool {
    let cells = nav_cells(cx, scale, ph);
    let (Some((_, first)), Some((_, last))) = (cells.first(), cells.last()) else { return false };
    x >= first.left - 16.0 * scale && x <= last.right + 16.0 * scale
        && y >= (dots_y(ph) - 4.0) * scale && y <= (ph + NAV_EXTRA + 10.0) * scale
}

static USAGE_APPS: AtomicU8 = AtomicU8::new(0b111);

pub fn set_usage_apps(mask: u8) {
    USAGE_APPS.store(mask, Ordering::Relaxed);
}

const USAGE_TAB_H: f32 = 22.0;
const USAGE_TAB_GAP: f32 = 4.0;
const SET_ROW: f32 = 18.0;
const SET_Y: f32 = 62.0;

pub fn panel_w(wide: bool) -> f32 {
    target(Mode::Expanded, false)[0] + if wide { LYRICS_EXTRA_W } else { 0.0 }
}

pub fn buttons(cx: f32, scale: f32, wide: bool) -> [(Button, D2D_RECT_F); 7] {
    buttons_from(cx / scale - panel_w(wide) / 2.0, scale)
}

fn buttons_from(left: f32, scale: f32) -> [(Button, D2D_RECT_F); 7] {
    let (x0, x1) = (SIDE + COVER + COVER_GAP, target(Mode::Expanded, false)[0] - SIDE);
    let mid = (x0 + x1) / 2.0;
    let round = |x: f32, size: f32| rect((left + x - size / 2.0) * scale, (CONTROLS_Y - size / 2.0) * scale, (left + x + size / 2.0) * scale, (CONTROLS_Y + size / 2.0) * scale);
    let seek = rect((left + x0) * scale, (BAR_Y - 8.0) * scale, (left + x1) * scale, (BAR_Y + 8.0) * scale);
    [
        (Button::Shuffle, round(mid - 2.0 * SKIP_GAP, SKIP_BTN)),
        (Button::Previous, round(mid - SKIP_GAP, SKIP_BTN)),
        (Button::PlayPause, round(mid, PLAY_BTN)),
        (Button::Next, round(mid + SKIP_GAP, SKIP_BTN)),
        (Button::Repeat, round(mid + 2.0 * SKIP_GAP, SKIP_BTN)),
        (Button::Seek, seek),
        (Button::Lyrics, round(x1 - LYRICS_BTN / 2.0, LYRICS_BTN)),
    ]
}

fn setting_rows(card: Card) -> &'static [(Setting, bool)] {
    match card {
        Card::Water => &[(Setting::WaterOn, true), (Setting::Cup, false), (Setting::Goal, false), (Setting::From, false), (Setting::To, false)],
        Card::Sit => &[(Setting::SitOn, true), (Setting::SitEvery, false)],
        Card::Tasks | Card::TaskEdit | Card::TaskDate => &[],
    }
}

pub fn page_buttons(cx: f32, scale: f32, page: Page, rows: usize, scroll: usize, settings: Option<Card>, wide: bool) -> Vec<(Button, D2D_RECT_F)> {
    let panel_h = panel_size(page)[1];
    let wide = wide && page == Page::Music;
    let w = panel_size(page)[0] + if wide { LYRICS_EXTRA_W } else { 0.0 };
    let left = cx / scale - w / 2.0;
    let r = |x: f32, y: f32, bw: f32, bh: f32| rect((left + x) * scale, y * scale, (left + x + bw) * scale, (y + bh) * scale);
    let mut out = Vec::new();
    if !wide {
        out.push((Button::PagePrev, r(ARROW_INSET, arrow_y(panel_h), ARROW, ARROW)));
        out.push((Button::PageNext, r(w - ARROW_INSET - ARROW, arrow_y(panel_h), ARROW, ARROW)));
    }
    let (cl, cw) = (SIDE, w - 2.0 * SIDE);
    match page {
        Page::Music => out.extend(buttons(cx, scale, wide)),
        Page::Task if matches!(settings, Some(Card::TaskEdit | Card::TaskDate)) => out.extend(task_page::edit_buttons(&r, cl, cw, rows, scroll, settings == Some(Card::TaskDate))),
        Page::Task => {
            use task_page::*;
            let x0 = cl + LIST_X;
            out.push((Button::TaskSwitch, r(cl + cw - 30.0 - SWITCH_W, HEAD_Y + 1.0, SWITCH_W, SWITCH_H)));
            out.push((Button::TaskEdit, r(cl + cw - 22.0, HEAD_Y - 1.0, 22.0, 22.0)));
            for (row, i) in (scroll..rows.min(scroll + TASK_ROWS)).enumerate() {
                out.push((Button::TaskRow(i), r(x0, TASK_ROW_Y + row as f32 * TASK_ROW_H, cw - LIST_X, TASK_ROW_H)));
            }
        }
        Page::Todo => {
            let (x0, rw) = (cl + LIST_X, cw - LIST_X);
            out.push((Button::ListInput, r(x0, INPUT_Y, rw, INPUT_H)));
            out.push((Button::ListClear, r(x0 + rw - 26.0, INPUT_Y, 26.0, INPUT_H)));
            out.push((Button::Gear(Card::Tasks), r(cl + HERO_W / 2.0 - 10.0, 152.0, 20.0, 18.0)));
            if settings == Some(Card::Tasks) {
                out.push((Button::RemindStep(-1), r(x0 + rw - 112.0, ROW_Y, 22.0, 22.0)));
                out.push((Button::RemindStep(1), r(x0 + rw - 24.0, ROW_Y, 22.0, 22.0)));
            } else {
                for (row, i) in (scroll..rows.min(scroll + LIST_ROWS)).enumerate() {
                    let y = ROW_Y + row as f32 * ROW_H;
                    out.push((Button::ListToggle(i), r(x0, y, rw - 56.0, ROW_H)));
                    out.push((Button::ListEdit(i), r(x0 + rw - 54.0, y, 26.0, ROW_H)));
                    out.push((Button::ListDelete(i), r(x0 + rw - 26.0, y, 26.0, ROW_H)));
                }
            }
        }
        Page::Weather => {
            if rows > 0 {
                out.push((Button::CityOff, r(cl + cw - 18.0, CITY_Y, 24.0, 24.0)));
                out.push((Button::SunToggle, r(cl + cw - CHIPS_R - 2.0 * UNIT_W - SUN_GAP - SUN_W, CITY_Y + 3.0, SUN_W, UNIT_H)));
                for (k, unit) in [weather::Unit::C, weather::Unit::F].into_iter().enumerate() {
                    out.push((Button::Unit(unit), r(cl + cw - CHIPS_R - 2.0 * UNIT_W + k as f32 * UNIT_W, CITY_Y + 3.0, UNIT_W, UNIT_H)));
                }
            } else {
                out.push((Button::ListInput, r(cl, INPUT_Y, cw, INPUT_H)));
                out.push((Button::ListClear, r(cl + cw - 26.0, INPUT_Y, 26.0, INPUT_H)));
            }
        }
        Page::Notify => {
            for (row, i) in (scroll..rows.min(scroll + NOTE_ROWS)).enumerate() {
                out.push((Button::NoteOpen(i), r(cl + NOTE_X, NOTE_Y + row as f32 * NOTE_H, cw - NOTE_X, NOTE_H - 2.0)));
            }
            if rows > 0 {
                out.push((Button::NotesClear, r(cl, CLEAR_Y, CLEAR_W, CLEAR_H)));
            }
        }
        Page::Calendar => {
            out.push((Button::CalPrev, r(cl + CAL_GRID_X, CAL_TITLE_Y, CAL_COL_W, 20.0)));
            out.push((Button::CalNext, r(cl + CAL_GRID_X + 6.0 * CAL_COL_W, CAL_TITLE_Y, CAL_COL_W, 20.0)));
            for i in 0..42 {
                out.push((Button::CalCell(i), r(cl + CAL_GRID_X + (i % 7) as f32 * CAL_COL_W, CAL_ROW0 + (i / 7) as f32 * CAL_ROW_H, CAL_COL_W, CAL_ROW_H)));
            }
            let y = CAL_TOP + (CAL_BLOCK_H - CAL_LEFT_H - CAL_SWITCH_H) / 2.0 + 102.0;
            let x = cl + (CAL_LEFT_W - 2.0 * CAL_SEG_W - 4.0) / 2.0 + 2.0;
            out.push((Button::CalMode(false), r(x, y, CAL_SEG_W, 22.0)));
            out.push((Button::CalMode(true), r(x + CAL_SEG_W, y, CAL_SEG_W, 22.0)));
        }
        Page::Usage => {
            let shown: Vec<usize> = (0..3).filter(|i| USAGE_APPS.load(Ordering::Relaxed) >> i & 1 == 1).collect();
            let chip_w = (cw - USAGE_TAB_GAP * (shown.len().max(1) - 1) as f32) / shown.len().max(1) as f32;
            for (place, &i) in shown.iter().enumerate() {
                out.push((Button::UsageTab(i), r(cl + place as f32 * (chip_w + USAGE_TAB_GAP), CARD_TOP, chip_w, USAGE_TAB_H)));
            }
        }
        Page::Focus => {
            let mut x = cl;
            for kind in [focus::Kind::Focus, focus::Kind::Short, focus::Kind::Long] {
                let w = focus_chip_w(focus_chip_label(kind));
                out.push((Button::FocusMode(kind), r(x, FOCUS_CHIP_Y, w, FOCUS_CHIP_H)));
                x += w + 6.0;
            }
            let right = cl + cw;
            let (skip_x, play_x) = (right - FOCUS_SMALL, right - FOCUS_SMALL - 14.0 - FOCUS_PLAY);
            out.push((Button::FocusSkip, r(skip_x, 72.0 - FOCUS_SMALL / 2.0, FOCUS_SMALL, FOCUS_SMALL)));
            out.push((Button::FocusPlay, r(play_x, 72.0 - FOCUS_PLAY / 2.0, FOCUS_PLAY, FOCUS_PLAY)));
            out.push((Button::FocusReset, r(play_x - 14.0 - FOCUS_SMALL, 72.0 - FOCUS_SMALL / 2.0, FOCUS_SMALL, FOCUS_SMALL)));
            for (i, (x0, x1)) in focus_segments(cw).into_iter().enumerate() {
                out.push((Button::FocusSeg(i), r(cl + x0, FOCUS_STRIP_Y - 7.0, x1 - x0, FOCUS_STRIP_H + 14.0)));
            }
        }
        Page::Health => {
            let (card_w, bottom) = ((cw - CARD_GAP) / 2.0, card_bottom(panel_h));
            for (card, x) in [(Card::Water, cl), (Card::Sit, cl + card_w + CARD_GAP)] {
                out.push((Button::Gear(card), r(x + card_w - 28.0, CARD_TOP + 4.0, 22.0, 22.0)));
                if settings == Some(card) {
                    for (k, &(set, switch)) in setting_rows(card).iter().enumerate() {
                        let y = SET_Y + k as f32 * SET_ROW;
                        if switch {
                            out.push((Button::Toggle(set), r(x + card_w - 46.0, y + 1.0, 34.0, 16.0)));
                        } else {
                            out.push((Button::Step(set, -1), r(x + card_w - 100.0, y, 18.0, 18.0)));
                            out.push((Button::Step(set, 1), r(x + card_w - 30.0, y, 18.0, 18.0)));
                        }
                    }
                } else if card == Card::Water {
                    out.push((Button::Drink, r(x + card_w - 48.0, bottom - 44.0, 34.0, 34.0)));
                    out.push((Button::Snooze, r(x + card_w - 72.0, CARD_TOP + 28.0, 60.0, 18.0)));
                } else {
                    out.push((Button::Stood, r(x + card_w - 48.0, bottom - 44.0, 34.0, 34.0)));
                }
            }
        }
        Page::LocalSend => out.extend(localsend_page::buttons(&r, cl, cw, rows, scroll)),
    }
    if nav_open() {
        out.extend(nav_cells(cx, scale, panel_h).into_iter().map(|(p, b)| (Button::GoPage(p), b)));
    } else {
        out.push((Button::Dots, dots_zone(cx, scale, panel_h)));
    }
    out
}

pub fn seek_bar(cx: f32, scale: f32, wide: bool) -> D2D_RECT_F {
    buttons(cx, scale, wide).into_iter().find(|(b, _)| *b == Button::Seek).map(|(_, r)| r).unwrap_or_default()
}

pub fn seek_at(cx: f32, scale: f32, x: f32, duration: u64, wide: bool) -> u64 {
    let r = seek_bar(cx, scale, wide);
    (((x - r.left) / (r.right - r.left)).clamp(0.0, 1.0) as f64 * duration as f64) as u64
}

pub fn hit_button(cx: f32, scale: f32, x: f32, y: f32, track: Option<&Track>, page: Page, rows: usize, scroll: usize, settings: Option<Card>, wide: bool) -> Option<Button> {
    page_buttons(cx, scale, page, rows, scroll, settings, wide).into_iter().find(|(b, r)| b.enabled(track)
        && x >= r.left && x <= r.right && y >= r.top && y <= r.bottom).map(|(b, _)| b)
}

pub fn banner_close(cx: f32, scale: f32, width: f32, pill: bool) -> D2D_RECT_F {
    let (inset, down) = if pill { (20.0, 18.0) } else { (12.0, 12.0) };
    let (x, y) = (cx + (width / 2.0 - inset) * scale, down * scale);
    let half = 10.0 * scale;
    rect(x - half, y - half, x + half, y + half)
}

pub fn approve_buttons(cx: f32, scale: f32, width: f32, height: f32, labels: &[String]) -> Vec<D2D_RECT_F> {
    let (top, bottom) = ((height - 34.0) * scale, (height - 8.0) * scale);
    let gap = 4.0 * scale;
    let mut right = cx + (width / 2.0 - 14.0) * scale;
    let mut out: Vec<D2D_RECT_F> = labels.iter().rev().map(|l| {
        let w = (24.0 + 7.0 * letter_widths(l)).clamp(56.0, 120.0) * scale;
        let b = rect(right - w, top, right, bottom);
        right -= w + gap;
        b
    }).collect();
    out.reverse();
    out
}

const LINE_ICON: f32 = 26.0;

fn translate(x: f32, y: f32) -> Matrix3x2 {
    Matrix3x2 { M11: 1.0, M12: 0.0, M21: 0.0, M22: 1.0, M31: x, M32: y }
}

fn scaling(k: f32) -> Matrix3x2 {
    Matrix3x2 { M11: k, M12: 0.0, M21: 0.0, M22: k, M31: 0.0, M32: 0.0 }
}

fn rotation(degrees: f32) -> Matrix3x2 {
    let (sin, cos) = degrees.to_radians().sin_cos();
    Matrix3x2 { M11: cos, M12: sin, M21: -sin, M22: cos, M31: 0.0, M32: 0.0 }
}

const F_SMALL: usize = 0;
const F_BODY: usize = 1;
const F_LABEL: usize = 2;
const F_ICON: usize = 3;
const F_TITLE: usize = 4;
const F_TINY_ICON: usize = 5;
const F_BODY_WRAP: usize = 6;
const BANNER_TEXT_W: f32 = 420.0 - 88.0;
const BANNER_MIN_W: f32 = 220.0;
const ROW_DOT_W: f32 = 26.0;
const F_SMALL_ICON: usize = 7;
const F_BIG: usize = 8;
const F_BANNER_ICON: usize = 9;
const BANNER_IMAGE_W: f32 = 64.0;
const BANNER_IMAGE_H: f32 = 40.0;
const BANNER_IMAGE_GAP: f32 = 10.0;
const BANNER_IMAGE_PX: (f32, f32) = (2.0 * BANNER_IMAGE_W, 2.0 * BANNER_IMAGE_H);
const F_LYRIC: usize = 10;
const F_BADGE: usize = 11;
const F_HEAD: usize = 12;
const F_CLOCK: usize = 13;
const F_CLOCK_BOLD: usize = 14;
const F_FIGURE: usize = 15;
const F_MARK: usize = 16;
const F_TEMP: usize = 17;
const F_SONG: usize = 18;
const F_TIME: usize = 19;
const F_DAY: usize = 20;
const F_CAL: usize = 21;
const F_CAL_BOLD: usize = 22;
const CAL_TOP: f32 = 34.0;
const CAL_BLOCK_H: f32 = 128.0;
const CAL_LEFT_W: f32 = 126.0;
const CAL_LEFT_H: f32 = 76.0;
const CAL_SWITCH_H: f32 = 48.0;
const CAL_SEG_W: f32 = 52.0;
const CAL_GRID_X: f32 = 148.0;
const CAL_COL_W: f32 = 34.0;
const CAL_TITLE_Y: f32 = 31.0;
const CAL_HEAD_Y: f32 = 50.0;
const CAL_ROW0: f32 = 64.5;
const CAL_ROW_H: f32 = 17.2;
const CAL_CHIP_H: f32 = 19.0;
const LYRIC_TOP: f32 = 30.0;
const LYRIC_BOTTOM: f32 = 168.0;
const LYRIC_GAP: f32 = 14.0;
const LYRIC_RIGHT: f32 = LYRIC_GAP;
const LYRIC_CLIP: f32 = 8.0;
const LYRIC_W: f32 = LYRICS_EXTRA_W + SIDE - 2.0 * LYRIC_GAP - LYRIC_RIGHT;

pub const ICON_VOLUME: &str = "\u{E767}";
pub const ICON_MUTE: &str = "\u{E74F}";
pub const ICON_MIC: &str = "\u{E720}";
pub const ICON_MIC_OFF: &str = "\u{F781}";
pub const ICON_BT: &str = "\u{E702}";
pub const ICON_BRIGHTNESS: &str = "\u{E706}";
pub const ICON_KEYBOARD: &str = "\u{E765}";
pub const ICON_WIFI: &str = "\u{E701}";
pub const ICON_WIFI_OFF: &str = "\u{EB5E}";
pub const ICON_NO_INTERNET: &str = "\u{F384}";
pub const ICON_AIRPLANE: &str = "\u{E709}";
pub const ICON_ETHERNET: &str = "\u{E839}";
pub const ICON_MOBILE: &str = "\u{EC3B}";
pub const ICON_PLUG: &str = "\u{EBB3}";
pub const ICON_BATTERY: &str = "\u{E83F}";
pub const ICON_BATTERY_LOW: &str = "\u{E850}";
pub const ICON_SAVER: &str = "\u{EBA6}";
pub const ICON_REMINDER: &str = "\u{EC92}";
pub const ICON_COPY: &str = "\u{E8C8}";
pub const ICON_DOWNLOAD: &str = "\u{E896}";
pub const ICON_BUILD: &str = "\u{E943}";
pub const ICON_WALK: &str = "\u{E805}";
pub const ICON_HEADPHONES: &str = "\u{E7F6}";
pub const ICON_SPEAKER: &str = "\u{E7F5}";
pub const ICON_PHONE_DEVICE: &str = "\u{E8EA}";
pub const ICON_MOUSE: &str = "\u{E962}";
pub const ICON_GAMEPAD: &str = "\u{E7FC}";
pub const ICON_USB: &str = "\u{1}usb";
pub const ICON_USB_OUT: &str = "\u{1}usb-out";
pub const ICON_UNPLUG: &str = "\u{1}unplug";
pub const ICON_DROP: &str = "\u{1}drop";
const ICON_GEAR: &str = "\u{E713}";
const ICON_MINUS: &str = "\u{E738}";
const ICON_PLUS: &str = "\u{E710}";
const ICON_PLAY: &str = "\u{E768}";
const ICON_PAUSE: &str = "\u{E769}";
const ICON_NOTE: &str = "\u{E8D6}";
pub const ICON_WARN: &str = "\u{E7BA}";
pub const ICON_BELL: &str = "\u{EA8F}";
const ICON_LEFT: &str = "\u{E76B}";
const ICON_RIGHT: &str = "\u{E76C}";
const ICON_ADD: &str = "\u{E710}";
const ICON_CHECK: &str = "\u{E73E}";
pub const ICON_DONE: &str = "\u{E930}";
pub const ICON_VPN: &str = "\u{E705}";
pub const ICON_FAILED: &str = "\u{EA39}";
pub const ICON_TRASH: &str = "\u{E74D}";
pub const ICON_MOVE: &str = "\u{E8DE}";
const ICON_CLOSE: &str = "\u{E711}";
const ICON_EDIT: &str = "\u{E70F}";
const YELLOW: (f32, f32, f32) = (1.0, 0.8, 0.2);
const GREEN: (f32, f32, f32) = (0.2, 0.84, 0.29);
const BLUE: (f32, f32, f32) = (0.3, 0.62, 1.0);
const ORANGE: (f32, f32, f32) = (1.0, 0.6, 0.2);
const CORAL: (f32, f32, f32) = (1.0, 0.42, 0.30);
const LED: (f32, f32, f32) = (0.93, 0.97, 1.0);
const LOW_RED: (f32, f32, f32) = (1.0, 0.27, 0.23);
const COUNTDOWN_H: f32 = 3.0;

pub fn device_icon(kind: DeviceKind) -> &'static str {
    use DeviceKind::*;
    match kind {
        Headphones => ICON_HEADPHONES,
        Speaker => ICON_SPEAKER,
        Phone => ICON_PHONE_DEVICE,
        Mouse => ICON_MOUSE,
        Keyboard => ICON_KEYBOARD,
        Gamepad => ICON_GAMEPAD,
        Other => ICON_BT,
    }
}

struct CoverCache {
    track_key: u64,
    bytes: Option<Arc<Vec<u8>>>,
    sizes: (u32, u32),
    bitmaps: Option<(ID2D1Bitmap, ID2D1Bitmap)>,
    glow: Option<(f32, f32, f32)>,
    aurora: [(f32, f32, f32); 2],
}

struct CoverFade {
    from: Option<(ID2D1Bitmap, ID2D1Bitmap)>,
    t: f32,
}

const SHADOW_STEPS: u32 = 10;
const SHADOW_STEP: f32 = 1.26;
const SHADOW_ALPHA: f32 = 0.20;
const SHADOW_DY: f32 = 2.0;

fn shadow_layer_alpha(k: u32) -> f32 {
    let n = SHADOW_STEPS as f32;
    let inside = |j: u32| (1.0 - j as f32 / n).max(0.0).powi(2);
    SHADOW_ALPHA * (inside(k - 1) - inside(k))
}

fn square_crop(w: u32, h: u32) -> (u32, u32, u32) {
    let side = w.min(h);
    ((w - side) / 2, (h - side) / 2, side)
}

fn luminance(r: f32, g: f32, b: f32) -> f32 {
    let f = |v: f32| if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
    0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b)
}

const COVER_SHADOW_PAD: f32 = 6.0;
const COVER_SHADOW_DROP: f32 = 3.0;
const COVER_SHADOW_ALPHA: f32 = 0.28;
const COVER_SHADOW_SHRINK: f32 = 5.0;

const GLOW_MAX_LUM: f32 = 0.17;

fn dim_to_lum((r, g, b): (f32, f32, f32), max: f32) -> (f32, f32, f32) {
    let mut k = 0.75;
    while k > 0.05 && luminance(r * k, g * k, b * k) > max {
        k -= 0.02;
    }
    (r * k, g * k, b * k)
}

fn soft_text((r, g, b): (f32, f32, f32), level: f32, grey_v: f32, a: f32) -> D2D1_COLOR_F {
    let mix = |tinted: f32| grey_v + (0.8 + 0.2 * tinted - grey_v) * level;
    color(mix(r), mix(g), mix(b), a)
}

fn glow_step(color: (f32, f32, f32), level: f32, target: Option<(f32, f32, f32)>, dt: f32) -> ((f32, f32, f32), f32, bool) {
    let k = anim::approach(dt, anim::GLOW_FADE_S);
    let lerp = |a: f32, b: f32| a + (b - a) * k;
    match target {
        Some(t) => {
            let from = if level < 0.02 { t } else { color };
            let c = (lerp(from.0, t.0), lerp(from.1, t.1), lerp(from.2, t.2));
            let l = lerp(level, 1.0);
            let done = l > 0.995 && (c.0 - t.0).abs().max((c.1 - t.1).abs()).max((c.2 - t.2).abs()) < 0.005;
            if done { (t, 1.0, false) } else { (c, l, true) }
        }
        None => {
            let l = level * (1.0 - k);
            if l < 0.005 { (color, 0.0, false) } else { (color, l, true) }
        }
    }
}


const GLOW_NEUTRAL: (f32, f32, f32) = (0.8, 0.8, 0.8);

fn glow_tint(pixels: &[u8]) -> (f32, f32, f32) {
    let bins = hue_bins(pixels);
    let (weight, sum) = bins.into_iter().fold((0.0, [0.0; 3]), |best, bin| if bin.0 > best.0 { bin } else { best });
    if weight <= pixels.len() as f32 / 4.0 * 0.0005 {
        return GLOW_NEUTRAL;
    }
    full_bright(sum.map(|c| c / weight))
}

fn full_bright([r, g, b]: [f32; 3]) -> (f32, f32, f32) {
    let max = r.max(g).max(b).max(1e-6);
    (r / max, g / max, b / max)
}



fn hue_bins(pixels: &[u8]) -> [(f32, [f32; 3]); 12] {
    let mut bins = [(0.0f32, [0.0f32; 3]); 12];
    for px in pixels.chunks_exact(4).filter(|p| p[3] > 0) {
        let un = |c: u8| (c as f32 / px[3] as f32).min(1.0);
        let (r, g, b) = (un(px[2]), un(px[1]), un(px[0]));
        let max = r.max(g).max(b);
        let chroma = max - r.min(g).min(b);
        let weight = chroma * chroma * max;
        if chroma < 0.1 || weight <= 0.0 {
            continue;
        }
        let hue = if max == r { ((g - b) / chroma).rem_euclid(6.0) } else if max == g { (b - r) / chroma + 2.0 } else { (r - g) / chroma + 4.0 };
        let bin = &mut bins[((hue * 2.0) as usize).min(11)];
        bin.0 += weight;
        for (sum, c) in bin.1.iter_mut().zip([r, g, b]) {
            *sum += weight * c;
        }
    }
    bins
}

struct IconLoader {
    ask: Sender<String>,
    got: Receiver<LoadedIcon>,
    pending: HashSet<String>,
    page_open: Arc<AtomicBool>,
    hwnd: Arc<AtomicIsize>,
}

struct LoadedIcon {
    id: String,
    pixels: Option<(u32, u32, Vec<u8>)>,
    deferred: bool,
}

impl IconLoader {
    fn start() -> Self {
        let (ask, asked) = channel::<String>();
        let (answer, got) = channel();
        let page_open = Arc::new(AtomicBool::new(false));
        let hwnd = Arc::new(AtomicIsize::new(0));
        let (open, target) = (page_open.clone(), hwnd.clone());
        crate::system::spawn("covers", move || unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let wic: Option<IWICImagingFactory> = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).ok();
            for id in asked {
                let deferred = !id.starts_with("img:") && !id.starts_with("now:") && !open.load(Ordering::Relaxed);
                let pixels = wic.as_ref().filter(|_| !deferred).and_then(|wic| match id.strip_prefix("img:") {
                    Some(path) => image_pixels(wic, path),
                    None => app_icon_pixels(wic, id.strip_prefix("now:").unwrap_or(&id)),
                });
                if answer.send(LoadedIcon { id, pixels, deferred }).is_err() {
                    break;
                }
                let hwnd = target.load(Ordering::Relaxed);
                if hwnd != 0 {
                    let _ = PostMessageW(Some(HWND(hwnd as _)), WM_ICONS, Default::default(), Default::default());
                }
            }
        });
        IconLoader { ask, got, pending: HashSet::new(), page_open, hwnd }
    }
}

unsafe fn app_icon_pixels(wic: &IWICImagingFactory, id: &str) -> Option<(u32, u32, Vec<u8>)> {
    let item: IShellItemImageFactory = SHCreateItemFromParsingName(&HSTRING::from(format!("shell:AppsFolder\\{id}")), None).ok()?;
    let hbmp = item.GetImage(SIZE { cx: 64, cy: 64 }, SIIGBF_BIGGERSIZEOK | SIIGBF_ICONONLY).ok()?;
    let src = wic.CreateBitmapFromHBITMAP(hbmp, HPALETTE::default(), WICBitmapUseAlpha);
    let _ = DeleteObject(hbmp.into());
    bgra_pixels(wic, &src.ok()?.into())
}

unsafe fn image_pixels(wic: &IWICImagingFactory, path: &str) -> Option<(u32, u32, Vec<u8>)> {
    let decoder = wic.CreateDecoderFromFilename(&HSTRING::from(path), None, GENERIC_READ, WICDecodeMetadataCacheOnDemand).ok()?;
    let frame = decoder.GetFrame(0).ok()?;
    let (mut w, mut h) = (0, 0);
    frame.GetSize(&mut w, &mut h).ok()?;
    let k = (BANNER_IMAGE_PX.0 / w.max(1) as f32).min(BANNER_IMAGE_PX.1 / h.max(1) as f32).min(1.0);
    let scaler = wic.CreateBitmapScaler().ok()?;
    scaler.Initialize(&frame, ((w as f32 * k).round() as u32).max(1), ((h as f32 * k).round() as u32).max(1), WICBitmapInterpolationModeFant).ok()?;
    bgra_pixels(wic, &scaler.into())
}

unsafe fn logo_pixels(wic: &IWICImagingFactory) -> Option<(u32, u32, Vec<u8>)> {
    let stream = wic.CreateStream().ok()?;
    stream.InitializeFromMemory(include_bytes!("../assets/puw_1024.png")).ok()?;
    let decoder = wic.CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnDemand).ok()?;
    let frame = decoder.GetFrame(0).ok()?;
    let scaler = wic.CreateBitmapScaler().ok()?;
    scaler.Initialize(&frame, 192, 192, WICBitmapInterpolationModeFant).ok()?;
    bgra_pixels(wic, &scaler.into())
}

unsafe fn png_pixels(wic: &IWICImagingFactory, bytes: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    let stream = wic.CreateStream().ok()?;
    stream.InitializeFromMemory(bytes).ok()?;
    let decoder = wic.CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnDemand).ok()?;
    let frame = decoder.GetFrame(0).ok()?;
    bgra_pixels(wic, &frame.into())
}

unsafe fn bgra_pixels(wic: &IWICImagingFactory, src: &IWICBitmapSource) -> Option<(u32, u32, Vec<u8>)> {
    let conv = wic.CreateFormatConverter().ok()?;
    conv.Initialize(src, &GUID_WICPixelFormat32bppPBGRA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeMedianCut).ok()?;
    let (mut w, mut h) = (0, 0);
    conv.GetSize(&mut w, &mut h).ok()?;
    let mut pixels = vec![0u8; (w * h * 4) as usize];
    conv.CopyPixels(std::ptr::null(), w * 4, &mut pixels).ok()?;
    Some((w, h, pixels))
}

#[derive(Clone, Copy)]
struct Prep<'a> {
    weather_line: &'a Option<(&'static icons::Icon, Vec<ID2D1PathGeometry>)>,
    weather_empty: &'a Option<(&'static icons::Icon, Vec<ID2D1PathGeometry>)>,
    hour_lines: &'a [(weather::Hour, &'static icons::Icon, Vec<ID2D1PathGeometry>)],
    focus_icons: &'a [(&'static icons::Icon, Vec<ID2D1PathGeometry>)],
    figure_icons: &'a [(&'static icons::Icon, Vec<ID2D1PathGeometry>)],
    player_icons: &'a [(&'static icons::Icon, Vec<ID2D1PathGeometry>)],
    note_icons: &'a [Option<ID2D1Bitmap>],
    lyric_heights: &'a [f32],
    lyric_tops: &'a [f32],
    moon_line: &'a Option<(&'static icons::Icon, Vec<ID2D1PathGeometry>)>,
    store_badges: &'a [Option<ID2D1Bitmap>; 2],
    tint: (f32, f32, f32),
    level: f32,
    fonts: &'a [IDWriteTextFormat],
}

#[derive(Clone, Copy)]
struct Ctx<'a> {
    v: &'a View<'a>,
    s: f32,
    l: f32,
    r: f32,
    cx: f32,
    nh: f32,
    gy: f32,
    shape: &'a ID2D1PathGeometry,
    text: &'a dyn Fn(&str, usize, D2D_RECT_F, DWRITE_TEXT_ALIGNMENT, D2D1_COLOR_F) -> Result<()>,
    width: &'a dyn Fn(&str, usize) -> f32,
    micon: &'a dyn Fn(&'static str, &'static str, usize, D2D_RECT_F, D2D1_COLOR_F) -> Result<()>,
    wx_icon: &'a dyn Fn(&icons::Icon, &[ID2D1PathGeometry], f32, f32, f32, Option<((f32, f32, f32), (f32, f32, f32))>, f32, f32) -> Result<()>,
    cover: &'a dyn Fn(D2D_RECT_F, f32, f32) -> Result<()>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Owner {
    Pill,
    Panel,
    Banner,
}

pub struct Renderer {
    owner: Owner,
    factory: ID2D1Factory,
    d3d: ID3D11Device,
    ctx: ID2D1DeviceContext,
    rt: ID2D1RenderTarget,
    dw: IDWriteFactory,
    wic: Option<IWICImagingFactory>,
    surface: Option<Surface>,
    liquid: Option<liquid::LiquidPass>,
    liquid_failed: bool,
    liquid_drawn: bool,
    liquid_fallback: bool,
    liquid_compact: bool,
    liquid_lp: Option<liquid::LiquidParams>,
    ink_settled: bool,
    last_canvas: (i32, i32, i32, i32),
    w: i32,
    h: i32,
    placed: (i32, i32, i32, i32),
    notch_area: (i32, i32, i32, i32),
    shift: i32,
    region: (i32, i32, i32, i32),
    bubble_at: Option<(f32, f32, f32, f32)>,
    bubble_ink: f32,
    bubble_white: bool,
    body_ink: f32,
    body_white: bool,
    ink_at: Instant,
    ink_now: std::cell::Cell<f32>,
    moving: bool,
    pub usage: crate::usage::Snapshot,
    pub localsend: crate::localsend::Snapshot,
    pub usage_tab: usize,
    pub close_hot: bool,
    pub banner_prev: Option<Toast>,
    pub banner_swap: f32,
    pub banner_queued: usize,
    pub style: notch::Style,
    pub glass: bool,
    pub glass_style: notch::GlassStyle,
    pub theme: notch::Theme,
    pub glass_tint: u8,
    pub glass_blur: u8,
    pub system_light: bool,
    #[cfg(test)]
    grab: bool,
    #[cfg(test)]
    grabbed: Vec<u8>,
    #[cfg(test)]
    inline_halos: bool,
    fonts: Option<((f32, Lang), Vec<IDWriteTextFormat>)>,
    cover: Option<CoverCache>,
    cover_fade: Option<CoverFade>,
    cover_shadow: Option<(f32, ID2D1Bitmap)>,
    aurora_rts: RefCell<Option<((u32, u32), ID2D1BitmapRenderTarget, ID2D1BitmapRenderTarget)>>,
    glow: ((f32, f32, f32), f32, Instant),
    bars: f32,
    task_switch: Option<f32>,
    pub slow_frames: bool,
    line_geoms: HashMap<&'static str, ID2D1PathGeometry>,
    lyric_heights: Option<(usize, u32, Vec<f32>)>,
    lyric_motion: lyrics::Motion,
    app_icons: HashMap<String, Option<ID2D1Bitmap>>,
    img_order: VecDeque<String>,
    icon_loader: IconLoader,
    morphs: RefCell<HashMap<&'static str, (&'static str, &'static str, Instant)>>,
    sun_seen: std::cell::Cell<Option<(bool, Option<Instant>)>>,
    halos: RefCell<Vec<halo::HaloShot>>,
    halo_later: std::cell::Cell<bool>,
    halo_lit: bool,
    halo_shown: Instant,
    ring: RefCell<Option<bubble::RingShot>>,
    ring_later: std::cell::Cell<bool>,
    halo_pass: Option<halo_pass::HaloPass>,
    halo_box: (i32, i32, i32, i32),
    round: ID2D1StrokeStyle,
}

fn color(r: f32, g: f32, b: f32, a: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F { r, g, b, a }
}

fn grey(v: f32, a: f32) -> D2D1_COLOR_F {
    color(v, v, v, a)
}

fn app_initial(app: &str) -> String {
    app.chars().find(|c| c.is_alphanumeric()).map_or_else(|| "?".to_string(), |c| c.to_uppercase().collect())
}

fn app_tint(app: &str) -> (f32, f32, f32) {
    let hash = app.to_lowercase().bytes().fold(2166136261u32, |h, b| (h ^ b as u32).wrapping_mul(16777619));
    hue_tint((hash % 360) as f32)
}

fn hue_tint(hue: f32) -> (f32, f32, f32) {
    let (s, l) = (0.55, 0.30);
    let c = (1.0 - (2.0 * l - 1.0f32).abs()) * s;
    let x = c * (1.0 - ((hue / 60.0) % 2.0 - 1.0).abs());
    let (r, g, b) = match (hue / 60.0) as u32 { 0 => (c, x, 0.0), 1 => (x, c, 0.0), 2 => (0.0, c, x), 3 => (0.0, x, c), 4 => (x, 0.0, c), _ => (c, 0.0, x) };
    let m = l - c / 2.0;
    (r + m, g + m, b + m)
}

fn rect(l: f32, t: f32, r: f32, b: f32) -> D2D_RECT_F {
    D2D_RECT_F { left: l, top: t, right: r, bottom: b }
}

fn clock(ms: u64) -> String {
    let s = ms / 1000;
    format!("{:02}:{:02}", s / 60, s % 60)
}

fn rounded(r: D2D_RECT_F, radius: f32) -> D2D1_ROUNDED_RECT {
    D2D1_ROUNDED_RECT { rect: r, radiusX: radius, radiusY: radius }
}

enum CompTarget {
    Glass(glass::GlassSurface),
    Classic {
        dcomp: IDCompositionDevice,
        _target: IDCompositionTarget,
        root: IDCompositionVisual,
        content: IDCompositionVisual,
    },
}

struct LiquidLayer {
    swap: IDXGISwapChain1,
    visual: LayerVisual,
    size: (i32, i32),
    at: (i32, i32),
}

struct Surface {
    hwnd: HWND,
    swap: IDXGISwapChain1,
    comp: CompTarget,
    built_for_winrt_glass: bool,
    waitable: Option<HANDLE>,
    liquid_layer: Option<LiquidLayer>,
    halo_layer: Option<TopLayer>,
    ring_layer: Option<TopLayer>,
}

fn want_winrt_glass(glass: bool, glass_style: notch::GlassStyle, liquid_fallback: bool) -> bool {
    glass && (glass_style != notch::GlassStyle::Liquid || liquid_fallback)
}

fn liquid_box(compact: bool, canvas: (i32, i32), l: f32, r: f32, gy: f32, nh: f32, ear: f32, s: f32, bubble: Option<(f32, f32, f32, f32)>) -> (i32, i32, i32, i32) {
    if !compact || canvas.0 <= 0 || canvas.1 <= 0 {
        return (0, 0, canvas.0, canvas.1);
    }
    let pad = (16.0 * s).ceil();
    let mut min_x = l - ear - pad;
    let mut max_x = r + ear + pad;
    let mut max_y = gy + nh + pad;
    if let Some((bx, by, rx, ry)) = bubble {
        min_x = min_x.min(bx - rx - pad);
        max_x = max_x.max(bx + rx + pad);
        max_y = max_y.max(gy + by + ry + pad);
    }
    let mut x0 = ((min_x.floor() as i32).max(0)) & !15;
    let x1 = (((max_x.ceil() as i32) + 15) & !15).min(canvas.0);
    let y1 = (((max_y.ceil() as i32) + 15) & !15).min(canvas.1);
    let lw = (x1 - x0).max(16).min(canvas.0);
    let lh = y1.max(16).min(canvas.1);
    x0 = x0.min((canvas.0 - lw).max(0));
    (x0, 0, lw, lh)
}

#[derive(Clone, Copy)]
enum Top {
    Halo,
    Ring,
}

enum LayerVisual {
    Glass(windows::UI::Composition::SpriteVisual),
    Classic(IDCompositionVisual),
}

struct TopLayer {
    swap: IDXGISwapChain1,
    visual: LayerVisual,
    size: (i32, i32),
    at: (i32, i32),
    spin: Option<(f32, f32)>,
}

fn layer_swap(d3d: &ID3D11Device, w: i32, h: i32) -> Result<IDXGISwapChain1> {
    unsafe {
        let factory: IDXGIFactory2 = d3d.cast::<IDXGIDevice>()?.GetAdapter()?.GetParent()?;
        factory.CreateSwapChainForComposition(d3d, &layer_desc(w, h, false), None)
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        if let Some(h) = self.waitable.take() {
            if !h.is_invalid() {
                unsafe { let _ = CloseHandle(h); }
            }
        }
    }
}

impl Surface {
    fn set_shift(&self, shift: i32) {
        match &self.comp {
            CompTarget::Glass(g) => { let _ = g.set_shift(shift); }
            CompTarget::Classic { dcomp, root, .. } => unsafe {
                let _ = root.SetOffsetX2(-(shift as f32));
                let _ = dcomp.Commit();
            },
        }
    }

    fn has_glass(&self) -> bool {
        matches!(self.comp, CompTarget::Glass(_))
    }

    fn liquid_swap(&mut self, d3d: &ID3D11Device, (lx, ly, lw, lh): (i32, i32, i32, i32)) -> Result<(IDXGISwapChain1, bool)> {
        let mut created = false;
        if self.liquid_layer.as_ref().is_some_and(|l| l.size != (lw, lh)) {
            self.drop_liquid_layer();
        }
        if self.liquid_layer.is_none() {
            created = true;
            let swap = layer_swap(d3d, lw, lh)?;
            let visual = match &self.comp {
                CompTarget::Glass(g) => LayerVisual::Glass(g.layer(&swap, lw, lh, true)?),
                CompTarget::Classic { dcomp, root, content, .. } => unsafe {
                    let child = dcomp.CreateVisual()?;
                    child.SetContent(&swap)?;
                    root.AddVisual(&child, false, Some(content))?;
                    dcomp.Commit()?;
                    LayerVisual::Classic(child)
                },
            };
            self.liquid_layer = Some(LiquidLayer { swap, visual, size: (lw, lh), at: (i32::MIN, i32::MIN) });
        }
        let layer = self.liquid_layer.as_mut().ok_or_else(|| windows::core::Error::from(windows::Win32::Foundation::E_FAIL))?;
        if layer.at != (lx, ly) {
            layer.at = (lx, ly);
            match &layer.visual {
                LayerVisual::Glass(v) => v.SetOffset(windows_numerics::Vector3 { X: lx as f32, Y: ly as f32, Z: 0.0 })?,
                LayerVisual::Classic(v) => unsafe {
                    v.SetOffsetX2(lx as f32)?;
                    v.SetOffsetY2(ly as f32)?;
                },
            }
            if let CompTarget::Classic { dcomp, .. } = &self.comp {
                unsafe { dcomp.Commit()? };
            }
        }
        Ok((layer.swap.clone(), created))
    }

    fn top(&mut self, which: Top) -> (&CompTarget, &mut Option<TopLayer>) {
        match which {
            Top::Halo => (&self.comp, &mut self.halo_layer),
            Top::Ring => (&self.comp, &mut self.ring_layer),
        }
    }

    fn top_swap(&mut self, which: Top, d3d: &ID3D11Device, (l, t, r, b): (i32, i32, i32, i32)) -> Result<IDXGISwapChain1> {
        let size = (r - l, b - t);
        if self.top(which).1.as_ref().is_some_and(|h| h.size != size) {
            self.drop_top(which);
        }
        let (comp, slot) = self.top(which);
        if slot.is_none() {
            let swap = layer_swap(d3d, size.0, size.1)?;
            let visual = match comp {
                CompTarget::Glass(g) => LayerVisual::Glass(g.layer(&swap, size.0, size.1, false)?),
                CompTarget::Classic { dcomp, root, .. } => unsafe {
                    let child = dcomp.CreateVisual()?;
                    child.SetContent(&swap)?;
                    root.AddVisual(&child, false, None::<&IDCompositionVisual>)?;
                    LayerVisual::Classic(child)
                },
            };
            *slot = Some(TopLayer { swap, visual, size, at: (i32::MIN, i32::MIN), spin: None });
        }
        let layer = slot.as_mut().ok_or_else(|| windows::core::Error::from(windows::Win32::Foundation::E_FAIL))?;
        if layer.at != (l, t) {
            layer.at = (l, t);
            match &layer.visual {
                LayerVisual::Glass(v) => v.SetOffset(windows_numerics::Vector3 { X: l as f32, Y: t as f32, Z: 0.0 })?,
                LayerVisual::Classic(v) => unsafe {
                    v.SetOffsetX2(l as f32)?;
                    v.SetOffsetY2(t as f32)?;
                },
            }
            if let CompTarget::Classic { dcomp, .. } = comp {
                unsafe { dcomp.Commit()? };
            }
        }
        Ok(layer.swap.clone())
    }

    fn spin_top(&mut self, which: Top, centre: Option<(f32, f32)>) -> Result<()> {
        let (comp, slot) = self.top(which);
        let Some(layer) = slot.as_mut() else { return Ok(()) };
        if layer.spin == centre {
            return Ok(());
        }
        layer.spin = centre;
        let angle = windows::core::HSTRING::from("RotationAngleInDegrees");
        match (&layer.visual, comp) {
            (LayerVisual::Glass(v), _) => match centre {
                Some((x, y)) => {
                    let compositor = v.Compositor()?;
                    v.SetCenterPoint(windows_numerics::Vector3 { X: x, Y: y, Z: 0.0 })?;
                    let turn = compositor.CreateScalarKeyFrameAnimation()?;
                    turn.InsertKeyFrame(0.0, 0.0)?;
                    turn.InsertKeyFrameWithEasingFunction(1.0, 360.0, &compositor.CreateLinearEasingFunction()?)?;
                    turn.SetDuration(windows::Foundation::TimeSpan { Duration: (bubble::SPIN_TURN_S * 10_000_000.0) as i64 })?;
                    turn.SetIterationBehavior(windows::UI::Composition::AnimationIterationBehavior::Forever)?;
                    v.StartAnimation(&angle, &turn)?;
                }
                None => {
                    v.StopAnimation(&angle)?;
                    v.SetRotationAngleInDegrees(0.0)?;
                }
            },
            (LayerVisual::Classic(v), CompTarget::Classic { dcomp, .. }) => unsafe {
                match centre {
                    Some((x, y)) => {
                        let rotate = dcomp.CreateRotateTransform()?;
                        rotate.SetCenterX2(x)?;
                        rotate.SetCenterY2(y)?;
                        let turn = dcomp.CreateAnimation()?;
                        turn.AddCubic(0.0, 0.0, 360.0 / bubble::SPIN_TURN_S, 0.0, 0.0)?;
                        turn.AddRepeat(bubble::SPIN_TURN_S as f64, bubble::SPIN_TURN_S as f64)?;
                        rotate.SetAngle(&turn)?;
                        v.SetTransform(&rotate)?;
                    }
                    None => v.SetTransform(None::<&IDCompositionTransform>)?,
                }
                dcomp.Commit()?;
            },
            _ => {}
        }
        Ok(())
    }

    fn drop_top(&mut self, which: Top) {
        let (comp, slot) = self.top(which);
        let Some(layer) = slot.take() else { return };
        match (&layer.visual, comp) {
            (LayerVisual::Glass(v), CompTarget::Glass(g)) => g.drop_layer(v),
            (LayerVisual::Classic(v), CompTarget::Classic { dcomp, root, .. }) => unsafe {
                let _ = root.RemoveVisual(v);
                let _ = dcomp.Commit();
            },
            _ => {}
        }
    }

    fn drop_liquid_layer(&mut self) {
        let Some(layer) = self.liquid_layer.take() else { return };
        match (&layer.visual, &self.comp) {
            (LayerVisual::Glass(v), CompTarget::Glass(g)) => g.drop_layer(v),
            (LayerVisual::Classic(v), CompTarget::Classic { dcomp, root, .. }) => unsafe {
                let _ = root.RemoveVisual(v);
                let _ = dcomp.Commit();
            },
            _ => {}
        }
    }

    fn sync_glass(&mut self, shape: &ID2D1PathGeometry, gy: f32, opacity: f32, blur_sigma: f32, saturation: f32) {
        if let CompTarget::Glass(g) = &mut self.comp {
            if let Err(e) = g.set_params(blur_sigma, saturation) {
                crate::system::log(&format!("glass params failed: {e}"));
            }
            if let Err(e) = g.sync(shape, gy, opacity) {
                crate::system::log(&format!("glass sync failed: {e}"));
            }
        }
    }
}

fn layer_desc(w: i32, h: i32, waitable: bool) -> DXGI_SWAP_CHAIN_DESC1 {
    DXGI_SWAP_CHAIN_DESC1 {
        Width: w as u32,
        Height: h as u32,
        Format: DXGI_FORMAT_B8G8R8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
        BufferCount: 2,
        Scaling: DXGI_SCALING_STRETCH,
        SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
        AlphaMode: DXGI_ALPHA_MODE_PREMULTIPLIED,
        Flags: if waitable { DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT.0 as u32 } else { 0 },
        ..Default::default()
    }
}

const PIXELS: D2D1_PIXEL_FORMAT = D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED };

const NOTCH_GPU_PRIORITY: i32 = 7;

fn gpu_device(factory: &ID2D1Factory) -> Result<(ID3D11Device, ID2D1DeviceContext, ID2D1RenderTarget)> {
    unsafe {
        let make = |driver: D3D_DRIVER_TYPE| -> Result<ID3D11Device> {
            let mut dev = None;
            D3D11CreateDevice(None, driver, HMODULE::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT, None, D3D11_SDK_VERSION, Some(&mut dev), None, None)?;
            dev.ok_or_else(|| windows::core::Error::from(windows::Win32::Foundation::E_FAIL))
        };
        let d3d = make(D3D_DRIVER_TYPE_HARDWARE).or_else(|_| make(D3D_DRIVER_TYPE_WARP))?;
        let dxgi: IDXGIDevice1 = d3d.cast()?;
        if let Ok(desc) = dxgi.GetAdapter().and_then(|a| a.GetDesc()) {
            let name = String::from_utf16_lossy(&desc.Description);
            crate::system::log(&format!("GPU: {}", name.trim_end_matches('\0')));
        }
        dxgi.SetMaximumFrameLatency(1)?;
        let raised = dxgi.SetGPUThreadPriority(NOTCH_GPU_PRIORITY).is_ok();
        crate::system::log(&format!("GPU priority {}: {}", NOTCH_GPU_PRIORITY, if raised { "set" } else { "refused" }));
        let ctx = factory.cast::<ID2D1Factory1>()?.CreateDevice(&dxgi)?.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;
        ctx.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
        let rt = ctx.cast()?;
        Ok((d3d, ctx, rt))
    }
}

impl Renderer {
    pub fn new() -> Result<Self> {
        unsafe {
            let factory: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let (d3d, ctx, rt) = gpu_device(&factory)?;
            let dw: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let wic = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).ok();
            let round = factory.CreateStrokeStyle(&D2D1_STROKE_STYLE_PROPERTIES {
                startCap: D2D1_CAP_STYLE_ROUND, endCap: D2D1_CAP_STYLE_ROUND, dashCap: D2D1_CAP_STYLE_ROUND,
                lineJoin: D2D1_LINE_JOIN_ROUND, miterLimit: 1.0, dashStyle: D2D1_DASH_STYLE_SOLID, dashOffset: 0.0,
            }, None)?;
            Ok(Renderer { factory, d3d, ctx, rt, dw, wic, surface: None, liquid: None, liquid_failed: false, liquid_drawn: false, liquid_fallback: false, liquid_compact: false, liquid_lp: None, ink_settled: false, last_canvas: (0, 0, 0, 0), w: 0, h: 0, placed: (0, 0, 0, 0), notch_area: (0, 0, 0, 0), shift: 0, region: (0, 0, 0, 0), bubble_at: None, bubble_ink: 1.0, bubble_white: true, body_ink: 1.0, body_white: true, ink_at: Instant::now(), ink_now: std::cell::Cell::new(1.0), moving: false, usage: Default::default(), localsend: Default::default(), usage_tab: 0, close_hot: false, banner_prev: None, banner_swap: 1.0, banner_queued: 0, style: notch::Style::Ears, glass: true, glass_style: notch::GlassStyle::Raised, theme: notch::Theme::System, glass_tint: glass::DEFAULT_GLASS_TINT, glass_blur: glass::DEFAULT_GLASS_BLUR, system_light: false,
                owner: Owner::Pill,
                #[cfg(test)] grab: false, #[cfg(test)] grabbed: Vec::new(), #[cfg(test)] inline_halos: false,
                fonts: None, cover: None, cover_fade: None, cover_shadow: None, aurora_rts: RefCell::new(None), glow: (GLOW_NEUTRAL, 0.0, Instant::now()), bars: 0.0, task_switch: None, slow_frames: false, line_geoms: HashMap::new(), lyric_heights: None, lyric_motion: lyrics::Motion::default(), app_icons: HashMap::new(), img_order: VecDeque::new(), icon_loader: IconLoader::start(), morphs: RefCell::new(HashMap::new()), sun_seen: std::cell::Cell::new(None), halos: RefCell::new(Vec::new()), halo_later: std::cell::Cell::new(false), halo_lit: false, halo_shown: Instant::now(), ring: RefCell::new(None), ring_later: std::cell::Cell::new(false), halo_pass: None, halo_box: (0, 0, 0, 0), round })
        }
    }

    fn lose_device(&mut self, why: &str) -> Result<()> {
        crate::system::log(&format!("GPU device lost ({why}), removed reason {:?}; making it again", unsafe { self.d3d.GetDeviceRemovedReason() }));
        (self.d3d, self.ctx, self.rt) = gpu_device(&self.factory)?;
        self.surface = None;
        self.halo_pass = None;
        self.halos.get_mut().clear();
        self.liquid = None;
        self.liquid_failed = false;
        self.cover = None;
        self.cover_shadow = None;
        self.cover_fade = None;
        *self.aurora_rts.get_mut() = None;
        self.app_icons.clear();
        self.img_order.clear();
        Ok(())
    }

    fn want_winrt_glass(&self) -> bool {
        want_winrt_glass(self.glass, self.glass_style, self.liquid_fallback)
    }

    fn ensure_surface(&mut self, hwnd: HWND, w: i32, h: i32) -> Result<()> {
        let want_glass = self.want_winrt_glass();
        let same_window = self.surface.as_ref().is_some_and(|s| s.hwnd == hwnd && s.built_for_winrt_glass == want_glass);
        if same_window && (w, h) == (self.w, self.h) {
            return Ok(());
        }
        unsafe {
            self.ctx.SetTarget(None);
            self.surface = None;
            self.region = (0, 0, 0, 0);
            self.shift = 0;
            self.placed = (0, 0, 0, 0);
            let dxgi: IDXGIDevice = self.d3d.cast()?;
            let factory: IDXGIFactory2 = dxgi.GetAdapter()?.GetParent()?;
            let swap = factory.CreateSwapChainForComposition(&self.d3d, &layer_desc(w, h, true), None)?;
            let waitable = swap.cast::<IDXGISwapChain2>().ok().and_then(|s2| {
                let _ = s2.SetMaximumFrameLatency(1);
                let h = s2.GetFrameLatencyWaitableObject();
                (!h.is_invalid()).then_some(h)
            });
            let glass = if want_glass { glass::GlassSurface::new(hwnd, &swap, w, h).map_err(|e| crate::system::log(&format!("glass init failed: {e}"))).ok() } else { None };
            let comp = match glass {
                Some(g) => CompTarget::Glass(g),
                None => {
                    let dcomp: IDCompositionDevice = DCompositionCreateDevice(&dxgi)?;
                    let target = dcomp.CreateTargetForHwnd(hwnd, true)?;
                    let root = dcomp.CreateVisual()?;
                    let content = dcomp.CreateVisual()?;
                    content.SetContent(&swap)?;
                    root.AddVisual(&content, false, None::<&IDCompositionVisual>)?;
                    target.SetRoot(&root)?;
                    dcomp.Commit()?;
                    CompTarget::Classic { dcomp, _target: target, root, content }
                }
            };
            self.surface = Some(Surface { hwnd, swap, comp, built_for_winrt_glass: want_glass, waitable, liquid_layer: None, halo_layer: None, ring_layer: None });
            let buffer: IDXGISurface = self.surface.as_ref().unwrap().swap.GetBuffer(0)?;
            let props = D2D1_BITMAP_PROPERTIES1 {
                pixelFormat: PIXELS,
                dpiX: 96.0,
                dpiY: 96.0,
                bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
                ..Default::default()
            };
            let bitmap = self.ctx.CreateBitmapFromDxgiSurface(&buffer, Some(&props))?;
            self.ctx.SetTarget(&bitmap);
        }
        self.w = w;
        self.h = h;
        Ok(())
    }

    pub fn trim_gpu(&self) {
        self.aurora_rts.borrow_mut().take();
        unsafe {
            if let Ok(device) = self.ctx.GetDevice() {
                device.ClearResources(0);
            }
            if let Ok(dxgi3) = self.d3d.cast::<windows::Win32::Graphics::Dxgi::IDXGIDevice3>() {
                dxgi3.Trim();
            }
        }
    }

    pub fn release_unseen(&mut self, seen: Option<Page>) {
        if seen != Some(Page::Music) {
            *self.aurora_rts.get_mut() = None;
            self.cover_shadow = None;
            self.cover_fade = None;
            self.lyric_heights = None;
        }
        self.app_icons.retain(|key, _| icon_kept(key, seen));
    }

    pub fn poll_liquid_backdrop(&mut self) -> bool {
        if !self.glass || self.glass_style != notch::GlassStyle::Liquid {
            return false;
        }
        let Some(lp) = self.liquid_lp else {
            return false;
        };
        if lp.canvas_w <= 0 || lp.canvas_h <= 0 {
            return false;
        }
        let (Some(pass), Some(hwnd)) = (self.liquid.as_mut(), self.surface.as_ref().map(|s| s.hwnd)) else {
            return false;
        };
        let status = pass.capture_region(&self.d3d, hwnd, self.notch_area, lp.screen_x, lp.screen_y, lp.canvas_w, lp.canvas_h);
        let updated = status == liquid::CaptureStatus::Updated;
        let backdrop_gone = status == liquid::CaptureStatus::Unavailable && self.liquid_drawn;
        let read = pass.collect_luma(&self.d3d);
        updated || backdrop_gone || read || pass.transitioning() || pass.settle_due(Instant::now())
    }

    pub fn set_moving(&mut self, moving: bool) {
        self.moving = moving;
    }

    pub fn placed(&self) -> (i32, i32, i32, i32) {
        self.placed
    }

    pub fn frame_waitable(&self) -> Option<HANDLE> {
        self.surface.as_ref().and_then(|s| s.waitable)
    }

    pub fn reset_placement(&mut self) {
        self.placed = (0, 0, 0, 0);
        self.region = (0, 0, 0, 0);
        self.notch_area = (0, 0, 0, 0);
    }

    pub fn reset_liquid(&mut self) {
        if let Some(pass) = self.liquid.as_mut() {
            pass.reset_capture();
        }
        if let Some(surface) = self.surface.as_mut() {
            surface.drop_liquid_layer();
        }
        self.liquid_drawn = false;
        self.liquid_fallback = false;
        self.liquid_compact = false;
        self.liquid_lp = None;
    }

    pub fn liquid_wait_ms(&self, now: Instant, default_ms: u32) -> u32 {
        self.liquid.as_ref().map_or(default_ms, |pass| pass.wait_ms(now, default_ms))
    }

    /// The window hugs the notch, page or banner on every frame and stays centred at the top of the screen, so window
    /// captures and the mouse beside it are never caught by a wide empty window. The picture is shifted against the
    /// window by its left edge. While the notch moves the window also covers last frame's region, because the picture
    /// on screen is one frame behind the window and would otherwise lose its edge for a frame while shrinking.
    fn place(&mut self, hwnd: HWND, at: (i32, i32, i32, i32), region: (i32, i32, i32, i32)) {
        unsafe {
            let target = if self.moving && self.region.2 > self.region.0 { region_union(self.region, region) } else { region };
            self.region = region;
            let (shift, window) = window_over(at, target);
            self.notch_area = region_on_screen(at, target);
            if shift != self.shift {
                self.shift = shift;
                if let Some(s) = &self.surface {
                    s.set_shift(shift);
                }
            }
            let mut actual = RECT::default();
            let drifted = GetWindowRect(hwnd, &mut actual).is_ok()
                && (actual.left, actual.top, actual.right - actual.left, actual.bottom - actual.top) != window;
            if window != self.placed || drifted {
                self.placed = window;
                let _ = SetWindowPos(hwnd, None, window.0, window.1, window.2, window.3, SWP_NOZORDER | SWP_NOACTIVATE);
            }
        }
    }

    /// Mouse messages arrive in window coordinates; the drawing works in canvas coordinates.
    pub fn canvas_point(&self, lp: windows::Win32::Foundation::LPARAM) -> windows::Win32::Foundation::LPARAM {
        let x = (lp.0 & 0xffff) as i16 as i32 + self.shift;
        windows::Win32::Foundation::LPARAM((lp.0 & !0xffff) | (x as u16 as isize))
    }

    pub fn bubble_hit(&self, x: f32, y: f32) -> bool {
        self.bubble_at.is_some_and(|(bx, by, rx, ry)| ((x - bx) / rx).powi(2) + ((y - by) / ry).powi(2) <= 1.0)
    }

    #[cfg(test)]
    fn grab_frame(&mut self) -> Result<()> {
        let surface = self.surface.as_ref().unwrap();
        let content = self.read_back(&surface.swap)?;
        self.grabbed = match surface.liquid_layer.as_ref().filter(|_| self.liquid_drawn) {
            Some(layer) => {
                let under = self.read_back(&layer.swap)?;
                let mut out = content;
                let full_w = (out.len() / 4) / self.h.max(1) as usize;
                let (lw, lh) = (layer.size.0 as usize, layer.size.1 as usize);
                for y in 0..lh {
                    for x in 0..lw {
                        let (gx, gy) = (layer.at.0 as usize + x, layer.at.1 as usize + y);
                        if gx >= full_w || gy >= self.h as usize {
                            continue;
                        }
                        let (u, o) = ((y * lw + x) * 4, (gy * full_w + gx) * 4);
                        let keep = 255 - out[o + 3] as u32;
                        for i in 0..4 {
                            out[o + i] = (out[o + i] as u32 + (under[u + i] as u32 * keep + 127) / 255).min(255) as u8;
                        }
                    }
                }
                out
            }
            None => content,
        };
        for halo in [&surface.halo_layer, &surface.ring_layer].into_iter().flatten() {
            let top = self.read_back(&halo.swap)?;
            let full_w = (self.grabbed.len() / 4) / self.h.max(1) as usize;
            let (hw, hh) = (halo.size.0 as usize, halo.size.1 as usize);
            for y in 0..hh {
                for x in 0..hw {
                    let (gx, gy) = (halo.at.0 as usize + x, halo.at.1 as usize + y);
                    if gx >= full_w || gy >= self.h as usize {
                        continue;
                    }
                    let (t, o) = ((y * hw + x) * 4, (gy * full_w + gx) * 4);
                    let keep = 255 - top[t + 3] as u32;
                    for i in 0..4 {
                        self.grabbed[o + i] = (top[t + i] as u32 + (self.grabbed[o + i] as u32 * keep + 127) / 255).min(255) as u8;
                    }
                }
            }
        }
        Ok(())
    }

    #[cfg(test)]
    fn read_back(&self, swap: &IDXGISwapChain1) -> Result<Vec<u8>> {
        let mut out = Vec::new();
        unsafe {
            let back: ID3D11Texture2D = swap.GetBuffer(0)?;
            let mut desc = D3D11_TEXTURE2D_DESC::default();
            back.GetDesc(&mut desc);
            desc.Usage = D3D11_USAGE_STAGING;
            desc.BindFlags = 0;
            desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
            desc.MiscFlags = 0;
            let mut staging = None;
            self.d3d.CreateTexture2D(&desc, None, Some(&mut staging))?;
            let staging = staging.unwrap();
            let ctx = self.d3d.GetImmediateContext()?;
            ctx.CopyResource(&staging, &back);
            let mut map = D3D11_MAPPED_SUBRESOURCE::default();
            ctx.Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut map))?;
            let row = desc.Width as usize * 4;
            for y in 0..desc.Height as usize {
                out.extend_from_slice(std::slice::from_raw_parts((map.pData as *const u8).add(y * map.RowPitch as usize), row));
            }
            ctx.Unmap(&staging, 0);
        }
        Ok(out)
    }

    fn show_liquid_layer(&mut self, layer: &IDXGISwapChain1) -> Result<bool> {
        let shown = unsafe { layer.Present(0, DXGI_PRESENT(0)) };
        if shown == DXGI_ERROR_DEVICE_REMOVED || shown == DXGI_ERROR_DEVICE_RESET {
            self.lose_device(&format!("liquid Present returned {shown:?}"))?;
            return Ok(true);
        }
        shown.ok()?;
        Ok(false)
    }

    pub fn glass_frame(&mut self) -> Result<bool> {
        let (Some(lp), true) = (self.liquid_lp, self.ink_settled) else { return Ok(false) };
        let Some(layer) = self.surface.as_ref().and_then(|s| s.liquid_layer.as_ref()).map(|l| l.swap.clone()) else { return Ok(false) };
        let light = self.light();
        let Some(pass) = self.liquid.as_mut() else { return Ok(false) };
        let Some((_, drew)) = pass.render(&self.d3d, &layer, lp, true)? else {
            return Ok(false);
        };
        let (body, bubble) = (pass.body_luma(), pass.bubble_luma());
        let same_ink = glass::ink_white(self.body_white, body, lp.tint_alpha, light) == self.body_white
            && glass::ink_white(self.bubble_white, bubble, lp.tint_alpha, light) == self.bubble_white;
        if !same_ink {
            return Ok(false);
        }
        #[cfg(test)]
        if self.grab {
            self.grab_frame()?;
        }
        if drew && self.show_liquid_layer(&layer)? {
            return Ok(false);
        }
        Ok(true)
    }

    fn fonts(&mut self, scale: f32) -> Result<Vec<IDWriteTextFormat>> {
        let lang = crate::i18n::lang();
        if self.fonts.as_ref().map(|f| f.0) != Some((scale, lang)) {
            let make = |family: PCWSTR, size: f32, weight: DWRITE_FONT_WEIGHT| -> Result<IDWriteTextFormat> {
                unsafe {
                    let f = self.dw.CreateTextFormat(family, None, weight, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, size * scale, lang.locale())?;
                    f.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
                    f.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
                    let sign = self.dw.CreateEllipsisTrimmingSign(&f)?;
                    let trim = DWRITE_TRIMMING { granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER, delimiter: 0, delimiterCount: 0 };
                    f.SetTrimming(&trim, &sign)?;
                    Ok(f)
                }
            };
            let wrap = |f: IDWriteTextFormat| -> Result<IDWriteTextFormat> {
                unsafe {
                    f.SetWordWrapping(DWRITE_WORD_WRAPPING_WRAP)?;
                    f.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_NEAR)?;
                    let sign = self.dw.CreateEllipsisTrimmingSign(&f)?;
                    let trim = DWRITE_TRIMMING { granularity: DWRITE_TRIMMING_GRANULARITY_WORD, delimiter: 0, delimiterCount: 0 };
                    f.SetTrimming(&trim, &sign)?;
                }
                Ok(f)
            };
            let ui = w!("Segoe UI");
            let (display, cal_fam) = unsafe {
                let mut collection = None;
                let col = self.dw.GetSystemFontCollection(&mut collection, false).ok().and(collection);
                let has = |name: PCWSTR| {
                    let (mut index, mut found) = (0u32, false.into());
                    col.as_ref().is_some_and(|c| c.FindFamilyName(name, &mut index, &mut found).is_ok() && found.as_bool())
                };
                let d = if has(w!("Segoe UI Variable Display")) { w!("Segoe UI Variable Display") } else { ui };
                let c = if has(w!("Bahnschrift")) { w!("Bahnschrift") } else { ui };
                (d, c)
            };
            let make_ink = |family: PCWSTR, size: f32, weight: DWRITE_FONT_WEIGHT| -> Result<IDWriteTextFormat> {
                unsafe {
                    let f = self.dw.CreateTextFormat(family, None, weight, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, size * scale, lang.locale())?;
                    f.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
                    f.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_NEAR)?;
                    f.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_LEADING)?;
                    Ok(f)
                }
            };
            let set = vec![
                make(ui, 15.0, DWRITE_FONT_WEIGHT_BOLD)?,
                make(ui, 13.0, DWRITE_FONT_WEIGHT_NORMAL)?,
                make(ui, 12.0, DWRITE_FONT_WEIGHT_NORMAL)?,
                make(w!("Segoe Fluent Icons"), 16.0, DWRITE_FONT_WEIGHT_NORMAL)?,
                make(ui, 14.0, DWRITE_FONT_WEIGHT_SEMI_BOLD)?,
                make(w!("Segoe Fluent Icons"), 8.0, DWRITE_FONT_WEIGHT_NORMAL)?,
                wrap(make(ui, 13.0, DWRITE_FONT_WEIGHT_NORMAL)?)?,
                make(w!("Segoe Fluent Icons"), 12.0, DWRITE_FONT_WEIGHT_NORMAL)?,
                make(ui, 24.0, DWRITE_FONT_WEIGHT_SEMI_BOLD)?,
                make(w!("Segoe Fluent Icons"), 22.0, DWRITE_FONT_WEIGHT_NORMAL)?,
                {
                    let f = make(ui, 14.0, DWRITE_FONT_WEIGHT_SEMI_BOLD)?;
                    unsafe {
                        f.SetWordWrapping(DWRITE_WORD_WRAPPING_WRAP)?;
                        f.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_NEAR)?;
                        f.SetTrimming(&DWRITE_TRIMMING { granularity: DWRITE_TRIMMING_GRANULARITY_NONE, delimiter: 0, delimiterCount: 0 }, None)?;
                    }
                    f
                },
                make(ui, 30.0, DWRITE_FONT_WEIGHT_NORMAL)?,
                make(display, 18.0, DWRITE_FONT_WEIGHT_SEMI_BOLD)?,
                make(display, 14.0, DWRITE_FONT_WEIGHT_NORMAL)?,
                make(display, 14.0, DWRITE_FONT_WEIGHT_SEMI_BOLD)?,
                make(display, 30.0, DWRITE_FONT_WEIGHT_SEMI_BOLD)?,
                make(w!("Segoe Fluent Icons"), 96.0, DWRITE_FONT_WEIGHT_NORMAL)?,
                make(display, 40.0, DWRITE_FONT_WEIGHT_SEMI_BOLD)?,
                make(display, 21.0, DWRITE_FONT_WEIGHT_BOLD)?,
                make(display, 46.0, DWRITE_FONT_WEIGHT_MEDIUM)?,
                make(display, 52.0, DWRITE_FONT_WEIGHT_SEMI_BOLD)?,
                make_ink(cal_fam, 13.0, DWRITE_FONT_WEIGHT_NORMAL)?,
                make_ink(cal_fam, 13.0, DWRITE_FONT_WEIGHT_BOLD)?,
            ];
            self.fonts = Some(((scale, lang), set));
        }
        Ok(self.fonts.as_ref().unwrap().1.clone())
    }

    fn cover(&mut self, t: &Track, big: u32, small: u32) -> Option<(ID2D1Bitmap, ID2D1Bitmap)> {
        let cached = self.cover.as_ref().is_some_and(|cache| cache.track_key == t.art_key && cache.sizes == (big, small)
            && match (&cache.bytes, &t.art) { (None, None) => true, (Some(a), Some(b)) => Arc::ptr_eq(a, b), _ => false });
        if !cached {
            let decoded = t.art.as_ref().and_then(|bytes| unsafe {
                let wic = self.wic.as_ref()?;
                let stream = wic.CreateStream().ok()?;
                stream.InitializeFromMemory(bytes).ok()?;
                let decoder = wic.CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnDemand).ok()?;
                let frame = decoder.GetFrame(0).ok()?;
                let conv = wic.CreateFormatConverter().ok()?;
                conv.Initialize(&frame, &GUID_WICPixelFormat32bppPBGRA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeMedianCut).ok()?;
                let tiny = wic.CreateBitmapScaler().ok()?;
                tiny.Initialize(&conv, 16, 16, WICBitmapInterpolationModeFant).ok()?;
                let mut px = [0u8; 16 * 16 * 4];
                tiny.CopyPixels(std::ptr::null(), 16 * 4, &mut px).ok()?;
                let (mut w, mut h) = (0, 0);
                conv.GetSize(&mut w, &mut h).ok()?;
                let (x, y, side) = square_crop(w, h);
                let clip = wic.CreateBitmapClipper().ok()?;
                clip.Initialize(&conv, &WICRect { X: x as i32, Y: y as i32, Width: side as i32, Height: side as i32 }).ok()?;
                let fit = |px: u32| -> Option<ID2D1Bitmap> {
                    let scaler = wic.CreateBitmapScaler().ok()?;
                    let mode = if px < side { WICBitmapInterpolationModeFant } else { WICBitmapInterpolationModeHighQualityCubic };
                    scaler.Initialize(&clip, px, px, mode).ok()?;
                    self.rt.CreateBitmapFromWicBitmap(&scaler, None).ok()
                };
                Some(((fit(big)?, fit(small)?), glow_tint(&px), aurora::tints(&px)))
            });
            let (bitmaps, glow, aurora) = match decoded { Some((b, g, au)) => (Some(b), Some(g), au), None => (None, None, [GLOW_NEUTRAL; 2]) };
            let same_art = |old: &CoverCache| match (&old.bytes, &t.art) { (None, None) => true, (Some(a), Some(b)) => Arc::ptr_eq(a, b), _ => false };
            self.cover_fade = match (&self.cover, &bitmaps) {
                (Some(old), Some(_)) if old.track_key != t.art_key || !same_art(old) => Some(CoverFade { from: old.bitmaps.clone(), t: 0.0 }),
                _ => None,
            };
            self.cover = Some(CoverCache { track_key: t.art_key, bytes: t.art.clone(), sizes: (big, small), bitmaps, glow, aurora });
        }
        self.cover.as_ref().and_then(|c| c.bitmaps.clone())
    }

    fn line_geometry(&mut self, d: &'static str) -> Option<ID2D1PathGeometry> {
        if let Some(g) = self.line_geoms.get(d) {
            return Some(g.clone());
        }
        let segs = icons::parse(d)?;
        let p = |x: f32, y: f32| Vector2 { X: x, Y: y };
        let geo = unsafe {
            let geo = self.factory.CreatePathGeometry().ok()?;
            let sink = geo.Open().ok()?;
            let mut open = false;
            for seg in segs {
                match seg {
                    Seg::Move(x, y) => {
                        if open {
                            sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        }
                        sink.BeginFigure(p(x, y), D2D1_FIGURE_BEGIN_HOLLOW);
                        open = true;
                    }
                    Seg::Line(x, y) => sink.AddLine(p(x, y)),
                    Seg::Cubic([x1, y1, x2, y2, x, y]) => sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(x1, y1), point2: p(x2, y2), point3: p(x, y) }),
                    Seg::Arc { rx, ry, rot, large, sweep, x, y } => sink.AddArc(&D2D1_ARC_SEGMENT {
                        point: p(x, y),
                        size: D2D_SIZE_F { width: rx, height: ry },
                        rotationAngle: rot,
                        sweepDirection: if sweep { D2D1_SWEEP_DIRECTION_CLOCKWISE } else { D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE },
                        arcSize: if large { D2D1_ARC_SIZE_LARGE } else { D2D1_ARC_SIZE_SMALL },
                    }),
                    Seg::Close => {
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        open = false;
                    }
                }
            }
            if open {
                sink.EndFigure(D2D1_FIGURE_END_OPEN);
            }
            sink.Close().ok()?;
            geo
        };
        self.line_geoms.insert(d, geo.clone());
        Some(geo)
    }

    fn lyric_heights(&mut self, lines: &Arc<Vec<(u64, String)>>, width: f32, min_h: f32, fonts: &[IDWriteTextFormat]) -> Vec<f32> {
        let (key, w) = (Arc::as_ptr(lines) as usize, width.round() as u32);
        if let Some((k, kw, heights)) = &self.lyric_heights {
            if *k == key && *kw == w {
                return heights.clone();
            }
        }
        let heights: Vec<f32> = lines
            .iter()
            .map(|(_, text)| unsafe {
                let units: Vec<u16> = text.encode_utf16().collect();
                let mut m = DWRITE_TEXT_METRICS::default();
                match self.dw.CreateTextLayout(&units, &fonts[F_LYRIC], width, 4000.0) {
                    Ok(layout) if layout.GetMetrics(&mut m).is_ok() => m.height.max(min_h),
                    _ => min_h,
                }
            })
            .collect();
        self.lyric_motion = lyrics::Motion::default();
        self.lyric_heights = Some((key, w, heights.clone()));
        heights
    }

    fn app_icon(&mut self, id: &str) -> Option<ID2D1Bitmap> {
        self.prefetch_icon(id);
        self.app_icons.get(id).cloned().flatten()
    }

    fn banner_icon(&mut self, aumid: &str) -> Option<ID2D1Bitmap> {
        let key = format!("now:{aumid}");
        if !self.app_icons.contains_key(&key) && self.icon_loader.pending.insert(key.clone()) {
            let _ = self.icon_loader.ask.send(key.clone());
        }
        self.app_icons.get(&key).cloned().flatten()
    }

    fn logo(&mut self) -> Option<ID2D1Bitmap> {
        const KEY: &str = "puw:logo";
        if !self.app_icons.contains_key(KEY) {
            let bitmap = self.wic.as_ref().and_then(|wic| unsafe { logo_pixels(wic) }).and_then(|(w, h, px)| unsafe {
                let props = D2D1_BITMAP_PROPERTIES { pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED }, dpiX: 96.0, dpiY: 96.0 };
                self.rt.CreateBitmap(D2D_SIZE_U { width: w, height: h }, Some(px.as_ptr() as *const _), w * 4, &props).ok()
            });
            self.app_icons.insert(KEY.to_string(), bitmap);
        }
        self.app_icons.get(KEY).cloned().flatten()
    }

    fn store_badges(&mut self) -> [Option<ID2D1Bitmap>; 2] {
        const KEYS: [&str; 2] = ["puw:badge:apple", "puw:badge:google"];
        const BYTES: [&[u8]; 2] = [
            include_bytes!("../assets/badge-appstore.png"),
            include_bytes!("../assets/badge-googleplay.png"),
        ];
        for (key, bytes) in KEYS.iter().zip(BYTES.iter()) {
            if !self.app_icons.contains_key(*key) {
                let bitmap = self.wic.as_ref().and_then(|wic| unsafe { png_pixels(wic, bytes) }).and_then(|(w, h, px)| unsafe {
                    let props = D2D1_BITMAP_PROPERTIES {
                        pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
                        dpiX: 96.0,
                        dpiY: 96.0,
                    };
                    self.rt.CreateBitmap(D2D_SIZE_U { width: w, height: h }, Some(px.as_ptr() as *const _), w * 4, &props).ok()
                });
                self.app_icons.insert((*key).to_string(), bitmap);
            }
        }
        [
            self.app_icons.get(KEYS[0]).cloned().flatten(),
            self.app_icons.get(KEYS[1]).cloned().flatten(),
        ]
    }

    pub fn set_page_open(&self, open: bool) {
        self.icon_loader.page_open.store(open, Ordering::Relaxed);
    }

    fn prefetch_icon(&mut self, id: &str) {
        if !id.starts_with("img:") && !self.icon_loader.page_open.load(Ordering::Relaxed) { return; }
        if !self.app_icons.contains_key(id) && self.icon_loader.pending.insert(id.to_string()) {
            let _ = self.icon_loader.ask.send(id.to_string());
        }
    }
}

const MAX_BANNER_IMAGES: usize = 16;

fn icon_kept(key: &str, seen: Option<Page>) -> bool {
    if key.starts_with("puw:badge:") {
        return seen == Some(Page::LocalSend);
    }
    key.starts_with("img:") || key.starts_with("now:") || key.starts_with("puw:") || seen == Some(Page::Notify)
}

fn evict_old_images<V>(cache: &mut HashMap<String, V>, order: &mut VecDeque<String>, key: &str, max: usize) {
    if !key.starts_with("img:") {
        return;
    }
    if let Some(pos) = order.iter().position(|k| k == key) {
        order.remove(pos);
    }
    order.push_back(key.to_string());
    while order.len() > max {
        if let Some(old) = order.pop_front() {
            cache.remove(&old);
        }
    }
}

impl Renderer {
    fn take_icons(&mut self) {
        while let Ok(LoadedIcon { id, pixels, deferred }) = self.icon_loader.got.try_recv() {
            self.icon_loader.pending.remove(&id);
            if deferred { continue; }
            let bitmap = pixels.and_then(|(w, h, px)| unsafe {
                let props = D2D1_BITMAP_PROPERTIES { pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED }, dpiX: 96.0, dpiY: 96.0 };
                self.rt.CreateBitmap(D2D_SIZE_U { width: w, height: h }, Some(px.as_ptr() as *const _), w * 4, &props).ok()
            });
            evict_old_images(&mut self.app_icons, &mut self.img_order, &id, MAX_BANNER_IMAGES);
            self.app_icons.insert(id, bitmap);
        }
    }

    pub fn light(&self) -> bool {
        match self.theme {
            notch::Theme::Light => true,
            notch::Theme::Dark => false,
            notch::Theme::System => self.system_light,
        }
    }

    fn in_own_colours<R>(&self, draw: impl FnOnce() -> R) -> R {
        let ink = self.ink_now.replace(1.0);
        let out = draw();
        self.ink_now.set(ink);
        out
    }

    /// A card on a page: see-through white over the glass, a little brighter on the black notch so it still shows.
    fn draw_card(&self, r: D2D_RECT_F, s: f32, a: f32) -> Result<()> {
        let (fill, edge) = if self.glass { (0.07, 0.14) } else { (0.10, 0.16) };
        let shape = rounded(r, 14.0 * s);
        unsafe {
            self.rt.FillRoundedRectangle(&shape, &self.brush(grey(1.0, a * fill))?);
            self.rt.DrawRoundedRectangle(&shape, &self.brush(grey(1.0, a * edge))?, 1.0 * s, None);
        }
        Ok(())
    }

    fn brush(&self, c: D2D1_COLOR_F) -> Result<ID2D1SolidColorBrush> {
        unsafe { self.rt.CreateSolidColorBrush(&glass::inked(c, self.ink_now.get()), None) }
    }

    fn notch_shape(&self, l: f32, r: f32, h: f32, radius: f32, ear: f32, closed: bool) -> Result<ID2D1PathGeometry> {
        if self.style == notch::Style::Pill {
            return self.pill_shape(l, r, h, radius);
        }
        let p = |x: f32, y: f32| Vector2 { X: x, Y: y };
        let rad = radius.min(h - ear).min((r - l) / 2.0).max(0.0);
        let arc = |to: Vector2, size: f32, dir: D2D1_SWEEP_DIRECTION| D2D1_ARC_SEGMENT {
            point: to,
            size: D2D_SIZE_F { width: size, height: size },
            rotationAngle: 0.0,
            sweepDirection: dir,
            arcSize: D2D1_ARC_SIZE_SMALL,
        };
        unsafe {
            let geo = self.factory.CreatePathGeometry()?;
            let sink = geo.Open()?;
            sink.BeginFigure(p(l - ear, 0.0), D2D1_FIGURE_BEGIN_FILLED);
            sink.AddArc(&arc(p(l, ear), ear, D2D1_SWEEP_DIRECTION_CLOCKWISE));
            sink.AddLine(p(l, h - rad));
            sink.AddArc(&arc(p(l + rad, h), rad, D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE));
            sink.AddLine(p(r - rad, h));
            sink.AddArc(&arc(p(r, h - rad), rad, D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE));
            sink.AddLine(p(r, ear));
            sink.AddArc(&arc(p(r + ear, 0.0), ear, D2D1_SWEEP_DIRECTION_CLOCKWISE));
            sink.EndFigure(if closed { D2D1_FIGURE_END_CLOSED } else { D2D1_FIGURE_END_OPEN });
            sink.Close()?;
            Ok(geo)
        }
    }

    fn pill_shape(&self, l: f32, r: f32, h: f32, radius: f32) -> Result<ID2D1PathGeometry> {
        let p = |x: f32, y: f32| Vector2 { X: x, Y: y };
        let rad = (h / 2.0).min(radius * 1.1).min((r - l) / 2.0).max(0.0);
        let arc = |to: Vector2| D2D1_ARC_SEGMENT {
            point: to,
            size: D2D_SIZE_F { width: rad, height: rad },
            rotationAngle: 0.0,
            sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
            arcSize: D2D1_ARC_SIZE_SMALL,
        };
        unsafe {
            let geo = self.factory.CreatePathGeometry()?;
            let sink = geo.Open()?;
            sink.BeginFigure(p(l + rad, 0.0), D2D1_FIGURE_BEGIN_FILLED);
            sink.AddLine(p(r - rad, 0.0));
            sink.AddArc(&arc(p(r, rad)));
            sink.AddLine(p(r, h - rad));
            sink.AddArc(&arc(p(r - rad, h)));
            sink.AddLine(p(l + rad, h));
            sink.AddArc(&arc(p(l, h - rad)));
            sink.AddLine(p(l, rad));
            sink.AddArc(&arc(p(l + rad, 0.0)));
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
            sink.Close()?;
            Ok(geo)
        }
    }

    fn draw_face(&self, e: &Eyes, cx: f32, cy: f32, s: f32, a: f32) -> Result<()> {
        let rt = &self.rt;
        let ink = match e.face {
            Face::Happy => GREEN,
            Face::Sad => LOW_RED,
            _ => LED,
        };
        let led = |alpha: f32| unsafe { rt.CreateSolidColorBrush(&color(ink.0, ink.1, ink.2, alpha), None) };
        let lit = led(a)?;
        let halo: Vec<(f32, ID2D1SolidColorBrush)> = [(1.2, 0.16), (2.6, 0.09), (4.4, 0.045)].into_iter().map(|(grow, alpha)| led(a * alpha).map(|b| (grow, b))).collect::<Result<_>>()?;
        let p = |x: f32, y: f32| Vector2 { X: x, Y: y };
        let quad = |a: Vector2, c: Vector2, b: Vector2| -> Vec<Vector2> {
            (0..=8).map(|i| {
                let t = i as f32 / 8.0;
                let u = 1.0 - t;
                p(u * u * a.X + 2.0 * u * t * c.X + t * t * b.X, u * u * a.Y + 2.0 * u * t * c.Y + t * t * b.Y)
            }).collect()
        };
        let path = |pts: &[Vector2], closed: bool| -> Result<ID2D1PathGeometry> {
            unsafe {
                let geo = self.factory.CreatePathGeometry()?;
                let sink = geo.Open()?;
                sink.BeginFigure(pts[0], if closed { D2D1_FIGURE_BEGIN_FILLED } else { D2D1_FIGURE_BEGIN_HOLLOW });
                sink.AddLines(&pts[1..]);
                sink.EndFigure(if closed { D2D1_FIGURE_END_CLOSED } else { D2D1_FIGURE_END_OPEN });
                sink.Close()?;
                Ok(geo)
            }
        };
        let stroke = |pts: &[Vector2], width: f32| -> Result<()> {
            let geo = path(pts, false)?;
            unsafe {
                for (grow, b) in &halo {
                    rt.DrawGeometry(&geo, b, (width + 2.0 * grow) * s, &self.round);
                }
                rt.DrawGeometry(&geo, &lit, width * s, &self.round);
            }
            Ok(())
        };
        let block = |x: f32, y: f32, w: f32, h: f32| unsafe {
            for (grow, b) in &halo {
                let g = grow * s;
                rt.FillRoundedRectangle(&rounded(rect(x - w / 2.0 - g, y - h / 2.0 - g, x + w / 2.0 + g, y + h / 2.0 + g), 1.5 * s + g), b);
            }
            rt.FillRoundedRectangle(&rounded(rect(x - w / 2.0, y - h / 2.0, x + w / 2.0, y + h / 2.0), 1.5 * s), &lit);
        };
        let (fx, ey) = (cx + e.gaze.0 * 3.0 * s, cy + e.gaze.1 * 2.4 * s);
        let lid = |h: f32| (h * e.open).max(1.6) * s;
        let u = s;
        for side in [-1.0f32, 1.0] {
            let x = fx + side * 14.0 * s;
            match e.face {
                Face::Normal => block(x, ey, 7.0 * s, lid(EYE_H)),
                Face::Curious => {
                    let (left, right) = curious_eyes(e.curious);
                    let h = if side < 0.0 { left } else { right };
                    block(x, ey + ((left + right) / 4.0 - h / 2.0) * s, 7.0 * s, lid(h))
                }
                Face::Greet => stroke(&[p(x - 4.0 * u, ey + 2.5 * u), p(x, ey - 2.5 * u), p(x + 4.0 * u, ey + 2.5 * u)], 2.0)?,
                Face::Happy => {
                    let d = -side;
                    stroke(&[p(x - 3.0 * d * u, ey - 4.0 * u), p(x + 3.0 * d * u, ey), p(x - 3.0 * d * u, ey + 4.0 * u)], 2.0)?
                }
                Face::Sad => {
                    let d = -side;
                    let v = |dy: f32| ey + 1.0 * u + (dy - 1.0) * u * e.open.max(0.18);
                    let pts = [p(x - 3.5 * u, v(-2.0 - d * 1.5)), p(x + 3.5 * u, v(-2.0 + d * 1.5)), p(x + 3.5 * u, v(4.0)), p(x - 3.5 * u, v(4.0))];
                    let geo = path(&pts, true)?;
                    unsafe {
                        for (grow, b) in &halo {
                            rt.DrawGeometry(&geo, b, 2.0 * grow * s, &self.round);
                        }
                        rt.FillGeometry(&geo, &lit, None);
                    }
                }
                Face::Sleep => stroke(&quad(p(x - 4.0 * u, ey - 1.0 * u), p(x, ey + 3.0 * u), p(x + 4.0 * u, ey - 1.0 * u)), 2.0)?,
            }
        }
        if e.face == Face::Happy {
            let white = |alpha: f32| unsafe { rt.CreateSolidColorBrush(&color(LED.0, LED.1, LED.2, alpha), None) };
            let (spark, glow) = (white(a)?, white(a * 0.14)?);
            for (k, (dx, dy, size)) in [(35.0f32, -4.0f32, 3.2f32), (42.0, 4.0, 2.4)].into_iter().enumerate() {
                let r = size * (0.75 + 0.25 * (e.time * 7.0 + k as f32 * 2.0).sin()) * s;
                let (x, y, c) = (cx + dx * s, cy + dy * s, 0.3 * r);
                let star = path(&[p(x, y - r), p(x + c, y - c), p(x + r, y), p(x + c, y + c), p(x, y + r), p(x - c, y + c), p(x - r, y), p(x - c, y - c)], true)?;
                unsafe {
                    rt.DrawGeometry(&star, &glow, 3.0 * s, &self.round);
                    rt.FillGeometry(&star, &spark, None);
                }
            }
        }
        if e.face == Face::Sad {
            let k = 0.55 + 0.45 * (0.5 + 0.5 * (e.time * std::f32::consts::TAU / 1.5).sin());
            let (plug, glow) = (led(a * k)?, led(a * k * 0.16)?);
            let at = |dx: f32, dy: f32| p(cx + dx * s, cy + dy * s);
            let body = rounded(rect(cx + 31.0 * s, cy - 3.0 * s, cx + 40.0 * s, cy + 3.5 * s), 1.8 * s);
            let lines = [path(&[at(33.5, -6.0), at(33.5, -3.0)], false)?, path(&[at(37.5, -6.0), at(37.5, -3.0)], false)?, path(&[at(35.5, 3.5), at(35.5, 6.5)], false)?];
            unsafe {
                for (width, brush) in [(5.5, &glow), (1.5, &plug)] {
                    rt.DrawRoundedRectangle(&body, brush, width * s, &self.round);
                    for line in &lines {
                        rt.DrawGeometry(line, brush, width * s, &self.round);
                    }
                }
            }
        }
        if e.face == Face::Sleep {
            for k in 0..2 {
                let t = (e.time * 0.45 + k as f32 * 0.5).fract();
                let q = ((1.5 + t * 0.5) * s).round().max(1.0);
                let (x, y) = ((cx + (30.0 + t * 12.0) * s).round(), (cy + (1.0 - t * 15.0) * s).round());
                let zb = led(a * (1.0 - t))?;
                let z = [(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (3.0, 0.0), (2.0, 1.0), (1.0, 2.0), (0.0, 3.0), (1.0, 3.0), (2.0, 3.0), (3.0, 3.0)];
                for (i, j) in z {
                    unsafe { rt.FillRectangle(&rect(x + i * q, y + j * q, x + (i + 1.0) * q, y + (j + 1.0) * q), &zb) };
                }
            }
        }
        Ok(())
    }

    fn water_drop(&self, cx: f32, cy: f32, size: f32) -> Result<ID2D1PathGeometry> {
        let p = |x: f32, y: f32| Vector2 { X: cx + x * size, Y: cy + y * size };
        let r = 0.33;
        let bottom = 0.5 - r;
        let arc = |to: Vector2| D2D1_ARC_SEGMENT { point: to, size: D2D_SIZE_F { width: r * size, height: r * size }, rotationAngle: 0.0, sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE, arcSize: D2D1_ARC_SIZE_SMALL };
        unsafe {
            let geo = self.factory.CreatePathGeometry()?;
            let sink = geo.Open()?;
            sink.BeginFigure(p(0.0, -0.5), D2D1_FIGURE_BEGIN_FILLED);
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(0.06, -0.3), point2: p(r, -0.08), point3: p(r, bottom) });
            sink.AddArc(&arc(p(0.0, 0.5)));
            sink.AddArc(&arc(p(-r, bottom)));
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(-r, -0.08), point2: p(-0.06, -0.3), point3: p(0.0, -0.5) });
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
            sink.Close()?;
            Ok(geo)
        }
    }


    pub fn forget_morph(&self, slot: &'static str) {
        self.morphs.borrow_mut().remove(slot);
    }

    pub fn status_banner_width(&mut self, title: &str, body: &str, rows: &[Row], scale: f32) -> f32 {
        let Ok(fonts) = self.fonts(scale) else { return notch::alert_size(0)[0] };
        let line = |text: &str, font: usize| -> f32 {
            let u: Vec<u16> = text.encode_utf16().collect();
            let mut m = DWRITE_TEXT_METRICS::default();
            unsafe {
                match self.dw.CreateTextLayout(&u, &fonts[font], 10_000.0, 40.0) {
                    Ok(layout) if layout.GetMetrics(&mut m).is_ok() => m.widthIncludingTrailingWhitespace / scale,
                    _ => 0.0,
                }
            }
        };
        let text = rows.iter().map(|r| line(&r.text, F_BODY) + ROW_DOT_W + if r.icon.is_some() { 58.0 } else { 0.0 }).fold(line(title, F_TITLE).max(line(body, F_BODY)), f32::max);
        (18.0 + 36.0 + 12.0 + text.ceil() + 22.0).clamp(BANNER_MIN_W, 420.0)
    }

    pub fn banner_lines(&mut self, text: &str, scale: f32, with_image: bool, choice: bool) -> u32 {
        let Ok(fonts) = self.fonts(scale) else { return 1 };
        let u: Vec<u16> = text.encode_utf16().collect();
        let mut m = DWRITE_TEXT_METRICS::default();
        let width = BANNER_TEXT_W + if choice { notch::alert_size_choice(1)[0] - notch::alert_size(1)[0] } else { 0.0 } - if with_image { BANNER_IMAGE_W + BANNER_IMAGE_GAP } else { 0.0 };
        unsafe {
            match self.dw.CreateTextLayout(&u, &fonts[F_BODY_WRAP], width * scale, 10_000.0) {
                Ok(layout) if layout.GetMetrics(&mut m).is_ok() => m.lineCount.max(1),
                _ => 1,
            }
        }
    }

    fn cover_shadow(&mut self, scale: f32) -> Option<ID2D1Bitmap> {
        if let Some((s, bmp)) = &self.cover_shadow {
            if *s == scale {
                return Some(bmp.clone());
            }
        }
        let (k, side, pad) = (COVER_SHADOW_SHRINK, COVER * scale, COVER_SHADOW_PAD * scale);
        let n = side + 2.0 * pad;
        let clear = color(0.0, 0.0, 0.0, 0.0);
        let mode = D2D1_COMPATIBLE_RENDER_TARGET_OPTIONS_NONE;
        let bmp = unsafe {
            let tiny = self.rt.CreateCompatibleRenderTarget(Some(&D2D_SIZE_F { width: n / k, height: n / k }), None, None, mode).ok()?;
            tiny.BeginDraw();
            tiny.Clear(Some(&clear));
            let body = rect(pad / k, pad / k, (pad + side) / k, (pad + side) / k);
            tiny.FillRoundedRectangle(&rounded(body, 14.0 * scale / k), &tiny.CreateSolidColorBrush(&color(0.0, 0.0, 0.0, 1.0), None).ok()?);
            tiny.EndDraw(None, None).ok()?;
            let mid = self.rt.CreateCompatibleRenderTarget(Some(&D2D_SIZE_F { width: n / 2.0, height: n / 2.0 }), None, None, mode).ok()?;
            mid.BeginDraw();
            mid.Clear(Some(&clear));
            mid.DrawBitmap(&tiny.GetBitmap().ok()?, Some(&rect(0.0, 0.0, n / 2.0, n / 2.0)), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None);
            mid.EndDraw(None, None).ok()?;
            mid.GetBitmap().ok()?
        };
        self.cover_shadow = Some((scale, bmp.clone()));
        Some(bmp)
    }

    pub fn present(&mut self, hwnd: HWND, x: i32, y: i32, w: i32, h: i32, scale: f32, v: &View) -> Result<bool> {
        match self.present_frame(hwnd, x, y, w, h, scale, v) {
            Err(e) => {
                static LAST_MS: AtomicU64 = AtomicU64::new(0);
                let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
                if now.saturating_sub(LAST_MS.load(Ordering::Relaxed)) < 1000 {
                    return Err(e);
                }
                LAST_MS.store(now, Ordering::Relaxed);
                self.lose_device(&format!("draw failed: {e} ({:?})", e.code()))?;
                Ok(true)
            }
            ok => ok,
        }
    }

    fn present_frame(&mut self, hwnd: HWND, x: i32, y: i32, w: i32, h: i32, scale: f32, v: &View) -> Result<bool> {
        let page = visible_page(v.mode, false, v.page);
        let drawn = drawn_page(v, self.owner);
        self.set_page_open(page == Some(Page::Notify));
        self.icon_loader.hwnd.store(hwnd.0 as isize, Ordering::Relaxed);
        self.ensure_surface(hwnd, w, h)?;
        self.take_icons();
        let fonts = self.fonts(scale)?;
        let cover = if page == Some(Page::Music) || (v.live && matches!(v.mode, Mode::Collapsed | Mode::Peek)) {
            v.music.and_then(|t| self.cover(t, (COVER * scale).round() as u32, (20.0 * scale).round() as u32))
        } else { v.music.and_then(|t| self.cover.as_ref().filter(|c| c.track_key == t.art_key).and_then(|c| c.bitmaps.clone())) };
        let cover_shadow = cover.as_ref().and_then(|_| self.cover_shadow(scale));
        let target = if v.music.is_some_and(|t| t.playing) && page == Some(Page::Music) { self.cover.as_ref().and_then(|c| c.glow) } else { None };
        let now = Instant::now();
        let elapsed = now.duration_since(self.glow.2).as_secs_f32();
        let dt = elapsed.min(0.1);
        let (tint, level, glow_busy) = glow_step(self.glow.0, self.glow.1, target, dt);
        self.glow = (tint, level, now);
        let music_showing = (page == Some(Page::Music) && v.mode == Mode::Expanded)
            || (v.live && matches!(v.mode, Mode::Collapsed | Mode::Peek));
        if !music_showing {
            self.cover_fade = None;
        }
        if let Some(f) = &mut self.cover_fade {
            f.t += dt / anim::COVER_FADE_S;
        }
        if self.cover_fade.as_ref().is_some_and(|f| f.t >= 1.0) {
            self.cover_fade = None;
        }
        let cover_fading = self.cover_fade.is_some();
        let cover_fade = self.cover_fade.as_ref().map(|f| (f.from.clone(), anim::cover_fade(f.t)));
        let bars_to = if v.music.is_some_and(|t| t.playing) { 1.0 } else { 0.0 };
        self.bars = anim::follow(self.bars, bars_to, dt, anim::BARS_RATE);
        let bars_busy = (bars_to - self.bars).abs() > 0.01;
        if !bars_busy {
            self.bars = bars_to;
        }
        let bars_level = self.bars;
        let task_switch_busy = if let Some(tasks) = v.task.tasks {
            let to = if tasks.enabled { 1.0 } else { 0.0 };
            let cur = self.task_switch.get_or_insert(to);
            *cur = anim::follow(*cur, to, dt, anim::LIST_GLIDE_RATE);
            let busy = (to - *cur).abs() > 0.005;
            if !busy {
                *cur = to;
            }
            busy
        } else {
            false
        };
        let banner_line = (|| {
            let icon = if v.mode == Mode::Alert { v.banner?.icon.unwrap_or(ICON_BELL) } else { return None };
            let ic = icons::lookup(icon)?;
            let geoms = ic.parts.iter().map(|part| self.line_geometry(part.d)).collect::<Option<Vec<_>>>()?;
            Some((ic, geoms))
        })();
        let weather_line = (|| {
            let n = v.weather.now?;
            let ic = icons::weather(n.sky, n.day);
            let geoms = ic.parts.iter().map(|part| self.line_geometry(part.d)).collect::<Option<Vec<_>>>()?;
            Some((ic, geoms))
        })();
        let hour_lines: Vec<_> = if drawn == Some(Page::Weather) {
            v.weather.hours.iter().step_by(3).filter_map(|h| {
                let ic = icons::weather(h.sky, h.day);
                let geoms = ic.parts.iter().map(|part| self.line_geometry(part.d)).collect::<Option<Vec<_>>>()?;
                Some((*h, ic, geoms))
            }).collect()
        } else { Vec::new() };
        let weather_empty = (|| {
            let ic = icons::weather(weather::Sky::PartlyCloudy, true);
            let geoms = ic.parts.iter().map(|part| self.line_geometry(part.d)).collect::<Option<Vec<_>>>()?;
            Some((ic, geoms))
        })();
        let player_icons: Vec<(&'static icons::Icon, Vec<ID2D1PathGeometry>)> = if drawn == Some(Page::Music) {
            [&icons::PLAYER_SHUFFLE, &icons::PLAYER_PREV, &icons::PLAYER_NEXT, &icons::PLAYER_REPEAT, &icons::PLAYER_REPEAT_ONE].into_iter()
                .filter_map(|ic| Some((ic, ic.parts.iter().map(|part| self.line_geometry(part.d)).collect::<Option<Vec<_>>>()?))).collect()
        } else { Vec::new() };
        if !(drawn == Some(Page::Weather) && v.sun_view) {
            self.sun_seen.set(None);
        }
        let moon_line = if drawn == Some(Page::Weather) && v.sun_view {
            let ic = icons::weather(weather::Sky::Clear, false);
            ic.parts.iter().map(|part| self.line_geometry(part.d)).collect::<Option<Vec<_>>>().map(|geoms| (ic, geoms))
        } else { None };
        let figure_icons: Vec<(&'static icons::Icon, Vec<ID2D1PathGeometry>)> = if drawn == Some(Page::Weather) && v.weather.now.is_some() {
            [&icons::FIG_PIN, &icons::FIG_THERMO, &icons::FIG_DROP, &icons::FIG_WIND, &icons::FIG_UP].into_iter()
                .filter_map(|ic| Some((ic, ic.parts.iter().map(|part| self.line_geometry(part.d)).collect::<Option<Vec<_>>>()?))).collect()
        } else { Vec::new() };
        let focus_icons: Vec<(&'static icons::Icon, Vec<ID2D1PathGeometry>)> = if drawn == Some(Page::Focus) || v.morph.is_some_and(|m| m.shows(Page::Focus)) {
            [&icons::FOCUS_RESET, &icons::PLAYER_NEXT].into_iter()
                .filter_map(|ic| Some((ic, ic.parts.iter().map(|part| self.line_geometry(part.d)).collect::<Option<Vec<_>>>()?))).collect()
        } else { Vec::new() };
        let lyric_heights: Vec<f32> = match v.music {
            Some(t) if drawn == Some(Page::Music) && v.size[0] > notch::target(Mode::Expanded, false)[0] + 1.0 && !t.lyrics.is_empty() =>
                self.lyric_heights(&t.lyrics, LYRIC_W * scale, 20.0 * scale, &fonts),
            _ => Vec::new(),
        };
        let lyric_tops = lyrics::tops(&lyric_heights, 8.0 * scale);
        let lyric_moving = match v.music {
            Some(t) if !lyric_heights.is_empty() => {
                let position = t.position_ms();
                let phase = lyrics::phase(&t.lyrics, position);
                let focus = lyrics::focus(&lyric_tops, &lyric_heights, phase);
                self.lyric_motion.step(focus, phase, position, elapsed, if t.playing { t.rate } else { 0.0 })
            }
            _ => {
                self.lyric_motion = lyrics::Motion::default();
                false
            }
        };
        let note_icons: Vec<Option<ID2D1Bitmap>> = if drawn.is_some() { v.notes.iter().map(|n| self.app_icon(&n.id)).collect() } else { Vec::new() };
        let banner_image: Option<ID2D1Bitmap> = v.banner.filter(|_| v.mode == Mode::Alert).and_then(|b| b.image.as_deref()).and_then(|p| self.app_icon(&format!("img:{p}")));
        let banner_app: Option<ID2D1Bitmap> = v.banner.filter(|b| v.mode == Mode::Alert && b.kind() == BannerKind::Notification)
            .and_then(|b| b.app_id.clone()).and_then(|id| self.banner_icon(&id));
        let banner_prev_app: Option<ID2D1Bitmap> = self.banner_prev.as_ref()
            .filter(|b| v.mode == Mode::Alert && self.banner_swap < 1.0 && b.kind() == BannerKind::Notification)
            .and_then(|b| b.app_id.clone())
            .and_then(|id| self.banner_icon(&id));
        let store_badges = if v.page == Page::LocalSend || v.morph.is_some_and(|m| m.shows(Page::LocalSend)) { self.store_badges() } else { [None, None] };
        match v.mode {
            Mode::Expanded => self.owner = Owner::Panel,
            Mode::Alert => self.owner = Owner::Banner,
            _ if v.size[1] <= 39.0 => self.owner = Owner::Pill,
            _ => {}
        }
        let panel_ok = self.owner == Owner::Panel;
        let rt = &self.rt;
        let s = scale;
        let [nw, nh, nr] = v.size.map(|d| d * s);
        let cx = w as f32 / 2.0;
        let (l, r) = (cx - nw / 2.0, cx + nw / 2.0);
        let glass_active = self.glass && (self.glass_style == notch::GlassStyle::Liquid || self.surface.as_ref().is_some_and(|s| s.has_glass()));

        let open = ((nh - 39.0 * s) / (20.0 * s)).clamp(0.0, 1.0);
        let on_glass = glass_active;
        let light = self.light();
        let gy = (self.style.gap_at(v.size[1]) * s).round();
        let ear = if self.style == notch::Style::Pill { 0.0 } else { notch::ear(v.size[1]) * s };
        let bg_alpha = glass::bg_alpha(glass_active, glass::glass_alpha(light, self.glass_tint));
        self.last_canvas = (x, y, w, h);
        let bubble_c = v.bubble.and_then(|b| bubble::bubble_shape(self.style == notch::Style::Pill, r, nh, s, &b));
        self.bubble_at = bubble_c;

        let use_liquid = self.glass && self.glass_style == notch::GlassStyle::Liquid && bg_alpha < 0.999;
        if !use_liquid {
            if let Some(surface) = self.surface.as_mut() {
                surface.drop_liquid_layer();
            }
            self.liquid_lp = None;
            self.liquid_fallback = false;
            self.liquid_compact = false;
            if let Some(mut pass) = self.liquid.take() {
                pass.restore_affinity(hwnd);
                drop(pass);
                self.trim_gpu();
            }
        }

        let mut liquid_reveal = None;
        let mut glass_layer = None;
        let mut shrunk_liquid = false;
        if use_liquid {
            if self.liquid.is_none() && !self.liquid_failed {
                match liquid::LiquidPass::new(&self.d3d) {
                    Ok(pass) => self.liquid = Some(pass),
                    Err(e) => {
                        crate::system::log(&format!("liquid shader init failed: {e}"));
                        self.liquid_failed = true;
                    }
                }
            }
            let compact = !self.moving && open <= 0.001 && !matches!(v.mode, Mode::Expanded | Mode::Alert);
            #[cfg(test)]
            let compact = compact && !self.liquid.as_ref().is_some_and(|p| p.is_held());
            let (lx, ly, lw, lh) = liquid_box(compact, (w, h), l, r, gy, nh, ear, s, bubble_c);
            let layer = match (self.liquid.is_some(), self.surface.as_mut()) {
                (true, Some(surface)) => surface.liquid_swap(&self.d3d, (lx, ly, lw, lh)).map_err(|e| crate::system::log(&format!("liquid layer failed: {e}"))).ok(),
                _ => None,
            };
            if let (Some(pass), Some((layer, created))) = (self.liquid.as_mut(), layer) {
                let is_pill = self.style == notch::Style::Pill;
                let shader_rad = if is_pill { (nr * 1.1).min(nh / 2.0).min(nw / 2.0).max(0.0) } else { nr.min(nh - ear).min(nw / 2.0).max(0.0) };
                let lp = liquid::LiquidParams {
                    hwnd,
                    own_window: self.notch_area,
                    screen_x: x + lx,
                    screen_y: y + ly,
                    canvas_w: lw,
                    canvas_h: lh,
                    notch_l: l - lx as f32,
                    notch_gy: gy - ly as f32,
                    notch_w: nw,
                    notch_h: nh,
                    radius: shader_rad,
                    ear,
                    scale: s,
                    blur_sigma: glass::glass_blur_sigma(self.glass_blur),
                    tint_alpha: bg_alpha,
                    is_pill,
                    open,
                    bubble: bubble_c.map_or([0.0; 4], |(bx, by, rx, ry)| [bx - l, by, rx, ry]),
                    thick: glass_thickness(self.owner, v.size[1]),
                    goo: bubble_c.map_or(0.0, |b| bubble::goo_hold(is_pill, r, nh, s, b)),
                };
                self.liquid_lp = Some(lp);
                let force = created || cfg!(test);
                let mut liquid_drew = false;
                match pass.render(&self.d3d, &layer, lp, force) {
                    Ok(Some((reveal, drew))) => {
                        liquid_reveal = Some(reveal);
                        liquid_drew = drew;
                    }
                    Ok(None) => {}
                    Err(e) => crate::system::log(&format!("liquid render failed: {e}")),
                }
                if liquid_reveal.is_some() {
                    glass_layer = liquid_drew.then_some(layer);
                    shrunk_liquid = compact && !self.liquid_compact;
                }
            }
            self.liquid_compact = compact;
        }
        let liquid_rendered = liquid_reveal.is_some();
        let mut fallback_switched = false;
        if use_liquid && !liquid_rendered {
            if !self.liquid_fallback {
                self.liquid_fallback = true;
                fallback_switched = true;
            }
        } else if use_liquid && liquid_rendered && self.liquid_fallback {
            self.liquid_fallback = false;
        }
        if !liquid_rendered {
            if let Some(surface) = self.surface.as_mut() {
                surface.drop_liquid_layer();
            }
        }
        let lumas = self.liquid.as_ref().map_or((None, None), |p| (p.body_luma(), p.bubble_luma()));
        let light = self.light();
        self.body_white = !liquid_rendered || glass::ink_white(self.body_white, lumas.0, bg_alpha, light);
        self.bubble_white = !liquid_rendered || glass::ink_white(self.bubble_white, lumas.1, bg_alpha, light);
        let ink_dt = self.ink_at.elapsed().as_secs_f32().min(0.1);
        self.ink_at = Instant::now();
        self.body_ink = glass::ink_step(self.body_ink, self.body_white, ink_dt);
        self.bubble_ink = if v.bubble.is_none() { glass::ink_step(self.bubble_ink, self.bubble_white, 1.0) } else { glass::ink_step(self.bubble_ink, self.bubble_white, ink_dt) };
        let ink_settled = self.body_ink == if self.body_white { 1.0 } else { 0.0 } && self.bubble_ink == if self.bubble_white { 1.0 } else { 0.0 };
        self.ink_settled = ink_settled;
        let liquid_wanted = use_liquid;
        if liquid_wanted && liquid_rendered != self.liquid_drawn {
            crate::system::log(if liquid_rendered { "liquid: glass drawn by the liquid pass" } else { "liquid: fell back to the plain glass (no backdrop)" });
        }
        self.liquid_drawn = liquid_rendered;
        unsafe {
            let text = |t: &str, f: usize, b: D2D_RECT_F, align: DWRITE_TEXT_ALIGNMENT, c: D2D1_COLOR_F| -> Result<()> {
                let t: Vec<u16> = t.encode_utf16().collect();
                fonts[f].SetTextAlignment(align)?;
                rt.DrawText(&t, &fonts[f], &line_box(&fonts[f], b), &self.brush(glass::vibrant_text(c, on_glass))?, D2D1_DRAW_TEXT_OPTIONS_CLIP, DWRITE_MEASURING_MODE_NATURAL);
                Ok(())
            };
            let draw_cover = |box_: D2D_RECT_F, radius: f32, a: f32| -> Result<()> {
                if let (true, Some(shadow)) = (box_.right - box_.left > 40.0 * s, &cover_shadow) {
                    let (pad, drop) = (COVER_SHADOW_PAD * s, COVER_SHADOW_DROP * s);
                    let area = rect(box_.left - pad, box_.top + drop - pad, box_.right + pad, box_.bottom + drop + pad);
                    rt.DrawBitmap(shadow, Some(&area), COVER_SHADOW_ALPHA * a, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None);
                }
                let big_box = box_.right - box_.left > 40.0 * s;
                let paint = |bmp: &ID2D1Bitmap, a: f32, k: f32| -> Result<()> {
                    let size = bmp.GetSize();
                    let (w, h) = (size.width * k, size.height * k);
                    let (x, y) = if k == 1.0 { (box_.left.round(), box_.top.round()) } else { ((box_.left + box_.right - w) / 2.0, (box_.top + box_.bottom - h) / 2.0) };
                    let b = rt.CreateBitmapBrush(bmp, None, None)?;
                    b.SetTransform(&Matrix3x2 { M11: k, M12: 0.0, M21: 0.0, M22: k, M31: x, M32: y });
                    b.SetOpacity(a);
                    rt.FillRoundedRectangle(&rounded(rect(x, y, x + w, y + h), radius * k), &b);
                    Ok(())
                };
                let placeholder = |a: f32| -> Result<()> {
                    rt.FillRoundedRectangle(&rounded(box_, radius), &self.brush(grey(0.2, a))?);
                    text(ICON_NOTE, F_ICON, box_, DWRITE_TEXT_ALIGNMENT_CENTER, grey(1.0, a * 0.8))
                };
                match &cover {
                    Some((big, small)) => {
                        let bmp = if big_box { big } else { small };
                        match &cover_fade {
                            Some((from, (fade, k))) => {
                                match from {
                                    Some((old_big, old_small)) => {
                                        let old = if big_box { old_big } else { old_small };
                                        paint(old, a, 1.0)?;
                                    }
                                    None => placeholder(a)?,
                                }
                                paint(bmp, a * fade, *k)?;
                            }
                            None => paint(bmp, a, 1.0)?,
                        }
                    }
                    None => placeholder(a)?,
                }
                Ok(())
            };
            let draw_wx_icon = |ic: &icons::Icon, geoms: &[ID2D1PathGeometry], x: f32, y: f32, size: f32, tint: Option<((f32, f32, f32), (f32, f32, f32))>, a: f32, age: f32| -> Result<()> {
                self.stroke_icon(ic, geoms, x, y, size, tint, a, age)
            };
            let center = DWRITE_TEXT_ALIGNMENT_CENTER;
            let dw = &self.dw;
            let width = |t: &str, f: usize| -> f32 {
                let u: Vec<u16> = t.encode_utf16().collect();
                let mut m = DWRITE_TEXT_METRICS::default();
                match dw.CreateTextLayout(&u, &fonts[f], 10_000.0, 100.0) {
                    Ok(layout) if layout.GetMetrics(&mut m).is_ok() => m.widthIncludingTrailingWhitespace,
                    _ => 0.0,
                }
            };

            let morphing = std::cell::Cell::new(false);
            let micon = |slot: &'static str, icon: &'static str, f: usize, b: D2D_RECT_F, c: D2D1_COLOR_F| -> Result<()> {
                let (prev, t) = {
                    let mut m = self.morphs.borrow_mut();
                    let e = m.entry(slot).or_insert((icon, icon, Instant::now() - std::time::Duration::from_secs(9)));
                    if e.0 != icon {
                        *e = (icon, e.0, Instant::now());
                    }
                    (e.1, e.2.elapsed().as_secs_f32() / anim::ICON_MORPH_S)
                };
                if t >= 1.0 || prev == icon {
                    return text(icon, f, b, center, c);
                }
                morphing.set(true);
                let base = { let mut m = Matrix3x2::default(); rt.GetTransform(&mut m); m };
                let (mx, my) = ((b.left + b.right) / 2.0, (b.top + b.bottom) / 2.0);
                let scaled = |k: f32| Matrix3x2 { M11: k, M12: 0.0, M21: 0.0, M22: k, M31: mx - k * mx, M32: my - k * my } * base;
                let fade = |a: f32| D2D1_COLOR_F { a: c.a * a, ..c };
                rt.SetTransform(&scaled((1.0 - t).max(0.01)));
                text(prev, f, b, center, fade((1.0 - t * 1.6).max(0.0)))?;
                rt.SetTransform(&scaled(ease_out_back(t).max(0.01)));
                text(icon, f, b, center, fade(t.min(1.0)))?;
                rt.SetTransform(&base);
                Ok(())
            };

            self.halos.borrow_mut().clear();
            *self.ring.borrow_mut() = None;
            self.ring_later.set(!self.moving);
            let later = v.morph.is_none() && drawn == Some(Page::Weather);
            #[cfg(test)]
            let later = later && !self.inline_halos;
            self.halo_later.set(later);
            rt.BeginDraw();
            self.ink_now.set(1.0);
            rt.Clear(Some(&color(0.0, 0.0, 0.0, 0.0)));

            rt.SetTransform(&Matrix3x2::translation(0.0, gy));
            let shape = self.notch_shape(l, r, nh, nr, ear, true)?;
            let shape = match bubble_c {
                Some(b) => self.with_bubble(&shape, b, bubble::goo_bridge(self.style == notch::Style::Pill, r, nh, s, b))?,
                None => shape,
            };
            let prep = Prep { weather_line: &weather_line, weather_empty: &weather_empty, hour_lines: &hour_lines, focus_icons: &focus_icons, figure_icons: &figure_icons, player_icons: &player_icons,
                note_icons: &note_icons, lyric_heights: &lyric_heights, lyric_tops: &lyric_tops, moon_line: &moon_line, store_badges: &store_badges, tint, level, fonts: &fonts };
            let ctx = Ctx { v, s, l, r, cx, nh, gy, shape: &shape, text: &text, width: &width, micon: &micon, wx_icon: &draw_wx_icon, cover: &draw_cover };
            let glass_opacity = if glass_active && !liquid_rendered { 1.0 } else { 0.0 };
            let has_glass_fx = bg_alpha < 0.999 && self.glass_style != notch::GlassStyle::Flat;
            if open > 0.0 && !liquid_rendered {
                let shadow_k = if has_glass_fx { 0.55 } else if bg_alpha < 0.999 { 0.35 } else { 1.0 };
                let base = { let mut m = Matrix3x2::default(); rt.GetTransform(&mut m); m };
                rt.SetTransform(&(Matrix3x2::translation(0.0, SHADOW_DY * s) * base));
                for k in (1..=SHADOW_STEPS).rev() {
                    rt.DrawGeometry(&shape, &self.brush(color(0.0, 0.0, 0.0, shadow_layer_alpha(k) * open * shadow_k))?, 2.0 * SHADOW_STEP * k as f32 * s, &self.round);
                }
                rt.SetTransform(&base);
            }
            if !liquid_rendered && bg_alpha < 0.999 {
                self.ctx.SetPrimitiveBlend(D2D1_PRIMITIVE_BLEND_COPY);
                rt.FillGeometry(&shape, &self.brush(color(0.0, 0.0, 0.0, bg_alpha))?, None);
                self.ctx.SetPrimitiveBlend(D2D1_PRIMITIVE_BLEND_SOURCE_OVER);
                match self.glass_style {
                    notch::GlassStyle::Flat => {}
                    notch::GlassStyle::Raised => {
                        let line = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: Vector2 { X: 0.0, Y: 0.0 }, endPoint: Vector2 { X: 0.0, Y: nh } };
                        let stops = |list: &[glass::Stop]| -> Vec<D2D1_GRADIENT_STOP> {
                            list.iter().map(|&(position, white, alpha)| D2D1_GRADIENT_STOP { position, color: grey(white, alpha) }).collect()
                        };
                        let (sheen_list, rim_list) = if self.style == notch::Style::Pill {
                            (&glass::SHEEN, &glass::RIM)
                        } else {
                            (&glass::SHEEN_EARS, &glass::RIM_EARS)
                        };
                        let sheen_stops = rt.CreateGradientStopCollection(&stops(sheen_list), D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP)?;
                        rt.FillGeometry(&shape, &rt.CreateLinearGradientBrush(&line, None, &sheen_stops)?, None);
                        let rim_stops = rt.CreateGradientStopCollection(&stops(rim_list), D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP)?;
                        let params = D2D1_LAYER_PARAMETERS {
                            contentBounds: rect(l - ear, 0.0, r + ear, nh),
                            geometricMask: std::mem::ManuallyDrop::new(Some(shape.clone().into())),
                            maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                            maskTransform: Matrix3x2::identity(),
                            opacity: 1.0,
                            opacityBrush: std::mem::ManuallyDrop::new(None),
                            layerOptions: D2D1_LAYER_OPTIONS_NONE,
                        };
                        rt.PushLayer(&params, None);
                        let rim_shape = if self.style == notch::Style::Pill { shape.clone() } else { self.notch_shape(l, r, nh, nr, ear, false)? };
                        rt.DrawGeometry(&rim_shape, &rt.CreateLinearGradientBrush(&line, None, &rim_stops)?, glass::RIM_WIDTH * s, &self.round);
                        rt.PopLayer();
                        drop(std::mem::ManuallyDrop::into_inner(params.geometricMask));
                    }
                    notch::GlassStyle::Liquid => {
                        let is_pill = self.style == notch::Style::Pill;
                        // Fallback when Desktop Duplication is unavailable: uses the exact bg_alpha already filled above.
                        if is_pill {
                            // Subtle top specular gleam (Pill only — never brightens the top screen edge on Ears)
                            let sheen_a = if light { 0.14 } else { 0.08 };
                            let coll = rt.CreateGradientStopCollection(
                                &[
                                    D2D1_GRADIENT_STOP { position: 0.00, color: color(1.0, 1.0, 1.0, sheen_a) },
                                    D2D1_GRADIENT_STOP { position: 0.50, color: color(1.0, 1.0, 1.0, sheen_a * 0.22) },
                                    D2D1_GRADIENT_STOP { position: 1.00, color: color(1.0, 1.0, 1.0, 0.0) },
                                ],
                                D2D1_GAMMA_2_2,
                                D2D1_EXTEND_MODE_CLAMP,
                            )?;
                            let props = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES {
                                center: Vector2 { X: cx, Y: -nh * 0.04 },
                                gradientOriginOffset: Vector2 { X: 0.0, Y: 0.0 },
                                radiusX: nw * 0.50,
                                radiusY: (nh * 0.14).max(6.0 * s),
                            };
                            let br = rt.CreateRadialGradientBrush(&props, None, &coll)?;
                            rt.FillGeometry(&shape, &br, None);
                        }

                        // Thin 1.0px opposite-corner diagonal specular rim (gentle in Dark, crisp with micro-hairline in Light)
                        let rim_shape = if is_pill { shape.clone() } else { self.notch_shape(l, r, nh, nr, ear, false)? };
                        if light {
                            rt.DrawGeometry(&rim_shape, &self.brush(color(0.0, 0.0, 0.0, 0.13))?, 0.75 * s, &self.round);
                        }

                        let params = D2D1_LAYER_PARAMETERS {
                            contentBounds: rect(l - ear, 0.0, r + ear, nh),
                            geometricMask: std::mem::ManuallyDrop::new(Some(shape.clone().into())),
                            maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                            maskTransform: Matrix3x2::identity(),
                            opacity: 1.0,
                            opacityBrush: std::mem::ManuallyDrop::new(None),
                            layerOptions: D2D1_LAYER_OPTIONS_NONE,
                        };
                        rt.PushLayer(&params, None);
                        let (rim_line, rim_stops_arr) = if is_pill {
                            let (hi, mid, lo) = if light { (0.44, 0.10, 0.28) } else { (0.36, 0.07, 0.24) };
                            (
                                D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: Vector2 { X: l, Y: 0.0 }, endPoint: Vector2 { X: r, Y: nh } },
                                [
                                    D2D1_GRADIENT_STOP { position: 0.00, color: color(1.0, 1.0, 1.0, hi) },
                                    D2D1_GRADIENT_STOP { position: 0.36, color: color(1.0, 1.0, 1.0, mid) },
                                    D2D1_GRADIENT_STOP { position: 0.68, color: color(1.0, 1.0, 1.0, mid) },
                                    D2D1_GRADIENT_STOP { position: 1.00, color: color(1.0, 1.0, 1.0, lo) },
                                ],
                            )
                        } else {
                            let (mid, bot) = if light { (0.08, 0.28) } else { (0.06, 0.22) };
                            (
                                D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: Vector2 { X: 0.0, Y: 0.0 }, endPoint: Vector2 { X: 0.0, Y: nh } },
                                [
                                    D2D1_GRADIENT_STOP { position: 0.00, color: color(0.0, 0.0, 0.0, 0.0) },
                                    D2D1_GRADIENT_STOP { position: 0.30, color: color(0.0, 0.0, 0.0, 0.0) },
                                    D2D1_GRADIENT_STOP { position: 0.62, color: color(1.0, 1.0, 1.0, mid) },
                                    D2D1_GRADIENT_STOP { position: 1.00, color: color(1.0, 1.0, 1.0, bot) },
                                ],
                            )
                        };
                        let rim_coll = rt.CreateGradientStopCollection(&rim_stops_arr, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP)?;
                        rt.DrawGeometry(&rim_shape, &rt.CreateLinearGradientBrush(&rim_line, None, &rim_coll)?, glass::RIM_WIDTH * s, &self.round);
                        rt.PopLayer();
                        drop(std::mem::ManuallyDrop::into_inner(params.geometricMask));
                    }
                }
            } else if !liquid_rendered {
                rt.FillGeometry(&shape, &self.brush(grey(0.0, 1.0))?, None);
            }

            let gate = v.morph.filter(|m| m.shows(Page::Music)).map_or(1.0, |m| m.alpha_of(Page::Music));
            if level > 0.0 && open > 0.0 && panel_ok {
                let (gr, gg, gb) = dim_to_lum(tint, GLOW_MAX_LUM);
                let stop = |position: f32, a: f32| D2D1_GRADIENT_STOP { position, color: color(gr, gg, gb, a * open * level * gate) };
                let stops = rt.CreateGradientStopCollection(&[stop(0.58, 0.0), stop(0.68, 0.08), stop(0.82, 0.28), stop(1.0, 0.65)], D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP)?;
                let line = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: Vector2 { X: 0.0, Y: 0.0 }, endPoint: Vector2 { X: 0.0, Y: nh } };
                rt.FillGeometry(&shape, &rt.CreateLinearGradientBrush(&line, None, &stops)?, None);
            }
            let aurora_a = open * level * gate;
            if aurora_a > 0.01 && panel_ok {
                self.draw_aurora(&shape, (l, r, nh), w, s, v.phase, aurora_a, panel_size(v.page)[1] * s);
            }

            let fade = |from: f32, span: f32| ((nh - from * s) / (span * s)).clamp(0.0, 1.0);
            let small_a = 1.0 - fade(39.0, 20.0);
            self.ink_now.set(self.body_ink);
            if nh >= 20.0 * s && small_a > 0.0 && v.mode != Mode::Alert {
                self.draw_pill(&ctx, &weather_line, bars_level, small_a)?;
            }

            let mut icon_busy = !ink_settled;
            if let (Some(b), Some(at)) = (v.bubble, bubble_c) {
                self.ink_now.set(self.bubble_ink);
                icon_busy |= self.draw_bubble(&ctx, b, at)?;
                self.ink_now.set(self.body_ink);
            }
            if let (Mode::Alert, Some(t)) = (v.mode, v.banner) {
                icon_busy |= self.draw_banner(&ctx, t, &banner_line, &banner_image, &banner_app, &banner_prev_app)?;
            }

            let a = fade(PAGE_FADE_FROM, PAGE_FADE_SPAN);
            if a > 0.0 && panel_ok {
                rt.PushAxisAlignedClip(&rect(l, 0.0, r, nh), D2D1_ANTIALIAS_MODE_ALIASED);
                let drawn = self.draw_header(&ctx, a)
                    .and_then(|_| self.draw_pages(&ctx, &prep, a))
                    .and_then(|_| self.draw_nav(&ctx, &weather_empty, a, panel_size(v.page)[1]));
                rt.PopAxisAlignedClip();
                drawn?;
            }
            self.ink_now.set(1.0);
            if let Err(e) = rt.EndDraw(None, None) {
                if e.code() != D2DERR_RECREATE_TARGET {
                    return Err(e);
                }
                self.lose_device("EndDraw asked to recreate the target")?;
                return Ok(true);
            }
            let halo_layer = self.finish_halos()?;
            let ring_layer = self.finish_ring()?;
            #[cfg(test)]
            if self.grab {
                self.grab_frame()?;
            }
            if let Some(surface) = self.surface.as_mut() {
                let sat = if self.glass_style == notch::GlassStyle::Liquid { glass::LIQUID_SATURATION } else { 1.0 };
                surface.sync_glass(&shape, gy, glass_opacity, glass::glass_blur_sigma(self.glass_blur), sat);
            }
            let sync = if cfg!(test) { 0 } else { 1 };
            if let Some(layer) = &glass_layer {
                layer.Present(0, DXGI_PRESENT(0)).ok()?;
            }
            for layer in [&halo_layer, &ring_layer].into_iter().flatten() {
                layer.Present(0, DXGI_PRESENT(0)).ok()?;
            }
            let shown = self.surface.as_ref().unwrap().swap.Present(sync, DXGI_PRESENT(0));
            if shown == DXGI_ERROR_DEVICE_REMOVED || shown == DXGI_ERROR_DEVICE_RESET {
                self.lose_device(&format!("Present returned {shown:?}"))?;
                return Ok(true);
            }
            shown.ok()?;
            let reach = if open > 0.0 { (SHADOW_STEPS as f32 * SHADOW_STEP + SHADOW_DY) * s } else { 0.0 };
            let rim = if liquid_rendered { RIM_SHADOW * s } else { 0.0 };
            let reach = reach.max(rim);
            let reach_below = if open > 0.0 { reach } else { CLOSED_MARGIN_BELOW * s };
            let nh_hit = if nav_open() && v.mode == Mode::Expanded { nh.max((panel_size(v.page)[1] + NAV_EXTRA) * s) } else { nh };
            let (right, bottom) = match bubble_c {
                Some((bx, by, rx, ry)) => ((r + ear + reach).max(bx + rx + rim.max(1.0)), (gy + nh_hit + reach_below).max(gy + by + ry + rim.max(1.0))),
                None => (r + ear + reach, gy + nh_hit + reach_below),
            };
            let region = (((l - ear - reach).floor() as i32).max(0), 0, (right.ceil() as i32).min(w), (bottom.ceil() as i32).min(h));
            self.place(hwnd, (x, y, w, h), region);
            let lyrics_run = !lyric_heights.is_empty() && v.music.is_some_and(|t| t.playing);
            self.slow_frames = lyrics_run;
            let sun_moving = v.sun_view && v.weather.sun.is_some() && (v.chart_age < sun_path::WALK_S || self.sun_swapping());
            let curve_moving = v.weather.now.is_some() && !v.sun_view && v.chart_age < anim::CURVE_ENTRY_S;
            let wx_busy = v.page == Page::Weather && v.mode == Mode::Expanded && (v.page_age < anim::ICON_MOTION_S || sun_moving || curve_moving);
            if shrunk_liquid {
                self.trim_gpu();
            }
            Ok(fallback_switched || morphing.get() || glow_busy || bars_busy || task_switch_busy || icon_busy || wx_busy || lyric_moving || cover_fading)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn winrt_glass_is_used_only_for_raised_flat_or_liquid_fallback() {
        assert!(!want_winrt_glass(false, notch::GlassStyle::Raised, false));
        assert!(!want_winrt_glass(false, notch::GlassStyle::Liquid, true));
        assert!(want_winrt_glass(true, notch::GlassStyle::Raised, false));
        assert!(want_winrt_glass(true, notch::GlassStyle::Flat, false));
        assert!(!want_winrt_glass(true, notch::GlassStyle::Liquid, false));
        assert!(want_winrt_glass(true, notch::GlassStyle::Liquid, true));
    }

    #[test]
    fn liquid_box_shrinks_when_compact_and_covers_ears_and_bubble() {
        let canvas = (820, 330);
        assert_eq!(liquid_box(false, canvas, 335.0, 485.0, 0.0, 30.0, 10.5, 1.0, None), (0, 0, 820, 330));
        let (lx, ly, lw, lh) = liquid_box(true, canvas, 335.0, 485.0, 0.0, 30.0, 10.5, 1.0, None);
        assert_eq!(ly, 0);
        assert_eq!(lx % 16, 0);
        assert_eq!(lw % 16, 0);
        assert_eq!(lh % 16, 0);
        assert!(lx as f32 <= 335.0 - 10.5 - 16.0);
        assert!((lx + lw) as f32 >= 485.0 + 10.5 + 16.0);
        assert!(lh as f32 >= 30.0 + 16.0);
        assert!(lw < 300 && lh < 80, "compact box should be much smaller than full canvas: {lw}x{lh}");
        let (bx, by, blw, blh) = liquid_box(true, canvas, 335.0, 485.0, 6.0, 30.0, 0.0, 1.0, Some((520.0, 15.0, 15.0, 15.0)));
        assert_eq!(by, 0);
        assert!((bx + blw) as f32 >= 520.0 + 15.0 + 16.0);
        assert!(blh as f32 >= 6.0 + 30.0 + 16.0);
    }

    #[test]
    fn wide_letters_get_wide_buttons_and_thai_marks_take_no_room() {
        assert_eq!(letter_widths("Đồng ý"), 6.0);
        assert!((letter_widths("アプリで回答") - 11.4).abs() < 0.01);
        assert_eq!(letter_widths("พักสั้น"), 4.0);
    }

    #[test]
    fn a_page_left_behind_gives_back_its_icons_and_shared_ones_stay() {
        assert!(!icon_kept("Microsoft.Teams", None), "note icons go when the notch closes");
        assert!(!icon_kept("Microsoft.Teams", Some(Page::Music)), "and when another page is shown");
        assert!(icon_kept("Microsoft.Teams", Some(Page::Notify)));
        assert!(!icon_kept("puw:badge:apple", Some(Page::Notify)), "store badges belong to LocalSend");
        assert!(icon_kept("puw:badge:apple", Some(Page::LocalSend)));
        for shared in ["img:C:/a.png", "now:Spotify", "puw:logo"] {
            assert!(icon_kept(shared, None), "{shared} serves banners and the pill");
        }
    }

    fn preview_cover() -> Option<Arc<Vec<u8>>> {
        let bytes = std::env::var("PUW_PREVIEW_COVER").ok().and_then(|p| std::fs::read(p).ok()).unwrap_or_else(|| include_bytes!("../assets/sample-cover.jpg").to_vec());
        Some(Arc::new(bytes))
    }

    #[test]
    fn lyric_layout_cache_resets_motion_for_tracks_and_dpi() {
        let mut renderer = Renderer::new().unwrap();
        let fonts = renderer.fonts(1.0).unwrap();
        let first = Arc::new(vec![(0, "first".into()), (5000, "second".into())]);
        renderer.lyric_heights(&first, LYRIC_W, 20.0, &fonts);
        renderer.lyric_motion.step(10.0, 0.0, 4900, 0.016, 1.0);
        renderer.lyric_motion.step(50.0, 1.0, 4920, 0.02, 1.0);
        let before = renderer.lyric_motion.focus();
        renderer.lyric_heights(&first, LYRIC_W, 20.0, &fonts);
        assert_eq!(renderer.lyric_motion.focus(), before, "cached layout preserves motion");
        let other = Arc::new(vec![(0, "another song".into())]);
        renderer.lyric_heights(&other, LYRIC_W, 20.0, &fonts);
        assert!(!renderer.lyric_motion.step(90.0, 0.0, 4920, 0.016, 1.0));
        assert_eq!(renderer.lyric_motion.focus(), 90.0, "new lyrics land on their own current line");
        renderer.lyric_heights(&other, LYRIC_W * 1.5, 30.0, &fonts);
        assert!(!renderer.lyric_motion.step(135.0, 0.0, 4936, 0.016, 1.0));
        assert_eq!(renderer.lyric_motion.focus(), 135.0, "DPI change resets pixel coordinates");
    }

    #[test]
    fn the_focus_page_buttons_do_not_overlap_and_the_whole_strip_is_hittable() {
        let (cx, scale) = (300.0, 1.0);
        let list = page_buttons(cx, scale, Page::Focus, 0, 0, None, false);
        assert_eq!(list.iter().filter(|(b, _)| matches!(b, Button::FocusMode(_) | Button::FocusPlay | Button::FocusReset | Button::FocusSkip | Button::FocusSeg(_))).count(), 3 + 3 + 8);
        let overlap = |a: &D2D_RECT_F, b: &D2D_RECT_F| a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom;
        let ones: Vec<_> = list.iter().filter(|(b, _)| matches!(b, Button::FocusMode(_) | Button::FocusPlay | Button::FocusReset | Button::FocusSkip)).collect();
        for (i, (a, ra)) in ones.iter().enumerate() {
            for (b, rb) in &ones[i + 1..] {
                assert!(!overlap(ra, rb), "{a:?} and {b:?} overlap");
            }
        }
        let mid = |b: Button| list.iter().find(|(x, _)| *x == b).map(|(_, r)| ((r.left + r.right) / 2.0, (r.top + r.bottom) / 2.0)).unwrap();
        for b in [Button::FocusPlay, Button::FocusReset, Button::FocusSkip, Button::FocusMode(focus::Kind::Long), Button::FocusSeg(0), Button::FocusSeg(7)] {
            let (x, y) = mid(b);
            assert_eq!(hit_button(cx, scale, x, y, None, Page::Focus, 0, 0, None, false), Some(b));
        }
        let segs = focus_segments(392.0);
        assert!(((segs[7].1 - segs[7].0) / (segs[1].1 - segs[1].0) - 3.0).abs() < 0.01);
        assert!((segs[7].1 - 392.0).abs() < 0.01, "the strip fills the width");
    }

    #[test]
    fn a_tall_banner_shrinking_back_shows_no_page() {
        unsafe {
            use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let (w, h) = (900i32, 300i32);
            let hwnd = CreateWindowExW(WS_EX_NOREDIRECTIONBITMAP, w!("STATIC"), w!("Shrink"), WS_POPUP, 0, 0, w, h, None, None, None, None).unwrap();
            let mut renderer = Renderer::new().unwrap();
            renderer.grab = true;
            renderer.glass = false;
            let toast = Toast { app: "Claude".into(), title: "x".into(), body: "y".into(), level: None, icon: None, image: None, open: None, badge: None, choices: Vec::new(), app_id: None, rows: Vec::new() };
            let (wx, health, idle_focus) = (weather::State::default(), Health::default(), Focus::default());
            macro_rules! view { ($mode:expr, $banner:expr) => { View { mode: $mode, size: [520.0, 139.0, 24.0], time: "20:49", date: "T2, 26/10",
                battery: Some(Battery { percent: 76, charging: false, saver: false }), banner: $banner, music: None, live: false, robot: None, phase: 0.0,
                banner_age: 2.0, lyrics: false, hovered: None, page: Page::Health, morph: None, todos: &[], notes: &[], weather: &wx, page_age: 9.0, chart_age: 9.0, unit: weather::Unit::C, sun_view: false, cal: Default::default(), task: Default::default(), bubble: None,
                list: ListView { counts: (0, 0), remind_before: 15, now: 0, draft: "", editing: false, edit_item: None, caret: false, scroll: 0, note_pos: 0.0 },
                focus: &idle_focus, health: HealthView { h: &health, now: 0, minute_of_day: 0, settings: None } } }; }
            let lit = |r: &Renderer| r.grabbed.chunks(4).enumerate().filter(|(i, p)| (i / w as usize) >= 40 && p[3] > 0 && (p[0] > 40 || p[1] > 40 || p[2] > 40)).count();
            for _ in 0..3 {
                renderer.present(hwnd, 0, 0, w, h, 1.0, &view!(Mode::Alert, Some(&toast))).unwrap();
            }
            for _ in 0..3 {
                renderer.present(hwnd, 0, 0, w, h, 1.0, &view!(Mode::Collapsed, None)).unwrap();
            }
            assert_eq!(lit(&renderer), 0, "the page showed while the banner shrank");
            for _ in 0..3 {
                renderer.present(hwnd, 0, 0, w, h, 1.0, &view!(Mode::Expanded, None)).unwrap();
            }
            assert!(lit(&renderer) > 0);
            DestroyWindow(hwnd).unwrap();
        }
    }

    #[test]
    fn expanded_page_uses_lit_frosted_glass_with_only_a_faint_bottom_bounce_inside() {
        unsafe {
            use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let (w, h) = (900i32, 300i32);
            let hwnd = CreateWindowExW(WS_EX_NOREDIRECTIONBITMAP, w!("STATIC"), w!("PageGlass"), WS_POPUP, 0, 0, w, h, None, None, None, None).unwrap();
            let mut renderer = Renderer::new().unwrap();
            renderer.grab = true;
            renderer.theme = notch::Theme::Dark;
            let (wx, health, idle_focus) = (weather::State::default(), Health::default(), Focus::default());
            let ph = panel_size(Page::Todo)[1];
            let view = View {
                mode: Mode::Expanded, size: [480.0, ph, 28.0], time: "20:49", date: "T2, 26/10",
                battery: None, banner: None, music: None, live: false, robot: None, phase: 0.0,
                banner_age: 0.0, lyrics: false, hovered: None, page: Page::Todo, morph: None,
                todos: &[], notes: &[], weather: &wx, page_age: 9.0, chart_age: 9.0, unit: weather::Unit::C,
                sun_view: false, cal: Default::default(), task: Default::default(), bubble: None,
                list: ListView { counts: (0, 0), remind_before: 15, now: 0, draft: "", editing: false, edit_item: None, caret: false, scroll: 0, note_pos: 0.0 },
                focus: &idle_focus, health: HealthView { h: &health, now: 0, minute_of_day: 0, settings: None },
            };
            for _ in 0..3 {
                renderer.present(hwnd, 0, 0, w, h, 1.0, &view).unwrap();
            }
            // Sample an empty background pixel near the left-bottom interior of the page panel (no text/card).
            let (sx, sy) = ((w / 2 - 220) as usize, (ph as usize).saturating_sub(14));
            let px = &renderer.grabbed[(sy * w as usize + sx) * 4..][..4];
            if renderer.surface.as_ref().is_some_and(|s| s.has_glass()) {
                assert!(px[0] <= 12 && px[1] <= 12 && px[2] <= 12, "keeps dark neutral glass base, got {px:?}");
                let expected_dark = (glass::glass_alpha(false, renderer.glass_tint) * 255.0).round() as i32;
                assert!((px[3] as i32 - expected_dark).abs() <= 24, "page interior alpha should be ~{expected_dark} plus the lit bottom bounce, got {}", px[3]);
                renderer.glass_style = notch::GlassStyle::Flat;
                for _ in 0..3 {
                    renderer.present(hwnd, 0, 0, w, h, 1.0, &view).unwrap();
                }
                let flat_px = &renderer.grabbed[(sy * w as usize + sx) * 4..][..4];
                let flat_a = flat_px[3];
                assert!((flat_a as i32 - expected_dark).abs() <= 2, "flat glass has no lit bottom bounce, got {flat_px:?}");
                renderer.theme = notch::Theme::Light;
                for _ in 0..3 {
                    renderer.present(hwnd, 0, 0, w, h, 1.0, &view).unwrap();
                }
                let light_px = &renderer.grabbed[(sy * w as usize + sx) * 4..][..4];
                let expected_light = (glass::glass_alpha(true, renderer.glass_tint) * 255.0).round() as i32;
                assert!(light_px[0] <= 12 && light_px[1] <= 12 && light_px[2] <= 12, "light mode uses a soft dark veil, never a white wash, got {light_px:?}");
                assert!((light_px[3] as i32 - expected_light).abs() <= 2 && light_px[3] < flat_a, "light veil (~{expected_light}) is softer than dark ({expected_dark}), got {}", light_px[3]);
                renderer.theme = notch::Theme::Dark;
                renderer.glass_style = notch::GlassStyle::Raised;
                renderer.glass = false;
                for _ in 0..3 {
                    renderer.present(hwnd, 0, 0, w, h, 1.0, &view).unwrap();
                }
                let solid_px = &renderer.grabbed[(sy * w as usize + sx) * 4..][..4];
                assert_eq!((solid_px[0], solid_px[1], solid_px[2], solid_px[3]), (0, 0, 0, 255), "turning glass off restores solid black");
            } else {
                assert_eq!((px[0], px[1], px[2], px[3]), (0, 0, 0, 255), "classic fallback remains solid black");
            }
            DestroyWindow(hwnd).unwrap();
        }
    }

    #[test]
    #[ignore = "diagnostic: shows a 1 px stripe backdrop and a white backdrop through the glass, prints what a screen capture sees"]
    fn glass_backdrop_probe() {
        unsafe {
            use windows::Win32::Graphics::Gdi::*;
            use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
            use windows::Win32::UI::HiDpi::{SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_SYSTEM_AWARE};
            use windows::Win32::UI::WindowsAndMessaging::*;
            let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_SYSTEM_AWARE);
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let (w, h) = (900i32, 300i32);
            let mut stripe = [0u32; 64];
            for (i, px) in stripe.iter_mut().enumerate() {
                *px = if (i % 8) < 4 { 0xFF000000 } else { 0xFFFFFFFF };
            }
            let stripes = CreatePatternBrush(CreateBitmap(8, 8, 1, 32, Some(stripe.as_ptr() as *const _)));
            unsafe extern "system" fn probe_proc(hwnd: HWND, msg: u32, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM) -> windows::Win32::Foundation::LRESULT {
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            let pump = |ms: u128| {
                let t = Instant::now();
                while t.elapsed().as_millis() < ms {
                    let mut msg = MSG::default();
                    while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                        let _ = TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                    }
                    std::thread::sleep(std::time::Duration::from_millis(15));
                }
            };
            let (wx, health, idle_focus) = (weather::State::default(), Health::default(), Focus::default());
            let ph = panel_size(Page::Todo)[1];
            let view = View {
                mode: Mode::Expanded, size: [480.0, ph, 28.0], time: "20:49", date: "T2, 26/10",
                battery: None, banner: None, music: None, live: false, robot: None, phase: 0.0,
                banner_age: 0.0, lyrics: false, hovered: None, page: Page::Todo, morph: None,
                todos: &[], notes: &[], weather: &wx, page_age: 9.0, chart_age: 9.0, unit: weather::Unit::C,
                sun_view: false, cal: Default::default(), task: Default::default(), bubble: None,
                list: ListView { counts: (0, 0), remind_before: 15, now: 0, draft: "", editing: false, edit_item: None, caret: false, scroll: 0, note_pos: 0.0 },
                focus: &idle_focus, health: HealthView { h: &health, now: 0, minute_of_day: 0, settings: None },
            };
            let capture = || -> Vec<u8> {
                let screen = GetDC(None);
                let mem = CreateCompatibleDC(Some(screen));
                let shot = CreateCompatibleBitmap(screen, w, h);
                let old = SelectObject(mem, shot.into());
                let _ = BitBlt(mem, 0, 0, w, h, Some(screen), 0, 0, SRCCOPY | CAPTUREBLT);
                let mut info = BITMAPINFO::default();
                info.bmiHeader = BITMAPINFOHEADER { biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, biCompression: 0, ..Default::default() };
                let mut buf = vec![0u8; (w * h * 4) as usize];
                GetDIBits(mem, shot, 0, h as u32, Some(buf.as_mut_ptr() as *mut _), &mut info, DIB_RGB_COLORS);
                SelectObject(mem, old);
                let _ = DeleteObject(shot.into());
                let _ = DeleteDC(mem);
                ReleaseDC(None, screen);
                buf
            };
            let row = ph as i32 - 14;
            for (name, brush) in [("stripes", stripes), ("white", HBRUSH(GetStockObject(WHITE_BRUSH).0))] {
                let class = if name == "stripes" { w!("GlassProbeStripes") } else { w!("GlassProbeWhite") };
                RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(probe_proc), lpszClassName: class, hbrBackground: brush, ..Default::default() });
                let back = CreateWindowExW(WS_EX_TOPMOST | WS_EX_NOACTIVATE, class, w!("back"), WS_POPUP | WS_VISIBLE, 0, 0, w, h, None, None, None, None).unwrap();
                pump(400);
                let glass = CreateWindowExW(WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOPMOST | WS_EX_NOACTIVATE, w!("STATIC"), w!("GlassProbe"), WS_POPUP | WS_VISIBLE, 0, 0, w, h, None, None, None, None).unwrap();
                let mut renderer = Renderer::new().unwrap();
                for _ in 0..40 {
                    renderer.present(glass, 0, 0, w, h, 1.0, &view).unwrap();
                    pump(30);
                }
                let shot = capture();
                let pick = |y: i32| -> Vec<i32> { (232..264).map(|x| shot[((y * w + x) * 4 + 1) as usize] as i32).collect() };
                let (inside, outside) = (pick(row), pick(h - 10));
                println!("PROBE {name} inside min/max={}/{} outside min/max={}/{}", inside.iter().min().unwrap(), inside.iter().max().unwrap(), outside.iter().min().unwrap(), outside.iter().max().unwrap());
                let _ = DestroyWindow(glass);
                pump(100);
                let _ = DestroyWindow(back);
                pump(100);
            }
        }
    }

    #[test]
    fn the_hover_zone_of_the_page_dots_reaches_the_outermost_dots() {
        for scale in [1.0, 1.5] {
            let (cx, ph) = (400.0, 200.0);
            let zone = dots_zone(cx, scale, ph);
            let half = dots_width() / 2.0 * scale;
            assert!(zone.left <= cx - half && zone.right >= cx + half, "zone {}..{} must cover the dots {}..{}", zone.left, zone.right, cx - half, cx + half);
        }
    }

    #[test]
    fn the_sun_chip_sits_beside_the_unit_capsule_and_the_x_without_touching_them() {
        let list = page_buttons(300.0, 1.0, Page::Weather, 1, 0, None, false);
        let rect_of = |b: Button| list.iter().find(|(x, _)| *x == b).map(|(_, r)| *r).unwrap();
        let (sun, c, f, off) = (rect_of(Button::SunToggle), rect_of(Button::Unit(weather::Unit::C)), rect_of(Button::Unit(weather::Unit::F)), rect_of(Button::CityOff));
        assert!(sun.right < c.left && f.right < off.left, "left of the capsule, which is left of the x");
        assert!((sun.top - c.top).abs() < 0.01 && (sun.bottom - c.bottom).abs() < 0.01, "level with the unit chips");
        let (x, y) = ((sun.left + sun.right) / 2.0, (sun.top + sun.bottom) / 2.0);
        assert_eq!(hit_button(300.0, 1.0, x, y, None, Page::Weather, 1, 0, None, false), Some(Button::SunToggle));
        assert!(page_buttons(300.0, 1.0, Page::Weather, 0, 0, None, false).iter().all(|(b, _)| *b != Button::SunToggle), "no chip before there is a city");
    }

    #[test]
    fn the_city_search_row_exists_only_while_there_is_no_city() {
        let has_input = |rows| page_buttons(300.0, 1.0, Page::Weather, rows, 0, None, false).iter().any(|(b, _)| *b == Button::ListInput);
        assert!(has_input(0), "no city yet: the row to type one");
        assert!(!has_input(1), "a city is shown: the row would sit under its name");
    }

    #[test]
    fn the_window_follows_the_bottom_of_banners_as_they_grow_and_settle() {
        unsafe {
            use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let (w, h) = (900i32, 330i32);
            let hwnd = CreateWindowExW(WS_EX_NOREDIRECTIONBITMAP, w!("STATIC"), w!("Banner bottom"), WS_POPUP, 0, 0, w, h, None, None, None, None).unwrap();
            let (wx, health, idle_focus) = (weather::State::default(), Health::default(), Focus::default());
            macro_rules! view { ($h:expr) => { View { mode: Mode::Alert, size: [420.0, $h, 24.0], time: "20:49", date: "T2, 26/10",
                battery: None, banner: None, music: None, live: false, robot: None, phase: 0.0, banner_age: 0.0, lyrics: false, hovered: None, page: Page::Todo,
                morph: None, todos: &[], notes: &[], weather: &wx, page_age: 9.0, chart_age: 9.0, unit: weather::Unit::C, sun_view: false, cal: Default::default(), task: Default::default(), bubble: None,
                list: ListView { counts: (0, 0), remind_before: 15, now: 0, draft: "", editing: false, edit_item: None, caret: false, scroll: 0, note_pos: 0.0 },
                focus: &idle_focus, health: HealthView { h: &health, now: 0, minute_of_day: 0, settings: None } } }; }
            let panel_bottom = |r: &Renderer| (0..h as usize).rev().find(|&y| r.grabbed[(y * w as usize + w as usize / 2) * 4 + 3] >= 250).map_or(0, |y| y as i32 + 1);
            let sizes = [notch::alert_size(0)[1], notch::alert_size(1)[1], notch::alert_size(2)[1], notch::alert_size(4)[1], notch::alert_size_choice(1)[1], notch::alert_size_choice(3)[1]];
            let mut renderer = Renderer::new().unwrap();
            renderer.grab = true;
            renderer.glass = false;
            for height in sizes {
                renderer.set_moving(true);
                renderer.present(hwnd, 0, 0, w, h, 1.0, &view!(height)).unwrap();
                let drawn = panel_bottom(&renderer);
                assert!(renderer.placed.3 >= drawn, "growing to {height}: window ends at {} but the panel reaches {drawn}", renderer.placed.3);
                renderer.set_moving(false);
                for _ in 0..2 {
                    renderer.present(hwnd, 0, 0, w, h, 1.0, &view!(height)).unwrap();
                }
                let drawn = panel_bottom(&renderer);
                let shadow_end = (0..h as usize).rev().find(|&y| renderer.grabbed[(y * w as usize + w as usize / 2) * 4 + 3] > 0).map_or(0, |y| y as i32 + 1);
                let (below, ends) = (renderer.placed.3 - drawn, renderer.placed.3);
                assert!(below >= 0, "settled at {height}: window ends at {ends} but the panel reaches {drawn}");
                assert!(ends >= shadow_end, "settled at {height}: window ends at {ends} and cuts the shadow that reaches {shadow_end}");
                assert!(below <= 16, "settled at {height}: {below} px of empty window below the panel");
                assert_eq!(renderer.region.3, ends, "the window and its region end together");
            }
            DestroyWindow(hwnd).unwrap();
        }
    }

    #[test]
    fn the_square_in_the_row_of_page_icons_glides_between_cells_while_the_page_changes() {
        unsafe {
            use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let (w, h) = (900i32, 300i32);
            let hwnd = CreateWindowExW(WS_EX_NOREDIRECTIONBITMAP, w!("STATIC"), w!("Nav glide"), WS_POPUP, 0, 0, w, h, None, None, None, None).unwrap();
            let (wx, health, idle_focus) = (weather::State::default(), Health::default(), Focus::default());
            let ph = panel_size(Page::Todo)[1];
            set_nav_open(true);
            macro_rules! view { ($morph:expr) => { View { mode: Mode::Expanded, size: [480.0, ph + NAV_EXTRA, 28.0], time: "20:49", date: "T2, 26/10",
                battery: None, banner: None, music: None, live: false, robot: None, phase: 0.0, banner_age: 0.0, lyrics: false, hovered: None, page: Page::Todo,
                morph: $morph, todos: &[], notes: &[], weather: &wx, page_age: 9.0, chart_age: 9.0, unit: weather::Unit::C, sun_view: false, cal: Default::default(), task: Default::default(), bubble: None,
                list: ListView { counts: (0, 0), remind_before: 15, now: 0, draft: "", editing: false, edit_item: None, caret: false, scroll: 0, note_pos: 0.0 },
                focus: &idle_focus, health: HealthView { h: &health, now: 0, minute_of_day: 0, settings: None } } }; }
            let cells = nav_cells(450.0, 1.0, ph);
            let (from, to) = (cells.iter().find(|(p, _)| *p == Page::Music).unwrap().1, cells.iter().find(|(p, _)| *p == Page::Todo).unwrap().1);
            let (gx, gy) = (((from.right + to.left) / 2.0) as usize, ((from.top + from.bottom) / 2.0) as usize);
            let lit_in_gap = |t: Option<f32>| {
                let mut renderer = Renderer::new().unwrap();
                renderer.grab = true;
                for _ in 0..4 {
                    renderer.present(hwnd, 0, 0, w, h, 1.0, &view!(t.map(|t| PageMorph::start(None, Page::Music, Page::Todo, 1).at(t)))).unwrap();
                }
                let px = &renderer.grabbed[(gy * w as usize + gx) * 4..][..4];
                px[3] > 0 && px[0].max(px[1]).max(px[2]) > 20
            };
            assert!(!lit_in_gap(None), "resting: the square is on its own cell");
            assert!(!lit_in_gap(Some(0.0)), "just starting: still on the old cell");
            assert!(lit_in_gap(Some(0.5)), "half way: the square is passing through the gap");
            assert!(!lit_in_gap(Some(1.0)), "arrived: on the new cell");
            set_nav_open(false);
            DestroyWindow(hwnd).unwrap();
        }
    }

    #[test]
    fn the_weather_credit_gives_way_to_the_row_of_page_icons() {
        unsafe {
            use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let (w, h) = (900i32, 300i32);
            let hwnd = CreateWindowExW(WS_EX_NOREDIRECTIONBITMAP, w!("STATIC"), w!("Credit"), WS_POPUP, 0, 0, w, h, None, None, None, None).unwrap();
            let (health, idle_focus) = (Health::default(), Focus::default());
            let ph = panel_size(Page::Weather)[1];
            let state = |updated: Option<u64>| weather::State {
                place: Some(weather::Place { name: "Hà Nội".into(), lat: 21.0, lon: 105.8 }),
                now: Some(weather::Now { temp: 29.0, feels: 31.0, humidity: 77.0, wind: 6.0, sky: weather::Sky::Clear, day: true }),
                updated, ..weather::State::default() };
            macro_rules! view { ($wx:expr, $h:expr) => { View { mode: Mode::Expanded, size: [480.0, $h, 28.0], time: "08:14", date: "T5, 05/11",
                battery: None, banner: None, music: None, live: false, robot: None, phase: 0.0, banner_age: 0.0, lyrics: false, hovered: None, page: Page::Weather,
                morph: None, todos: &[], notes: &[], weather: $wx, page_age: 9.0, chart_age: 9.0, unit: weather::Unit::C, sun_view: false, cal: Default::default(), task: Default::default(), bubble: None,
                list: ListView { counts: (0, 0), remind_before: 15, now: 0, draft: "", editing: false, edit_item: None, caret: false, scroll: 0, note_pos: 0.0 },
                focus: &idle_focus, health: HealthView { h: &health, now: 0, minute_of_day: 0, settings: None } } }; }
            let frame = |open: bool, wx: &weather::State| {
                set_nav_open(open);
                let mut renderer = Renderer::new().unwrap();
                renderer.grab = true;
                renderer.glass = false;
                for _ in 0..4 {
                    renderer.present(hwnd, 0, 0, w, h, 1.0, &view!(wx, if open { ph + NAV_EXTRA } else { ph })).unwrap();
                }
                renderer.grabbed.clone()
            };
            let (with, without) = (state(Some(202611050813)), state(None));
            assert!(frame(true, &with) == frame(true, &without), "the credit text lies under the page icons");
            assert!(frame(false, &with) != frame(false, &without), "the credit shows when the row is closed");
            set_nav_open(false);
            DestroyWindow(hwnd).unwrap();
        }
    }

    #[test]
    fn at_sunset_the_blue_path_is_still_there_when_the_sun_has_just_set_and_gone_for_a_view_opened_at_night() {
        unsafe {
            use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let (w, h) = (900i32, 300i32);
            let hwnd = CreateWindowExW(WS_EX_NOREDIRECTIONBITMAP, w!("STATIC"), w!("Sunset"), WS_POPUP, 0, 0, w, h, None, None, None, None).unwrap();
            let (health, idle_focus) = (Health::default(), Focus::default());
            let ph = panel_size(Page::Weather)[1];
            let wx = weather::State {
                place: Some(weather::Place { name: "Hà Nội".into(), lat: 21.0, lon: 105.8 }),
                now: Some(weather::Now { temp: 29.0, feels: 31.0, humidity: 77.0, wind: 6.0, sky: weather::Sky::Clear, day: true }),
                sun: Some(weather::Sun { rise: 342, set: 1068 }), ..weather::State::default() };
            macro_rules! view { ($minute:expr) => { View { mode: Mode::Expanded, size: [480.0, ph, 28.0], time: "17:48", date: "T5, 05/11",
                battery: None, banner: None, music: None, live: false, robot: None, phase: 0.0, banner_age: 0.0, lyrics: false, hovered: None, page: Page::Weather,
                morph: None, todos: &[], notes: &[], weather: &wx, page_age: 9.0, chart_age: 9.0, unit: weather::Unit::C, sun_view: true, cal: Default::default(), task: Default::default(), bubble: None,
                list: ListView { counts: (0, 0), remind_before: 15, now: 0, draft: "", editing: false, edit_item: None, caret: false, scroll: 0, note_pos: 0.0 },
                focus: &idle_focus, health: HealthView { h: &health, now: 0, minute_of_day: $minute, settings: None } } }; }
            let blue = |r: &Renderer| r.grabbed.chunks(4).enumerate().filter(|(i, p)| {
                let (x, y) = (i % w as usize, i / w as usize);
                (88..140).contains(&y) && (330..620).contains(&x) && p[3] > 0 && p[0] > p[2] / 2 + 60 && p[0] > 120 && p[1] < p[0]
            }).count();
            let present = |r: &mut Renderer, minute: u32| { for _ in 0..3 { r.present(hwnd, 0, 0, w, h, 1.0, &view!(minute)).unwrap(); } };
            let mut watched = Renderer::new().unwrap();
            watched.grab = true;
            present(&mut watched, 1000);
            let by_day = blue(&watched);
            present(&mut watched, 1100);
            let just_set = blue(&watched);
            drop(watched);
            let mut late = Renderer::new().unwrap();
            late.grab = true;
            present(&mut late, 1100);
            let at_night = blue(&late);
            assert!(by_day > 0, "by day the path is lit");
            assert!(just_set > at_night, "the lit path lingers just after the sunset that was watched: {just_set} vs {at_night}");
            DestroyWindow(hwnd).unwrap();
        }
    }

    #[test]
    fn the_radar_runs_on_its_own_only_while_the_weather_page_is_open_and_a_column_is_now() {
        unsafe {
            use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let (w, h) = (900i32, 300i32);
            let hwnd = CreateWindowExW(WS_EX_NOREDIRECTIONBITMAP, w!("STATIC"), w!("Radar"), WS_POPUP, 0, 0, w, h, None, None, None, None).unwrap();
            let (health, idle_focus) = (Health::default(), Focus::default());
            let ph = panel_size(Page::Weather)[1];
            let hours: Vec<weather::Hour> = (0..24).map(|i| weather::Hour { hour: ((2 + i) % 24) as u8, temp: 25.0, rain: 0, wind: 5.0, sky: weather::Sky::Clear, day: true }).collect();
            let wx = weather::State {
                place: Some(weather::Place { name: "Hà Nội".into(), lat: 21.0, lon: 105.8 }),
                now: Some(weather::Now { temp: 29.0, feels: 31.0, humidity: 77.0, wind: 6.0, sky: weather::Sky::Clear, day: true }),
                hours, ..weather::State::default() };
            macro_rules! view { ($mode:expr, $size:expr, $page:expr, $minute:expr) => { View { mode: $mode, size: $size, time: "14:00", date: "T5, 05/11",
                battery: None, banner: None, music: None, live: false, robot: None, phase: 0.0, banner_age: 0.0, lyrics: false, hovered: None, page: $page,
                morph: None, todos: &[], notes: &[], weather: &wx, page_age: 9.0, chart_age: 9.0, unit: weather::Unit::C, sun_view: false, cal: Default::default(), task: Default::default(), bubble: None,
                list: ListView { counts: (0, 0), remind_before: 15, now: 0, draft: "", editing: false, edit_item: None, caret: false, scroll: 0, note_pos: 0.0 },
                focus: &idle_focus, health: HealthView { h: &health, now: 0, minute_of_day: $minute, settings: None } } }; }
            let busy = |mode: Mode, size: [f32; 3], page: Page, minute: u32| {
                let mut r = Renderer::new().unwrap();
                let mut last = true;
                for _ in 0..8 {
                    last = r.present(hwnd, 0, 0, w, h, 1.0, &view!(mode, size, page, minute)).unwrap();
                }
                (last, r.halos_live())
            };
            assert_eq!(busy(Mode::Expanded, [480.0, ph, 28.0], Page::Weather, 14 * 60), (false, true), "the open page stands still, only the radar keeps going");
            assert_eq!(busy(Mode::Expanded, [480.0, ph, 28.0], Page::Weather, 20 * 60), (false, false), "no column is now: nothing to ping");
            assert_eq!(busy(Mode::Expanded, [480.0, ph, 28.0], Page::Todo, 14 * 60), (false, false), "another page: still");
            assert_eq!(busy(Mode::Collapsed, [150.0, 30.0, 14.0], Page::Weather, 14 * 60), (false, false), "in the pill: still");
            DestroyWindow(hwnd).unwrap();
        }
    }

    #[test]
    fn a_radar_frame_repaints_only_the_ping_over_the_kept_page_and_matches_a_full_frame() {
        unsafe {
            use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let (w, h) = (900i32, 300i32);
            let hwnd = CreateWindowExW(WS_EX_NOREDIRECTIONBITMAP, w!("STATIC"), w!("Halo"), WS_POPUP, 0, 0, w, h, None, None, None, None).unwrap();
            let (health, idle_focus) = (Health::default(), Focus::default());
            let ph = panel_size(Page::Weather)[1];
            let hours: Vec<weather::Hour> = (0..24).map(|i| weather::Hour { hour: ((12 + i) % 24) as u8, temp: 20.0 + (i % 5) as f32, rain: 0, wind: 5.0, sky: weather::Sky::Clear, day: true }).collect();
            let wx = weather::State {
                place: Some(weather::Place { name: "Hà Nội".into(), lat: 21.0, lon: 105.8 }),
                now: Some(weather::Now { temp: 29.0, feels: 31.0, humidity: 77.0, wind: 6.0, sky: weather::Sky::Clear, day: true }),
                sun: Some(weather::Sun { rise: 342, set: 1068 }),
                hours, ..weather::State::default() };
            macro_rules! view { ($sun:expr, $minute:expr) => { View { mode: Mode::Expanded, size: [480.0, ph, 28.0], time: "14:00", date: "T5, 05/11",
                battery: None, banner: None, music: None, live: false, robot: None, phase: 0.0, banner_age: 0.0, lyrics: false, hovered: None, page: Page::Weather,
                morph: None, todos: &[], notes: &[], weather: &wx, page_age: 5.0, chart_age: 5.0, unit: weather::Unit::C, sun_view: $sun, cal: Default::default(), task: Default::default(), bubble: None,
                list: ListView { counts: (0, 0), remind_before: 15, now: 0, draft: "", editing: false, edit_item: None, caret: false, scroll: 0, note_pos: 0.0 },
                focus: &idle_focus, health: HealthView { h: &health, now: 0, minute_of_day: $minute, settings: None } } }; }
            for (sun, minute, what) in [(false, 14 * 60, "the curve dot"), (true, 14 * 60, "the sun"), (true, 22 * 60, "the moon")] {
                let mut r = Renderer::new().unwrap();
                r.grab = true;
                r.glass = false;
                for _ in 0..4 {
                    r.present(hwnd, 0, 0, w, h, 1.0, &view!(sun, minute)).unwrap();
                }
                let full = r.grabbed.clone();
                let taken = r.halo_taken().expect("the ping is kept for its own frames");
                let live: Vec<(f32, f32)> = r.halos.borrow().iter().filter(|h| h.halo.strength > 0.0).map(|h| h.halo.at).collect();
                assert_eq!(live.len(), 1, "{what}: only the spot of the present time blinks");
                let layer = r.surface.as_ref().unwrap().halo_layer.as_ref().expect("the ping has its own layer");
                assert!(layer.size.0 < 120 && layer.size.1 < 120 && layer.at.0 > 0 && layer.at.1 >= 0, "{what}: a small layer just around the dot on the curve: {:?} at {:?}", layer.size, layer.at);
                assert!(r.halo_frame_at(taken).unwrap(), "{what}: a radar frame is drawn");
                assert!(r.grabbed == full, "{what}: the kept page with the ping on top is the full frame, pixel for pixel");
                assert!(r.halo_frame_at(taken + std::time::Duration::from_millis(300)).unwrap());
                assert!(r.grabbed != full, "{what}: the ping still moves");
                for k in 1..=5 {
                    r.halo_frame_at(taken + std::time::Duration::from_millis(40 * k)).unwrap();
                }
                r.halo_frame_at(taken).unwrap();
                assert!(r.grabbed == full, "{what}: later ping frames still match the full frame");
                let changed = r.grabbed.chunks(4).zip(full.chunks(4)).filter(|(a, b)| a != b).count();
                assert!(changed < 2000, "{what}: only the ping changes, {changed} pixels");
                let seen = r.sun_seen.get();
                drop(r);
                let mut d2d = Renderer::new().unwrap();
                d2d.grab = true;
                d2d.glass = false;
                d2d.inline_halos = true;
                d2d.sun_seen.set(seen);
                for _ in 0..4 {
                    d2d.present(hwnd, 0, 0, w, h, 1.0, &view!(sun, minute)).unwrap();
                }
                let drift = |a: &[u8], b: &[u8]| a.iter().zip(b).map(|(x, y)| x.abs_diff(*y)).max().unwrap_or(0);
                let edge: Vec<u8> = full.chunks(4).zip(d2d.grabbed.chunks(4)).map(|(a, b)| drift(a, b)).filter(|d| *d > 0).collect();
                let worst = edge.iter().copied().max().unwrap_or(0);
                assert!(edge.len() < 400 && worst < 64, "{what}: drawn on the GPU it looks as Direct2D drew it: {} pixels differ, worst {worst}", edge.len());
            }
            DestroyWindow(hwnd).unwrap();
        }
    }

    #[test]
    fn arriving_on_weather_draws_the_chart_in_while_its_icon_stands_still() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let (w, h) = (900i32, 300i32);
            let hwnd = CreateWindowExW(WS_EX_NOREDIRECTIONBITMAP, w!("STATIC"), w!("Chart"), WS_POPUP, 0, 0, w, h, None, None, None, None).unwrap();
            let (health, idle_focus) = (Health::default(), Focus::default());
            let hours: Vec<weather::Hour> = (0..24).map(|i| weather::Hour { hour: ((12 + i) % 24) as u8, temp: 20.0 + (i % 5) as f32, rain: 0, wind: 5.0, sky: weather::Sky::Clear, day: true }).collect();
            let wx = weather::State {
                place: Some(weather::Place { name: "Hà Nội".into(), lat: 21.0, lon: 105.8 }),
                now: Some(weather::Now { temp: 29.0, feels: 31.0, humidity: 77.0, wind: 6.0, sky: weather::Sky::Clear, day: true }),
                sun: Some(weather::Sun { rise: 342, set: 1068 }),
                hours, ..weather::State::default() };
            let view = |sun_view: bool, chart_age: f32| View { mode: Mode::Expanded, size: [480.0, panel_size(Page::Weather)[1], 28.0], time: "14:00", date: "T5, 05/11",
                battery: None, banner: None, music: None, live: false, robot: None, phase: 0.0, banner_age: 0.0, lyrics: false, hovered: None, page: Page::Weather,
                morph: None, todos: &[], notes: &[], weather: &wx, page_age: 9.0, chart_age, unit: weather::Unit::C, sun_view, cal: Default::default(), task: Default::default(), bubble: None,
                list: ListView { counts: (0, 0), remind_before: 15, now: 0, draft: "", editing: false, edit_item: None, caret: false, scroll: 0, note_pos: 0.0 },
                focus: &idle_focus, health: HealthView { h: &health, now: 0, minute_of_day: 14 * 60, settings: None } };
            for sun in [false, true] {
                let mut r = Renderer::new().unwrap();
                r.grab = true;
                r.glass = false;
                let mut busy = true;
                for _ in 0..4 {
                    busy = r.present(hwnd, 0, 0, w, h, 1.0, &view(sun, 9.0)).unwrap();
                }
                assert!(!busy, "sun {sun}: a drawn chart asks for no more frames");
                let drawn = r.grabbed.clone();
                assert!(r.present(hwnd, 0, 0, w, h, 1.0, &view(sun, 0.2)).unwrap(), "sun {sun}: the frames keep coming while the chart draws in");
                let changed: Vec<usize> = r.grabbed.chunks(4).zip(drawn.chunks(4)).enumerate().filter(|(_, (a, b))| a != b).map(|(i, _)| i % w as usize).collect();
                let left = (w as usize - 480) / 2;
                assert!(changed.len() > 200, "sun {sun}: the chart is only partly drawn: {}", changed.len());
                assert!(changed.iter().all(|x| *x > left + 140), "sun {sun}: the weather icon and the temperature stay as they are");
            }
            DestroyWindow(hwnd).unwrap();
        }
    }

    #[test]
    fn a_new_backdrop_repaints_only_the_glass_layer_and_matches_a_full_frame() {
        unsafe {
            use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let (w, h) = (900i32, 300i32);
            let hwnd = CreateWindowExW(WS_EX_NOREDIRECTIONBITMAP, w!("STATIC"), w!("Probe"), WS_POPUP, 0, 0, w, h, None, None, None, None).unwrap();
            let (health, idle_focus) = (Health::default(), Focus::default());
            let ph = panel_size(Page::Weather)[1];
            let hours: Vec<weather::Hour> = (0..24).map(|i| weather::Hour { hour: ((12 + i) % 24) as u8, temp: 20.0 + (i % 5) as f32, rain: 0, wind: 5.0, sky: weather::Sky::Clear, day: true }).collect();
            let wx = weather::State { place: Some(weather::Place { name: "Hà Nội".into(), lat: 21.0, lon: 105.8 }),
                now: Some(weather::Now { temp: 29.0, feels: 31.0, humidity: 77.0, wind: 6.0, sky: weather::Sky::Clear, day: true }), hours, ..weather::State::default() };
            let view = View { mode: Mode::Expanded, size: [480.0, ph, 28.0], time: "14:00", date: "T5, 05/11",
                battery: None, banner: None, music: None, live: false, robot: None, phase: 0.0, banner_age: 0.0, lyrics: false, hovered: None, page: Page::Weather,
                morph: None, todos: &[], notes: &[], weather: &wx, page_age: 5.0, chart_age: 5.0, unit: weather::Unit::C, sun_view: false, cal: Default::default(), task: Default::default(), bubble: None,
                list: ListView { counts: (0, 0), remind_before: 15, now: 0, draft: "", editing: false, edit_item: None, caret: false, scroll: 0, note_pos: 0.0 },
                focus: &idle_focus, health: HealthView { h: &health, now: 0, minute_of_day: 14 * 60, settings: None } };
            let backdrop = |blue: u8| -> Vec<u8> { (0..(w * h) as usize).flat_map(|i| { let (x, y) = (i % w as usize, i / w as usize); [(x * 255 / w as usize) as u8, (y * 255 / h as usize) as u8, blue, 255u8] }).collect() };
            let mut r = Renderer::new().unwrap();
            r.grab = true;
            r.glass_style = notch::GlassStyle::Liquid;
            r.inline_halos = true;
            let mut pass = liquid::LiquidPass::new(&r.d3d).unwrap();
            pass.hold_backdrop(&r.d3d, w as u32, h as u32, &backdrop(120)).unwrap();
            r.liquid = Some(pass);
            for _ in 0..60 {
                r.present(hwnd, 0, 0, w, h, 1.0, &view).unwrap();
                std::thread::sleep(std::time::Duration::from_millis(16));
            }
            assert!(r.liquid_drawn, "the liquid pass drew the glass");
            let page = r.read_back(&r.surface.as_ref().unwrap().swap).unwrap();
            let before = r.grabbed.clone();
            r.liquid.as_mut().unwrap().hold_backdrop(&r.d3d, w as u32, h as u32, &backdrop(200)).unwrap();
            assert!(r.glass_frame().unwrap(), "a new backdrop is shown by the glass layer alone");
            assert!(r.read_back(&r.surface.as_ref().unwrap().swap).unwrap() == page, "the page layer is left as it was");
            let glass_only = r.grabbed.clone();
            assert!(glass_only != before, "the glass follows the new backdrop");
            r.present(hwnd, 0, 0, w, h, 1.0, &view).unwrap();
            assert!(r.grabbed == glass_only, "a glass-only frame looks the same as a full frame");
            DestroyWindow(hwnd).unwrap();
        }
    }

    #[test]
    fn the_thin_shadow_around_closed_liquid_glass_is_never_cut_by_the_window() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let (w, h) = (640i32, 120i32);
            let white = vec![255u8; (w * h * 4) as usize];
            let (wx, health, focus) = (weather::State::default(), Health::default(), Focus::default());
            for (style, s) in [(notch::Style::Ears, 1.0f32), (notch::Style::Ears, 1.5), (notch::Style::Pill, 1.0), (notch::Style::Pill, 1.5)] {
                for bubble in [None, Some(Bubble { kind: BubbleKind::Focus, t: 1.0, size: 1.0, age: 9.0 })] {
                    let hwnd = CreateWindowExW(WS_EX_NOREDIRECTIONBITMAP, w!("STATIC"), w!("Rim shadow"), WS_POPUP, 0, 0, w, h, None, None, None, None).unwrap();
                    let mut r = Renderer::new().unwrap();
                    r.grab = true;
                    r.style = style;
                    r.theme = notch::Theme::Light;
                    r.glass_style = notch::GlassStyle::Liquid;
                    let mut pass = liquid::LiquidPass::new(&r.d3d).unwrap();
                    pass.hold_backdrop(&r.d3d, w as u32, h as u32, &white).unwrap();
                    r.liquid = Some(pass);
                    let v = View { mode: Mode::Collapsed, size: target(Mode::Collapsed, false), time: "14:00", date: "T5, 05/11",
                        battery: None, banner: None, music: None, live: false, robot: None, phase: 0.0, banner_age: 9.0, lyrics: false, hovered: None, page: Page::Todo,
                        morph: None, todos: &[], notes: &[], weather: &wx, page_age: 9.0, chart_age: 9.0, unit: weather::Unit::C, sun_view: false, cal: Default::default(), task: Default::default(), bubble,
                        list: ListView { counts: (0, 0), remind_before: 15, now: 0, draft: "", editing: false, edit_item: None, caret: false, scroll: 0, note_pos: 0.0 },
                        focus: &focus, health: HealthView { h: &health, now: 0, minute_of_day: 0, settings: None } };
                    for _ in 0..3 {
                        r.present(hwnd, 0, 0, w, h, s, &v).unwrap();
                    }
                    assert!(r.liquid_drawn);
                    let lit: Vec<(i32, i32, u8)> = (0..w * h).map(|i| (i % w, i / w, r.grabbed[i as usize * 4 + 3])).filter(|p| p.2 > 0).collect();
                    let (left, _, right, bottom) = r.region;
                    let cut = lit.iter().find(|p| p.0 < left || p.0 >= right || p.1 >= bottom);
                    let what = format!("{style:?} at {s}, bubble {}", bubble.is_some());
                    assert!(cut.is_none(), "{what}: {cut:?} is drawn outside {:?}", r.region);
                    let below: Vec<u8> = lit.iter().filter(|p| p.0 == w / 2 && p.2 < 200).map(|p| p.2).collect();
                    assert!(below.iter().any(|a| (20..=66).contains(a)), "{what}: a faint shadow lies under the notch: {below:?}");
                    drop(r);
                    DestroyWindow(hwnd).unwrap();
                }
            }
        }
    }

    #[test]
    fn the_glass_thickens_with_an_open_page_only() {
        let open = target(Mode::Expanded, false)[1];
        assert_eq!(glass_thickness(Owner::Panel, open), 1.0, "a fully open page has the thickest glass");
        assert_eq!(glass_thickness(Owner::Panel, open + 15.0), 1.0, "no thicker when the page grows for the page bar");
        assert_eq!(glass_thickness(Owner::Panel, target(Mode::Collapsed, false)[1]), 0.0, "back to the notch's own glass once closed");
        assert_eq!(glass_thickness(Owner::Pill, 34.0), 0.0);
        assert_eq!(glass_thickness(Owner::Banner, 139.0), 0.0, "banners keep the notch's glass");
        assert!((60..186).all(|h| glass_thickness(Owner::Panel, h as f32) <= glass_thickness(Owner::Panel, h as f32 + 1.0)));
    }

    #[test]
    fn a_page_stays_inside_the_notch_while_it_opens_and_keeps_its_chart_while_it_closes() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let (w, h) = (530i32, 210i32);
            let (health, focus) = (Health::default(), Focus::default());
            let hours: Vec<weather::Hour> = (0..24).map(|i| weather::Hour { hour: ((12 + i) % 24) as u8, temp: 20.0 + (i % 5) as f32, rain: 0, wind: 5.0, sky: weather::Sky::Clear, day: true }).collect();
            let wx = weather::State { place: Some(weather::Place { name: "Hà Nội".into(), lat: 21.0, lon: 105.8 }),
                now: Some(weather::Now { temp: 29.0, feels: 31.0, humidity: 77.0, wind: 6.0, sky: weather::Sky::Clear, day: true }), hours, ..weather::State::default() };
            let view = |mode: Mode, height: f32| View { mode, size: [480.0, height, 28.0], time: "14:00", date: "T5, 05/11",
                battery: None, banner: None, music: None, live: false, robot: None, phase: 0.0, banner_age: 9.0, lyrics: false, hovered: None, page: Page::Weather,
                morph: None, todos: &[], notes: &[], weather: &wx, page_age: 9.0, chart_age: 9.0, unit: weather::Unit::C, sun_view: false, cal: Default::default(), task: Default::default(), bubble: None,
                list: ListView { counts: (0, 0), remind_before: 15, now: 0, draft: "", editing: false, edit_item: None, caret: false, scroll: 0, note_pos: 0.0 },
                focus: &focus, health: HealthView { h: &health, now: 0, minute_of_day: 14 * 60, settings: None } };
            for style in [notch::Style::Ears, notch::Style::Pill] {
                let hwnd = CreateWindowExW(WS_EX_NOREDIRECTIONBITMAP, w!("STATIC"), w!("Page edge"), WS_POPUP, 0, 0, w, h, None, None, None, None).unwrap();
                let mut r = Renderer::new().unwrap();
                r.grab = true;
                r.glass = false;
                r.style = style;
                r.inline_halos = true;
                r.present(hwnd, 0, 0, w, h, 1.0, &view(Mode::Expanded, 140.0)).unwrap();
                let edge = (style.gap_at(140.0).round() as usize + 141) * w as usize * 4;
                assert!(r.grabbed[edge..].chunks(4).all(|p| p[0].max(p[1]).max(p[2]) == 0), "{style:?}: no text below the notch while it opens");
                let opening = r.grabbed.clone();
                r.present(hwnd, 0, 0, w, h, 1.0, &view(Mode::Collapsed, 140.0)).unwrap();
                assert!(r.grabbed == opening, "{style:?}: the closing page shows all it showed while open");
                drop(r);
                DestroyWindow(hwnd).unwrap();
            }
        }
    }

    #[test]
    fn a_bubble_ring_has_its_own_layer_spins_without_frames_and_matches_a_full_frame() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let (w, h) = (530i32, 210i32);
            let hwnd = CreateWindowExW(WS_EX_NOREDIRECTIONBITMAP, w!("STATIC"), w!("Bubble ring"), WS_POPUP, 0, 0, w, h, None, None, None, None).unwrap();
            let (wx, health, focus) = (weather::State::default(), Health::default(), Focus::default());
            let view = |kind: BubbleKind| View { mode: Mode::Collapsed, size: target(Mode::Collapsed, false), time: "12:00", date: "30/10",
                battery: None, banner: None, music: None, live: false, robot: None, phase: 0.0, banner_age: 9.0,
                lyrics: false, hovered: None, page: Page::Notify, morph: None, todos: &[], notes: &[],
                weather: &wx, page_age: 9.0, chart_age: 9.0, unit: weather::Unit::C, sun_view: false, cal: Default::default(), task: Default::default(),
                bubble: Some(Bubble { kind, t: 1.0, size: 1.0, age: 3.0 }),
                list: ListView { counts: (0, 0), remind_before: 15, now: 0, draft: "", editing: false, edit_item: None, caret: false, scroll: 0, note_pos: 0.0 },
                focus: &focus, health: HealthView { h: &health, now: 0, minute_of_day: 0, settings: None } };
            for glass in [false, true] {
                let mut r = Renderer::new().unwrap();
                r.grab = true;
                r.glass = glass;
                let mut busy = true;
                for _ in 0..3 {
                    busy = r.present(hwnd, 0, 0, w, h, 1.0, &view(BubbleKind::Task(None, ICON_WALK))).unwrap();
                }
                assert!(!busy, "glass {glass}: the spinner needs no frames of ours");
                let layer = r.surface.as_ref().unwrap().ring_layer.as_ref().expect("the ring has its own layer");
                assert!(layer.spin.is_some() && layer.size.0 < 60 && layer.size.1 < 60, "glass {glass}: a small layer turned by Windows: {:?}", layer.size);
                for _ in 0..2 {
                    r.present(hwnd, 0, 0, w, h, 1.0, &view(BubbleKind::LocalSend(0.6))).unwrap();
                }
                assert!(r.surface.as_ref().unwrap().ring_layer.as_ref().is_some_and(|l| l.spin.is_none()), "glass {glass}: a progress ring stands still");
                assert!(r.ring_frame(0.9).unwrap(), "glass {glass}: the ring moves on by itself");
                let ring_only = r.grabbed.clone();
                r.present(hwnd, 0, 0, w, h, 1.0, &view(BubbleKind::LocalSend(0.9))).unwrap();
                assert!(r.grabbed == ring_only, "glass {glass}: a ring-only frame equals a full frame");
                drop(r);
            }
            DestroyWindow(hwnd).unwrap();
        }
    }

    #[test]
    fn closed_page_does_not_queue_icons() {
        let mut renderer = Renderer::new().unwrap();
        renderer.prefetch_icon("PuwNotch.ClosedPageTest");
        assert!(renderer.icon_loader.pending.is_empty(), "a closed page must not start loading icons");
    }

    #[test]
    fn page_work_stops_in_pill_mini_banner_and_fullscreen() {
        for mode in [Mode::Collapsed, Mode::Mini, Mode::Peek, Mode::PeekMini, Mode::Alert, Mode::Hidden] {
            assert_eq!(visible_page(mode, false, Page::Notify), None);
        }
        assert_eq!(visible_page(Mode::Expanded, true, Page::Music), None);
        assert_eq!(visible_page(Mode::Expanded, false, Page::Music), Some(Page::Music));
        assert_eq!(visible_page(Mode::Expanded, false, Page::Notify), Some(Page::Notify));
    }

    #[test]
    fn icons_load_on_open_and_banner_images_still_load_when_closed() {
        let mut renderer = Renderer::new().unwrap();
        renderer.set_page_open(true);
        renderer.prefetch_icon("PuwNotch.OpenPageTest");
        assert!(renderer.icon_loader.pending.contains("PuwNotch.OpenPageTest"));
        renderer.set_page_open(false);
        renderer.prefetch_icon("PuwNotch.ClosedPageTest");
        assert!(!renderer.icon_loader.pending.contains("PuwNotch.ClosedPageTest"));
        renderer.prefetch_icon("img:PuwNotch.MissingBannerImage");
        assert!(renderer.icon_loader.pending.contains("img:PuwNotch.MissingBannerImage"));
    }

    #[test]
    fn a_banner_asks_for_its_apps_icon_even_with_the_notifications_page_closed() {
        let mut renderer = Renderer::new().unwrap();
        renderer.set_page_open(false);
        assert!(renderer.banner_icon("PuwNotch.BannerIconTest").is_none(), "nothing until the loader answers");
        assert!(renderer.icon_loader.pending.contains("now:PuwNotch.BannerIconTest"));
        let loader = IconLoader::start();
        loader.ask.send("now:PuwNotch.BannerIconTest".into()).unwrap();
        let result = loader.got.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
        assert!(!result.deferred);
        assert_eq!(result.id, "now:PuwNotch.BannerIconTest");
    }

    #[test]
    fn icon_worker_defers_queued_page_work_after_close() {
        let loader = IconLoader::start();
        loader.ask.send("PuwNotch.CancelledIcon".into()).unwrap();
        let result = loader.got.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
        assert!(result.deferred && result.pixels.is_none());
        assert_eq!(result.id, "PuwNotch.CancelledIcon");
    }

    #[test]
    fn pending_icons_do_not_keep_frames_alive_and_closed_pages_do_not_prepare_music() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let hwnd = CreateWindowExW(WS_EX_NOREDIRECTIONBITMAP, w!("STATIC"), w!("Page lifecycle test"), WS_POPUP,
                0, 0, 530, 210, None, None, None, None).unwrap();
            let mut renderer = Renderer::new().unwrap();
            renderer.icon_loader.pending.insert("PuwNotch.HungIcon".into());
            let track = Track { art_key: 7, ..Track::default() };
            let note = Note { app: "Test".into(), id: "PuwNotch.NewIcon".into(), title: "Test".into(), body: String::new(), at: 0, open: None };
            let mut view = View { mode: Mode::Collapsed, size: target(Mode::Collapsed, false), time: "12:00", date: "30/10",
                battery: None, banner: None, music: Some(&track), live: false, robot: None, phase: 0.0, banner_age: 9.0,
                lyrics: false, hovered: None, page: Page::Notify, morph: None, todos: &[], notes: std::slice::from_ref(&note),
                weather: &weather::State::default(), page_age: 9.0, chart_age: 9.0, unit: weather::Unit::C, sun_view: false, cal: Default::default(), task: Default::default(), bubble: None,
                list: ListView { counts: (0, 0), remind_before: 15, now: 0, draft: "", editing: false, edit_item: None, caret: false, scroll: 0, note_pos: 0.0 },
                focus: &Focus::default(), health: HealthView { h: &Health::default(), now: 0, minute_of_day: 0, settings: None } };
            for mode in [Mode::Collapsed, Mode::Mini] {
                view.mode = mode;
                view.size = target(mode, false);
                assert!(!renderer.present(hwnd, 0, 0, 530, 210, 1.0, &view).unwrap(), "closed page must settle even with an unfinished icon");
                assert!(!renderer.icon_loader.pending.contains(&note.id));
                assert!(renderer.cover.is_none(), "closed page must not decode a cover");
            }
            view.mode = Mode::Expanded;
            view.size = target(Mode::Expanded, false);
            assert!(!renderer.present(hwnd, 0, 0, 530, 210, 1.0, &view).unwrap(), "open page also waits for icons by message, not VSync");
            assert!(renderer.icon_loader.pending.contains(&note.id));
            view.page = Page::Music;
            renderer.present(hwnd, 0, 0, 530, 210, 1.0, &view).unwrap();
            assert!(renderer.cover.is_some(), "opening Music prepares its cover cache");
            let next = Track { art_key: 8, playing: true, ..Track::default() };
            view.music = Some(&next);
            view.live = true;
            view.mode = Mode::Collapsed;
            view.size = target(Mode::Collapsed, true);
            renderer.grab = true;
            renderer.present(hwnd, 0, 0, 530, 210, 1.0, &view).unwrap();
            assert_eq!(renderer.cover.as_ref().unwrap().track_key, 8, "the visible pill must discard the previous track's cover");
            let first = renderer.grabbed.clone();
            std::thread::sleep(std::time::Duration::from_millis(30));
            view.phase = 0.4;
            renderer.present(hwnd, 0, 0, 530, 210, 1.0, &view).unwrap();
            assert_ne!(first, renderer.grabbed, "the playing pill's equaliser must move between frames");
            let mut notch = crate::notch::Notch::new(false);
            notch.set_live(true);
            for _ in 0..240 { notch.step(1.0 / 120.0); }
            notch.set_hidden(true);
            view.mode = Mode::Hidden;
            for _ in 0..240 {
                notch.step(1.0 / 120.0);
                if notch.is_hidden() { break; }
                view.size = notch.size();
                renderer.present(hwnd, 0, 0, 530, 210, 1.0, &view).unwrap();
            }
            assert!(notch.is_hidden(), "fullscreen shrink must reach a size where the OS window can hide");
            assert!(!renderer.icon_loader.page_open.load(Ordering::Relaxed));
            DestroyWindow(hwnd).unwrap();
        }
    }

    #[test]
    fn glow_tint_picks_the_strongest_hue_and_greys_out_dull_covers() {
        let px = |b: u8, g: u8, r: u8, a: u8, n: usize| [b, g, r, a].repeat(n);
        assert_eq!(glow_tint(&px(0, 0, 100, 255, 4)), (1.0, 0.0, 0.0), "dark red -> full red");
        assert_eq!(glow_tint(&px(0, 50, 100, 255, 4)), (1.0, 0.5, 0.0), "orange keeps its mix");
        assert_eq!(glow_tint(&px(0, 0, 50, 100, 4)), (1.0, 0.0, 0.0), "premultiplied alpha is undone");
        let mixed = [px(120, 120, 120, 255, 200), px(255, 40, 0, 255, 5)].concat();
        let (r, _, b) = glow_tint(&mixed);
        assert!(b == 1.0 && r < 0.3, "blue, got r={r} b={b}");
        let two = [px(255, 0, 0, 255, 2), px(0, 0, 255, 255, 6)].concat();
        assert_eq!(glow_tint(&two), (1.0, 0.0, 0.0));
        for dull in [px(10, 10, 10, 255, 256), px(128, 128, 128, 255, 256), px(255, 255, 255, 255, 256), px(0, 0, 0, 0, 256), Vec::new()] {
            assert_eq!(glow_tint(&dull), GLOW_NEUTRAL);
        }
    }

    #[test]
    fn app_initial_skips_symbols_and_uppercases() {
        assert_eq!(app_initial("zalo"), "Z");
        assert_eq!(app_initial("  (Telegram)"), "T");
        assert_eq!(app_initial("ép"), "É");
        assert_eq!(app_initial("..."), "?");
        assert_eq!(app_initial(""), "?");
    }

    #[test]
    fn app_tint_is_stable_and_white_text_readable() {
        assert_eq!(app_tint("Zalo"), app_tint("zalo"));
        for hue in 0..360 {
            let (r, g, b) = hue_tint(hue as f32);
            let ratio = 1.05 / (luminance(r, g, b) + 0.05);
            assert!(ratio >= 4.5, "hue {hue}: white on tile is only {ratio:.2}:1");
        }
    }

    #[test]
    fn glow_keeps_white_controls_readable() {
        for tint in [(1.0, 1.0, 0.0), (1.0, 1.0, 1.0), (0.0, 1.0, 1.0), (0.0, 1.0, 0.0), (1.0, 0.2, 0.2), (0.2, 0.4, 1.0)] {
            let (r, g, b) = dim_to_lum(tint, GLOW_MAX_LUM);
            let ratio = 1.05 / (luminance(r, g, b) + 0.05);
            assert!(ratio >= 4.5, "{tint:?}: white on the glow is only {ratio:.2}:1");
            assert!(r.max(g).max(b) > 0.2, "{tint:?}: glow went black");
        }
    }

    #[test]
    fn cover_shadow_ends_above_the_page_clip() {
        let bottom = COVER_TOP + COVER + COVER_SHADOW_DROP + COVER_SHADOW_PAD;
        assert!(bottom <= dots_y(186.0) - 3.0, "shadow ends at {bottom}, clipped at {}", dots_y(186.0) - 3.0);
    }

    #[test]
    fn lyrics_fit_inside_the_page_clip() {
        let right = target(Mode::Expanded, false)[0] - SIDE + 2.0 * LYRIC_GAP + LYRIC_W;
        assert!(right + 4.0 <= panel_w(true) - LYRIC_CLIP, "{right} vs {}", panel_w(true) - LYRIC_CLIP);
    }

    #[test]
    fn soft_text_moves_from_grey_to_tinted_white_with_the_level() {
        let red = (1.0, 0.0, 0.0);
        assert_eq!(soft_text(red, 0.0, 0.6, 1.0).r, 0.6, "no glow: plain grey");
        let c = soft_text(red, 1.0, 0.6, 1.0);
        assert!(c.r > c.g && c.g >= 0.8, "full glow: light, leaning towards red");
        let half = soft_text(red, 0.5, 0.6, 1.0);
        assert!(half.g > 0.6 && half.g < c.g, "in between while fading");
    }

    #[test]
    fn shadow_fades_out_smoothly() {
        let layers: Vec<f32> = (1..=SHADOW_STEPS).map(shadow_layer_alpha).collect();
        let total: f32 = layers.iter().sum();
        assert!((total - SHADOW_ALPHA).abs() < 1e-5, "edge darkness is SHADOW_ALPHA, got {total}");
        assert!(layers.windows(2).all(|w| w[0] > w[1] && w[1] > 0.0), "each wider stroke adds less: {layers:?}");
    }

    #[test]
    fn square_crop_is_the_centred_largest_square() {
        assert_eq!(square_crop(300, 300), (0, 0, 300));
        assert_eq!(square_crop(640, 360), (140, 0, 360));
        assert_eq!(square_crop(300, 301), (0, 0, 300));
        assert_eq!(square_crop(100, 400), (0, 150, 100));
    }

    #[test]
    fn glow_step_fades_in_slides_between_covers_and_settles() {
        let (red, blue) = ((1.0, 0.0, 0.0), (0.0, 0.0, 1.0));
        let (c, l, busy) = glow_step(GLOW_NEUTRAL, 0.0, Some(red), 0.016);
        assert_eq!(c, red);
        assert!(l > 0.0 && l < 0.3 && busy);
        let (mut c, mut l, mut busy) = (red, l, true);
        for _ in 0..120 { (c, l, busy) = glow_step(c, l, Some(red), 0.016); }
        assert_eq!((c, l, busy), (red, 1.0, false));
        let (c2, l2, busy2) = glow_step(red, 1.0, Some(blue), 0.016);
        assert!(busy2 && l2 == 1.0 && c2.0 < 1.0 && c2.0 > 0.8 && c2.2 > 0.0 && c2.2 < 0.2, "{c2:?}");
        let (c3, l3, busy3) = glow_step(red, 1.0, None, 0.016);
        assert!(c3 == red && l3 < 1.0 && l3 > 0.8 && busy3);
        let (mut l, mut busy) = (1.0, true);
        for _ in 0..200 { (_, l, busy) = glow_step(red, l, None, 0.016); }
        assert_eq!((l, busy), (0.0, false));
    }

    #[test]
    #[ignore = "uses native Direct2D/WIC; run explicitly for delayed cover loading"]
    fn cover_reloads_when_art_arrives_after_track() {
        unsafe {
            use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let mut renderer = Renderer::new().unwrap();
            let mut track = Track { art_key: 1, ..Default::default() };
            assert!(renderer.cover(&track, 120, 20).is_none());
            let mut bmp = Vec::from(&b"BM"[..]);
            bmp.extend_from_slice(&58u32.to_le_bytes()); bmp.extend_from_slice(&[0; 4]);
            bmp.extend_from_slice(&54u32.to_le_bytes()); bmp.extend_from_slice(&40u32.to_le_bytes());
            bmp.extend_from_slice(&1i32.to_le_bytes()); bmp.extend_from_slice(&1i32.to_le_bytes());
            bmp.extend_from_slice(&1u16.to_le_bytes()); bmp.extend_from_slice(&32u16.to_le_bytes());
            bmp.extend_from_slice(&[0; 24]); bmp.extend_from_slice(&[0, 0, 255, 255]);
            assert_eq!(bmp.len(), 58);
            track.art = Some(std::sync::Arc::new(bmp));
            assert!(renderer.cover(&track, 120, 20).is_some(), "late cover data must invalidate the cached empty image");
            assert!(renderer.cover_fade.as_ref().is_some_and(|f| f.from.is_none()), "late art fades in over the note");
            assert!(renderer.cover(&track, 140, 20).is_some());
            assert!(renderer.cover_fade.is_none());
            assert!(renderer.cover(&track, 120, 20).is_some());
        }
    }

    #[test]
    fn seek_and_icon_hit_areas_follow_dpi_and_capabilities() {
        let track = Track { duration_ms: 120_000, can_seek: true, can_toggle: true, can_previous: true, can_next: true,
            lyrics: Arc::new(vec![(0, "la la".into())]), ..Default::default() };
        for scale in [1.0, 1.5, 2.0] {
            let cx = 265.0 * scale;
            let [(_, shuffle), (_, prev), (_, play), (_, next), (_, repeat), (_, seek), (_, lyr)] = buttons(cx, scale, false);
            let mid = |r: D2D_RECT_F| ((r.left + r.right) / 2.0, (r.top + r.bottom) / 2.0);
            assert_eq!(seek_at(cx, scale, seek.left - 100.0, track.duration_ms, false), 0);
            assert_eq!(seek_at(cx, scale, seek.right + 100.0, track.duration_ms, false), 120_000);
            assert_eq!(seek_at(cx, scale, (seek.left + seek.right) / 2.0, track.duration_ms, false), 60_000);
            let (px, py) = mid(play);
            assert_eq!(hit_button(cx, scale, px, py, Some(&track), Page::Music, 0, 0, None, false), Some(Button::PlayPause));
            assert_eq!(hit_button(cx, scale, mid(prev).0, mid(prev).1, Some(&track), Page::Music, 0, 0, None, false), Some(Button::Previous));
            assert_eq!(hit_button(cx, scale, mid(next).0, mid(next).1, Some(&track), Page::Music, 0, 0, None, false), Some(Button::Next));
            assert_eq!(hit_button(cx, scale, mid(seek).0, mid(seek).1, Some(&track), Page::Music, 0, 0, None, false), Some(Button::Seek));
            assert_eq!(hit_button(cx, scale, mid(lyr).0, mid(lyr).1, Some(&track), Page::Music, 0, 0, None, false), Some(Button::Lyrics));
            assert_eq!(hit_button(cx, scale, px, py, None, Page::Music, 0, 0, None, false), None);
            assert!(buttons(cx, scale, false).iter().all(|(_, r)| r.bottom <= dots_y(186.0) * scale));
            let left = cx - 240.0 * scale;
            let cover_right = left + (SIDE + COVER) * scale;
            for r in [shuffle, prev, play, next, repeat, seek, lyr] {
                assert!(r.left > cover_right && r.right <= left + (480.0 - SIDE) * scale, "{r:?}");
            }
            assert!(shuffle.right <= prev.left && prev.right <= play.left && play.right <= next.left && next.right <= repeat.left && repeat.right <= lyr.left, "buttons must not overlap");
            assert_eq!(hit_button(cx, scale, mid(shuffle).0, mid(shuffle).1, Some(&track), Page::Music, 0, 0, None, false), None);
            let both = Track { can_shuffle: true, can_repeat: true, ..track.clone() };
            assert_eq!(hit_button(cx, scale, mid(shuffle).0, mid(shuffle).1, Some(&both), Page::Music, 0, 0, None, false), Some(Button::Shuffle));
            assert_eq!(hit_button(cx, scale, mid(repeat).0, mid(repeat).1, Some(&both), Page::Music, 0, 0, None, false), Some(Button::Repeat));
            assert!(seek.bottom <= prev.top.min(play.top).min(lyr.top), "bar above the buttons");
            let bare = Track { lyrics: Arc::new(Vec::new()), ..track.clone() };
            assert_eq!(hit_button(cx, scale, mid(lyr).0, mid(lyr).1, Some(&bare), Page::Music, 0, 0, None, false), None);
        }
    }

    #[test]
    fn clear_all_sits_in_the_left_column_and_the_rows_fit_the_panel() {
        let ph = panel_size(Page::Notify)[1];
        assert!(CLEAR_W <= NOTE_X && CLEAR_Y + CLEAR_H <= dots_y(ph) - 3.0, "Clear all stays in the left column, above the dots");
        assert!(NOTE_Y + NOTE_H * NOTE_ROWS as f32 <= dots_y(ph) - 3.0, "the rows end inside the pages' clip");
        for scale in [1.0, 1.5] {
            let cx = 265.0 * scale;
            let (x, y) = (cx + (-240.0 + SIDE + CLEAR_W / 2.0) * scale, (CLEAR_Y + CLEAR_H / 2.0) * scale);
            assert_eq!(hit_button(cx, scale, x, y, None, Page::Notify, 2, 0, None, false), Some(Button::NotesClear));
            assert_eq!(hit_button(cx, scale, x, y, None, Page::Notify, 0, 0, None, false), None, "nothing to clear: no button");
        }
    }

    #[test]
    fn with_the_lyrics_open_the_player_keeps_its_place_in_the_left_part() {
        let track = Track { duration_ms: 120_000, can_seek: true, can_toggle: true, can_previous: true, can_next: true,
            lyrics: Arc::new(vec![(0, "la la".into())]), ..Default::default() };
        for scale in [1.0, 1.5] {
            let cx = 400.0 * scale;
            let (narrow, wide) = (buttons(cx, scale, false), buttons(cx, scale, true));
            let shift = LYRICS_EXTRA_W / 2.0 * scale;
            for ((b, n), (_, w)) in narrow.iter().zip(wide.iter()) {
                assert!((n.left - shift - w.left).abs() < 0.01 && (n.right - shift - w.right).abs() < 0.01 && n.top == w.top, "{b:?}: moves left by half the extra width");
            }
            let (_, play) = wide[2];
            let (px, py) = ((play.left + play.right) / 2.0, (play.top + play.bottom) / 2.0);
            assert_eq!(hit_button(cx, scale, px, py, Some(&track), Page::Music, 0, 0, None, true), Some(Button::PlayPause));
            assert_ne!(hit_button(cx, scale, px, py, Some(&track), Page::Music, 0, 0, None, false), Some(Button::PlayPause), "the old place is no longer the button");
            let has_arrows = |wide| page_buttons(cx, scale, Page::Music, 0, 0, None, wide).iter().any(|(b, _)| matches!(b, Button::PagePrev | Button::PageNext));
            assert!(!has_arrows(true));
            assert!(has_arrows(false));
        }
    }

    #[test]
    #[ignore = "writes a Direct2D preview of the lyrics view for visual review"]
    fn lyrics_preview() {
        unsafe {
            use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let (w, h) = (820, 210);
            let hwnd = CreateWindowExW(WS_EX_NOREDIRECTIONBITMAP, w!("STATIC"), w!("Lyrics preview"), WS_POPUP, 0, 0, w, h, None, None, None, None).unwrap();
            let lines = [
                (0, "Lời mẫu cho ảnh xem trước"), (6_000, "Lời lấy từ LRCLIB và chạy theo đúng thời gian của bài đang phát trên máy"),
                (12_000, "Dòng đang hát sáng lên ở giữa"), (18_000, "Dòng dài tự xuống dòng cho vừa khung lời bên phải, không bị cắt mất chữ"),
                (24_000, "Bấm nút lời để mở hoặc đóng khung này"), (30_000, "Tua bài thì lời nhảy theo"),
                (36_000, "Hết lời thì khung tự trống"), (42_000, "Dòng mẫu cuối cùng"),
            ];
            let track = Track { title: "Bài hát mẫu".into(), artist: "Nghệ sĩ mẫu".into(), duration_ms: 210_000, position_ms: 14_000, playing: true,
                can_toggle: true, can_next: true, can_previous: true, can_seek: true,
                lyrics: Arc::new(lines.iter().map(|(t, s)| (*t as u64, s.to_string())).collect()),
                art: preview_cover(), art_key: 1, ..Default::default() };
            let mut size = target(Mode::Expanded, false);
            size[0] += LYRICS_EXTRA_W;
            let view = View { mode: Mode::Expanded, size, time: "23:16", date: "T7, 24/10", battery: Some(Battery { percent: 70, charging: true, saver: false }),
                banner: None, music: Some(&track), live: true, robot: None, phase: 0.0, banner_age: 0.0, lyrics: true, hovered: None, page: Page::Music,
                morph: None, todos: &[], notes: &[], weather: &weather::State::default(), page_age: 0.0, chart_age: 0.0, unit: weather::Unit::C, sun_view: false, cal: Default::default(), task: Default::default(), bubble: None,
                list: ListView { counts: (0, 0), remind_before: 15, now: 0, draft: "", editing: false, edit_item: None, caret: false, scroll: 0, note_pos: 0.0 },
                focus: &Focus::default(), health: HealthView { h: &Health::default(), now: 0, minute_of_day: 0, settings: None } };
            let mut renderer = Renderer::new().unwrap();
            renderer.grab = true;
            renderer.glass = false;
            let frames = std::env::var("PUW_PREVIEW_FRAMES").ok().and_then(|f| f.parse().ok()).unwrap_or(120);
            for _ in 0..(if track.art.is_some() { frames } else { 1 }) {
                renderer.present(hwnd, 0, 0, w, h, 1.0, &view).unwrap();
                std::thread::sleep(std::time::Duration::from_millis(25));
            }
            let pixels = &renderer.grabbed[..];
            let mut bytes = Vec::new(); bytes.extend_from_slice(b"BM");
            bytes.extend_from_slice(&(54u32 + pixels.len() as u32).to_le_bytes()); bytes.extend_from_slice(&[0; 4]);
            bytes.extend_from_slice(&54u32.to_le_bytes()); bytes.extend_from_slice(&40u32.to_le_bytes());
            bytes.extend_from_slice(&w.to_le_bytes()); bytes.extend_from_slice(&(-h).to_le_bytes());
            bytes.extend_from_slice(&1u16.to_le_bytes()); bytes.extend_from_slice(&32u16.to_le_bytes());
            bytes.extend_from_slice(&[0; 24]); bytes.extend_from_slice(pixels);
            std::fs::write(std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/lyrics-preview.bmp"), bytes).unwrap();
            DestroyWindow(hwnd).unwrap();
        }
    }

    #[test]
    #[ignore = "benchmark: prints the time one Music-page frame takes"]
    fn perf_music_page() {
        unsafe {
            use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let (w, h) = (820, 210);
            let hwnd = CreateWindowExW(WS_EX_NOREDIRECTIONBITMAP, w!("STATIC"), w!("perf"), WS_POPUP, 0, 0, w, h, None, None, None, None).unwrap();
            let track = Track { title: "Bản nhạc đang phát".into(), artist: "YouTube / foobar2000".into(),
                duration_ms: 210_000, position_ms: 14_000, playing: true, can_toggle: true, can_next: true,
                can_previous: true, can_seek: true,
                art: preview_cover(), art_key: 1,
                lyrics: Arc::new(vec![(0, "la la".into())]), ..Default::default() };
            let mut size = target(Mode::Expanded, false);
            size[0] += LYRICS_EXTRA_W;
            let view = View { mode: Mode::Expanded, size, time: "23:16", date: "T7, 24/10",
                battery: Some(Battery { percent: 70, charging: true, saver: false }), banner: None, music: Some(&track),
                live: true, robot: None, phase: 0.0, banner_age: 0.0, lyrics: true, hovered: None, page: Page::Music,
                morph: None, todos: &[], notes: &[], weather: &weather::State::default(), page_age: 0.0, chart_age: 0.0, unit: weather::Unit::C, sun_view: false, cal: Default::default(), task: Default::default(), bubble: None,
                list: ListView { counts: (0, 0), remind_before: 15, now: 0, draft: "", editing: false, edit_item: None, caret: false, scroll: 0, note_pos: 0.0 },
                focus: &Focus::default(), health: HealthView { h: &Health::default(), now: 0, minute_of_day: 0, settings: None } };
            let mut renderer = Renderer::new().unwrap();
            for _ in 0..400 {
                renderer.present(hwnd, 0, 0, w, h, 1.0, &view).unwrap();
            }
            let n = 400;
            let mut ms: Vec<f64> = Vec::with_capacity(n);
            for _ in 0..n {
                let t = std::time::Instant::now();
                renderer.present(hwnd, 0, 0, w, h, 1.0, &view).unwrap();
                ms.push(t.elapsed().as_secs_f64() * 1000.0);
            }
            ms.sort_by(|a, b| a.partial_cmp(b).unwrap());
            println!("present: median {:.3} ms | p90 {:.3} ms | mean {:.3} ms | min {:.3} ms",
                ms[n / 2], ms[n * 9 / 10], ms.iter().sum::<f64>() / n as f64, ms[0]);
            DestroyWindow(hwnd).unwrap();
        }
    }

    #[test]
    #[ignore = "writes target/task-preview.bmp: the Task page empty and with late, today, upcoming and done tasks"]
    fn task_preview() {
        crate::i18n::preview_lang();
        use crate::task::{Repeat, Task, Tasks, SLOT_BOOT};
        unsafe {
            use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let (w, h) = (530i32, 210i32);
            let hwnd = CreateWindowExW(WS_EX_NOREDIRECTIONBITMAP, w!("STATIC"), w!("Task preview"), WS_POPUP, 0, 0, w, h, None, None, None, None).unwrap();
            let now = 202611131000;
            let task = |title: &str, repeat: Repeat, due: u64, done: Vec<u32>, finished: bool| Task { title: title.into(), repeat, day: (due / 10_000 % 100) as u32, due, slots: SLOT_BOOT, snooze: 30, done, nag_at: None, told: 0, finished, due_fired: false };
            let mut full = Tasks::default();
            full.items = vec![
                task("Báo cáo thuế quý", Repeat::Quarterly, 202611110900, vec![], false),
                task("Họp tuần với phòng kế toán và khách hàng", Repeat::Weekly, 202611131100, vec![20261106], false),
                task("Gửi lương tháng", Repeat::Monthly, 202611150900, vec![], false),
                task("Đóng BHXH", Repeat::Once, 202611120900, vec![20261112], true),
                task("Gia hạn tên miền", Repeat::Once, 202611250900, vec![], false),
            ];
            let empty = Tasks::default();
            let frames = [(&empty, None, ""), (&full, None, ""), (&full, Some(Card::TaskEdit), ""), (&full, Some(Card::TaskEdit), "Nộp tờ khai VAT"), (&full, Some(Card::TaskDate), "")];
            let mut renderer = Renderer::new().unwrap();
            renderer.grab = true;
            renderer.glass = false;
            let mut sheet = Vec::new();
            for (tasks, settings, typed) in frames {
                let view = View { mode: Mode::Expanded, size: target(Mode::Expanded, false), time: "10:00", date: "T6, 13/11", battery: Some(Battery { percent: 82, charging: false, saver: false }),
                    banner: None, music: None, live: false, robot: None, phase: 0.0, banner_age: 0.0, lyrics: false, hovered: None, page: Page::Task,
                    morph: None, todos: &[], notes: &[], weather: &weather::State::default(), page_age: 9.0, chart_age: 9.0, unit: weather::Unit::C, sun_view: false, cal: Default::default(),
                    task: TaskView { tasks: Some(tasks), now, sel: Some(if settings == Some(Card::TaskDate) { 2 } else { 0 }), pick: (settings == Some(Card::TaskDate)).then_some((2026, 11)) }, bubble: None,
                    list: ListView { counts: (0, 0), remind_before: 15, now, draft: typed, editing: !typed.is_empty(), edit_item: None, caret: true, scroll: 0, note_pos: 0.0 },
                    focus: &Focus::default(), health: HealthView { h: &Health::default(), now: 0, minute_of_day: 0, settings } };
                for _ in 0..3 {
                    renderer.present(hwnd, 0, 0, w, h, 1.0, &view).unwrap();
                }
                sheet.extend_from_slice(&renderer.grabbed[..]);
            }
            let sh = h * frames.len() as i32;
            let mut bytes = Vec::new(); bytes.extend_from_slice(b"BM");
            bytes.extend_from_slice(&(54u32 + sheet.len() as u32).to_le_bytes()); bytes.extend_from_slice(&[0; 4]);
            bytes.extend_from_slice(&54u32.to_le_bytes()); bytes.extend_from_slice(&40u32.to_le_bytes());
            bytes.extend_from_slice(&w.to_le_bytes()); bytes.extend_from_slice(&(-sh).to_le_bytes());
            bytes.extend_from_slice(&1u16.to_le_bytes()); bytes.extend_from_slice(&32u16.to_le_bytes());
            bytes.extend_from_slice(&[0; 24]); bytes.extend_from_slice(&sheet);
            std::fs::write(std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/task-preview.bmp"), bytes).unwrap();
            DestroyWindow(hwnd).unwrap();
        }
    }

    #[test]
    #[ignore = "writes target/alert-preview.bmp: the centre reminder for one late task, one due today, and a list of six"]
    fn alert_preview() {
        crate::i18n::preview_lang();
        use crate::task::{Repeat, Task, Tasks};
        unsafe {
            use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let (w, h) = (560i32, 420i32);
            let hwnd = CreateWindowExW(WS_EX_NOREDIRECTIONBITMAP, w!("STATIC"), w!("Alert preview"), WS_POPUP, 0, 0, w, h, None, None, None, None).unwrap();
            let now = 202611131200;
            let task = |title: &str, due: u64, told: u32| Task { title: title.into(), repeat: Repeat::Once, day: 1, due, slots: crate::task::SLOT_BOOT, snooze: 30, done: vec![], nag_at: None, told, finished: false, due_fired: false };
            let mut t = Tasks::default();
            t.items = vec![
                task("Báo cáo thuế quý 4", 202611110900, 3),
                task("Họp tuần với phòng kế toán", 202611131600, 1),
                task("Gửi lương tháng", 202611150900, 2),
                task("Gia hạn tên miền", 202611180900, 1),
                task("Nộp BHXH", 202611190900, 1),
                task("Đặt lịch bảo dưỡng xe", 202611200900, 1),
            ];
            let frames: Vec<Vec<usize>> = vec![vec![0], vec![1], vec![0, 1, 2], vec![0, 1, 2, 3, 4, 5]];
            let mut renderer = Renderer::new().unwrap();
            renderer.grab = true;
            renderer.glass = false;
            let mut sheet = Vec::new();
            for shown in &frames {
                let rows = crate::task_alert::alert_rows(&t, shown, now);
                let view = alert::AlertView { rows: &rows, appear: 1.0, hovered: None, locked: false };
                renderer.present_alert(hwnd, w, h, 1.0, &view).unwrap();
                sheet.extend_from_slice(&renderer.grabbed[..]);
            }
            let sh = h * frames.len() as i32;
            let mut bytes = Vec::new(); bytes.extend_from_slice(b"BM");
            bytes.extend_from_slice(&(54u32 + sheet.len() as u32).to_le_bytes()); bytes.extend_from_slice(&[0; 4]);
            bytes.extend_from_slice(&54u32.to_le_bytes()); bytes.extend_from_slice(&40u32.to_le_bytes());
            bytes.extend_from_slice(&w.to_le_bytes()); bytes.extend_from_slice(&(-sh).to_le_bytes());
            bytes.extend_from_slice(&1u16.to_le_bytes()); bytes.extend_from_slice(&32u16.to_le_bytes());
            bytes.extend_from_slice(&[0; 24]); bytes.extend_from_slice(&sheet);
            std::fs::write(std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/alert-preview.bmp"), bytes).unwrap();
            DestroyWindow(hwnd).unwrap();
        }
    }

    #[test]
    #[ignore = "writes target/todo-preview.bmp: the Tasks page empty, with tasks of every kind, and while typing"]
    fn todo_preview() {
        crate::i18n::preview_lang();
        use crate::todo::{stamp, Item};
        unsafe {
            use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let (w, h) = (530i32, 210i32);
            let hwnd = CreateWindowExW(WS_EX_NOREDIRECTIONBITMAP, w!("STATIC"), w!("Todo preview"), WS_POPUP, 0, 0, w, h, None, None, None, None).unwrap();
            let now = stamp(20261029, 2, 5);
            let item = |text: &str, done: bool, at: Option<u64>| Item { text: text.into(), done: done.then_some(20261029), at, told_soon: false, told_now: false };
            let tasks = vec![
                item("Nộp báo cáo tuần", false, Some(stamp(20261028, 9, 0))),
                item("Uống thuốc", false, Some(stamp(20261029, 2, 15))),
                item("Họp nhóm dự án", false, Some(stamp(20261029, 21, 0))),
                item("Mua sữa và trứng", false, None),
                item("Khám răng", false, Some(stamp(20261030, 9, 0))),
                item("Gọi cho khách hàng", true, None),
            ];
            let frames: Vec<(Vec<Item>, (usize, usize), &str)> = vec![(vec![], (0, 0), ""), (tasks.clone(), (3, 1), ""), (tasks, (3, 1), "Họp 20:00 mai")];
            let mut renderer = Renderer::new().unwrap();
            renderer.grab = true;
            renderer.glass = false;
            let mut sheet = Vec::new();
            for (items, counts, typed) in &frames {
                let view = View { mode: Mode::Expanded, size: target(Mode::Expanded, false), time: "02:05", date: "T5, 29/10", battery: Some(Battery { percent: 76, charging: false, saver: false }),
                    banner: None, music: None, live: false, robot: None, phase: 0.0, banner_age: 0.0, lyrics: false, hovered: None, page: Page::Todo,
                    morph: None, todos: items, notes: &[], weather: &weather::State::default(), page_age: 9.0, chart_age: 9.0, unit: weather::Unit::C, sun_view: false, cal: Default::default(), task: Default::default(), bubble: None,
                    list: ListView { counts: *counts, remind_before: 15, now, draft: typed, editing: !typed.is_empty(), edit_item: None, caret: true, scroll: 0, note_pos: 0.0 },
                    focus: &Focus::default(), health: HealthView { h: &Health::default(), now: 0, minute_of_day: 0, settings: None } };
                for _ in 0..3 {
                    renderer.present(hwnd, 0, 0, w, h, 1.0, &view).unwrap();
                }
                sheet.extend_from_slice(&renderer.grabbed[..]);
            }
            let sh = h * frames.len() as i32;
            let mut bytes = Vec::new(); bytes.extend_from_slice(b"BM");
            bytes.extend_from_slice(&(54u32 + sheet.len() as u32).to_le_bytes()); bytes.extend_from_slice(&[0; 4]);
            bytes.extend_from_slice(&54u32.to_le_bytes()); bytes.extend_from_slice(&40u32.to_le_bytes());
            bytes.extend_from_slice(&w.to_le_bytes()); bytes.extend_from_slice(&(-sh).to_le_bytes());
            bytes.extend_from_slice(&1u16.to_le_bytes()); bytes.extend_from_slice(&32u16.to_le_bytes());
            bytes.extend_from_slice(&[0; 24]); bytes.extend_from_slice(&sheet);
            std::fs::write(std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/todo-preview.bmp"), bytes).unwrap();
            DestroyWindow(hwnd).unwrap();
        }
    }

    #[test]
    #[ignore = "writes target/weather-preview.bmp: the pill (plain and with music) and the Weather page in each sky"]
    fn weather_preview() {
        use weather::{Now, Place, Sky, State};
        unsafe {
            use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let (w, h) = (530i32, 210i32);
            let hwnd = CreateWindowExW(WS_EX_NOREDIRECTIONBITMAP, w!("STATIC"), w!("Weather preview"), WS_POPUP, 0, 0, w, h, None, None, None, None).unwrap();
            let track = Track { title: "Bài hát mẫu".into(), artist: "Nghệ sĩ mẫu".into(), duration_ms: 210_000, position_ms: 64_000, playing: true,
                can_toggle: true, can_next: true, can_previous: true, can_seek: true, ..Default::default() };
            let place = Some(Place { name: "Đà Nẵng".into(), lat: 16.0, lon: 108.0 });
            let state = |sky, day, temp: f32| State { place: place.clone(), now: Some(Now { temp, feels: temp + 3.0, humidity: 82.0, wind: 11.0, sky, day }), updated: Some(202610290140), ..State::default() };
            let mut renderer = Renderer::new().unwrap();
            renderer.grab = true;
            renderer.glass = false;
            let mut sheet = Vec::new();
            let frames: Vec<(Mode, bool, Page, State, &str, weather::Unit)> = vec![
                (Mode::Collapsed, false, Page::Music, state(Sky::Clear, true, 31.0), "", weather::Unit::F),
                (Mode::Expanded, false, Page::Weather, state(Sky::Cloudy, true, 28.0), "", weather::Unit::F),
                (Mode::Expanded, false, Page::Weather, State { updated: Some(202610290020), ..state(Sky::Rain, true, 26.0) }, "", weather::Unit::C),
                (Mode::Collapsed, false, Page::Music, state(Sky::PartlyCloudy, true, 29.0), "", weather::Unit::C),
                (Mode::Collapsed, true, Page::Music, state(Sky::Rain, true, 26.0), "", weather::Unit::C),
                (Mode::Expanded, false, Page::Weather, state(Sky::Storm, true, 27.0), "", weather::Unit::C),
                (Mode::Expanded, false, Page::Weather, state(Sky::Clear, false, 24.0), "", weather::Unit::C),
                (Mode::Expanded, false, Page::Weather, State::default(), "Đà Nẵ", weather::Unit::C),
                (Mode::Expanded, false, Page::Weather, State { not_found: Some("Xyz".into()), ..State::default() }, "", weather::Unit::C),
                (Mode::Expanded, false, Page::Weather, state(Sky::PartlyCloudy, true, 30.0), "", weather::Unit::C),
                (Mode::Expanded, false, Page::Weather, state(Sky::PartlyCloudy, false, 25.0), "", weather::Unit::C),
                (Mode::Expanded, false, Page::Weather, state(Sky::Cloudy, true, 28.0), "", weather::Unit::C),
                (Mode::Expanded, false, Page::Weather, state(Sky::Rain, true, 26.0), "", weather::Unit::C),
                (Mode::Expanded, false, Page::Weather, state(Sky::Fog, true, 22.0), "", weather::Unit::C),
                (Mode::Expanded, false, Page::Weather, state(Sky::Snow, true, 1.0), "", weather::Unit::C),
                (Mode::Expanded, false, Page::Weather, state(Sky::Clear, true, 33.0), "", weather::Unit::C),
                (Mode::Expanded, false, Page::Weather, state(Sky::Snow, true, -12.0), "", weather::Unit::C),
                (Mode::Expanded, false, Page::Weather, state(Sky::Clear, false, -89.0), "", weather::Unit::F),
                (Mode::Collapsed, false, Page::Music, state(Sky::Snow, true, -12.0), "", weather::Unit::C),
                (Mode::Collapsed, false, Page::Music, state(Sky::Clear, true, 9.0), "", weather::Unit::C),
                (Mode::Collapsed, false, Page::Music, state(Sky::Snow, true, -26.0), "", weather::Unit::F),
                (Mode::Collapsed, false, Page::Music, state(Sky::Snow, true, -89.0), "", weather::Unit::F),
                (Mode::Collapsed, false, Page::Music, state(Sky::Clear, true, 44.0), "", weather::Unit::F),
                (Mode::Collapsed, true, Page::Music, state(Sky::Snow, true, -26.0), "", weather::Unit::F),
            ];
            let n = frames.len() as i32;
            for (mode, music, page, st, typed, unit) in &frames {
                let view = View { mode: *mode, size: target(*mode, *music), time: "02:05", date: "T5, 29/10", battery: Some(Battery { percent: 76, charging: false, saver: false }),
                    banner: None, music: music.then_some(&track), live: *music, robot: None, phase: 0.0, banner_age: 0.0, lyrics: false, hovered: None, page: *page,
                    morph: None, todos: &[], notes: &[], weather: st, page_age: 9.0, chart_age: 9.0, unit: *unit, sun_view: false, cal: Default::default(), task: Default::default(), bubble: None,
                    list: ListView { counts: (0, 0), remind_before: 15, now: 202610290205, draft: typed, editing: !typed.is_empty(), edit_item: None, caret: true, scroll: 0, note_pos: 0.0 },
                    focus: &Focus::default(), health: HealthView { h: &Health::default(), now: 0, minute_of_day: 0, settings: None } };
                for _ in 0..3 {
                    renderer.present(hwnd, 0, 0, w, h, 1.0, &view).unwrap();
                }
                sheet.extend_from_slice(&renderer.grabbed[..]);
            }
            let sh = h * n;
            let mut bytes = Vec::new(); bytes.extend_from_slice(b"BM");
            bytes.extend_from_slice(&(54u32 + sheet.len() as u32).to_le_bytes()); bytes.extend_from_slice(&[0; 4]);
            bytes.extend_from_slice(&54u32.to_le_bytes()); bytes.extend_from_slice(&40u32.to_le_bytes());
            bytes.extend_from_slice(&w.to_le_bytes()); bytes.extend_from_slice(&(-sh).to_le_bytes());
            bytes.extend_from_slice(&1u16.to_le_bytes()); bytes.extend_from_slice(&32u16.to_le_bytes());
            bytes.extend_from_slice(&[0; 24]); bytes.extend_from_slice(&sheet);
            std::fs::write(std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/weather-preview.bmp"), bytes).unwrap();
            DestroyWindow(hwnd).unwrap();
        }
    }

    #[test]
    fn the_usage_tabs_share_the_content_width_evenly() {
        for mask in [0b111, 0b101, 0b010] {
            set_usage_apps(mask);
            let tabs: Vec<D2D_RECT_F> = page_buttons(410.0, 1.0, Page::Usage, 0, 0, None, false).into_iter().filter(|(b, _)| matches!(b, Button::UsageTab(_))).map(|(_, r)| r).collect();
            set_usage_apps(0b111);
            let (first, last) = (tabs[0], tabs[tabs.len() - 1]);
            assert!((last.right - first.left - (panel_size(Page::Usage)[0] - 2.0 * SIDE)).abs() < 0.01, "row spans the content width");
            assert!(tabs.iter().all(|r| ((r.right - r.left) - (first.right - first.left)).abs() < 0.01), "every tab is as wide as the first");
        }
    }

    #[test]
    fn only_the_apps_found_get_a_tab() {
        let tabs = |mask| {
            set_usage_apps(mask);
            let found: Vec<Button> = page_buttons(410.0, 1.0, Page::Usage, 0, 0, None, false).into_iter().map(|(b, _)| b).filter(|b| matches!(b, Button::UsageTab(_))).collect();
            set_usage_apps(0b111);
            found
        };
        assert_eq!(tabs(0b101), vec![Button::UsageTab(0), Button::UsageTab(2)], "Claude and Antigravity, no Codex");
        assert_eq!(tabs(0b010), vec![Button::UsageTab(1)]);
        assert!(tabs(0).is_empty(), "none of them: no tab");
    }

    #[test]
    fn banner_close_sits_in_the_top_right_corner() {
        let (cx, w) = (410.0, notch::alert_size(1)[0]);
        for (scale, pill) in [(1.0, false), (2.0, false), (1.0, true), (2.0, true)] {
            let b = banner_close(cx * scale, scale, w, pill);
            assert!(b.right <= (cx + w / 2.0) * scale && b.left > cx * scale, "inside the banner's right half");
            assert!(b.top >= 0.0 && b.bottom <= 28.0 * scale, "in the top row, above the title");
            assert!(b.right - b.left >= 20.0 * scale - 0.01, "easy to hit");
        }
    }

    #[test]
    #[ignore = "writes target/banner-preview.bmp: a notification banner (with its x), a Bluetooth battery banner and a charging banner and an approval banner"]
    fn banner_preview() {
        unsafe {
            use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let (w, h) = (500i32, 110i32);
            let hwnd = CreateWindowExW(WS_EX_NOREDIRECTIONBITMAP, w!("STATIC"), w!("Banner preview"), WS_POPUP, 0, 0, w, h, None, None, None, None).unwrap();
            let note = Toast { app: "powershell".into(), title: "Anh Minh".into(), body: "Tối nay 8h họp nhóm nhé, nhớ mang laptop.".into(), level: None, icon: None, image: None, open: Some("powershell".into()), badge: None, choices: Vec::new(), app_id: None, rows: Vec::new() };
            let device = Toast { app: "Bluetooth".into(), title: "UGREEN HiTune Max5c".into(), body: "Đã kết nối".into(), level: None,
                icon: Some(device_icon(crate::connectivity::DeviceKind::Headphones)), image: None, open: None, badge: Some("80%".into()), choices: Vec::new(), app_id: None, rows: Vec::new() };
            let charging = Toast { app: "Pin".into(), title: "Đang sạc".into(), body: "Đã cắm sạc".into(), level: None,
                icon: Some(ICON_PLUG), image: None, open: None, badge: Some("70%".into()), choices: Vec::new(), app_id: None, rows: Vec::new() };
            let mut renderer = Renderer::new().unwrap();
            renderer.grab = true;
            renderer.glass = false;
            let mut sheet = Vec::new();
            let approve = Toast { app: "Claude".into(), title: "Bash".into(), body: "Cho phép chạy list_projects của codebase-memory-mcp để liệt kê các project đã được index trong đồ thị mã nguồn (chỉ đọc, không thay đổi gì)?".into(), level: None, icon: Some(ICON_WARN), image: None, open: None, badge: None, choices: vec!["Đồng ý".into(), "Không đồng ý".into(), "Trong app".into()] , app_id: None, rows: Vec::new() };
            let downloading = Toast { app: "Tải xuống".into(), title: "Đang tải xuống: model.gguf".into(), body: "196.6 MB · 86.5 MB/s".into(), level: None,
                icon: Some(ICON_DOWNLOAD), image: None, open: None, badge: None, choices: Vec::new(), app_id: None, rows: Vec::new() };
            let downloaded = Toast { title: "Tải xuống hoàn tất".into(), body: "model.gguf · 1215.4 MB".into(), icon: Some(ICON_DONE), ..downloading.clone() };
            let deleting = Toast { app: "Tệp".into(), title: "Đang xóa · 42%".into(), body: "42%".into(), level: Some(0.42), icon: Some(ICON_TRASH), ..downloading.clone() };
            let moving = Toast { title: "Đang di chuyển · 42%".into(), icon: Some(ICON_MOVE), ..deleting.clone() };
            let copying = Toast { title: "Đang sao chép · 42%".into(), icon: Some(ICON_COPY), ..deleting.clone() };
            let plus = Toast { title: "Đang sao chép · 42% · +1".into(), icon: Some(ICON_COPY), ..deleting.clone() };
            let built = Toast { app: "Build".into(), title: "Cargo hoàn tất".into(), body: "1m 15s".into(), level: None, icon: Some(ICON_DONE), ..deleting.clone() };
            let failed = Toast { title: "Cargo thất bại".into(), icon: Some(ICON_FAILED), ..built.clone() };
            let banners = [(&note, 1), (&device, 0), (&charging, 0), (&approve, 3), (&downloading, 0), (&downloaded, 0), (&deleting, 0), (&moving, 0), (&copying, 0), (&plus, 0), (&built, 0), (&failed, 0)];
            for (toast, lines) in banners {
            let view = View { mode: Mode::Alert, size: if toast.choices.is_empty() { notch::alert_size(lines) } else { notch::alert_size_choice(lines) }, time: "20:49", date: "T2, 26/10", battery: Some(Battery { percent: 76, charging: true, saver: false }),
                banner: Some(toast), music: None, live: false, robot: None, phase: 0.0, banner_age: 3.0, lyrics: false, hovered: None, page: Page::Music,
                morph: None, todos: &[], notes: &[], weather: &weather::State::default(), page_age: 0.0, chart_age: 0.0, unit: weather::Unit::C, sun_view: false, cal: Default::default(), task: Default::default(), bubble: None,
                list: ListView { counts: (0, 0), remind_before: 15, now: 0, draft: "", editing: false, edit_item: None, caret: false, scroll: 0, note_pos: 0.0 },
                focus: &Focus::default(), health: HealthView { h: &Health::default(), now: 0, minute_of_day: 0, settings: None } };
            renderer.present(hwnd, 0, 0, w, h, 1.0, &view).unwrap();
            std::thread::sleep(std::time::Duration::from_secs_f32(anim::ICON_MORPH_S + 0.05));
            renderer.present(hwnd, 0, 0, w, h, 1.0, &view).unwrap();
            sheet.extend_from_slice(&renderer.grabbed[..]);
            }
            let (pixels, h) = (&sheet[..], h * banners.len() as i32);
            let mut bytes = Vec::new(); bytes.extend_from_slice(b"BM");
            bytes.extend_from_slice(&(54u32 + pixels.len() as u32).to_le_bytes()); bytes.extend_from_slice(&[0; 4]);
            bytes.extend_from_slice(&54u32.to_le_bytes()); bytes.extend_from_slice(&40u32.to_le_bytes());
            bytes.extend_from_slice(&w.to_le_bytes()); bytes.extend_from_slice(&(-h).to_le_bytes());
            bytes.extend_from_slice(&1u16.to_le_bytes()); bytes.extend_from_slice(&32u16.to_le_bytes());
            bytes.extend_from_slice(&[0; 24]); bytes.extend_from_slice(pixels);
            std::fs::write(std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/banner-preview.bmp"), bytes).unwrap();
            DestroyWindow(hwnd).unwrap();
        }
    }

    #[test]
    #[ignore = "writes target/aurora-preview.bmp: four frames of the Music page, 1.5 s apart"]
    fn aurora_preview() {
        unsafe {
            use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let (w, h) = (530i32, 210i32);
            let hwnd = CreateWindowExW(WS_EX_NOREDIRECTIONBITMAP, w!("STATIC"), w!("Aurora preview"), WS_POPUP, 0, 0, w, h, None, None, None, None).unwrap();
            let track = Track { title: "Bài hát mẫu".into(), artist: "Nghệ sĩ mẫu".into(), duration_ms: 210_000, position_ms: 64_000, playing: true,
                can_toggle: true, can_next: true, can_previous: true, can_seek: true,
                art: preview_cover(), art_key: 1, ..Default::default() };
            let mut renderer = Renderer::new().unwrap();
            renderer.grab = true;
            renderer.glass = false;
            let mut sheet = Vec::new();
            for (i, t) in [0.0f32, 1.5, 3.0, 4.5].into_iter().enumerate() {
                let view = View { mode: Mode::Expanded, size: target(Mode::Expanded, false), time: "23:16", date: "T5, 29/10",
                    battery: Some(Battery { percent: 70, charging: true, saver: false }), banner: None, music: Some(&track), live: true, robot: None,
                    phase: t, banner_age: 0.0, lyrics: false, hovered: None, page: Page::Music, morph: None, todos: &[], notes: &[], weather: &weather::State::default(), page_age: 0.0, chart_age: 0.0, unit: weather::Unit::C, sun_view: false, cal: Default::default(), task: Default::default(), bubble: None,
                    list: ListView { counts: (0, 0), remind_before: 15, now: 0, draft: "", editing: false, edit_item: None, caret: false, scroll: 0, note_pos: 0.0 },
                    focus: &Focus::default(), health: HealthView { h: &Health::default(), now: 0, minute_of_day: 0, settings: None } };
                for _ in 0..(if i == 0 { 80 } else { 1 }) {
                    renderer.present(hwnd, 0, 0, w, h, 1.0, &view).unwrap();
                    std::thread::sleep(std::time::Duration::from_millis(10));
                }
                sheet.extend_from_slice(&renderer.grabbed[..]);
            }
            let sh = h * 4;
            let mut bytes = Vec::new(); bytes.extend_from_slice(b"BM");
            bytes.extend_from_slice(&(54u32 + sheet.len() as u32).to_le_bytes()); bytes.extend_from_slice(&[0; 4]);
            bytes.extend_from_slice(&54u32.to_le_bytes()); bytes.extend_from_slice(&40u32.to_le_bytes());
            bytes.extend_from_slice(&w.to_le_bytes()); bytes.extend_from_slice(&(-sh).to_le_bytes());
            bytes.extend_from_slice(&1u16.to_le_bytes()); bytes.extend_from_slice(&32u16.to_le_bytes());
            bytes.extend_from_slice(&[0; 24]); bytes.extend_from_slice(&sheet);
            std::fs::write(std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/aurora-preview.bmp"), bytes).unwrap();
            DestroyWindow(hwnd).unwrap();
        }
    }

    #[test]
    #[ignore = "timing: prints ms per frame (average and worst) with music playing: pill, mini line, lyrics view and each page at 200 % scale"]
    fn frame_time() {
        unsafe {
            use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let scale = 2.0;
            let (w, h) = ((crate::notch::MAX_W * scale) as i32, (crate::notch::MAX_H * scale) as i32);
            let hwnd = CreateWindowExW(WS_EX_NOREDIRECTIONBITMAP, w!("STATIC"), w!("Frame time"), WS_POPUP, 0, 0, w, h, None, None, None, None).unwrap();
            let track = Track { title: "Bài hát mẫu".into(), artist: "Nghệ sĩ mẫu".into(), duration_ms: 210_000, position_ms: 64_000, playing: true,
                can_toggle: true, can_next: true, can_previous: true, can_seek: true, art_key: 1, at: Some(Instant::now()),
                lyrics: Arc::new((0..600).map(|k| (k * 400, format!("Dòng lời mẫu số {k} chạy theo bài đang phát"))).collect()),
                art: Some(Arc::new(std::fs::read(std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/screenshots/page-music.png")).unwrap())), ..Default::default() };
            let (wx, health, idle_focus) = (weather::State::default(), Health::default(), Focus::default());
            let mut renderer = Renderer::new().unwrap();
            let cases = [("pill", Mode::Collapsed, Page::Music, false), ("mini", Mode::Mini, Page::Music, false), ("lyrics", Mode::Expanded, Page::Music, true)].into_iter()
                .chain(PAGES.map(|p| ("page", Mode::Expanded, p, false)));
            for (name, mode, page, lyrics) in cases {
                let mut size = target(mode, true);
                if lyrics { size[0] += LYRICS_EXTRA_W; }
                let view = |phase: f32| View { mode, size, time: "23:16", date: "T5, 29/10",
                    battery: Some(Battery { percent: 70, charging: true, saver: false }), banner: None, music: Some(&track), live: true, robot: None,
                    phase, banner_age: 0.0, lyrics, hovered: None, page, morph: None, todos: &[], notes: &[], weather: &wx, page_age: 5.0, chart_age: 5.0, unit: weather::Unit::C, sun_view: false, cal: Default::default(), task: Default::default(), bubble: None,
                    list: ListView { counts: (0, 0), remind_before: 15, now: 0, draft: "", editing: false, edit_item: None, caret: false, scroll: 0, note_pos: 0.0 },
                    focus: &idle_focus, health: HealthView { h: &health, now: 1_000_000, minute_of_day: 840, settings: None } };
                for i in 0..120 {
                    renderer.present(hwnd, 0, 0, w, h, scale, &view(i as f32 / 60.0)).unwrap();
                    std::thread::sleep(std::time::Duration::from_millis(5));
                }
                let (n, mut sum, mut worst, mut over) = (600, 0.0f64, 0.0f64, 0);
                for i in 0..n {
                    let t0 = Instant::now();
                    renderer.present(hwnd, 0, 0, w, h, scale, &view(2.0 + i as f32 / 60.0)).unwrap();
                    let ms = t0.elapsed().as_secs_f64() * 1000.0;
                    sum += ms;
                    worst = worst.max(ms);
                    over += usize::from(ms > 1000.0 / 60.0);
                }
                println!("{name:6} {page:?}: {:.2} ms/frame, worst {worst:.2} ms, {over}/{n} over 16.7 ms", sum / n as f64);
            }
            DestroyWindow(hwnd).unwrap();
        }
    }

    #[test]
    fn evict_old_images_caps_banner_images_and_keeps_app_icons() {
        let mut cache: HashMap<String, usize> = HashMap::new();
        let mut order = VecDeque::new();
        cache.insert("now:App".into(), 0);
        cache.insert("puw:logo".into(), 0);
        for i in 1..=20 {
            let k = format!("img:{i}.png");
            evict_old_images(&mut cache, &mut order, &k, MAX_BANNER_IMAGES);
            cache.insert(k, i);
        }
        assert!(cache.contains_key("now:App") && cache.contains_key("puw:logo"));
        assert!(!cache.contains_key("img:1.png") && !cache.contains_key("img:4.png"));
        assert!(cache.contains_key("img:5.png") && cache.contains_key("img:20.png"));
        assert_eq!(order.len(), MAX_BANNER_IMAGES);
    }

    #[test]
    fn the_page_icons_close_up_when_there_are_many_so_the_row_always_fits() {
        assert_eq!(nav_pitch(7), NAV_PITCH, "as many pages as today: the usual spacing");
        for pages in [1, 7, 11, 14, 20, 30] {
            assert!(nav_pitch(pages) * pages as f32 <= NAV_ROW_W + 0.01, "{pages} pages: the row is {} wide", nav_pitch(pages) * pages as f32);
        }
        assert!(nav_pitch(14) < nav_pitch(7), "more pages, closer");
        let cells = nav_cells(240.0, 1.0, 186.0);
        assert!(cells.windows(2).all(|c| c[1].1.left - c[0].1.right >= NAV_GAP - 0.01), "neighbouring cells never touch");
    }

    #[test]
    fn the_page_icons_sit_where_the_dots_are_with_a_thin_margin_under_them() {
        let ph = 186.0;
        let cells = nav_cells(240.0, 1.0, ph);
        let first = cells[0].1;
        assert_eq!(first.top, dots_y(ph), "they open where the dots are");
        assert_eq!(first.bottom - first.top, 22.0);
        assert_eq!(ph - (dots_y(ph) + 5.0), 7.0);
        assert_eq!(ph + NAV_EXTRA - first.bottom, 5.0);
    }

    #[test]
    fn the_notch_region_on_screen_is_tight_on_both_sides_and_the_bottom() {
        let canvas = (100, 0, 800, 300);
        assert_eq!(region_on_screen(canvas, (300, 0, 500, 40)), (400, 0, 200, 40), "pill: tight on both sides and the bottom");
        assert_eq!(region_on_screen(canvas, (0, 0, 800, 300)), (100, 0, 800, 300), "while moving: the whole canvas");
        assert_eq!(region_on_screen(canvas, (-5, 0, 900, 400)), (100, 0, 800, 300), "never outside the canvas");
        assert_eq!(region_on_screen((0, 0, 0, 0), (0, 0, 0, 0)), (0, 0, 1, 1), "never an empty region");
    }

    #[test]
    fn every_window_hugs_the_notch_and_stays_centred_on_the_canvas() {
        let canvas = (100, 0, 800, 300);
        assert_eq!(window_over(canvas, (300, 0, 500, 40)), (300, (400, 0, 200, 40)), "pill: tight on both sides and the bottom");
        assert_eq!(window_over(canvas, (150, 0, 650, 207)), (150, (250, 0, 500, 207)), "panel: same centre as the pill");
        assert_eq!(window_over(canvas, (-5, 0, 900, 400)), (0, (100, 0, 800, 300)), "never outside the canvas");
        assert_eq!(window_over((0, 0, 0, 0), (0, 0, 0, 0)), (0, (0, 0, 1, 1)), "never an empty window");
        assert_eq!(region_union((300, 0, 500, 40), (150, 0, 650, 30)), (150, 0, 650, 40), "while moving: last frame's region too");
    }

    #[test]
    fn reset_placement_clears_cached_window_state() {
        let mut renderer = Renderer::new().unwrap();
        renderer.placed = (100, 0, 800, 40);
        renderer.region = (300, 0, 500, 40);
        renderer.notch_area = (400, 0, 200, 40);
        renderer.reset_placement();
        assert_eq!(renderer.placed(), (0, 0, 0, 0));
        assert_eq!(renderer.region, (0, 0, 0, 0));
        assert_eq!(renderer.notch_area, (0, 0, 0, 0));
    }

    #[test]
    fn the_dots_wait_until_the_opening_notch_has_covered_them() {
        let ph = 186.0;
        assert_eq!(dots_reached(160.0, ph), 0.0, "notch still above the dots");
        assert_eq!(dots_reached(dots_y(ph) + 6.0, ph), 0.0, "notch only just past the dots");
        assert_eq!(dots_reached(ph, ph), 1.0, "fully open");
    }

    #[test]
    #[ignore = "writes target/readme/<name>.bmp (900 x 230, the notch centred at the top): the README pictures of the pill and the pages"]
    fn readme_shots() {
        use weather::{Now, Place, Sky, State};
        unsafe {
            use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let (w, h) = (900, 340);
            let shot_lang = crate::i18n::preview_lang();
            let english = shot_lang != Lang::Vi;
            let tl = |vi: &'static str, en: &'static str| if english { en } else { vi };
            let en_date = |d: &'static str| if english { match d { "T7, 24/10" => "Sat, 24/10", "T2, 26/10" => "Mon, 26/10", "T5, 29/10" => "Thu, 29/10", "T7, 7/11" => "Sat, 7/11", d => d } } else { d };
            let hwnd = CreateWindowExW(WS_EX_NOREDIRECTIONBITMAP, w!("STATIC"), w!("README shots"), WS_POPUP, 0, 0, w, h, None, None, None, None).unwrap();
            let lines = [
                (0, tl("Lời mẫu cho ảnh xem trước", "Sample lyrics for the preview")),
                (6_000, tl("Lời lấy từ LRCLIB và chạy theo đúng thời gian của bài đang phát trên máy", "Lyrics come from LRCLIB and follow the song playing on this PC")),
                (12_000, tl("Dòng đang hát sáng lên ở giữa", "The line being sung lights up in the middle")),
                (18_000, tl("Dòng dài tự xuống dòng cho vừa khung lời bên phải, không bị cắt mất chữ", "A long line wraps to fit the lyrics column on the right, with no words cut off")),
                (24_000, tl("Bấm nút lời để mở hoặc đóng khung này", "Press the lyrics button to open or close this panel")),
                (30_000, tl("Tua bài thì lời nhảy theo", "Seek the song and the lyrics jump along")),
            ];
            let art = preview_cover();
            let song = |position_ms| Track { title: tl("Bài hát mẫu", "Sample song").into(), artist: tl("Nghệ sĩ mẫu", "Sample artist").into(), duration_ms: 210_000, position_ms, playing: true,
                can_toggle: true, can_next: true, can_previous: true, can_seek: true, can_shuffle: true, can_repeat: true,
                repeat: crate::music::Repeat::All, art: art.clone(), art_key: 1,
                lyrics: Arc::new(lines.iter().map(|(t, s)| (*t as u64, s.to_string())).collect()), ..Default::default() };
            let (playing, singing) = (song(64_000), song(14_000));
            let place = Some(Place { name: tl("Đà Nẵng", "Da Nang").into(), lat: 16.0, lon: 108.0 });
            let sky = |sky, temp: f32| State { place: place.clone(), now: Some(Now { temp, feels: temp + 3.0, humidity: 82.0, wind: 11.0, sky, day: true }), updated: Some(202610290140), ..State::default() };
            let (none, partly, rain) = (State::default(), sky(Sky::PartlyCloudy, 29.0), sky(Sky::Rain, 26.0));
            let hours: Vec<weather::Hour> = (0..24).map(|i| {
                let hour = ((2 + i) % 24) as u8;
                let rain = match hour { 5 => 15, 11 => 25, 14 => 40, 16 => 40, 17 => 70, _ => 0 };
                weather::Hour { hour, temp: if (6..18).contains(&hour) { 26.0 + (hour.min(13) - 6) as f32 } else { 25.0 }, rain, wind: 12.0, sky: if rain >= 50 { Sky::Rain } else { Sky::PartlyCloudy }, day: (6..18).contains(&hour) }
            }).collect();
            let partly_30 = State { hours, ..sky(Sky::PartlyCloudy, 30.0) };
            let sunny = State { sun: Some(weather::Sun { rise: 342, set: 1068 }), ..partly_30.clone() };
            let night = State { sun: Some(weather::Sun { rise: 270, set: 795 }), ..partly_30.clone() };
            let running_focus = Focus::demo(4, std::time::Duration::from_secs(7 * 60 + 18));
            let mut health = Health::default();
            (health.water_on, health.sit_on, health.taken_ml, health.water_mark, health.sitting_since) = (true, true, 750, Some(999_970), Some(999_958));
            let charging = |percent| Some(Battery { percent, charging: true, saver: false });
            let on_battery = Some(Battery { percent: 76, charging: false, saver: false });
            let readme_task = |title: &str, repeat, due: u64, done: Vec<u32>, finished: bool| crate::task::Task { title: title.into(), repeat, day: (due / 10_000 % 100) as u32, due, slots: crate::task::SLOT_BOOT, snooze: 30, done, nag_at: None, told: 0, finished, due_fired: false };
            let mut tasks = crate::task::Tasks::default();
            tasks.items = vec![
                readme_task(tl("Báo cáo thuế quý", "Quarterly tax report"), crate::task::Repeat::Quarterly, 202611050900, vec![], false),
                readme_task(tl("Họp tuần", "Weekly meeting"), crate::task::Repeat::Weekly, 202611071100, vec![20261031], false),
                readme_task(tl("Gửi lương tháng", "Send the monthly pay"), crate::task::Repeat::Monthly, 202611100900, vec![], false),
                readme_task(tl("Đóng BHXH", "Pay social insurance"), crate::task::Repeat::Once, 202611060900, vec![20261106], true),
            ];
            let shots: [(&str, Mode, Option<&Track>, Page, bool, &State, Option<Battery>, &str, &str); 20] = [
                ("page-nav", Mode::Expanded, Some(&playing), Page::Music, false, &none, charging(70), "23:16", "T7, 24/10"),
                ("pill-idle", Mode::Collapsed, None, Page::Music, false, &none, charging(76), "20:50", ""),
                ("robot", Mode::Collapsed, None, Page::Music, false, &none, on_battery, "20:50", ""),
                ("robot-happy", Mode::Collapsed, None, Page::Music, false, &none, charging(100), "20:50", ""),
                ("pill-music", Mode::Collapsed, Some(&playing), Page::Music, false, &none, charging(76), "20:49", ""),
                ("weather-pill", Mode::Collapsed, None, Page::Music, false, &partly, on_battery, "02:05", ""),
                ("weather-pill-music", Mode::Collapsed, Some(&playing), Page::Music, false, &rain, on_battery, "02:05", ""),
                ("page-music", Mode::Expanded, Some(&playing), Page::Music, false, &none, charging(70), "23:16", "T7, 24/10"),
                ("page-music-lyrics", Mode::Expanded, Some(&singing), Page::Music, true, &none, charging(70), "23:16", "T7, 24/10"),
                ("page-music-empty", Mode::Expanded, None, Page::Music, false, &none, charging(76), "20:55", "T2, 26/10"),
                ("page-health", Mode::Expanded, None, Page::Health, false, &none, charging(76), "20:49", "T2, 26/10"),
                ("page-focus", Mode::Expanded, None, Page::Focus, false, &none, charging(76), "20:49", "T2, 26/10"),
                ("pill-focus", Mode::Collapsed, None, Page::Music, false, &none, charging(76), "20:49", ""),
                ("page-weather", Mode::Expanded, None, Page::Weather, false, &partly_30, on_battery, "02:05", "T5, 29/10"),
                ("page-weather-sun", Mode::Expanded, None, Page::Weather, false, &sunny, on_battery, "02:05", "T5, 29/10"),
                ("page-weather-night", Mode::Expanded, None, Page::Weather, false, &night, on_battery, "02:05", "T5, 29/10"),
                ("page-calendar", Mode::Expanded, None, Page::Calendar, false, &none, on_battery, "04:21", "T7, 7/11"),
                ("page-calendar-lunar", Mode::Expanded, None, Page::Calendar, false, &none, on_battery, "04:21", "T7, 7/11"),
                ("page-task", Mode::Expanded, None, Page::Task, false, &none, on_battery, "10:00", "T7, 7/11"),
                ("page-localsend", Mode::Expanded, None, Page::LocalSend, false, &none, charging(79), "22:50", "T2, 14/12"),
            ];
            let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(if shot_lang == Lang::Vi { "target/readme".to_string() } else { format!("target/readme-{}", shot_lang.tag()) });
            std::fs::create_dir_all(&dir).unwrap();
            for (name, mode, music, page, lyrics, wx, battery, time, date) in shots {
                let date = en_date(date);
                let live = music.is_some();
                let mut size = target(mode, live);
                if mode == Mode::Expanded {
                    let [w, h] = panel_size(page);
                    (size[0], size[1]) = (w, h);
                }
                if lyrics {
                    size[0] += LYRICS_EXTRA_W;
                }
                let nav = name == "page-nav";
                set_nav_open(nav);
                if nav {
                    size[1] += NAV_EXTRA;
                }
                let eyes = |face, gaze: (f32, f32)| Some(Eyes { face, alpha: 1.0, gaze, curious: 0.0, open: 1.0, time: 0.4 });
                let robot = match name { "robot" => eyes(Face::Normal, (0.5, 0.9)), "robot-happy" => eyes(Face::Happy, (0.0, 0.0)), _ => None };
                let view = View { mode, size, time, date, battery, banner: None, music, live, robot, phase: 1.3, banner_age: 0.0, lyrics, hovered: nav.then_some(Button::GoPage(Page::Todo)), page,
                    morph: None, todos: &[], notes: &[], weather: wx, page_age: std::env::var("PUW_PREVIEW_AGE").ok().and_then(|s| s.parse().ok()).unwrap_or(9.0), chart_age: std::env::var("PUW_PREVIEW_AGE").ok().and_then(|s| s.parse().ok()).unwrap_or(9.0), unit: weather::Unit::C, cal: crate::calendar::CalView { year: 2026, month: 11, sel: 7, today: (2026, 11, 7), zone: name.starts_with("page-calendar").then_some(7.0), lunar_on: name == "page-calendar-lunar" }, task: TaskView { tasks: (name == "page-task").then_some(&tasks), now: 202611071000, sel: None, pick: None }, bubble: (name == "pill-focus").then_some(Bubble { kind: BubbleKind::Focus, t: 1.0, size: 1.0, age: 9.0 }), sun_view: matches!(name, "page-weather-sun" | "page-weather-night"),
                    list: ListView { counts: (0, 0), remind_before: 15, now: 202610290205, draft: "", editing: false, edit_item: None, caret: false, scroll: 0, note_pos: 0.0 },
                    focus: if name.ends_with("-focus") { &running_focus } else { &Focus::default() }, health: HealthView { h: &health, now: 1_000_000, minute_of_day: 840, settings: None } };
                let mut renderer = Renderer::new().unwrap();
                renderer.grab = true;
                if name == "page-localsend" {
                    use crate::localsend::{Device, DeviceType, Snapshot};
                    let now = Instant::now();
                    renderer.localsend = Snapshot {
                        devices: vec![
                            Device { id: "d1".into(), alias: tl("iPhone của Minh", "Alex's iPhone").into(), model: "iPhone".into(), device_type: DeviceType::Mobile, ip: "192.168.1.14".into(), port: 53317, https: true, last_seen: now },
                            Device { id: "d2".into(), alias: "MacBook Air".into(), model: "macOS".into(), device_type: DeviceType::Desktop, ip: "192.168.1.22".into(), port: 53317, https: true, last_seen: now },
                        ],
                        queued: Vec::new(),
                        incoming: None,
                        transfer: None,
                    };
                }
                for _ in 0..90 {
                    renderer.present(hwnd, 0, 0, w, h, 1.0, &view).unwrap();
                    std::thread::sleep(std::time::Duration::from_millis(16));
                }
                let pixels = &renderer.grabbed[..];
                let mut bytes = Vec::new(); bytes.extend_from_slice(b"BM");
                bytes.extend_from_slice(&(54u32 + pixels.len() as u32).to_le_bytes()); bytes.extend_from_slice(&[0; 4]);
                bytes.extend_from_slice(&54u32.to_le_bytes()); bytes.extend_from_slice(&40u32.to_le_bytes());
                bytes.extend_from_slice(&w.to_le_bytes()); bytes.extend_from_slice(&(-h).to_le_bytes());
                bytes.extend_from_slice(&1u16.to_le_bytes()); bytes.extend_from_slice(&32u16.to_le_bytes());
                bytes.extend_from_slice(&[0; 24]); bytes.extend_from_slice(pixels);
                std::fs::write(dir.join(format!("{name}.bmp")), bytes).unwrap();
            }
            {
                use crate::usage::{Bar, Snapshot};
                let now = crate::usage::now_secs();
                let bar = |label: &str, weekly, used, hours: i64| Bar { label: label.into(), weekly, used, resets_at: now + hours * 3600 };
                let mut snap = Snapshot::default();
                snap.apps[0] = Some(vec![bar(tl("5 giờ", "5 h"), false, 37.0, 3), bar(tl("Tuần", "Week"), true, 8.0, 150)]);
                snap.apps[1] = Some(vec![bar(tl("30 ngày", "30 days"), true, 14.0, 718)]);
                snap.plans[1] = Some("free".into());
                snap.updated[1] = Some(now);
                snap.apps[2] = Some(vec![bar(tl("Gemini · Tuần", "Gemini · Week"), true, 0.4, 150), bar(tl("Gemini · 5 giờ", "Gemini · 5 h"), false, 0.0, 4), bar(tl("Claude · GPT · Tuần", "Claude · GPT · Week"), true, 36.0, 160),
                    bar(tl("Claude · GPT · 5 giờ", "Claude · GPT · 5 h"), false, 30.0, 4), bar(tl("Argon · Tuần", "Argon · Week"), true, 89.0, 150)]);
                let toast = |app: &str, title: &str, body: &str, choices: &[&str]| Toast { app: app.into(), title: title.into(), body: body.into(), level: None, icon: Some(ICON_WARN),
                    image: None, open: None, badge: None, choices: choices.iter().map(|c| c.to_string()).collect(), app_id: None, rows: Vec::new() };
                let claude_ask = toast("Claude", tl("Duyệt lệnh", "Approve command"), tl("Cho phép chạy công cụ get_architecture của codebase-memory-mcp cho project này (chỉ đọc)?", "Allow the get_architecture tool of codebase-memory-mcp to run for this project (read only)?"),
                    if english { &["Allow", "Deny", "In the app"] } else { &["Đồng ý", "Không đồng ý", "Trong app"] });
                let notification = Toast { app: "powershell".into(), title: tl("Anh Minh", "Alex").into(), body: tl("Tối nay 8h họp nhóm nhé, nhớ mang laptop.", "Team call at 8 tonight, bring your laptop.").into(),
                    level: None, icon: None, image: None, open: None, badge: None, choices: Vec::new(),
                    app_id: Some(r"{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\WindowsPowerShell\v1.0\powershell.exe".into()), rows: Vec::new() };
                let status = |app: &str, title: &str, body: &str, level: Option<f32>, icon: &'static str| Toast { app: app.into(), title: title.into(), body: body.into(), level,
                    icon: Some(icon), image: None, open: None, badge: None, choices: Vec::new(), app_id: None, rows: Vec::new() };
                let water_goal = status(tl("Uống nước", "Water"), tl("Đạt mục tiêu 2.0 L hôm nay", "Goal of 2.0 L reached today"), "", Some(1.0), ICON_DROP);
                let antigravity_ask = toast("Antigravity", tl("Cho phép mcp", "Allow mcp"), "codebase-memory-mcp/get_architecture", if english { &["Allow", "Deny"] } else { &["Đồng ý", "Không"] });
                let item = |text: &str, done: bool, at: Option<u64>| crate::todo::Item { text: text.into(), done: done.then_some(20261029), at, told_soon: false, told_now: false };
                let stamp = crate::todo::stamp;
                let tasks = vec![
                    item(tl("Nộp báo cáo tuần", "Send the weekly report"), false, Some(stamp(20261028, 9, 0))), item(tl("Uống thuốc", "Take vitamins"), false, Some(stamp(20261029, 2, 15))),
                    item(tl("Họp nhóm dự án", "Project sync"), false, Some(stamp(20261029, 21, 0))), item(tl("Mua sữa và trứng", "Buy milk and eggs"), false, None),
                    item(tl("Khám răng", "Dentist"), false, Some(stamp(20261030, 9, 0))), item(tl("Gọi cho khách hàng", "Call the client"), true, None),
                ];
                let note = |app: &str, title: &str, body: &str, at: u64| Note { id: format!("none.{app}"), app: app.into(), title: title.into(), body: body.into(), at, open: None };
                let notes = vec![note("ScreenSketch", "Screenshot copied to clipboard", "Automatically saved to screenshots folder.", 202610291557),
                    note("Zalo", tl("Anh Minh", "Alex"), tl("Tối nay 8h họp nhóm nhé", "Team call at 8 tonight"), 202610291402), note("DolbySettings", "Headphones (UGREEN HiTune Max5c)", "", 202610290207),
                    note("Outlook", tl("Lịch họp tuần", "Weekly planning"), tl("Phòng 3, 9:00 thứ Hai", "Room 3, Monday 9:00"), 202610281730)];
                let now = Instant::now();
                let net = |title: &str, icon: &'static str, rows: Vec<Row>| Toast { app: "Network".into(), title: title.into(), body: String::new(), level: None, icon: Some(icon), image: None, open: None, badge: None, choices: Vec::new(), app_id: None, rows };
                let device = |name: &str, kind, battery: &str| Row { text: name.into(), at: now, icon: Some(device_icon(kind)), value: Some(battery.into()), low: false, state: RowState::Done, key: None };
                let wifi_on = net(tl("Đã bật Wi-Fi", "Turned on Wi-Fi"), ICON_WIFI, vec![Row::line(tl("Đã kết nối Home-WiFi", "Connected to Home-WiFi").into(), now), Row::line(tl("VPN kết nối", "VPN connected").into(), now)]);
                let air_off = net(tl("Chế độ máy bay Tắt", "Airplane mode Off"), ICON_AIRPLANE, vec![Row::line(tl("Wi-Fi bật", "Wi-Fi on").into(), now), Row::line(tl("Bluetooth bật", "Bluetooth on").into(), now),
                    Row::step(tl("Kết nối mạng", "Network connection").into(), RowState::Wait, now), Row::step("VPN".into(), RowState::Todo, now)]);
                let air_on = net(tl("Chế độ máy bay Bật", "Airplane mode On"), ICON_AIRPLANE, vec![Row::line(tl("VPN tắt", "VPN off").into(), now), Row::line(tl("Bluetooth tắt", "Bluetooth off").into(), now), Row::line(tl("Wi-Fi tắt", "Wi-Fi off").into(), now)]);
                let bluetooth = net(tl("2 thiết bị Bluetooth", "2 Bluetooth devices"), ICON_BT, vec![device("UGREEN HiTune Max5c", crate::connectivity::DeviceKind::Headphones, "80%"), device(tl("Chuột không dây", "Wireless mouse"), crate::connectivity::DeviceKind::Mouse, "56%")]);
                let extra: [(&str, notch::Style, Mode, Option<&Track>, Page, usize, Option<&Toast>); 18] = [
                    ("banner", notch::Style::Ears, Mode::Alert, None, Page::Music, 0, Some(&notification)),
                    ("bubble-water", notch::Style::Ears, Mode::Collapsed, None, Page::Music, 0, None),
                    ("banner-water-goal", notch::Style::Ears, Mode::Alert, None, Page::Music, 0, Some(&water_goal)),
                    ("bubble-standup", notch::Style::Ears, Mode::Collapsed, None, Page::Music, 0, None),
                    ("banner-wifi", notch::Style::Ears, Mode::Alert, None, Page::Music, 0, Some(&wifi_on)),
                    ("banner-airplane-off", notch::Style::Ears, Mode::Alert, None, Page::Music, 0, Some(&air_off)),
                    ("banner-airplane-on", notch::Style::Ears, Mode::Alert, None, Page::Music, 0, Some(&air_on)),
                    ("banner-bluetooth", notch::Style::Ears, Mode::Alert, None, Page::Music, 0, Some(&bluetooth)),
                    ("page-tasks", notch::Style::Ears, Mode::Expanded, None, Page::Todo, 0, None),
                    ("page-notifications", notch::Style::Ears, Mode::Expanded, None, Page::Notify, 0, None),
                    ("style-pill-idle", notch::Style::Pill, Mode::Collapsed, None, Page::Music, 0, None),
                    ("style-pill-music", notch::Style::Pill, Mode::Collapsed, Some(&playing), Page::Music, 0, None),
                    ("style-pill-page", notch::Style::Pill, Mode::Expanded, Some(&playing), Page::Music, 0, None),
                    ("page-usage-claude", notch::Style::Ears, Mode::Expanded, None, Page::Usage, 0, None),
                    ("page-usage-codex", notch::Style::Ears, Mode::Expanded, None, Page::Usage, 1, None),
                    ("page-usage-antigravity", notch::Style::Ears, Mode::Expanded, None, Page::Usage, 2, None),
                    ("banner-approve-claude", notch::Style::Pill, Mode::Alert, None, Page::Music, 0, Some(&claude_ask)),
                    ("banner-approve-antigravity", notch::Style::Pill, Mode::Alert, None, Page::Music, 0, Some(&antigravity_ask)),
                ];
                for (name, style, mode, music, page, tab, banner) in extra {
                    let live = music.is_some();
                    let size = match banner { Some(t) if t.choices.is_empty() => { let mut size = notch::alert_size(if t.icon.is_some() { 0 } else { 1 }); size[1] += notch::ROW_H * t.rows.len() as f32; size } Some(t) => notch::alert_size_choice(if t.body.chars().count() > 60 { 2 } else { 1 }), None if mode == Mode::Expanded => { let [w, h] = panel_size(page); [w, h, target(mode, live)[2]] } None => target(mode, live) };
                    let view = View { mode, size, time: "20:50", date: en_date("T2, 26/10"), battery: charging(76), banner, music, live, robot: None, phase: 1.3, banner_age: 9.0, lyrics: false, hovered: None, page,
                        morph: None, todos: if page == Page::Todo { &tasks } else { &[] }, notes: if page == Page::Notify { &notes } else { &[] }, weather: &none, page_age: 9.0, chart_age: 9.0, unit: weather::Unit::C, sun_view: false, cal: Default::default(), task: Default::default(),
                        bubble: match name { "bubble-water" => Some(Bubble { kind: BubbleKind::Drink, t: 1.0, size: 1.0, age: 9.0 }), "bubble-standup" => Some(Bubble { kind: BubbleKind::Stand, t: 1.0, size: 1.0, age: 9.0 }), _ => None },
                        list: ListView { counts: if page == Page::Todo { (3, 1) } else { (0, 0) }, remind_before: 15, now: crate::todo::stamp(20261029, 2, 5), draft: "", editing: false, edit_item: None, caret: false, scroll: 0, note_pos: 0.0 },
                        focus: &Focus::default(), health: HealthView { h: &health, now: 1_000_000, minute_of_day: 840, settings: None } };
                    let mut renderer = Renderer::new().unwrap();
                    renderer.grab = true;
                    (renderer.style, renderer.usage, renderer.usage_tab) = (style, snap.clone(), tab);
                    for _ in 0..90 {
                        renderer.present(hwnd, 0, 0, w, h, 1.0, &view).unwrap();
                        std::thread::sleep(std::time::Duration::from_millis(16));
                    }
                    let pixels = &renderer.grabbed[..];
                    let mut bytes = Vec::new(); bytes.extend_from_slice(b"BM");
                    bytes.extend_from_slice(&(54u32 + pixels.len() as u32).to_le_bytes()); bytes.extend_from_slice(&[0; 4]);
                    bytes.extend_from_slice(&54u32.to_le_bytes()); bytes.extend_from_slice(&40u32.to_le_bytes());
                    bytes.extend_from_slice(&w.to_le_bytes()); bytes.extend_from_slice(&(-h).to_le_bytes());
                    bytes.extend_from_slice(&1u16.to_le_bytes()); bytes.extend_from_slice(&32u16.to_le_bytes());
                    bytes.extend_from_slice(&[0; 24]); bytes.extend_from_slice(pixels);
                    std::fs::write(dir.join(format!("{name}.bmp")), bytes).unwrap();
                }
            }
            DestroyWindow(hwnd).unwrap();
        }
    }

    #[test]
    #[ignore = "writes target/readme/liquid-<style>.bmp over target/readme/liquid-backdrop.bgra (python tools/readme_shots.py --backdrop writes it): the README pictures of Liquid Glass"]
    fn readme_liquid_shots() {
        unsafe {
            use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let (w, h) = (900, 340);
            let shot_lang = crate::i18n::preview_lang();
            let english = shot_lang != Lang::Vi;
            let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
            let backdrop = std::fs::read(root.join("target/readme/liquid-backdrop.bgra")).expect("run python tools/readme_shots.py --backdrop first");
            let dir = root.join(if shot_lang == Lang::Vi { "target/readme".to_string() } else { format!("target/readme-{}", shot_lang.tag()) });
            std::fs::create_dir_all(&dir).unwrap();
            let hwnd = CreateWindowExW(WS_EX_NOREDIRECTIONBITMAP, w!("STATIC"), w!("README liquid shots"), WS_POPUP, 0, 0, w, h, None, None, None, None).unwrap();
            let (wx, health) = (weather::State::default(), Health::default());
            let [pw, ph] = panel_size(Page::Calendar);
            for (name, style) in [("liquid-ears", notch::Style::Ears), ("liquid-pill", notch::Style::Pill)] {
                let view = View { mode: Mode::Expanded, size: [pw, ph, target(Mode::Expanded, false)[2]], time: "04:21", date: if english { "Sat, 7/11" } else { "T7, 7/11" },
                    battery: Some(Battery { percent: 78, charging: true, saver: false }), banner: None, music: None, live: false, robot: None, phase: 1.3, banner_age: 0.0, lyrics: false, hovered: None,
                    page: Page::Calendar, morph: None, todos: &[], notes: &[], weather: &wx, page_age: 9.0, chart_age: 9.0, unit: weather::Unit::C, sun_view: false,
                    cal: crate::calendar::CalView { year: 2026, month: 11, sel: 7, today: (2026, 11, 7), zone: Some(7.0), lunar_on: false }, task: Default::default(), bubble: None,
                    list: ListView { counts: (0, 0), remind_before: 15, now: 0, draft: "", editing: false, edit_item: None, caret: false, scroll: 0, note_pos: 0.0 },
                    focus: &Focus::default(), health: HealthView { h: &health, now: 1_000_000, minute_of_day: 840, settings: None } };
                let mut renderer = Renderer::new().unwrap();
                renderer.grab = true;
                (renderer.style, renderer.glass_style) = (style, notch::GlassStyle::Liquid);
                let mut pass = liquid::LiquidPass::new(&renderer.d3d).unwrap();
                pass.hold_backdrop(&renderer.d3d, w as u32, h as u32, &backdrop).unwrap();
                renderer.liquid = Some(pass);
                for _ in 0..90 {
                    renderer.present(hwnd, 0, 0, w, h, 1.0, &view).unwrap();
                    std::thread::sleep(std::time::Duration::from_millis(16));
                }
                assert!(renderer.liquid_drawn, "{name}: the liquid pass drew the glass");
                let pixels = &renderer.grabbed[..];
                let mut bytes = Vec::new(); bytes.extend_from_slice(b"BM");
                bytes.extend_from_slice(&(54u32 + pixels.len() as u32).to_le_bytes()); bytes.extend_from_slice(&[0; 4]);
                bytes.extend_from_slice(&54u32.to_le_bytes()); bytes.extend_from_slice(&40u32.to_le_bytes());
                bytes.extend_from_slice(&w.to_le_bytes()); bytes.extend_from_slice(&(-h).to_le_bytes());
                bytes.extend_from_slice(&1u16.to_le_bytes()); bytes.extend_from_slice(&32u16.to_le_bytes());
                bytes.extend_from_slice(&[0; 24]); bytes.extend_from_slice(pixels);
                std::fs::write(dir.join(format!("{name}.bmp")), bytes).unwrap();
            }
            DestroyWindow(hwnd).unwrap();
        }
    }

    #[test]
    #[ignore = "writes target/battery-preview.bmp: the resting pill at each battery state, stacked"]
    fn battery_preview() {
        unsafe {
            use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let (w, h) = (240, 40);
            let hwnd = CreateWindowExW(WS_EX_NOREDIRECTIONBITMAP, w!("STATIC"), w!("Battery preview"), WS_POPUP, 0, 0, w, h, None, None, None, None).unwrap();
            let states = [(79, true, false), (90, false, false), (50, false, false), (25, false, false), (15, false, false), (8, false, false), (40, false, true)];
            let mut renderer = Renderer::new().unwrap();
            renderer.grab = true;
            renderer.glass = false;
            let mut sheet = Vec::new();
            for (percent, charging, saver) in states {
                let view = View { mode: Mode::Collapsed, size: target(Mode::Collapsed, false), time: "16:00", date: "", battery: Some(Battery { percent, charging, saver }),
                    banner: None, music: None, live: false, robot: None, phase: 0.0, banner_age: 0.0, lyrics: false, hovered: None, page: Page::Music,
                    morph: None, todos: &[], notes: &[], weather: &weather::State::default(), page_age: 0.0, chart_age: 0.0, unit: weather::Unit::C, sun_view: false, cal: Default::default(), task: Default::default(), bubble: None,
                    list: ListView { counts: (0, 0), remind_before: 15, now: 0, draft: "", editing: false, edit_item: None, caret: false, scroll: 0, note_pos: 0.0 },
                    focus: &Focus::default(), health: HealthView { h: &Health::default(), now: 0, minute_of_day: 0, settings: None } };
                renderer.present(hwnd, 0, 0, w, h, 1.0, &view).unwrap();
                sheet.extend_from_slice(&renderer.grabbed);
            }
            let sh = h * states.len() as i32;
            let mut bytes = Vec::new(); bytes.extend_from_slice(b"BM");
            bytes.extend_from_slice(&(54u32 + sheet.len() as u32).to_le_bytes()); bytes.extend_from_slice(&[0; 4]);
            bytes.extend_from_slice(&54u32.to_le_bytes()); bytes.extend_from_slice(&40u32.to_le_bytes());
            bytes.extend_from_slice(&w.to_le_bytes()); bytes.extend_from_slice(&(-sh).to_le_bytes());
            bytes.extend_from_slice(&1u16.to_le_bytes()); bytes.extend_from_slice(&32u16.to_le_bytes());
            bytes.extend_from_slice(&[0; 24]); bytes.extend_from_slice(&sheet);
            std::fs::write(std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/battery-preview.bmp"), bytes).unwrap();
            DestroyWindow(hwnd).unwrap();
        }
    }

    #[test]
    #[ignore = "writes target/notify-preview.bmp: the Notifications page with a full list"]
    fn notify_preview() {
        unsafe {
            use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let (w, h) = (530, 210);
            let hwnd = CreateWindowExW(WS_EX_NOREDIRECTIONBITMAP, w!("STATIC"), w!("Notify preview"), WS_POPUP, 0, 0, w, h, None, None, None, None).unwrap();
            let note = |app: &str, title: &str, body: &str, at: u64| Note { id: String::new(), app: app.into(), title: title.into(), body: body.into(), at, open: None };
            let notes = [note("ScreenSketch", "Screenshot copied to clipboard", "Automatically saved to screenshots folder.", 202610291557),
                note("Zalo", "Anh Minh", "Tối nay 8h họp nhóm nhé", 202610291402),
                note("DolbySettings", "Headphones (UGREEN HiTune Max5c)", "", 202610290207),
                note("Outlook", "Lịch họp tuần", "Phòng 3, 9:00 thứ Hai", 202610281730)];
            let view = View { mode: Mode::Expanded, size: target(Mode::Expanded, false), time: "16:00", date: "T5, 29/10",
                battery: Some(Battery { percent: 79, charging: true, saver: false }), banner: None, music: None, live: false, robot: None,
                phase: 0.0, banner_age: 0.0, lyrics: false, hovered: None, page: Page::Notify, morph: None, todos: &[], notes: &notes,
                weather: &weather::State::default(), page_age: 0.0, chart_age: 0.0, unit: weather::Unit::C, sun_view: false, cal: Default::default(), task: Default::default(), bubble: None,
                list: ListView { counts: (0, 0), remind_before: 15, now: 202610291600, draft: "", editing: false, edit_item: None, caret: false, scroll: 0, note_pos: 0.0 },
                focus: &Focus::default(), health: HealthView { h: &Health::default(), now: 0, minute_of_day: 0, settings: None } };
            let mut renderer = Renderer::new().unwrap();
            renderer.grab = true;
            renderer.glass = false;
            renderer.present(hwnd, 0, 0, w, h, 1.0, &view).unwrap();
            let pixels = &renderer.grabbed[..];
            let mut bytes = Vec::new(); bytes.extend_from_slice(b"BM");
            bytes.extend_from_slice(&(54u32 + pixels.len() as u32).to_le_bytes()); bytes.extend_from_slice(&[0; 4]);
            bytes.extend_from_slice(&54u32.to_le_bytes()); bytes.extend_from_slice(&40u32.to_le_bytes());
            bytes.extend_from_slice(&w.to_le_bytes()); bytes.extend_from_slice(&(-h).to_le_bytes());
            bytes.extend_from_slice(&1u16.to_le_bytes()); bytes.extend_from_slice(&32u16.to_le_bytes());
            bytes.extend_from_slice(&[0; 24]); bytes.extend_from_slice(pixels);
            std::fs::write(std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/notify-preview.bmp"), bytes).unwrap();
            DestroyWindow(hwnd).unwrap();
        }
    }

    #[test]
    #[ignore = "writes a Direct2D preview for visual review"]
    fn media_preview() {
        unsafe {
            use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let hwnd = CreateWindowExW(WS_EX_NOREDIRECTIONBITMAP, w!("STATIC"), w!("Media preview"), WS_POPUP,
                0, 0, 530, 210, None, None, None, None).unwrap();
            let track = Track { title: "Bản nhạc đang phát".into(), artist: "YouTube / foobar2000".into(),
                duration_ms: 210_000, playing: true, can_toggle: true, can_next: true,
                can_previous: true, can_seek: true, ..Default::default() };
            let view = View { mode: Mode::Expanded, size: target(Mode::Expanded, false), time: "23:16",
                date: "T7, 24/10", battery: Some(Battery { percent: 70, charging: true, saver: false }),
                banner: None, music: Some(&track), live: true, robot: None, phase: 0.0, banner_age: 0.0, lyrics: false, hovered: Some(Button::PlayPause), page: Page::Music,
                morph: None, todos: &[], notes: &[], weather: &weather::State::default(), page_age: 0.0, chart_age: 0.0, unit: weather::Unit::C, sun_view: false, cal: Default::default(), task: Default::default(), bubble: None,
                list: ListView { counts: (0, 0), remind_before: 15, now: 0, draft: "", editing: false, edit_item: None, caret: false, scroll: 0, note_pos: 0.0 },
                focus: &Focus::default(), health: HealthView { h: &Health::default(), now: 0, minute_of_day: 0, settings: None } };
            let mut renderer = Renderer::new().unwrap();
            renderer.grab = true;
            renderer.glass = false;
            renderer.present(hwnd, 0, 0, 530, 210, 1.0, &view).unwrap();
            let pixels = &renderer.grabbed[..];
            let mut bytes = Vec::new(); bytes.extend_from_slice(b"BM");
            bytes.extend_from_slice(&(54u32 + pixels.len() as u32).to_le_bytes()); bytes.extend_from_slice(&[0; 4]);
            bytes.extend_from_slice(&54u32.to_le_bytes()); bytes.extend_from_slice(&40u32.to_le_bytes());
            bytes.extend_from_slice(&530i32.to_le_bytes()); bytes.extend_from_slice(&(-210i32).to_le_bytes());
            bytes.extend_from_slice(&1u16.to_le_bytes()); bytes.extend_from_slice(&32u16.to_le_bytes());
            bytes.extend_from_slice(&[0; 24]); bytes.extend_from_slice(pixels);
            std::fs::write(std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/media-preview.bmp"), bytes).unwrap();
            DestroyWindow(hwnd).unwrap();
        }
    }

    #[test]
    #[ignore = "writes target/promo/notch-vi.mov and notch-en.mov through PUW_FFMPEG (the promo's notch layer, 1680 x 680 at 2x); tools/promo.py composes the video"]
    fn promo_frames() {
        for english in [false, true] {
            promo_layer(english);
        }
        crate::i18n::set_lang(Lang::Vi);
    }

    fn promo_layer(english: bool) {
        use crate::notch::{GlassStyle, Notch, Style};
        use crate::robot::{Mood, Robot};
        use crate::todo::stamp;
        use crate::usage::{Bar, Snapshot};
        use std::io::Write;
        use weather::{Now, Place, Sky, State};
        crate::i18n::set_lang(if english { Lang::En } else { Lang::Vi });
        let tl = |vi: &'static str, en: &'static str| if english { en } else { vi };
        let (w, h, scale, fps, frames) = (1680, 680, 2.0, 30.0, 1149);
        let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/promo");
        std::fs::create_dir_all(&out).unwrap();
        let backdrop = std::fs::read(out.join("backdrop.bgra")).ok().filter(|b| b.len() == (w * h * 4) as usize);
        let ffmpeg = std::env::var("PUW_FFMPEG").unwrap_or_else(|_| "ffmpeg".into());
        let mut enc = std::process::Command::new(ffmpeg)
            .args(["-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "bgra", "-s", &format!("{w}x{h}"), "-r", "30", "-i", "-", "-c:v", "png"])
            .arg(out.join(if english { "notch-en.mov" } else { "notch-vi.mov" }))
            .stdin(std::process::Stdio::piped()).spawn().expect("ffmpeg (set PUW_FFMPEG)");
        let pipe = enc.stdin.as_mut().unwrap();

        let art = preview_cover();
        let lines: Vec<(u64, String)> = [(0, tl("Lời bài hát chạy theo nhạc", "Lyrics that follow the song")), (64_000, tl("Lời bài hát chạy theo nhạc", "Lyrics that follow the song")),
            (65_300, tl("Dòng đang hát sáng lên ở giữa", "The line being sung lights up")), (66_500, tl("Ngay trên notch của bạn", "Right in your notch")),
            (67_700, tl("Không cần mở thêm app nào", "No other app to open"))].into_iter().map(|(t, s)| (t, s.to_string())).collect();
        let song = |position_ms| Track { title: tl("Bài hát mẫu", "Sample song").into(), artist: tl("Nghệ sĩ mẫu", "Sample artist").into(), duration_ms: 210_000, position_ms, playing: true,
            can_toggle: true, can_next: true, can_previous: true, can_seek: true, can_shuffle: true, can_repeat: true, repeat: crate::music::Repeat::All,
            art: art.clone(), art_key: 1, lyrics: Arc::new(lines.clone()), ..Default::default() };
        let item = |text: &str, done: bool, at: Option<u64>| Item { text: text.into(), done: done.then_some(20261111), at, told_soon: false, told_now: false };
        let todos = vec![item(tl("Gửi báo cáo tuần", "Send the weekly report"), false, Some(stamp(20261111, 9, 0))), item(tl("Uống thuốc", "Take vitamins"), false, Some(stamp(20261111, 10, 15))),
            item(tl("Họp nhóm dự án", "Project sync"), false, Some(stamp(20261111, 20, 0))), item(tl("Mua sữa và trứng", "Buy milk and eggs"), false, None),
            item(tl("Gọi cho khách hàng", "Call the client"), true, None)];
        let mut promo_tasks = crate::task::Tasks::default();
        promo_tasks.enabled = true;
        let mk_task = |title: &str, repeat: crate::task::Repeat, day: u32, due: u64| crate::task::Task {
            title: title.into(), repeat, day, due, slots: crate::task::SLOT_BOOT, snooze: 30,
            done: Vec::new(), nag_at: None, told: 0, finished: false, due_fired: false,
        };
        promo_tasks.items = vec![
            mk_task(tl("Đóng tiền điện tháng này", "Pay monthly electric bill"), crate::task::Repeat::Monthly, 11, stamp(20261111, 18, 0)),
            mk_task(tl("Sao lưu mã nguồn dự án", "Back up project repo"), crate::task::Repeat::Weekly, 13, stamp(20261113, 9, 0)),
            mk_task(tl("Gia hạn tên miền", "Renew domain name"), crate::task::Repeat::Quarterly, 15, stamp(20261115, 10, 0)),
        ];
        let note = |app: &str, title: &str, body: &str, at: u64| Note { id: format!("promo.{app}"), app: app.into(), title: title.into(), body: body.into(), at, open: None };
        let notes = [note("Zalo", tl("Anh Minh", "Alex"), tl("Tối nay 8h họp nhóm nhé", "Team call at 8 tonight"), 202611110938),
            note("Outlook", tl("Lịch họp tuần", "Weekly planning"), tl("Phòng 3, 9:00 thứ Hai", "Room 3, Monday 9:00"), 202611110910),
            note("ScreenSketch", tl("Đã chép ảnh chụp màn hình", "Screenshot copied"), tl("Đã lưu vào thư mục ảnh chụp", "Saved to the screenshots folder"), 202611110852),
            note("Spotify", tl("Danh sách mới cho bạn", "New playlist for you"), tl("Nhạc tập trung buổi sáng", "Morning focus"), 202611110805)];
        let hours: Vec<weather::Hour> = (0..24).map(|i| {
            let hour = ((9 + i) % 24) as u8;
            let rain = match hour { 11 => 25, 14 => 40, 16 => 40, 17 => 70, _ => 0 };
            weather::Hour { hour, temp: if (6..18).contains(&hour) { 26.0 + (hour.min(13) - 6) as f32 } else { 25.0 }, rain, wind: 12.0, sky: if rain >= 50 { Sky::Rain } else { Sky::PartlyCloudy }, day: (6..18).contains(&hour) }
        }).collect();
        let wx = State { place: Some(Place { name: tl("Đà Nẵng", "Da Nang").into(), lat: 16.0, lon: 108.0 }),
            now: Some(Now { temp: 29.0, feels: 32.0, humidity: 78.0, wind: 9.0, sky: Sky::PartlyCloudy, day: true }), updated: Some(202611110930), hours, ..State::default() };
        let mut health = Health::default();
        (health.water_on, health.sit_on, health.taken_ml, health.water_mark, health.sitting_since) = (true, true, 750, Some(999_970), Some(999_958));
        let (focus, idle) = (Focus::demo(4, std::time::Duration::from_secs(7 * 60 + 18)), Focus::default());
        let now_secs = crate::usage::now_secs();
        let bar = |label: &str, weekly, used, hours: i64| Bar { label: label.into(), weekly, used, resets_at: now_secs + hours * 3600 };
        let mut snap = Snapshot::default();
        snap.apps[0] = Some(vec![bar(tl("5 giờ", "5 h"), false, 37.0, 3), bar(tl("Tuần", "Week"), true, 8.0, 150)]);
        snap.apps[1] = Some(vec![bar(tl("30 ngày", "30 days"), true, 14.0, 718)]);
        snap.plans[1] = Some("free".into());
        snap.updated[1] = Some(now_secs);
        snap.apps[2] = Some(vec![bar(tl("Gemini · Tuần", "Gemini · Week"), true, 0.4, 150), bar(tl("Claude · GPT · Tuần", "Claude · GPT · Week"), true, 36.0, 160)]);

        let at_row = Instant::now();
        let status = |app: &str, title: &str, body: &str, icon: &'static str, rows: Vec<Row>| Toast { app: app.into(), title: title.into(), body: body.into(), level: None, icon: Some(icon),
            image: None, open: None, badge: None, choices: Vec::new(), app_id: None, rows };
        let ask = |app: &str, title: &str, body: &str, choices: &[&str]| Toast { choices: choices.iter().map(|c| c.to_string()).collect(), ..status(app, title, body, ICON_WARN, Vec::new()) };
        let device = |name: &str, kind, battery: &str| Row { text: name.into(), at: at_row, icon: Some(device_icon(kind)), value: Some(battery.into()), low: false, state: RowState::Done, key: None };
        let wifi = status("Network", tl("Đã bật Wi-Fi", "Turned on Wi-Fi"), "", ICON_WIFI, vec![Row::line(tl("Đã kết nối Home-WiFi", "Connected to Home-WiFi").into(), at_row)]);
        let bluetooth = status("Network", tl("2 thiết bị Bluetooth", "2 Bluetooth devices"), "", ICON_BT,
            vec![device("UGREEN HiTune Max5c", crate::connectivity::DeviceKind::Headphones, "80%"), device(tl("Chuột không dây", "Wireless mouse"), crate::connectivity::DeviceKind::Mouse, "56%")]);
        let airplane = status("Network", tl("Chế độ máy bay Bật", "Airplane mode On"), "", ICON_AIRPLANE,
            vec![Row::line(tl("Bluetooth tắt", "Bluetooth off").into(), at_row), Row::line(tl("Wi-Fi tắt", "Wi-Fi off").into(), at_row)]);
        let plugged = Toast { badge: Some("82%".into()), ..status(tl("Pin", "Battery"), tl("Đang sạc", "Charging"), tl("Đã cắm sạc", "Charger connected"), ICON_PLUG, Vec::new()) };
        let built = status("Build", tl("Cargo hoàn tất", "Cargo finished"), "1m 15s", ICON_DONE, Vec::new());
        let claude = ask("Claude", tl("Duyệt lệnh", "Approve command"), tl("Cho phép chạy cargo build --release cho project này?", "Allow cargo build --release to run for this project?"),
            if english { &["Allow", "Deny", "In the app"] } else { &["Đồng ý", "Không đồng ý", "Trong app"] });
        let antigravity = ask("Antigravity", tl("Cho phép mcp", "Allow mcp"), "codebase-memory-mcp/get_architecture", if english { &["Allow", "Deny"] } else { &["Đồng ý", "Không"] });
        let date = tl("T4, 11/11", "Wed, 11/11");

        unsafe {
            use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let hwnd = CreateWindowExW(WS_EX_NOREDIRECTIONBITMAP, w!("STATIC"), w!("Promo"), WS_POPUP, 0, 0, w, h, None, None, None, None).unwrap();
            let mut renderer = Renderer::new().unwrap();
            renderer.grab = true;
            renderer.glass = false;
            (renderer.style, renderer.usage, renderer.usage_tab) = (Style::Pill, snap, 0);
            let mut notch = Notch::new(false);
            let mut robot = Robot::default();
            let (mut page, mut page_since, mut page_anim) = (Page::Music, 0.0f32, None::<(PageMorph<Page>, f32)>);
            let (mut live, mut charging, mut lyrics) = (false, false, false);
            let (mut banner, mut banner_at) = (None::<Toast>, 0.0f32);
            let clicks = [7.2, 8.5, 9.8, 11.1, 12.4, 13.7, 15.0, 16.3];
            let start = Instant::now();
            for i in 0..frames {
                let (now, before) = (i as f32 / fps, (i as f32 - 1.0) / fps);
                let at = |s: f32| before < s && now >= s;
                std::thread::sleep((start + std::time::Duration::from_secs_f32(now)).saturating_duration_since(Instant::now()));
                let mut show = None::<Toast>;
                if at(1.6) {
                    live = true;
                    notch.set_live(true);
                }
                if at(4.0) {
                    notch.on_enter();
                }
                if at(4.3) {
                    notch.on_dwell(true);
                    page_since = now;
                }
                if at(4.9) || at(6.6) {
                    lyrics = !lyrics;
                }
                if let Some(k) = clicks.iter().position(|&c| at(c)) {
                    let running = page_anim.map(|(m, t0): (PageMorph<Page>, f32)| m.at((now - t0) / anim::PAGE_MORPH_S));
                    page_anim = Some((PageMorph::start(running.as_ref(), page, PAGES[k + 1], 1), now));
                    page = PAGES[k + 1];
                    page_since = now;
                    notch.set_panel(panel_size(page));
                }
                if at(18.1) {
                    notch.on_leave();
                }
                for (s, t) in [(18.5, &wifi), (19.2, &bluetooth), (19.9, &airplane), (20.6, &plugged), (23.1, &built), (24.6, &claude), (26.0, &antigravity)] {
                    if at(s) {
                        show = Some(t.clone());
                    }
                }
                if at(20.6) {
                    charging = true;
                }
                if at(21.4) || at(24.3) || at(27.3) {
                    notch.on_alert_end();
                    banner = None;
                }
                if at(27.6) {
                    live = false;
                    notch.set_live(false);
                    robot.update(40, true);
                }
                if at(29.7) {
                    robot = Robot::default();
                    live = true;
                    notch.set_live(true);
                    page = Page::Music;
                    page_since = now;
                    notch.set_panel(panel_size(page));
                    notch.on_enter();
                    notch.on_dwell(true);
                    renderer.glass = true;
                    renderer.glass_style = GlassStyle::Flat;
                    if let Some(bg) = backdrop.as_deref() {
                        if let Ok(mut pass) = liquid::LiquidPass::new(&renderer.d3d) {
                            let _ = pass.hold_backdrop(&renderer.d3d, w as u32, h as u32, bg);
                            renderer.liquid = Some(pass);
                        }
                    }
                }
                if at(31.5) {
                    renderer.glass_style = GlassStyle::Raised;
                }
                if at(33.3) {
                    renderer.glass_style = GlassStyle::Liquid;
                }
                if at(35.3) {
                    notch.on_leave();
                }
                if let Some(t) = show {
                    let opening = notch.mode != Mode::Alert;
                    if t.choices.is_empty() && !opening {
                        notch.set_alert_status(t.rows.len() as u8);
                    } else if t.choices.is_empty() {
                        notch.on_alert(0);
                        notch.set_alert_rows(t.rows.len() as u8);
                    } else {
                        notch.on_alert_choice(renderer.banner_lines(&t.body, scale, false, true).clamp(1, 3) as u8);
                    }
                    if opening {
                        renderer.forget_morph("banner");
                    }
                    let width = if t.choices.is_empty() && t.badge.is_none() { renderer.status_banner_width(&t.title, &t.body, &t.rows, scale) } else { 0.0 };
                    notch.set_alert_width(width);
                    (banner, banner_at) = (Some(t), now);
                }
                notch.set_wide(lyrics && page == Page::Music && notch.mode == Mode::Expanded);
                notch.step(1.0 / fps);
                let morph = page_anim.map(|(m, t0)| m.at((now - t0) / anim::PAGE_MORPH_S));
                if morph.is_some_and(|m| m.done()) {
                    page_anim = None;
                }
                let eyes = robot.visible().then(|| robot.step(1.0 / fps, None, Mood::Normal));
                let track = song(62_000 + ((now - 1.6).max(0.0) * 1000.0) as u64);
                let mode = notch.mode;
                let copy_bubble = if (21.65..23.1).contains(&now) {
                    let age = now - 21.65;
                    let enter = ease_out_back((age / 0.38).min(1.0));
                    let leave = ease_out(((23.1 - now) / 0.22).min(1.0));
                    let k = enter.min(leave).clamp(0.0, 1.0);
                    let pct = (0.15 + 0.83 * (age / 1.35).clamp(0.0, 1.0)).clamp(0.0, 1.0);
                    Some(Bubble { kind: BubbleKind::Task(Some(pct), ICON_COPY), t: k, size: k, age })
                } else {
                    None
                };
                let view = View { mode, size: notch.size(), time: "09:41", date, battery: Some(Battery { percent: 82, charging, saver: false }),
                    banner: if mode == Mode::Alert { banner.as_ref() } else { None }, music: live.then_some(&track), live: notch.live, robot: eyes, phase: now,
                    banner_age: now - banner_at, lyrics: lyrics && page == Page::Music,
                    hovered: (mode == Mode::Expanded && (6.9..17.9).contains(&now)).then_some(Button::PageNext), page, morph,
                    list: ListView { counts: (4, 1), remind_before: 15, now: 202611110941, draft: "", editing: false, edit_item: None, caret: false, scroll: 0, note_pos: 0.0 },
                    todos: &todos, notes: &notes, focus: if page == Page::Focus && mode == Mode::Expanded { &focus } else { &idle }, health: HealthView { h: &health, now: 1_000_000, minute_of_day: 9 * 60 + 41, settings: None },
                    weather: &wx, page_age: if mode == Mode::Expanded { now - page_since } else { 0.0 }, chart_age: if mode == Mode::Expanded { now - page_since } else { 0.0 }, unit: weather::Unit::C, sun_view: false,
                    cal: crate::calendar::CalView { year: 2026, month: 11, sel: 11, today: (2026, 11, 11), zone: Some(7.0), lunar_on: true },
                    task: TaskView { tasks: Some(&promo_tasks), now: 202611110941, sel: None, pick: None }, bubble: copy_bubble };
                renderer.present(hwnd, 0, 0, w, h, scale, &view).unwrap();
                pipe.write_all(&renderer.grabbed).unwrap();
            }
            DestroyWindow(hwnd).unwrap();
        }
        drop(enc.stdin.take());
        assert!(enc.wait().unwrap().success());
    }
}
