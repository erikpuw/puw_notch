#![windows_subsystem = "windows"]

mod anim;
mod antigravity;
mod approve;
mod audio;
mod calendar;
mod connectivity;
mod music;
mod foobar;
mod focus;
mod health;
mod i18n;
mod icons;
mod itunes;
mod localsend;
mod lyrics;
mod monitor;
mod notch;
mod notify;
mod render;
mod robot;
mod screen;
mod hooks;
mod jsonedit;
mod settings_win;
mod status;
mod system;
mod task;
mod task_alert;
mod todo;
mod usage;
mod usb;
mod weather;
mod activity;

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering};
use std::time::{Duration, Instant};

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::{DwmGetCompositionTimingInfo, DWM_TIMING_INFO};
use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Power::{RegisterPowerSettingNotification, POWERBROADCAST_SETTING};
use windows::Win32::System::Threading::{CreateMutexW, GetCurrentProcess, ProcessPowerThrottling, SetProcessInformation, INFINITE, PROCESS_POWER_THROTTLING_CURRENT_VERSION, PROCESS_POWER_THROTTLING_EXECUTION_SPEED, PROCESS_POWER_THROTTLING_STATE};
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use connectivity::{Event, Net, RadioType, WM_CONN};
use notch::{Mode, Notch, ALERT_MS, DWELL_MS, MAX_H, MAX_W, STATUS_MS};
use music::WM_MUSIC;
use i18n::{fill, tr};
use audio::{WM_MIC, WM_VOLUME};
use status::{WM_LOCKKEY, WM_VOLUMEKEY};
use screen::WM_SCREENEVENT;
use notify::{Row, RowState, Toast};
use weather::WM_WEATHER;
use focus::Focus;
use render::{Bubble, BubbleKind, Button, Card, HealthView, ListView, Page, Renderer, View, LIST_ROWS, NOTE_ROWS, PAGES};

const WM_TRAY: u32 = WM_APP + 1;
const WM_AUTOSTART_DONE: u32 = WM_APP + 16;
const WM_MOUSELEAVE: u32 = 0x02A3;
const T_CHECK: usize = 2;
const T_DWELL: usize = 3;
const T_ALERT: usize = 4;
const T_CARET: usize = 6;
const T_SETTLE: usize = 7;
const T_CONN: usize = 8;
const CONN_MS: u32 = 1500;
const NOTE_MS: u32 = 3500;
const SETTLE_MS: u32 = 120;
const NOTES_MAX: usize = 30;
const CARET_MS: u32 = 530;
const CHECK_MS: u32 = 500;
const CHECK_IDLE_MS: u32 = 2000;
static ACTIVITY_SHOWN: AtomicBool = AtomicBool::new(true);
const TRIM_TICKS: u32 = 10;
const RETRIM_TICKS: u32 = 120;
const PAGE_TRIM_TICKS: u32 = 4;

fn trim_due(still: u32, after: u32) -> bool {
    still == after || (still > after && still % RETRIM_TICKS == 0)
}
const LIQUID_FAST_MS: u32 = 16;
const LIQUID_IDLE_MS: u32 = 250;
const LIQUID_BURST: Duration = Duration::from_millis(300);

fn liquid_poll_ms(now: Instant, fast_until: Instant) -> u32 {
    if now < fast_until { LIQUID_FAST_MS } else { LIQUID_IDLE_MS }
}
static BEAT: AtomicU64 = AtomicU64::new(0);
static WHERE: AtomicU8 = AtomicU8::new(0);
const STALL_MS: u64 = 6000;

fn unix_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

fn watchdog() {
    crate::system::spawn("watchdog", || {
        let mut said = false;
        loop {
            std::thread::sleep(Duration::from_secs(4));
            let (beat, here) = (BEAT.load(Ordering::Relaxed), WHERE.load(Ordering::Relaxed));
            if beat == 0 {
                continue;
            }
            let late = unix_ms().saturating_sub(beat);
            if late > STALL_MS && !said {
                said = true;
                system::log(&format!("window not answering for {} s (mode {}, page {})", late / 1000, here / 16, PAGES.get((here % 16) as usize).map_or("?", |p| p.name())));
            } else if late <= STALL_MS && said {
                said = false;
                system::log("window answers again");
            }
        }
    });
}
const MENU_SETTINGS: usize = 10;
const MENU_QUIT: usize = 12;
const MENU_ABOUT: usize = 16;
const REPO_URL: &str = "https://github.com/erikpuw/puw_notch";
const DONATE_URL: &str = "https://paypal.me/erikpuw";

struct SeekDrag {
    track: music::Track,
}

impl SeekDrag {
    fn new(track: &music::Track) -> Option<Self> {
        (track.can_seek && track.duration_ms > 0).then(|| Self { track: track.clone() })
    }

    fn update(&mut self, cx: f32, scale: f32, x: f32, wide: bool) {
        self.track.position_ms = render::seek_at(cx, scale, x, self.track.duration_ms, wide);
        self.track.at = None;
    }

    fn current(&self, track: Option<&music::Track>) -> bool {
        track.is_some_and(|t| t.can_seek && t.duration_ms > 0 && t.art_key == self.track.art_key && t.same_media(&self.track))
    }
}

struct App {
    hwnd: HWND,
    notch: Notch,
    renderer: Renderer,
    scale: f32,
    monitor: RECT,
    win: (i32, i32, i32, i32),
    monitor_choice: monitor::Choice,
    monitors: Vec<monitor::Monitor>,
    monitor_missing: bool,
    hidden: bool,
    tracking: bool,
    hover_in: bool,
    animating: bool,
    last_frame: Instant,
    taskbar_created: u32,
    time: String,
    date: String,
    battery: Option<system::Battery>,
    notifications: notify::Watcher,
    banner: Option<Toast>,
    banner_at: Instant,
    banner_swap_at: Option<Instant>,
    banner_paused: bool,
    lyrics_open: bool,
    usb_last: Option<(String, usb::Change, Instant)>,
    last_brightness: Option<u8>,
    audio: Option<audio::Audio>,
    mic_muted: Option<bool>,
    audio_ticks: u8,
    music: music::Music,
    usage: usage::Monitor,
    approve: approve::Server,
    approval: Option<approve::Pending>,
    hook_error: Option<String>,
    usage_watch: usage::Watch,
    usage_alerts: Vec<usage::Alert>,
    conn_queue: Vec<Toast>,
    conn_busy: bool,
    conn_list: Option<ConnList>,
    vpn_was_up: bool,
    vpn_lost: Option<Instant>,
    usage_tab: usize,
    usage_tab_chosen: bool,
    track: Option<music::Track>,
    seek_drag: Option<SeekDrag>,
    robot: robot::Robot,
    robot_on: bool,
    style: notch::Style,
    robot_at: Instant,
    paused_since: Option<Instant>,
    started: Instant,
    hovered_button: Option<Button>,
    last_foreground: Option<(isize, RECT)>,
    rested: u32,
    check_ms: u32,
    liquid_fast_until: Instant,
    liquid_polled: Instant,
    focus_mins: u64,
    logged_open: bool,
    last_gap_log: Option<Instant>,
    motion: MotionProbe,
    last_slow_tick: Option<Instant>,
    nav_open: bool,
    page: Page,
    todo: todo::Todo,
    tasks: task::Tasks,
    task_sel: Option<usize>,
    task_pick: (i32, u32),
    task_alert: Option<task_alert::Alert>,
    settings_win: Option<settings_win::SettingsWin>,
    task_pending: Vec<usize>,
    task_minute: u64,
    task_scroll: usize,
    today: u32,
    draft: String,
    editing: bool,
    edit_item: Option<usize>,
    caret: bool,
    todo_scroll: usize,
    notes: Vec<notify::Note>,
    note_scroll: usize,
    note_pos: f32,
    health: health::Health,
    activity: activity::Watch,
    reminder: Option<BubbleKind>,
    task_bubble: Option<(Option<f32>, &'static str)>,
    bubble_kind: Option<BubbleKind>,
    bubble_since: Instant,
    focus: Focus,
    settings_open: Option<Card>,
    page_anim: Option<(anim::PageMorph<Page>, Instant)>,
    icons_morphing: bool,
    active_page: Option<Page>,
    prev_foreground: HWND,
    high_surrogate: Option<u16>,
    weather: weather::Weather,
    wx: weather::State,
    city_draft: String,
    awaiting_city: bool,
    page_since: Instant,
    chart_since: Instant,
    unit: weather::Unit,
    sun_view: bool,
    cal_year: i32,
    cal_month: u32,
    cal_sel: u32,
    cal_lunar: bool,
    cal_zone: Option<f64>,
    cal_zone_at: Option<Instant>,
    unit_chosen: bool,
    localsend: localsend::LocalSend,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

impl App {
    fn find_monitor(&mut self) -> monitor::Monitor {
        self.monitors = monitor::enumerate();
        let found = monitor::resolve(&self.monitors, &self.monitor_choice);
        self.monitor_missing = found.is_some_and(|f| f.fallback);
        found.map_or_else(monitor::primary_fallback, |f| f.monitor.clone())
    }

    fn layout(&mut self) {
        let found = self.find_monitor();
        let (scale, win) = monitor::window_bounds(found.rect, found.dpi, MAX_W, MAX_H);
        if (self.monitor, self.scale) != (found.rect, scale) {
            let r = found.rect;
            let missing = if self.monitor_missing { ", the saved one is disconnected" } else { "" };
            system::log(&format!("notch on {} {} at {},{} ({}%){missing}", found.device, found.label(), r.left, r.top, found.scale_percent()));
        }
        (self.monitor, self.scale, self.win) = (found.rect, scale, win);
    }

    fn relayout(&mut self, reset_liquid: bool) {
        let (old_monitor, old_scale) = (self.monitor, self.scale);
        self.renderer.reset_placement();
        self.layout();
        let moved = self.monitor != old_monitor || (self.scale - old_scale).abs() > 0.001;
        if reset_liquid || moved {
            self.renderer.reset_liquid();
            self.bump_liquid_poll();
        }
        self.last_foreground = None;
        self.check_screen(self.notch.is_settled_rest());
        self.redraw();
        if moved {
            self.kick();
        }
        self.refresh_settings_win();
    }

    fn refresh_settings_win(&mut self) {
        if self.settings_win.is_some() {
            let model = self.settings_model();
            if let Some(win) = &mut self.settings_win {
                win.model = model;
                win.draw();
            }
        }
    }

    fn choose_monitor(&mut self, choice: monitor::Choice) {
        if self.monitor_choice.same(&choice) {
            return;
        }
        self.monitor_choice = choice;
        system::save_settings(self.settings());
        self.relayout(false);
    }

    fn liquid_active(&self) -> bool {
        !self.hidden && self.renderer.glass && self.renderer.glass_style == notch::GlassStyle::Liquid
    }

    fn bump_liquid_poll(&mut self) {
        self.liquid_fast_until = Instant::now() + LIQUID_BURST;
    }

    fn sync_page_work(&mut self) {
        let page = render::visible_page(self.notch.mode, self.hidden, self.page);
        self.music.set_pill_visible(!self.hidden && matches!(self.notch.mode, Mode::Collapsed | Mode::Peek));
        if self.active_page != page {
            self.active_page = page;
            self.music.set_page_open(page == Some(Page::Music));
            let notes = page.is_some() && render::page_shown(Page::Notify);
            self.renderer.set_page_open(notes);
            self.usage.set_page_open(page == Some(Page::Usage));
            self.localsend.set_page_open(page == Some(Page::LocalSend) && render::page_shown(Page::LocalSend));
            if page == Some(Page::LocalSend) {
                self.renderer.localsend = self.localsend.snapshot();
            }
            if notes { self.refresh_notes(); }
        }
    }

    fn redraw(&mut self) {
        self.sync_page_work();
        if self.hidden && self.notch.is_hidden() { return; }
        if self.sync_bubble() {
            self.kick();
        }
        if self.notch.mode != Mode::Expanded {
            self.page_since = Instant::now();
        }
        let eyes = self.robot_eyes();
        let (x, y, w, h) = self.win;
        let now = system::now_stamp();
        let cal = self.cal_view(now);
        let view = View {
            mode: self.notch.mode,
            size: self.notch.size(),
            time: &self.time,
            date: &self.date,
            battery: self.battery,
            banner: self.banner.as_ref(),
            music: self.seek_drag.as_ref().map(|drag| &drag.track).or(self.track.as_ref()),
            live: self.notch.live,
            robot: eyes,
            phase: self.started.elapsed().as_secs_f32(),
            banner_age: self.banner_at.elapsed().as_secs_f32(),
            lyrics: self.lyrics_wide(),
            hovered: self.hovered_button,
            page: self.page,
            morph: self.page_morph(),
            list: ListView {
                counts: self.todo.counts(self.today),
                remind_before: self.todo.remind_before,
                now,
                draft: if self.page == Page::Weather { &self.city_draft } else { &self.draft },
                editing: self.editing,
                edit_item: self.edit_item,
                caret: self.caret,
                scroll: self.scroll(),
                note_pos: self.note_pos,
            },
            todos: &self.todo.items,
            notes: &self.notes,
            focus: &self.focus, health: HealthView { h: &self.health, now: todo::minutes(now), minute_of_day: minute_of_day(now), settings: self.settings_open },
            weather: &self.wx,
            page_age: self.page_since.elapsed().as_secs_f32(),
            chart_age: self.page_since.max(self.chart_since).elapsed().as_secs_f32(),
            unit: self.unit, sun_view: self.sun_view, cal,
            task: render::TaskView { tasks: Some(&self.tasks), now, sel: self.task_sel, pick: (self.settings_open == Some(Card::TaskDate)).then_some(self.task_pick) },
            bubble: self.bubble_kind.filter(|_| !self.notch.bubble_gone()).map(|kind| Bubble { kind, t: self.notch.bubble(), size: self.notch.bubble_size(), age: self.bubble_since.elapsed().as_secs_f32() }),
        };
        self.renderer.banner_queued = self.conn_queue.iter().filter(|t| t.kind() == notify::BannerKind::Notification).count();
        self.renderer.banner_swap = self.banner_swap_at.map_or(1.0, |t0| (t0.elapsed().as_secs_f32() / anim::BANNER_SWAP_S).min(1.0));
        self.icons_morphing = self.renderer.present(self.hwnd, x, y, w, h, self.scale, &view).unwrap_or(false);
        if self.icons_morphing && !self.animating {
            self.kick();
        }
    }

    fn focus_ring_only(&mut self) -> bool {
        let now = Instant::now();
        let mins = self.focus.remaining(now).as_secs().div_ceil(60);
        let same_figure = std::mem::replace(&mut self.focus_mins, mins) == mins;
        let bubble_only = self.notch.mode != Mode::Expanded && !self.animating && self.bubble_kind == Some(BubbleKind::Focus);
        same_figure && bubble_only && self.renderer.ring_frame(self.focus.fill(self.focus.seg, now)).unwrap_or(false)
    }

    fn halo_live(&self) -> bool {
        !self.hidden && self.notch.mode == Mode::Expanded && self.renderer.halos_live()
    }

    fn liquid_poll_left_ms(&self, now: Instant) -> u32 {
        let since = now.saturating_duration_since(self.liquid_polled).as_millis();
        (self.liquid_wait_ms(now) as u128).saturating_sub(since) as u32
    }

    fn liquid_wait_ms(&self, now: Instant) -> u32 {
        self.renderer.liquid_wait_ms(now, liquid_poll_ms(now, self.liquid_fast_until))
    }

    fn wait_mode(&self) -> WaitMode {
        let now = Instant::now();
        if self.animating && !(self.hidden && self.notch.is_hidden()) {
            WaitMode::Animate(self.renderer.frame_waitable())
        } else if self.halo_live() {
            let halo_ms = self.renderer.halo_wait_ms().unwrap_or(0);
            let ms = if self.liquid_active() { halo_ms.min(self.liquid_poll_left_ms(now)) } else { halo_ms };
            if halo_ms == 0 { WaitMode::Animate(self.renderer.frame_waitable()) } else { WaitMode::Timed(ms) }
        } else if self.liquid_active() {
            WaitMode::Timed(self.liquid_wait_ms(now))
        } else {
            WaitMode::Idle
        }
    }

    fn sync_check_timer(&mut self) {
        let idle = self.notch.is_settled_rest()
            && !self.animating
            && !self.focus.running()
            && self.task_bubble.is_none()
            && self.conn_queue.is_empty()
            && !self.bars_active()
            && self.approval.is_none();
        let want = if idle { CHECK_IDLE_MS } else { CHECK_MS };
        if want != self.check_ms {
            self.check_ms = want;
            unsafe { SetTimer(Some(self.hwnd), T_CHECK, want, None) };
        }
    }

    fn on_wait_ready(&mut self) {
        if self.animating {
            self.frame();
            return;
        }
        let now = Instant::now();
        if self.liquid_active() && self.liquid_poll_left_ms(now) == 0 {
            self.liquid_polled = now;
            if self.renderer.poll_liquid_backdrop() {
                self.bump_liquid_poll();
                if !self.renderer.glass_frame().unwrap_or(false) {
                    self.redraw();
                }
                return;
            }
        }
        if self.halo_live() && !self.renderer.halo_frame().unwrap_or(false) {
            self.redraw();
        }
    }

    fn bubble_wanted(&self) -> Option<BubbleKind> {
        self.localsend
            .bubble_progress()
            .map(BubbleKind::LocalSend)
            .or(self.reminder)
            .or(self.task_bubble.map(|(p, glyph)| BubbleKind::Task(p, glyph)))
            .or(self.focus.running().then_some(BubbleKind::Focus))
    }

    fn sync_bubble(&mut self) -> bool {
        let want = self.bubble_wanted();
        if let (Some(w), Some(k)) = (want, self.bubble_kind) {
            if w.same_slot(k) {
                let changed = self.bubble_kind != Some(w);
                self.bubble_kind = Some(w);
                return self.notch.set_bubble(true) || changed;
            }
        }
        if !self.notch.bubble_gone() {
            return self.notch.set_bubble(false);
        }
        let changed = self.bubble_kind != want;
        if changed && want.is_some() {
            self.bubble_since = Instant::now();
        }
        self.bubble_kind = want;
        self.notch.set_bubble(want.is_some()) || changed
    }

    fn bubble_click(&mut self, x: f32, y: f32) -> bool {
        let Some(kind) = self.bubble_kind.filter(|_| self.renderer.bubble_hit(x, y)) else { return false };
        let page = match kind {
            BubbleKind::Focus => Page::Focus,
            BubbleKind::Drink | BubbleKind::Stand => {
                self.reminder = None;
                Page::Health
            }
            BubbleKind::Task(..) => return true,
            BubbleKind::LocalSend(_) => Page::LocalSend,
        };
        if render::page_shown(page) {
            self.cancel_task_edit();
            self.end_edit();
            self.page = page;
            self.hover_in = true;
            self.notch.open_panel();
        }
        self.kick();
        true
    }

    fn kick(&mut self) {
        self.sync_page_work();
        if self.hidden && self.notch.is_hidden() { return; }
        if !self.animating {
            self.animating = true;
            self.last_frame = Instant::now();
        }
        self.sync_check_timer();
    }

    fn bars_active(&self) -> bool {
        let playing = self.track.as_ref().is_some_and(|t| t.playing);
        let bars = playing && matches!(self.notch.mode, Mode::Collapsed | Mode::Peek);
        let aurora = playing && self.notch.mode == Mode::Expanded && self.page == Page::Music;
        !self.hidden && (bars || aurora || self.robot.visible())
    }

    fn settings(&self) -> system::Settings {
        system::Settings { pages: render::pages_on(), minimal: self.notch.minimal, lang: i18n::lang(), robot: self.robot_on, volume_keys: status::taking_volume_keys(), style: self.style, approve: self.approve.is_enabled(), place: self.wx.place.clone(), unit: self.unit_chosen.then_some(self.unit), sun_view: self.sun_view, notes_cleared: self.notifications.cleared(), activity: self.activity.enabled, glass: self.renderer.glass, glass_style: self.renderer.glass_style, theme: self.renderer.theme, glass_tint: self.renderer.glass_tint, glass_blur: self.renderer.glass_blur, monitor: self.monitor_choice.clone() }
    }

    fn refresh_robot(&mut self) {
        let allowed = self.robot_on && !self.hidden && self.notch.mode == Mode::Collapsed && !self.notch.live;
        if self.robot.update(idle_seconds(), allowed) || (self.robot.visible() && !self.animating) {
            self.kick();
        }
    }

    fn robot_eyes(&mut self) -> Option<robot::Eyes> {
        if !self.robot.visible() {
            self.robot_at = Instant::now();
            return None;
        }
        let dt = self.robot_at.elapsed().as_secs_f32().min(0.1);
        self.robot_at = Instant::now();
        let mut p = POINT::default();
        let cursor = unsafe { GetCursorPos(&mut p) }.is_ok().then(|| {
            let cx = (self.win.0 + self.win.2 / 2) as f32;
            let cy = self.win.1 as f32 + self.top_px() + self.notch.size()[1] * self.scale / 2.0;
            let (half_w, h) = (((self.monitor.right - self.monitor.left) as f32 / 2.0).max(1.0), ((self.monitor.bottom - self.monitor.top) as f32).max(1.0));
            (((p.x as f32 - cx) / half_w).clamp(-1.0, 1.0), ((p.y as f32 - cy) / h).clamp(-1.0, 1.0))
        });
        let mood = match self.battery {
            Some(b) if b.percent <= 20 && !b.charging => robot::Mood::Low,
            _ => robot::Mood::Normal,
        };
        Some(self.robot.step(dt, cursor, mood))
    }

    fn page_morph(&self) -> Option<anim::PageMorph<Page>> {
        self.page_anim.map(|(m, t0)| m.at(t0.elapsed().as_secs_f32() / anim::PAGE_MORPH_S))
    }

    fn change_page(&mut self, to: Page, dir: i32) {
        let running = self.page_morph();
        self.page_anim = Some((anim::PageMorph::start(running.as_ref(), self.page, to, dir), Instant::now()));
        self.page = to;
        self.chart_since = Instant::now();
    }

    fn frame(&mut self) {
        let now = Instant::now();
        let gap = (now - self.last_frame).as_secs_f32();
        let period = refresh_period_s();
        let dt = pace_dt(gap, period);
        self.last_frame = now;
        let limit = 0.08;
        if gap > limit && self.animating && self.last_gap_log.is_none_or(|t| t.elapsed().as_secs() >= 10) {
            self.last_gap_log = Some(now);
            system::log(&format!("late frame: {:.0} ms (mode {:?}, page {})", gap * 1000.0, self.notch.mode, self.page.name()));        }
        if self.notch.mode != Mode::Expanded {
            self.lyrics_open = false;
        }
        self.notch.set_wide(self.lyrics_wide());
        if self.nav_open && self.notch.mode != Mode::Expanded {
            self.nav_open = false;
            render::set_nav_open(false);
        }
        let [pw, ph] = render::panel_size(self.page);
        self.notch.set_panel([pw, ph + if self.nav_open { render::NAV_EXTRA } else { 0.0 }]);
        self.sync_bubble();
        let mut moving = self.notch.step(dt);
        if self.hidden && self.notch.is_hidden() {
            self.motion.reset();
            unsafe { let _ = ShowWindow(self.hwnd, SW_HIDE); }
            self.renderer.set_moving(false);
            self.animating = false;
            return;
        }
        if let Some(line) = self.motion.sample(moving, gap, period, self.notch.mode) {
            system::log(&line);
        }
        let goal = self.note_scroll as f32;
        if self.note_pos != goal {
            self.note_pos = anim::follow(self.note_pos, goal, dt, anim::LIST_GLIDE_RATE);
            if (goal - self.note_pos).abs() < 0.01 {
                self.note_pos = goal;
            }
            moving = true;
        }
        let morphing = match self.page_morph() {
            Some(m) if !m.done() => true,
            Some(_) => {
                self.page_anim = None;
                false
            }
            None => false,
        };
        let banner_swapping = match self.banner_swap_at {
            Some(t0) if t0.elapsed().as_secs_f32() < anim::BANNER_SWAP_S => true,
            Some(_) => {
                self.banner_swap_at = None;
                self.renderer.banner_prev = None;
                self.renderer.banner_swap = 1.0;
                false
            }
            None => false,
        };
        let alert_moving = if let Some(alert) = &mut self.task_alert {
            if alert.animating() {
                alert.draw(&self.tasks, system::now_stamp());
            }
            alert.animating()
        } else {
            false
        };
        self.renderer.set_moving(moving);
        self.redraw();
        if !moving && self.notch.mode != Mode::Alert && self.banner.is_some() {
            self.banner = None;
            self.banner_swap_at = None;
            self.banner_paused = false;
            self.renderer.banner_prev = None;
            self.renderer.banner_swap = 1.0;
            self.renderer.forget_morph("banner");
            self.activity.forget();
        }
        if !(moving || morphing || banner_swapping || self.icons_morphing || self.bars_active() || self.renderer.slow_frames || alert_moving) {
            self.animating = false;
            self.rested = 0;
            self.renderer.release_unseen(render::visible_page(self.notch.mode, self.hidden, self.page));
            if self.notch.is_settled_rest() {
                self.rested = TRIM_TICKS;
                self.trim_memory();
            }
        }
    }

    fn trim_memory(&mut self) {
        self.renderer.release_unseen(render::visible_page(self.notch.mode, self.hidden, self.page));
        self.renderer.trim_gpu();
        unsafe { let _ = windows::Win32::System::Threading::SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX); }
    }

    fn refresh_music(&mut self) {
        self.track = self.music.snapshot().filter(|_| render::page_shown(Page::Music));
        if self.seek_drag.as_ref().is_some_and(|drag| !drag.current(self.track.as_ref())) {
            self.cancel_seek();
        }
        let playing = self.track.as_ref().is_some_and(|t| t.playing);
        self.paused_since = if self.track.is_some() && !playing { Some(self.paused_since.unwrap_or_else(Instant::now)) } else { None };
        let live = music::shows_pill(playing, self.paused_since.map(|t| t.elapsed()));
        if self.notch.set_live(live) || (self.bars_active() && !self.animating) {
            self.kick();
        }
    }

    fn top_px(&self) -> f32 {
        (self.style.gap_at(self.notch.size()[1]) * self.scale).round()
    }

    fn set_nav(&mut self, open: bool) {
        if self.nav_open != open {
            self.nav_open = open;
            render::set_nav_open(open);
            system::log(if open { "page icons shown" } else { "page icons hidden" });
            self.kick();
        }
    }

    fn cursor_inside(&self) -> bool {
        let mut p = POINT::default();
        if unsafe { GetCursorPos(&mut p) }.is_err() {
            return false;
        }
        let (half, h) = notch::hover_area(self.notch.size());
        let h = if self.nav_open && self.notch.mode == Mode::Expanded { h.max(render::panel_size(self.page)[1] + render::NAV_EXTRA) } else { h };
        let (half, h) = (half * self.scale, h * self.scale);
        let cx = (self.win.0 + self.win.2 / 2) as f32;
        let (x, y) = (p.x as f32, (p.y - self.win.1) as f32);
        (x - cx).abs() <= half && y >= 0.0 && y <= h + self.top_px()
    }

    fn refresh_audio(&mut self) {
        let hwnd = self.hwnd;
        let Some(a) = &mut self.audio else { return };
        if a.watch_speaker(hwnd) {
            connectivity::nudge();
        }
        if a.watch_mic(hwnd) || self.mic_muted.is_none() {
            self.mic_muted = a.mic_muted();
        }
    }

    fn mic_changed(&mut self, muted: bool) {
        if self.mic_muted.replace(muted) == Some(muted) {
            return;
        }
        let (title, icon) = if muted { (tr("Đã tắt mic", "Mic off"), render::ICON_MIC_OFF) } else { (tr("Đã bật mic", "Mic on"), render::ICON_MIC) };
        self.show_banner(status_toast("Mic", title.to_string(), "", None, icon), STATUS_MS);
    }

    fn usb_changed(&mut self, change: usb::Change, path: &str) {
        let Some(id) = usb::instance_id(path) else { return };
        let now = Instant::now();
        if usb::is_root_hub(path) || usb::is_repeat(self.usb_last.as_ref(), &id, change, now) {
            return;
        }
        self.usb_last = Some((id, change, now));
        let (state, icon) = match change {
            usb::Change::Arrived => (tr("Đã kết nối", "Connected"), render::ICON_USB),
            usb::Change::Removed => (tr("Đã ngắt kết nối", "Disconnected"), render::ICON_USB_OUT),
        };
        self.show_banner(status_toast("USB", usb::device_name(path), state, None, icon), ALERT_MS);
    }

    fn release_stale_hover(&mut self) {
        let lbtn_down = unsafe { GetAsyncKeyState(VK_LBUTTON.0 as i32) } < 0;
        if self.seek_drag.is_some() && !lbtn_down {
            self.cancel_seek();
        }
        if lbtn_down
            && self.seek_drag.is_none()
            && !self.hidden
            && render::page_shown(Page::LocalSend)
            && self.banner_target().is_none()
            && self.approval.is_none()
            && self.notch.mode != Mode::Expanded
            && self.cursor_inside()
        {
            self.page = Page::LocalSend;
            self.hover_in = true;
            self.notch.open_panel();
            self.kick();
            return;
        }
        if !self.cursor_inside() {
            self.resume_banner();
        }
        let typing = self.editing && matches!(self.page, Page::Todo | Page::Weather);
        if self.seek_drag.is_some() || !notch::hover_stale(self.notch.mode, self.hover_in, typing, self.cursor_inside()) {
            return;
        }
        self.hover_in = false;
        self.tracking = false;
        self.hovered_button = None;
        unsafe { let _ = KillTimer(Some(self.hwnd), T_DWELL); }
        self.notch.on_leave();
        self.kick();
    }

    fn keep_on_top(&self) {
        if self.hidden {
            return;
        }
        let p = self.renderer.placed();
        let mut actual = RECT::default();
        let drifted = p.2 > 0
            && p.3 > 0
            && unsafe { GetWindowRect(self.hwnd, &mut actual) }.is_ok()
            && (actual.left, actual.top, actual.right - actual.left, actual.bottom - actual.top) != p;
        if drifted {
            unsafe { let _ = SetWindowPos(self.hwnd, Some(HWND_TOPMOST), p.0, p.1, p.2, p.3, SWP_NOACTIVATE); }
        } else if screen::buried(self.hwnd) {
            unsafe { let _ = SetWindowPos(self.hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); }
        }
    }

    fn beat(&mut self) {
        BEAT.store(unix_ms(), Ordering::Relaxed);
        WHERE.store(self.notch.mode as u8 * 16 + PAGES.iter().position(|p| *p == self.page).unwrap_or(0) as u8, Ordering::Relaxed);
        let open = self.notch.mode == Mode::Expanded;
        if open != self.logged_open {
            self.logged_open = open;
            system::log(&if open { format!("panel open: {}", self.page.name()) } else { "panel closed".to_string() });
        }
    }

    fn check_screen(&mut self, sample: bool) {
        let cx = self.win.0 + self.win.2 / 2;
        let pill_w = notch::target(Mode::Collapsed, self.notch.live)[0];
        match screen::check(self.hwnd, cx, self.monitor, self.scale, pill_w, sample, &mut self.last_foreground) {
            screen::Check::Fullscreen => self.set_hidden(true),
            screen::Check::Settling => {
                self.set_hidden(false);
                unsafe { SetTimer(Some(self.hwnd), T_SETTLE, SETTLE_MS, None) };
            }
            screen::Check::Unknown => self.set_hidden(false),
            screen::Check::Busy(busy) => {
                self.set_hidden(false);
                if sample {
                    let before = self.notch.mode;
                    self.notch.report_busy(busy);
                    if self.notch.mode != before {
                        let fg = screen::class_name(unsafe { GetForegroundWindow() });
                        system::log(&if busy { format!("thin line: content under the pill, foreground {fg}") } else { "back to the pill".to_string() });
                        self.kick();
                    }
                    if !busy && self.notch.obstructed() {
                        unsafe { SetTimer(Some(self.hwnd), T_SETTLE, SETTLE_MS, None) };
                    }
                }
            }
        }
    }

    fn check_tasks(&mut self) {
        let now = system::now_stamp();
        let minute_changed = now != self.task_minute;
        if minute_changed {
            let starting = self.task_minute == 0;
            self.task_minute = now;
            for i in self.tasks.due_now(now, starting) {
                if !self.task_pending.contains(&i) {
                    self.task_pending.push(i);
                }
            }
        }
        if self.task_pending.is_empty() || self.hidden {
            if minute_changed {
                if let Some(alert) = &mut self.task_alert {
                    alert.draw(&self.tasks, now);
                }
            }
            return;
        }
        let pending = std::mem::take(&mut self.task_pending);
        match &mut self.task_alert {
            Some(alert) => {
                for i in pending {
                    if !alert.shown.contains(&i) {
                        alert.shown.push(i);
                    }
                }
            }
            None => self.task_alert = task_alert::Alert::open(self.monitor, self.scale, pending),
        }
        if let Some(alert) = &mut self.task_alert {
            alert.draw(&self.tasks, now);
            if alert.animating() {
                self.kick();
            }
        }
    }

    fn choose_task(&mut self, choice: task_alert::Choice) {
        let Some(alert) = &mut self.task_alert else { return };
        let now = system::now_stamp();
        let picked = alert.take(choice);
        for i in picked {
            match choice {
                task_alert::Choice::Done(_) => self.tasks.mark_done(i, now),
                _ => self.tasks.not_yet(i, now),
            }
        }
        if alert.shown.is_empty() {
            self.task_alert = None;
        } else {
            alert.hovered = None;
            alert.draw(&self.tasks, now);
        }
        self.redraw();
    }

    fn handle_alert(&mut self, msg: u32, wp: WPARAM, lp: LPARAM) -> Option<LRESULT> {
        let alert = self.task_alert.as_mut()?;
        let now = system::now_stamp();
        match msg {
            WM_MOUSEMOVE => {
                let hit = alert.hit((lp.0 & 0xffff) as i16 as f32, ((lp.0 >> 16) & 0xffff) as i16 as f32);
                if hit != alert.hovered {
                    alert.hovered = hit;
                    alert.draw(&self.tasks, now);
                }
            }
            WM_LBUTTONUP => {
                let hit = alert.hit((lp.0 & 0xffff) as i16 as f32, ((lp.0 >> 16) & 0xffff) as i16 as f32);
                if let Some(choice) = hit.filter(|_| !alert.locked()) {
                    self.choose_task(choice);
                }
            }
            WM_KEYDOWN => {
                if let Some(choice) = task_alert::key_choice(wp.0 as u16, &alert.shown).filter(|_| !alert.locked()) {
                    self.choose_task(choice);
                }
            }
            _ => return None,
        }
        Some(LRESULT(0))
    }

    fn tick(&mut self) {
        if self.editing && unsafe { GetForegroundWindow() } != self.hwnd {
            self.end_edit();
        }
        self.check_tasks();
        self.beat();
        let mut lap = Instant::now();
        let mut laps = [0u32; 6];
        let mut mark = |i: usize, lap: &mut Instant| {
            laps[i] = lap.elapsed().as_micros() as u32;
            *lap = Instant::now();
        };
        self.keep_on_top();
        self.release_stale_hover();
        let (time, date) = system::clock();
        let battery = system::battery_cached();
        mark(0, &mut lap);
        let mut changed = (&time, &date, battery) != (&self.time, &self.date, self.battery);
        if let (Some(old), Some(new)) = (self.battery, battery) {
            for e in system::power_events(old, new) {
                match e {
                    system::PowerEvent::Full => self.robot.full_battery(true),
                    system::PowerEvent::Unplugged => self.robot.full_battery(false),
                    _ => {}
                }
                self.show_banner(power_toast(e, new), STATUS_MS * 2);
            }
        }
        (self.time, self.date, self.battery) = (time, date, battery);
        let today = system::today();
        if today != self.today {
            self.today = today;
            changed |= self.todo.new_day(today);
            self.health.new_day(today);
            self.clamp_scroll();
        }
        self.audio_ticks = self.audio_ticks.wrapping_add(1);
        if self.audio_ticks % 4 == 0 {
            self.refresh_audio();
        }
        mark(1, &mut lap);
        self.refresh_music();
        self.refresh_robot();
        mark(2, &mut lap);
        changed |= self.notch.mode == Mode::Expanded && self.page == Page::Music && self.track.as_ref().is_some_and(|t| t.playing);
        changed |= self.notch.mode == Mode::Alert && self.approval.is_some();
        if self.focus.running() && self.audio_ticks % 2 == 0 {
            changed |= !self.focus_ring_only();
        }

        let sample = self.notch.is_settled_rest();
        let open_still = matches!(self.notch.mode, Mode::Expanded | Mode::Alert) && !self.animating && self.notch.is_settled();
        if sample || open_still {
            let target = if sample { TRIM_TICKS } else { PAGE_TRIM_TICKS };
            let step = (self.check_ms / CHECK_MS).max(1);
            let mut should_trim = false;
            for _ in 0..step {
                self.rested = self.rested.saturating_add(1);
                if trim_due(self.rested, target) {
                    should_trim = true;
                }
            }
            if should_trim {
                self.trim_memory();
            }
        } else {
            self.rested = 0;
        }
        self.check_screen(sample);

        mark(3, &mut lap);
        self.remind();
        self.focus_tick();
        self.usage_banner();
        mark(4, &mut lap);

        let now = Instant::now();
        if self.conn_list.as_mut().is_some_and(|l| l.expire(now)) {
            let t = self.conn_list.as_ref().map(|l| (list_toast(l), l.life_ms(now)));
            if let Some((t, ms)) = t {
                self.show_connection_list(t, ms, false);
            }
        }
        let current = self.activity.poll(Instant::now(), self.hwnd.0 as isize);
        self.activity_banner(current);
        if !self.conn_busy && !self.conn_queue.is_empty() && !self.hidden && self.notch.mode != Mode::Expanded && self.approval.is_none() {
            self.next_connection_banner();
        }

        mark(5, &mut lap);
        let total: u32 = laps.iter().sum();
        if total > 30_000 && self.last_slow_tick.is_none_or(|t| t.elapsed().as_secs() >= 10) {
            self.last_slow_tick = Some(Instant::now());
            system::log(&format!("slow tick: {} ms (clock+battery {}, audio {}, music+robot {}, screen {}, reminders {}, notifications {} us)", total / 1000, laps[0], laps[1], laps[2], laps[3], laps[4], laps[5]));
        }
        if changed && !self.animating {
            self.redraw();
        }
        self.sync_check_timer();
    }

    fn pause_banner(&mut self) {
        if self.notch.mode == Mode::Alert
            && self.banner.as_ref().is_some_and(|b| b.kind() == notify::BannerKind::Notification)
            && !self.banner_paused
        {
            self.banner_paused = true;
            unsafe {
                let _ = KillTimer(Some(self.hwnd), T_ALERT);
                let _ = KillTimer(Some(self.hwnd), T_CONN);
            }
        }
    }

    fn resume_banner(&mut self) {
        if !self.banner_paused {
            return;
        }
        self.banner_paused = false;
        if self.notch.mode == Mode::Alert {
            unsafe { SetTimer(Some(self.hwnd), T_ALERT, 3000, None); }
            if !self.conn_queue.is_empty() {
                self.conn_busy = true;
                unsafe { SetTimer(Some(self.hwnd), T_CONN, 2500, None); }
            }
        }
    }

    fn banner_target(&self) -> Option<&str> {
        self.banner.as_ref().filter(|_| self.notch.mode == Mode::Alert).and_then(|b| b.image.as_deref().or(b.open.as_deref()))
    }

    fn show_banner(&mut self, t: Toast, ms: u32) -> bool {
        if self.approval.is_some() && t.choices.is_empty() {
            return false;
        }
        let lines = if !t.choices.is_empty() {
            self.renderer.banner_lines(&t.body, self.scale, false, true).clamp(1, 3) as u8
        } else if t.icon.is_none() && !t.body.is_empty() {
            self.renderer.banner_lines(&t.body, self.scale, t.image.is_some(), false).min(notch::BANNER_MAX_LINES) as u8
        } else {
            0
        };
        let opening = self.notch.mode != Mode::Alert;
        let shown = if t.choices.is_empty() { self.notch.on_alert(lines) } else { self.notch.on_alert_choice(lines) };
        if self.hidden || !shown {
            return false;
        }
        if opening {
            self.renderer.forget_morph("banner");
        }
        if t.icon.is_some() && t.choices.is_empty() && t.badge.is_none() {
            let width = self.renderer.status_banner_width(&t.title, &t.body, &t.rows, self.scale);
            self.notch.set_alert_width(width);
        }
        self.notch.set_alert_rows(t.rows.len() as u8);
        if !opening
            && self.banner.as_ref().is_some_and(|b| b.kind() == notify::BannerKind::Notification)
            && t.kind() == notify::BannerKind::Notification
        {
            self.renderer.banner_prev = self.banner.take();
            self.banner_swap_at = Some(Instant::now());
            self.renderer.banner_swap = 0.0;
        } else {
            self.renderer.banner_prev = None;
            self.banner_swap_at = None;
            self.renderer.banner_swap = 1.0;
        }
        self.banner = Some(t);
        self.banner_at = Instant::now();
        if self.banner_paused {
            unsafe { let _ = KillTimer(Some(self.hwnd), T_ALERT); }
        } else {
            unsafe { SetTimer(Some(self.hwnd), T_ALERT, ms, None) };
        }
        self.kick();
        true
    }

    fn activity_banner(&mut self, current: Option<activity::LiveActivity>) {
        let next = current.map(|a| (a.progress, activity_icon(a.kind)));
        let changed = next != self.task_bubble;
        self.task_bubble = next;
        if self.task_bubble.is_none() {
            if let Some(a) = self.activity.take_finished() {
                self.show_activity(activity_toast(&a), ALERT_MS);
            }
        }
        if changed && !self.animating {
            if self.sync_bubble() {
                self.kick();
            } else {
                self.redraw();
            }
        }
    }

    fn show_connection_list(&mut self, t: Toast, ms: u32, replaces: bool) {
        if self.approval.is_some() {
            self.wait_for_room(t);
            return;
        }
        if self.notch.mode == Mode::Alert && self.banner.as_ref().is_some_and(|b| (replaces || b.app == t.app) && b.choices.is_empty()) {
            let width = if t.badge.is_none() { self.renderer.status_banner_width(&t.title, &t.body, &t.rows, self.scale) } else { 0.0 };
            self.notch.set_alert_width(width);
            self.notch.set_alert_status(t.rows.len() as u8);
            self.banner = Some(t);
            unsafe { SetTimer(Some(self.hwnd), T_ALERT, ms, None) };
            self.kick();
        } else if !self.show_banner(t.clone(), ms) {
            self.wait_for_room(t);
        }
    }

    fn wait_for_room(&mut self, t: Toast) {
        if self.hidden {
            return;
        }
        self.conn_queue.retain(|q| q.app != t.app);
        self.conn_queue.push(t);
    }

    fn next_connection_banner(&mut self) {
        if self.conn_queue.is_empty() {
            self.conn_busy = false;
            unsafe { let _ = KillTimer(Some(self.hwnd), T_CONN); }
            return;
        }
        let t = self.conn_queue.remove(0);
        let opening = self.notch.mode != Mode::Alert;
        let spacing = if t.icon.is_none() {
            if opening { 4500 } else { NOTE_MS }
        } else {
            CONN_MS
        };
        let alert_ms = if self.conn_queue.is_empty() { ALERT_MS } else { spacing + 1500 };
        if !self.show_banner(t.clone(), alert_ms) {
            if !self.hidden {
                self.conn_queue.insert(0, t);
            }
            self.conn_busy = false;
            unsafe { let _ = KillTimer(Some(self.hwnd), T_CONN); }
            return;
        }
        self.conn_busy = true;
        unsafe { SetTimer(Some(self.hwnd), T_CONN, spacing, None) };
    }

    fn show_activity(&mut self, t: Toast, ms: u32) {
        if self.approval.is_some() {
            return;
        }
        if self.notch.mode != Mode::Alert {
            let mode = self.notch.mode;
            let hidden = self.hidden;
            let shown = self.show_banner(t, ms);
            if ACTIVITY_SHOWN.swap(shown, Ordering::Relaxed) != shown {
                system::log(&format!("live activity banner {}: notch mode {mode:?}, hidden {hidden}", if shown { "shown" } else { "refused" }));
            }
        } else if self.banner.as_ref().is_some_and(|b| (b.app == t.app || (is_activity_app(&b.app) && is_activity_app(&t.app))) && b.icon.is_some() && b.choices.is_empty()) {
            let width = self.renderer.status_banner_width(&t.title, &t.body, &t.rows, self.scale);
            self.notch.set_alert_width(width);
            self.banner = Some(t);
            unsafe { SetTimer(Some(self.hwnd), T_ALERT, ms, None) };
            self.kick();
        }
    }

    fn approve_next(&mut self) {
        if self.approval.is_some() {
            return;
        }
        while let Some(p) = self.approve.next() {
            if !self.approve.is_enabled() || self.approve.take_cancelled(p.id) {
                p.answer(approve::Answer::Ask);
                continue;
            }
            let choices = if p.options.is_empty() { vec![tr("Đồng ý", "Allow").to_string(), tr("Không", "Deny").to_string()] } else { p.options.clone() };
            let (title, body) = approve::format_banner(&p.title, &p.detail, !p.options.is_empty());
            let toast = Toast { app: p.app.clone(), title, body, level: None, icon: Some(render::ICON_WARN), image: None, open: None, badge: None, choices, app_id: None, rows: Vec::new() };
            if self.show_banner(toast, approve::BANNER.as_millis() as u32) {
                self.approval = Some(p);
                return;
            }
            p.answer(approve::Answer::Busy);
        }
    }

    fn finish_approval(&mut self, answer: approve::Answer) {
        let Some(p) = self.approval.take() else { return };
        p.answer(answer);
        unsafe { let _ = KillTimer(Some(self.hwnd), T_ALERT); }
        self.notch.on_alert_end();
        self.kick();
        self.approve_next();
    }

    fn usage_banner(&mut self) {
        if !render::page_shown(Page::Usage) {
            return;
        }
        let Some(alert) = self.usage_alerts.first() else { return };
        let now = usage::now_secs();
        let (title, body) = alert.text(now);
        let toast = status_toast(tr("Giới hạn", "Limits"), title, &body, Some(alert.bar.used / 100.0), render::ICON_WARN);
        if self.show_banner(toast, ALERT_MS) {
            self.usage_alerts.remove(0);
        }
    }

    fn focus_tick(&mut self) {
        if !render::page_shown(Page::Focus) {
            return;
        }
        if let Some(done) = self.focus.tick(Instant::now()) {
            if self.show_banner(focus_toast(done), ALERT_MS) {
                self.page = Page::Focus;
            }
        }
    }

    fn remind(&mut self) {
        if self.notch.mode == Mode::Alert {
            return;
        }
        let now = system::now_stamp();
        let hhmm = |d: u64| format!("{:02}:{:02}", d / 100 % 100, d % 100);
        let (tasks, health) = (render::page_shown(Page::Todo), render::page_shown(Page::Health));
        for (i, ring) in self.todo.rings(now).into_iter().filter(|_| tasks) {
            let Some(item) = self.todo.items.get(i) else { continue };
            let at = item.at.unwrap_or(now);
            let when = match ring {
                todo::Ring::Soon => format!("{} · {}", fill(tr("Còn {0} phút", "In {0} min"), &[&(todo::minutes(at) - todo::minutes(now))]), hhmm(at)),
                todo::Ring::Now => format!("{} · {}", tr("Đến giờ", "It's time"), hhmm(at)),
            };
            let toast = status_toast(tr("Nhắc ghi chú", "Note reminder"), item.text.clone(), &when, None, render::ICON_REMINDER);
            if !self.show_banner(toast, ALERT_MS) {
                return;
            }
            self.todo.mark(i, ring);
            if render::page_shown(Page::Todo) {
                if self.page != Page::Todo {
                    self.cancel_task_edit();
                }
                self.page = Page::Todo;
            }
            return;
        }
        let goal = self.health.goal_ml;
        if !health {
            return;
        }
        let mut ringed = false;
        for ring in self.health.tick(todo::minutes(now), minute_of_day(now), idle_seconds()) {
            ringed = true;
            match ring {
                health::Ring::Drink => self.reminder = Some(BubbleKind::Drink),
                health::Ring::StandUp => self.reminder = Some(BubbleKind::Stand),
                health::Ring::GoalReached => {
                    let toast = status_toast(tr("Uống nước", "Water"), fill(tr("Đạt mục tiêu {0} L hôm nay", "Goal of {0} L reached today"), &[&format!("{:.1}", goal as f32 / 1000.0)]), "", Some(1.0), render::ICON_DROP);
                    if self.show_banner(toast, ALERT_MS) && render::page_shown(Page::Health) {
                        self.page = Page::Health;
                    }
                }
            }
        }
        if !self.animating {
            if ringed && self.sync_bubble() {
                self.kick();
            } else if ringed || (self.notch.mode == Mode::Expanded && self.page == Page::Health) {
                self.redraw();
            }
        }
    }

    fn cal_view(&mut self, now: u64) -> calendar::CalView {
        let date = (now / 10_000) as u32;
        let today = ((date / 10_000) as i32, date / 100 % 100, date % 100);
        if self.cal_year == 0 {
            (self.cal_year, self.cal_month, self.cal_sel) = today;
        }
        if self.page == Page::Calendar && self.cal_zone_at.is_none_or(|t| t.elapsed() >= Duration::from_secs(3)) {
            self.cal_zone = calendar::lunar_zone(&calendar::region());
            self.cal_zone_at = Some(Instant::now());
        }
        calendar::CalView { year: self.cal_year, month: self.cal_month, sel: self.cal_sel, today, zone: self.cal_zone, lunar_on: self.cal_lunar && self.cal_zone.is_some() }
    }

    fn scroll(&self) -> usize {
        match self.page {
            Page::Notify => self.note_scroll,
            Page::Task => self.task_scroll,
            Page::LocalSend => self.renderer.localsend.button_mask(),
            _ => self.todo_scroll,
        }
    }

    fn rows(&self) -> usize {
        match self.page {
            Page::Todo => self.todo.items.len(),
            Page::Task => self.tasks.items.len(),
            Page::Notify => self.notes.len(),
            Page::Weather => usize::from(self.wx.now.is_some()),
            Page::LocalSend => self.renderer.localsend.devices.len(),
            _ => 0,
        }
    }

    fn refresh_notes(&mut self) {
        self.notifications.request_refresh(NOTES_MAX, system::utc_offset_min());
    }

    fn hit(&self, x: f32, y: f32) -> Option<Button> {
        render::hit_button(self.win.2 as f32 / 2.0, self.scale, x, y, self.track.as_ref(), self.page, self.rows(), self.scroll(), self.settings_open, self.lyrics_wide())
    }

    fn lyrics_wide(&self) -> bool {
        self.lyrics_open && self.page == Page::Music && self.notch.mode == Mode::Expanded
    }

    fn cancel_seek(&mut self) {
        if self.seek_drag.take().is_some() {
            unsafe { if GetCapture() == self.hwnd { let _ = ReleaseCapture(); } }
        }
    }

    fn update_seek(&mut self, x: f32) {
        let wide = self.lyrics_wide();
        if let Some(drag) = &mut self.seek_drag {
            drag.update(self.win.2 as f32 / 2.0, self.scale, x, wide);
        }
        self.redraw();
    }

    fn click(&mut self, x: f32, y: f32) {
        if self.notch.mode != Mode::Expanded {
            return;
        }
        let Some(button) = self.hit(x, y) else { return };
        match button {
            Button::Previous => self.music.send(music::Cmd::Previous),
            Button::PlayPause => self.music.send(music::Cmd::PlayPause),
            Button::Next => self.music.send(music::Cmd::Next),
            Button::Shuffle => if let Some(t) = self.music.snapshot() { self.music.send(music::Cmd::Shuffle(!t.shuffle)) },
            Button::Repeat => if let Some(t) = self.music.snapshot() { self.music.send(music::Cmd::Repeat(t.repeat.next())) },
            Button::Seek => return,
            Button::Lyrics => {
                self.lyrics_open = !self.lyrics_open;
                self.kick();
            }
            Button::UsageTab(i) => {
                (self.usage_tab, self.usage_tab_chosen) = (i, true);
                self.renderer.usage_tab = i;
                self.kick();
            }
            Button::Dots => self.set_nav(true),
            Button::GoPage(target) => {
                self.cancel_task_edit();
                self.end_edit();
                if target != self.page {
                    let from = PAGES.iter().position(|p| *p == self.page).unwrap_or(0);
                    let to = PAGES.iter().position(|p| *p == target).unwrap_or(0);
                    self.change_page(target, if to > from { 1 } else { -1 });
                    self.settings_open = None;
                }
                self.kick();
            }
            Button::PagePrev | Button::PageNext => {
                self.cancel_task_edit();
                self.end_edit();
                let dir = if button == Button::PageNext { 1 } else { -1 };
                let mut i = PAGES.iter().position(|p| *p == self.page).unwrap_or(0) as i32;
                let next = loop {
                    i = (i + dir).rem_euclid(PAGES.len() as i32);
                    if render::page_shown(PAGES[i as usize]) {
                        break PAGES[i as usize];
                    }
                };
                self.change_page(next, dir);
                self.settings_open = None;
                self.kick();
            }
            Button::ListInput => self.begin_edit(),
            Button::ListClear => {
                if self.page == Page::Weather || self.edit_item.is_none() {
                    self.draft_mut().clear();
                }
                self.begin_edit();
            }
            Button::ListEdit(i) => {
                self.draft = self.todo.edit_text(i, self.today);
                self.edit_item = Some(i);
                self.begin_edit();
            }
            Button::ListToggle(i) => {
                self.cancel_task_edit();
                self.todo.toggle(i, self.today);
            }
            Button::ListDelete(i) => {
                self.cancel_task_edit();
                self.todo.remove(i);
                self.clamp_scroll();
            }
            Button::CityOff => {
                self.weather.clear();
                self.wx = self.weather.snapshot();
                self.awaiting_city = false;
                system::save_settings(self.settings());
            }
            Button::Unit(unit) => {
                (self.unit, self.unit_chosen) = (unit, true);
                system::save_settings(self.settings());
            }
            Button::SunToggle => {
                self.sun_view = !self.sun_view;
                self.page_since = Instant::now();
                system::save_settings(self.settings());
            }
            Button::CalPrev | Button::CalNext => {
                let delta = if button == Button::CalNext { 1 } else { -1 };
                (self.cal_year, self.cal_month) = calendar::shift_month(self.cal_year, self.cal_month, delta);
                let date = system::today();
                let (ty, tm, td) = ((date / 10_000) as i32, date / 100 % 100, date % 100);
                self.cal_sel = if (ty, tm) == (self.cal_year, self.cal_month) { td } else { 1 };
            }
            Button::CalCell(i) => {
                let (cy, cm, cd, _) = calendar::cell_date(self.cal_year, self.cal_month, i);
                (self.cal_year, self.cal_month, self.cal_sel) = (cy, cm, cd);
            }
            Button::CalMode(on) if self.cal_zone.is_some() => self.cal_lunar = on,
            Button::CalMode(_) => {}
            Button::NoteOpen(i) => {
                if let Some(target) = self.notes.get(i).and_then(|n| n.open.as_deref()) {
                    open_target(target);
                }
            }
            Button::NotesClear => {
                self.notifications.clear(NOTES_MAX, system::utc_offset_min());
                system::save_settings(self.settings());
            }
            Button::Gear(card) => self.settings_open = if self.settings_open == Some(card) { None } else { Some(card) },
            Button::RemindStep(dir) => self.todo.step_remind(dir, system::now_stamp()),
            Button::Drink => {
                self.health.drink(todo::minutes(system::now_stamp()));
                self.reminder = self.reminder.filter(|r| *r != BubbleKind::Drink);
            }
            Button::Snooze => {
                self.health.snooze(todo::minutes(system::now_stamp()));
                self.reminder = self.reminder.filter(|r| *r != BubbleKind::Drink);
            }
            Button::Stood => {
                self.health.stood_up(todo::minutes(system::now_stamp()));
                self.reminder = self.reminder.filter(|r| *r != BubbleKind::Stand);
            }
            Button::Step(set, dir) => self.health.change(set, dir),
            Button::Toggle(set) => self.health.change(set, 1),
            Button::FocusPlay => self.focus.toggle(Instant::now()),
            Button::FocusReset => self.focus.reset(),
            Button::FocusSkip => self.focus.skip(Instant::now()),
            Button::FocusMode(kind) => self.focus.pick(kind, Instant::now()),
            Button::FocusSeg(seg) => self.focus.jump(seg, Instant::now()),
            Button::TaskSwitch => {
                self.tasks.enabled = !self.tasks.enabled;
                self.tasks.save();
            }
            Button::TaskEdit => self.settings_open = Some(Card::TaskEdit),
            Button::TaskRow(i) => {
                self.task_sel = Some(i);
                self.settings_open = Some(Card::TaskEdit);
            }
            Button::TaskBack => {
                self.settings_open = None;
                self.edit_item = None;
                self.draft.clear();
                self.end_edit();
            }
            Button::TaskPick(i) => {
                self.task_sel = Some(i);
                self.settings_open = Some(Card::TaskEdit);
                self.cancel_task_edit();
            }
            Button::TaskName => {
                if let Some(i) = render::picked(self.task_sel, self.tasks.items.len()) {
                    self.draft = self.tasks.items[i].title.clone();
                    self.edit_item = Some(i);
                    self.begin_edit();
                }
            }
            Button::TaskDelete => {
                if let Some(i) = render::picked(self.task_sel, self.tasks.items.len()) {
                    self.tasks.remove(i);
                    task_alert::forget(&mut self.task_pending, i);
                    if let Some(alert) = &mut self.task_alert {
                        task_alert::forget(&mut alert.shown, i);
                    }
                    self.task_sel = None;
                    self.cancel_task_edit();
                    self.clamp_scroll();
                }
            }
            Button::LsPick => self.localsend.pick_files_async(),
            Button::LsPaste => {
                if let Some(txt) = localsend::read_clipboard_text() {
                    self.localsend.queue_text(txt);
                }
            }
            Button::LsClear => self.localsend.clear_queue(),
            Button::LsRefresh => self.localsend.refresh(),
            Button::LsSend(i) => self.localsend.send_to(i),
            Button::LsAccept => self.localsend.respond_incoming(true),
            Button::LsDecline => self.localsend.respond_incoming(false),
            Button::LsCancel => self.localsend.cancel_transfer(),
            Button::LsAppStore => unsafe {
                ShellExecuteW(None, w!("open"), w!("https://apps.apple.com/app/localsend/id1661733229"), None, None, SW_SHOWNORMAL);
            },
            Button::LsPlayStore => unsafe {
                ShellExecuteW(None, w!("open"), w!("https://play.google.com/store/apps/details?id=org.localsend.localsend_app"), None, None, SW_SHOWNORMAL);
            },
            Button::TaskDueOpen => {
                if let Some(i) = render::picked(self.task_sel, self.tasks.items.len()) {
                    let date = task::date_of(self.tasks.items[i].due);
                    self.task_pick = ((date / 10_000) as i32, date / 100 % 100);
                    self.settings_open = Some(Card::TaskDate);
                }
            }
            Button::TaskPickMonth(dir) => {
                let (y, m) = calendar::shift_month(self.task_pick.0, self.task_pick.1, dir);
                if y * 12 + m as i32 >= (self.today / 10_000) as i32 * 12 + (self.today / 100 % 100) as i32 {
                    self.task_pick = (y, m);
                }
            }
            Button::TaskPickDay(c) => {
                let (y, m, d, _) = calendar::cell_date(self.task_pick.0, self.task_pick.1, c);
                if let Some(i) = render::picked(self.task_sel, self.tasks.items.len()) {
                    if task::set_due_date(&mut self.tasks.items[i], y as u32 * 10_000 + m * 100 + d, self.today) {
                        self.tasks.save();
                        self.settings_open = Some(Card::TaskEdit);
                    }
                }
            }
            Button::TaskPickClose => self.settings_open = Some(Card::TaskEdit),
            Button::TaskRepeat(_) | Button::TaskHour(_) | Button::TaskSlot(_) | Button::TaskSnooze(_) => {
                if let Some(i) = render::picked(self.task_sel, self.tasks.items.len()) {
                    let today = self.today;
                    let t = &mut self.tasks.items[i];
                    match button {
                        Button::TaskRepeat(r) => task::set_repeat(t, r, today),
                        Button::TaskHour(dir) => task::step_hour(t, dir),
                        Button::TaskSlot(slot) => t.slots ^= slot,
                        Button::TaskSnooze(dir) => t.snooze = task::step_snooze(t.snooze, dir),
                        _ => {}
                    }
                    self.tasks.save();
                }
            }
        }
        self.hovered_button = self.hit(x, y);
        self.redraw();
    }

    fn cancel_task_edit(&mut self) {
        if self.edit_item.take().is_some() {
            self.draft.clear();
        }
    }

    fn draft_mut(&mut self) -> &mut String {
        if self.page == Page::Weather { &mut self.city_draft } else { &mut self.draft }
    }

    fn submit(&mut self) {
        if self.page == Page::Weather {
            if !self.city_draft.trim().is_empty() {
                self.weather.find(&self.city_draft);
                self.wx = self.weather.snapshot();
                self.awaiting_city = true;
            }
            return;
        }
        let now = system::now_stamp();
        if self.page == Page::Task {
            let saved = match self.edit_item {
                Some(i) => self.tasks.rename(i, &self.draft),
                None => self.tasks.add(&self.draft, now).map(|i| self.task_sel = Some(i)).is_some(),
            };
            if saved {
                self.edit_item = None;
                self.draft.clear();
                self.clamp_scroll();
            }
            return;
        }
        let saved = match self.edit_item {
            Some(i) => self.todo.update(i, &self.draft, now),
            None => self.todo.add(&self.draft, now),
        };
        if saved {
            if self.edit_item.take().is_none() {
                self.todo_scroll = 0;
            }
            self.draft.clear();
            self.clamp_scroll();
        }
    }

    fn clamp_scroll(&mut self) {
        self.todo_scroll = self.todo_scroll.min(self.todo.items.len().saturating_sub(LIST_ROWS));
        self.task_scroll = self.task_scroll.min(self.tasks.items.len().saturating_sub(LIST_ROWS));
        self.note_scroll = self.note_scroll.min(self.notes.len().saturating_sub(NOTE_ROWS));
    }

    fn begin_edit(&mut self) {
        if self.editing {
            return;
        }
        unsafe {
            self.prev_foreground = GetForegroundWindow();
            let ex = GetWindowLongPtrW(self.hwnd, GWL_EXSTYLE);
            SetWindowLongPtrW(self.hwnd, GWL_EXSTYLE, ex & !(WS_EX_NOACTIVATE.0 as isize));
            let _ = SetForegroundWindow(self.hwnd);
            let _ = SetFocus(Some(self.hwnd));
            SetTimer(Some(self.hwnd), T_CARET, CARET_MS, None);
        }
        self.editing = true;
        self.caret = true;
    }

    fn end_edit(&mut self) {
        if !self.editing {
            return;
        }
        self.editing = false;
        unsafe {
            let _ = KillTimer(Some(self.hwnd), T_CARET);
            let ex = GetWindowLongPtrW(self.hwnd, GWL_EXSTYLE);
            SetWindowLongPtrW(self.hwnd, GWL_EXSTYLE, ex | WS_EX_NOACTIVATE.0 as isize);
            let prev = self.prev_foreground;
            if !prev.is_invalid() && prev != self.hwnd && IsWindow(Some(prev)).as_bool() && GetForegroundWindow() == self.hwnd {
                let _ = SetForegroundWindow(prev);
            }
        }
        self.prev_foreground = HWND::default();
        if !self.tracking && !self.cursor_inside() {
            self.notch.on_leave();
            self.kick();
        }
    }

    fn type_char(&mut self, unit: u16) {
        match unit {
            0x0D => self.submit(),
            0x1B => {
                self.draft_mut().clear();
                self.edit_item = None;
                self.end_edit();
            }
            0x08 => {
                self.draft_mut().pop();
            }
            0xD800..=0xDBFF => self.high_surrogate = Some(unit),
            0xDC00..=0xDFFF => {
                if let Some(high) = self.high_surrogate.take() {
                    if let Some(c) = char::decode_utf16([high, unit]).next().and_then(|r| r.ok()) {
                        self.push_char(c);
                    }
                }
            }
            u if u >= 0x20 => {
                if let Some(c) = char::from_u32(u as u32) {
                    self.push_char(c);
                }
            }
            _ => {}
        }
        self.caret = true;
        self.redraw();
    }

    fn push_char(&mut self, c: char) {
        let draft = self.draft_mut();
        if draft.chars().count() < todo::MAX_LEN {
            draft.push(c);
        }
    }

    fn set_hidden(&mut self, hide: bool) {
        if self.hidden != hide {
            self.hidden = hide;
            self.notch.set_hidden(hide);
            let fg = unsafe { GetForegroundWindow() };
            system::log(&if hide { format!("hidden, foreground {}", screen::class_name(fg)) } else { "shown again".to_string() });
            if hide {
                self.cancel_seek();
                self.end_edit();
                self.hover_in = false;
                self.tracking = false;
                self.hovered_button = None;
                self.page_anim = None;
                unsafe { let _ = KillTimer(Some(self.hwnd), T_DWELL); }
            } else {
                unsafe { let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE); }
            }
            self.kick();
        }
    }

    fn tray(&self, msg: NOTIFY_ICON_MESSAGE) {
        let mut nid = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.hwnd,
            uID: 1,
            uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
            uCallbackMessage: WM_TRAY,
            hIcon: app_icon(true),
            ..Default::default()
        };
        for (d, s) in nid.szTip.iter_mut().zip("PUW Notch".encode_utf16()) {
            *d = s;
        }
        unsafe { let _ = Shell_NotifyIconW(msg, &nid); }
    }

    fn menu(&mut self) {
        unsafe {
            let Ok(menu) = CreatePopupMenu() else { return };
            let text = |s: &str| windows::core::HSTRING::from(s);
            let _ = AppendMenuW(menu, MF_STRING, MENU_SETTINGS, &text(tr("Cài đặt…", "Settings…")));
            let _ = AppendMenuW(menu, MF_STRING, MENU_ABOUT, &text(tr("Giới thiệu PUW Notch", "About PUW Notch")));
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
            let _ = AppendMenuW(menu, MF_STRING, MENU_QUIT, &text(tr("Thoát", "Quit")));
            let mut p = POINT::default();
            let _ = GetCursorPos(&mut p);
            let _ = SetForegroundWindow(self.hwnd);
            let cmd = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON, p.x, p.y, None, self.hwnd, None).0 as usize;
            let _ = DestroyMenu(menu);
            match cmd {
                MENU_SETTINGS => self.open_settings(),
                MENU_ABOUT => {
                    let body = windows::core::HSTRING::from(format!("{}\n\n{}", about_text(env!("CARGO_PKG_VERSION")), tr("Mở trang GitHub?", "Open the GitHub page?")));
                    let title = windows::core::HSTRING::from(tr("Giới thiệu PUW Notch", "About PUW Notch"));
                    if MessageBoxW(Some(self.hwnd), &body, &title, MB_YESNO | MB_ICONINFORMATION) == IDYES {
                        self.apply_setting(settings_win::Action::OpenRepo);
                    }
                }
                MENU_QUIT => { let _ = DestroyWindow(self.hwnd); }
                _ => self.kick(),
            }
        }
    }

    fn apply_setting(&mut self, action: settings_win::Action) {
        use settings_win::Action;
        match action {
            Action::Minimal => {
                let on = !self.notch.minimal;
                self.notch.set_minimal(on);
                system::save_settings(self.settings());
                self.kick();
            }
            Action::NotchStyle(style) => {
                self.style = style;
                self.renderer.style = style;
                system::save_settings(self.settings());
                self.kick();
            }
            Action::Page(page) => {
                let mask = settings_win::toggled_pages(render::pages_on(), page);
                if mask == render::pages_on() {
                    return;
                }
                render::set_pages_on(mask);
                if !render::page_shown(self.page) {
                    self.page = PAGES.into_iter().find(|p| render::page_shown(*p)).unwrap_or(Page::Music);
                    self.page_since = Instant::now();
                    self.settings_open = None;
                }
                if !render::page_shown(Page::Focus) {
                    self.focus = Focus::default();
                }
                if !render::page_shown(Page::Usage) {
                    self.usage_alerts.clear();
                }
                if !render::page_shown(Page::LocalSend) {
                    self.localsend.set_page_open(false);
                }
                if render::page_shown(Page::Weather) {
                    self.weather.refresh();
                }
                self.refresh_music();
                system::save_settings(self.settings());
                self.kick();
            }
            Action::Activity => {
                self.activity.enabled = !self.activity.enabled;
                system::save_settings(self.settings());
                self.kick();
            }
            Action::Glass => {
                self.renderer.glass = !self.renderer.glass;
                self.rested = 0;
                self.bump_liquid_poll();
                system::save_settings(self.settings());
                self.kick();
            }
            Action::GlassStyle(gs) => {
                self.renderer.glass_style = gs;
                self.rested = 0;
                self.bump_liquid_poll();
                system::save_settings(self.settings());
                self.kick();
            }
            Action::Connect(hook) => {
                self.hook_error = match hooks::Env::real() {
                    Some(env) => hooks::set(&env, hook, !hooks::is_on(&env, hook)).err(),
                    None => Some(tr("Không tìm thấy thư mục người dùng", "The user folder was not found").to_string()),
                }
                .map(|e| format!("{}: {e}", hooks::app_name(hook)));
                self.kick();
            }
            Action::Theme(theme) => {
                self.renderer.theme = theme;
                system::save_settings(self.settings());
                self.kick();
            }
            Action::GlassTint(tint) => {
                self.renderer.glass_tint = tint.min(100);
                system::save_settings(self.settings());
                self.kick();
            }
            Action::GlassBlur(blur) => {
                self.renderer.glass_blur = blur.min(100);
                system::save_settings(self.settings());
                self.kick();
            }
            Action::Approve => {
                self.approve.set_enabled(!self.approve.is_enabled());
                if self.approve.is_enabled() {
                    if let Some(env) = hooks::Env::real() {
                        hooks::sync_scripts(&env);
                    }
                }
                system::save_settings(self.settings());
                self.finish_approval(approve::Answer::Ask);
            }
            Action::Autostart => {
                let target = self.hwnd.0 as isize;
                system::set_autostart(!system::autostart_enabled(), move || unsafe {
                    let _ = PostMessageW(Some(HWND(target as _)), WM_AUTOSTART_DONE, WPARAM(0), LPARAM(0));
                });
            }
            Action::MonitorPrimary => self.choose_monitor(monitor::Choice::Primary),
            Action::Monitor(index) => {
                let listed = self.settings_win.as_ref().and_then(|win| win.model.monitors.get(index)).map(|m| m.id.clone());
                if let Some(id) = listed.or_else(|| self.monitors.get(index).map(|m| m.id.clone())).filter(|id| !id.is_empty()) {
                    self.choose_monitor(monitor::Choice::Id(id));
                }
            }
            Action::Robot => {
                self.robot_on = !self.robot_on;
                system::save_settings(self.settings());
                self.refresh_robot();
            }
            Action::VolumeKeys => {
                status::take_volume_keys(!status::taking_volume_keys());
                system::save_settings(self.settings());
            }
            Action::Lang(lang) => {
                i18n::set_lang(lang);
                system::save_settings(self.settings());
                (self.time, self.date) = system::clock();
                self.redraw();
            }
            Action::OpenRepo => unsafe {
                let url = windows::core::HSTRING::from(REPO_URL);
                ShellExecuteW(None, w!("open"), &url, None, None, SW_SHOWNORMAL);
            },
            Action::Donate => unsafe {
                let url = windows::core::HSTRING::from(DONATE_URL);
                ShellExecuteW(None, w!("open"), &url, None, None, SW_SHOWNORMAL);
            },
            Action::Quit => unsafe {
                let _ = DestroyWindow(self.hwnd);
            },
            Action::Go(_) | Action::Close | Action::LangMenu => {}
        }
    }

    fn settings_model(&self) -> settings_win::Model {
        settings_win::Model {
            minimal: self.notch.minimal,
            robot: self.robot_on,
            glass: self.renderer.glass,
            glass_style: self.renderer.glass_style,
            theme: self.renderer.theme,
            glass_tint: self.renderer.glass_tint,
            glass_blur: self.renderer.glass_blur,
            glass_alpha: render::glass_alpha(self.renderer.light(), self.renderer.glass_tint),
            style: self.style,
            pages: render::pages_on(),
            approve: self.approve.is_enabled(),
            volume_keys: status::taking_volume_keys(),
            activity: self.activity.enabled,
            autostart: system::autostart_enabled(),
            lang: i18n::lang(),
            hooks: hooks::Env::real().map_or([false; 3], |env| hooks::ALL.map(|h| hooks::is_on(&env, h))),
            hook_error: self.hook_error.clone(),
            monitor: self.monitor_choice.clone(),
            monitors: self.monitors.iter().map(|m| settings_win::MonitorItem { id: m.id.clone(), label: m.label(), note: Some(format!("{}%", m.scale_percent())) }).collect(),
            monitor_missing: self.monitor_missing,
        }
    }

    fn open_settings(&mut self) {
        self.find_monitor();
        self.refresh_settings_win();
        if let Some(win) = &self.settings_win {
            unsafe {
                if IsWindow(Some(win.hwnd)).as_bool() {
                    let _ = ShowWindow(win.hwnd, SW_SHOW);
                    let _ = BringWindowToTop(win.hwnd);
                    let _ = SetForegroundWindow(win.hwnd);
                    return;
                }
            }
            self.settings_win = None;
        }
        self.settings_win = settings_win::SettingsWin::open(self.monitor, self.scale, self.settings_model());
    }

    fn settings_action(&mut self, action: settings_win::Action) {
        match action {
            settings_win::Action::Close => {
                self.settings_win = None;
                return;
            }
            settings_win::Action::Go(section) => {
                if let Some(win) = &mut self.settings_win {
                    win.go(section);
                }
            }
            settings_win::Action::LangMenu => {
                if let Some(win) = &mut self.settings_win {
                    win.menu_open = !win.menu_open;
                }
            }
            other => {
                self.hook_error = None;
                self.apply_setting(other);
                let flips = !matches!(other, settings_win::Action::Autostart | settings_win::Action::MonitorPrimary | settings_win::Action::Monitor(_));
                if self.hook_error.is_none() && flips {
                    if let Some(win) = &mut self.settings_win {
                        win.flipped(other);
                    }
                }
            }
        }
        let model = self.settings_model();
        if let Some(win) = &mut self.settings_win {
            win.menu_open &= action == settings_win::Action::LangMenu;
            win.model = model;
            win.draw();
        }
    }

    fn handle_settings(&mut self, msg: u32, wp: WPARAM, lp: LPARAM) -> Option<LRESULT> {
        let win = self.settings_win.as_mut()?;
        let point = |lp: LPARAM| ((lp.0 & 0xffff) as i16 as f32, ((lp.0 >> 16) & 0xffff) as i16 as f32);
        match msg {
            WM_NCHITTEST => {
                use windows::Win32::Graphics::Gdi::ScreenToClient;
                let mut at = POINT { x: (lp.0 & 0xffff) as i16 as i32, y: ((lp.0 >> 16) & 0xffff) as i16 as i32 };
                unsafe {
                    let _ = ScreenToClient(win.hwnd, &mut at);
                }
                return Some(LRESULT(if win.caption(at.x as f32, at.y as f32) { HTCAPTION } else { HTCLIENT } as isize));
            }
            WM_SETCURSOR if win.hovered.is_some() => {
                unsafe { let _ = SetCursor(LoadCursorW(None, IDC_HAND).ok()); }
                return Some(LRESULT(1));
            }
            WM_MOUSEMOVE => {
                win.track_leave();
                let (x, y) = point(lp);
                if let Some(kind) = win.dragging_slider {
                    if let Some(v) = win.slider_drag(kind, x) {
                        let hov = match kind {
                            settings_win::SliderKind::Tint => {
                                self.renderer.glass_tint = v;
                                settings_win::Action::GlassTint(v)
                            }
                            settings_win::SliderKind::Blur => {
                                self.renderer.glass_blur = v;
                                settings_win::Action::GlassBlur(v)
                            }
                        };
                        self.kick();
                        let model = self.settings_model();
                        if let Some(w) = &mut self.settings_win {
                            w.hovered = Some(hov);
                            w.model = model;
                            w.draw();
                        }
                    }
                } else {
                    let hit = win.hit(x, y);
                    if hit != win.hovered {
                        win.hovered = hit;
                        win.draw();
                    }
                }
            }
            WM_MOUSELEAVE => {
                if win.dragging_slider.is_none() {
                    win.left();
                    win.draw();
                }
            }
            WM_MOUSEWHEEL => {
                win.wheel(((wp.0 >> 16) & 0xffff) as i16 as f32 / 120.0);
                let at = POINT { x: (lp.0 & 0xffff) as i16 as i32, y: ((lp.0 >> 16) & 0xffff) as i16 as i32 };
                let mut local = at;
                unsafe {
                    let _ = windows::Win32::Graphics::Gdi::ScreenToClient(win.hwnd, &mut local);
                }
                win.hovered = win.hit(local.x as f32, local.y as f32);
                win.draw();
            }
            WM_TIMER if win.is_timer(wp.0) => win.draw(),
            WM_LBUTTONDOWN => {
                let (x, y) = point(lp);
                if let Some((kind, v)) = win.slider_hit(x, y) {
                    win.dragging_slider = Some(kind);
                    unsafe { let _ = windows::Win32::UI::Input::KeyboardAndMouse::SetCapture(win.hwnd); }
                    let hov = match kind {
                        settings_win::SliderKind::Tint => {
                            self.renderer.glass_tint = v;
                            settings_win::Action::GlassTint(v)
                        }
                        settings_win::SliderKind::Blur => {
                            self.renderer.glass_blur = v;
                            settings_win::Action::GlassBlur(v)
                        }
                    };
                    self.kick();
                    let model = self.settings_model();
                    if let Some(w) = &mut self.settings_win {
                        w.hovered = Some(hov);
                        w.model = model;
                        w.draw();
                    }
                }
            }
            WM_LBUTTONUP => {
                let (x, y) = point(lp);
                if let Some(kind) = win.dragging_slider.take() {
                    unsafe { let _ = windows::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture(); }
                    if let Some(v) = win.slider_drag(kind, x) {
                        match kind {
                            settings_win::SliderKind::Tint => self.renderer.glass_tint = v,
                            settings_win::SliderKind::Blur => self.renderer.glass_blur = v,
                        }
                        self.kick();
                    }
                    system::save_settings(self.settings());
                    let model = self.settings_model();
                    if let Some(w) = &mut self.settings_win {
                        w.model = model;
                        w.hovered = w.hit(x, y);
                        w.draw();
                    }
                } else if let Some(action) = win.hit(x, y) {
                    if !matches!(action, settings_win::Action::GlassTint(_) | settings_win::Action::GlassBlur(_)) {
                        self.settings_action(action);
                    }
                } else if win.menu_open {
                    win.menu_open = false;
                    win.draw();
                }
            }
            WM_CAPTURECHANGED => {
                if win.dragging_slider.take().is_some() {
                    system::save_settings(self.settings());
                }
            }
            WM_KEYDOWN if wp.0 == 0x1B && win.menu_open => {
                win.menu_open = false;
                win.draw();
            }
            WM_KEYDOWN if wp.0 == 0x1B => self.settings_win = None,
            WM_CLOSE => self.settings_win = None,
            _ => return None,
        }
        Some(LRESULT(0))
    }
    fn handle(&mut self, msg: u32, wp: WPARAM, lp: LPARAM) -> Option<LRESULT> {
        let lp = if (WM_MOUSEMOVE..=WM_MBUTTONDBLCLK).contains(&msg) { self.renderer.canvas_point(lp) } else { lp };
        match msg {
            WM_AUTOSTART_DONE => {
                let model = self.settings_model();
                if let Some(win) = &mut self.settings_win {
                    if win.model.autostart != model.autostart {
                        win.flipped(settings_win::Action::Autostart);
                    }
                    win.model = model;
                    win.draw();
                }
            }
            WM_TIMER => match wp.0 {
                T_CHECK => self.tick(),
                T_DWELL => {
                    unsafe { let _ = KillTimer(Some(self.hwnd), T_DWELL); }
                    let inside = self.cursor_inside();
                    self.hover_in &= inside;
                    self.notch.on_dwell(inside);
                    self.kick();
                }
                T_SETTLE => {
                    unsafe { let _ = KillTimer(Some(self.hwnd), T_SETTLE); }
                    let sample = self.notch.is_settled_rest();
                    self.check_screen(sample);
                }
                T_CARET => {
                    self.caret = !self.caret;
                    self.redraw();
                }
                T_CONN => self.next_connection_banner(),
                T_ALERT => {
                    unsafe {
                        let _ = KillTimer(Some(self.hwnd), T_ALERT);
                        let _ = KillTimer(Some(self.hwnd), T_CONN);
                    }
                    self.conn_busy = false;
                    self.notch.on_alert_end();
                    self.finish_approval(approve::Answer::Ask);
                    if self.hover_in && self.notch.on_enter() {
                        unsafe { SetTimer(Some(self.hwnd), T_DWELL, DWELL_MS, None) };
                    }
                    self.kick();
                }
                _ => return None,
            },
            WM_MOUSEMOVE => {
                if self.seek_drag.is_some() {
                    self.update_seek((lp.0 & 0xffff) as i16 as f32);
                    return Some(LRESULT(0));
                }
                if !self.tracking {
                    let mut tme = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: self.hwnd, dwHoverTime: 0 };
                    self.tracking = unsafe { TrackMouseEvent(&mut tme) }.is_ok();
                }
                if self.cursor_inside() {
                    self.pause_banner();
                }
                if !self.hover_in && self.cursor_inside() {
                    self.hover_in = true;
                    if self.notch.on_enter() && self.banner_target().is_none() && self.approval.is_none() {
                        unsafe { SetTimer(Some(self.hwnd), T_DWELL, DWELL_MS, None) };
                    }
                    self.kick();
                }
                let hover = if self.notch.mode == Mode::Expanded {
                    let x = (lp.0 & 0xffff) as i16 as f32;
                    let y = ((lp.0 >> 16) & 0xffff) as i16 as f32 - self.top_px();
                    self.hit(x, y)
                } else { None };
                if hover != self.hovered_button { self.hovered_button = hover; self.redraw(); }
                if self.notch.mode == Mode::Expanded {
                    let (x, y) = ((lp.0 & 0xffff) as i16 as f32, ((lp.0 >> 16) & 0xffff) as i16 as f32 - self.top_px());
                    if !self.nav_open && hover == Some(Button::Dots) {
                        self.set_nav(true);
                    } else if self.nav_open && !render::in_nav_zone(self.win.2 as f32 / 2.0, self.scale, render::panel_size(self.page)[1], x, y) {
                        self.set_nav(false);
                    }
                }
                let hot = self.notch.mode == Mode::Alert && self.banner_target().is_some() && {
                    let (x, y) = ((lp.0 & 0xffff) as i16 as f32, ((lp.0 >> 16) & 0xffff) as i16 as f32 - self.top_px());
                    let b = render::banner_close(self.win.2 as f32 / 2.0, self.scale, self.notch.size()[0], self.style == notch::Style::Pill);
                    x >= b.left && x <= b.right && y >= b.top && y <= b.bottom
                };
                if hot != self.renderer.close_hot { self.renderer.close_hot = hot; self.redraw(); }
            }
            WM_SETCURSOR if self.banner_target().is_some() || self.approval.is_some() => {
                unsafe { let _ = SetCursor(LoadCursorW(None, IDC_HAND).ok()); }
                return Some(LRESULT(1));
            }
            WM_SETCURSOR if self.hovered_button.is_some_and(|b| b.enabled(self.track.as_ref())) => {
                let cursor = if self.hovered_button == Some(Button::ListInput) { IDC_IBEAM } else { IDC_HAND };
                unsafe { let _ = SetCursor(LoadCursorW(None, cursor).ok()); }
                return Some(LRESULT(1));
            }
            WM_MOUSELEAVE => {
                if self.seek_drag.is_some() {
                    self.tracking = false;
                    return Some(LRESULT(0));
                }
                self.hovered_button = None;
                if std::mem::take(&mut self.renderer.close_hot) { self.redraw(); }
                self.tracking = false;
                self.hover_in = false;
                self.resume_banner();
                unsafe { let _ = KillTimer(Some(self.hwnd), T_DWELL); }
                if !self.editing && self.seek_drag.is_none() {
                    self.notch.on_leave();
                }
                self.kick();
            }
            WM_CHAR if self.editing => self.type_char(wp.0 as u16),
            WM_ACTIVATE if self.editing && (wp.0 & 0xffff) as u32 == WA_INACTIVE => self.end_edit(),
            WM_MOUSEWHEEL if self.notch.mode == Mode::Expanded && matches!(self.page, Page::Todo | Page::Notify | Page::Task) => {
                let delta = ((wp.0 >> 16) & 0xffff) as i16;
                let max = self.rows().saturating_sub(if self.page == Page::Notify { NOTE_ROWS } else { LIST_ROWS });
                let scroll = match self.page {
                    Page::Notify => &mut self.note_scroll,
                    Page::Task => &mut self.task_scroll,
                    _ => &mut self.todo_scroll,
                };
                *scroll = if delta > 0 { scroll.saturating_sub(1) } else { (*scroll + 1).min(max) };
                if self.page == Page::Notify { self.kick(); } else { self.redraw(); }
            }
            WM_LBUTTONDOWN => {
                let x = (lp.0 & 0xffff) as i16 as f32;
                let y = ((lp.0 >> 16) & 0xffff) as i16 as f32 - self.top_px();
                if self.notch.mode == Mode::Expanded && self.hit(x, y) == Some(Button::Seek) {
                    self.seek_drag = self.track.as_ref().and_then(SeekDrag::new);
                    if self.seek_drag.is_some() {
                        unsafe { SetCapture(self.hwnd); }
                        if unsafe { GetCapture() } != self.hwnd { self.seek_drag = None; }
                        self.hovered_button = Some(Button::Seek);
                        self.update_seek(x);
                    }
                }
            }
            WM_CAPTURECHANGED | WM_CANCELMODE => {
                self.cancel_seek();
                self.release_stale_hover();
                self.redraw();
            }
            WM_LBUTTONUP => {
                let x = (lp.0 & 0xffff) as i16 as f32;
                let y = ((lp.0 >> 16) & 0xffff) as i16 as f32 - self.top_px();
                if self.seek_drag.is_some() {
                    self.update_seek(x);
                    let drag = self.seek_drag.take().unwrap();
                    if drag.current(self.music.snapshot().as_ref()) {
                        self.music.seek(&drag.track);
                        let mut preview = drag.track;
                        preview.at = Some(Instant::now());
                        self.track = Some(preview);
                    }
                    unsafe { if GetCapture() == self.hwnd { let _ = ReleaseCapture(); } }
                    self.release_stale_hover();
                    self.redraw();
                    return Some(LRESULT(0));
                }
                if let Some(p) = &self.approval {
                    let plain = p.options.is_empty();
                    let labels = self.banner.as_ref().map(|b| b.choices.clone()).unwrap_or_default();
                    let size = self.notch.size();
                    let hit = render::approve_buttons(self.win.2 as f32 / 2.0, self.scale, size[0], size[1], &labels)
                        .iter().position(|b| x >= b.left && x <= b.right && y >= b.top && y <= b.bottom);
                    if let Some(i) = hit {
                        self.finish_approval(match (plain, i) {
                            (true, 0) => approve::Answer::Allow,
                            (true, _) => approve::Answer::Deny,
                            (false, i) => approve::Answer::Choice(i),
                        });
                    }
                    return Some(LRESULT(0));
                }
                let close = render::banner_close(self.win.2 as f32 / 2.0, self.scale, self.notch.size()[0], self.style == notch::Style::Pill);
                match self.banner_target() {
                    Some(_) if x >= close.left && x <= close.right && y >= close.top && y <= close.bottom => {
                        unsafe {
                            let _ = KillTimer(Some(self.hwnd), T_ALERT);
                            let _ = KillTimer(Some(self.hwnd), T_DWELL);
                            let _ = KillTimer(Some(self.hwnd), T_CONN);
                        }
                        self.conn_busy = false;
                        self.conn_queue.clear();
                        self.banner_paused = false;
                        self.banner_swap_at = None;
                        self.renderer.banner_prev = None;
                        self.notch.on_alert_end();
                        self.kick();
                    }
                    Some(target) => open_target(target),
                    None => {
                        if !self.bubble_click(x, y) {
                            self.click(x, y);
                        }
                    }
                }
            }
            WM_SCREENEVENT => {
                self.bump_liquid_poll();
                unsafe { SetTimer(Some(self.hwnd), T_SETTLE, SETTLE_MS, None); }
            }
            WM_LOCKKEY => {
                let (name, on) = status::lock_state(wp.0);
                self.show_banner(status_toast(tr("Bàn phím", "Keyboard"), name.to_string(), on_off(on), None, render::ICON_KEYBOARD), STATUS_MS);
            }
            WM_VOLUMEKEY => {
                if let Some(a) = &self.audio {
                    a.volume_key(wp.0 as u16);
                }
            }
            WM_VOLUME => {
                let (pct, muted) = (wp.0 as u8, lp.0 != 0);
                let title = if muted { tr("Đã tắt tiếng", "Muted").to_string() } else { format!("{} {pct}%", tr("Âm lượng", "Volume")) };
                let level = if muted { 0.0 } else { pct as f32 / 100.0 };
                self.show_banner(status_toast(tr("Loa", "Speaker"), title, "", Some(level), if muted { render::ICON_MUTE } else { render::ICON_VOLUME }), STATUS_MS);
                if !self.animating {
                    self.redraw();
                }
            }
            WM_MIC => self.mic_changed(lp.0 != 0),
            WM_POWERBROADCAST if wp.0 as u32 == PBT_APMPOWERSTATUSCHANGE => system::battery_changed(),
            WM_POWERBROADCAST if wp.0 as u32 == PBT_POWERSETTINGCHANGE => {
                let setting = unsafe { (lp.0 as *const POWERBROADCAST_SETTING).as_ref() };
                let level = setting.and_then(|ps| {
                    let data = unsafe { std::slice::from_raw_parts(ps.Data.as_ptr(), ps.DataLength as usize) };
                    status::brightness_setting(&ps.PowerSetting, data)
                });
                if let Some(p) = level {
                    if self.last_brightness.is_some_and(|before| before != p) {
                        self.show_banner(status_toast(tr("Màn hình", "Display"), format!("{} {p}%", tr("Độ sáng", "Brightness")), "", Some(p as f32 / 100.0), render::ICON_BRIGHTNESS), STATUS_MS);
                    }
                    self.last_brightness = Some(p);
                }
                return Some(LRESULT(1));
            }
            WM_MUSIC => {
                self.refresh_music();
                if !self.animating {
                    self.redraw();
                }
            }
            activity::WM_ACTIVITY => {
                let current = self.activity.latest(Instant::now());
                self.activity_banner(current);
            }
            render::WM_ICONS => {
                if self.active_page == Some(Page::Notify) || (!self.hidden && self.notch.mode == Mode::Alert) {
                    self.redraw();
                }
            }
            notify::WM_NOTIFY => {
                let (new, notes) = self.notifications.take();
                let mut redraw = false;
                if let Some(list) = notes {
                    self.notes = list;
                    self.clamp_scroll();
                    redraw = self.active_page == Some(Page::Notify) && !self.hidden && !self.animating;
                }
                if !new.is_empty() {
                    let mut pushed = false;
                    for toast in new {
                        let dup = self.conn_queue.last().or_else(|| self.banner.as_ref().filter(|_| self.notch.mode == Mode::Alert))
                            .is_some_and(|last| last.app == toast.app && last.title == toast.title && last.body == toast.body);
                        if !dup {
                            self.conn_queue.push(toast);
                            pushed = true;
                        }
                    }
                    if !self.conn_busy && !self.banner_paused && !self.hidden && self.notch.mode != Mode::Expanded && self.approval.is_none() {
                        self.next_connection_banner();
                    } else if pushed && !self.hidden && self.notch.mode == Mode::Alert && !self.animating {
                        redraw = true;
                    }
                }
                if redraw {
                    self.redraw();
                }
            }
            WM_CONN => {
                self.weather.refresh();
                let mut shown_at = None;
                let mut replaces = None;
                for e in connectivity::take_events() {
                    let now = Instant::now();
                    match &e {
                        Event::Device { up: true, .. } | Event::DeviceBattery { .. } if self.conn_list.as_ref().is_some_and(|l| l.hushes_devices(now)) => {}
                        Event::Device { up: false, .. } => self.conn_queue.push(connection_toast(e)),
                        Event::DeviceBattery { name, percent, .. } => {
                            if self.conn_list.as_mut().is_some_and(|l| device_battery(l, name, *percent, now)) {
                                shown_at = Some(now);
                            } else {
                                self.conn_queue.push(connection_toast(e));
                            }
                        }
                        _ => {
                            let expected = vpn_expected(self.vpn_was_up, self.vpn_lost, &e, self.conn_list.as_ref(), now);
                            if matches!(e, Event::Vpn(false)) && self.vpn_was_up && !expected {
                                self.vpn_lost = Some(now);
                            }
                            let devices = connectivity::expected_devices();
                            replaces.get_or_insert(self.conn_list.as_ref().is_some_and(|l| l.fresh(now)));
                            let list = conn_list_add(self.conn_list.take(), &e, now, Expect { vpn: self.vpn_was_up, devices: &devices });
                            self.vpn_was_up = expected;
                            self.conn_list = Some(list);
                            shown_at = Some(now);
                        }
                    }
                }
                if let Some(now) = shown_at {
                    let t = self.conn_list.as_ref().map(|l| (list_toast(l), l.life_ms(now)));
                    if let Some((t, ms)) = t {
                        self.show_connection_list(t, ms, replaces.unwrap_or(false));
                    }
                }
                if !self.conn_busy && !self.conn_queue.is_empty() {
                    self.next_connection_banner();
                }
            }
            localsend::WM_LOCALSEND => {
                if self.localsend.take_picked_ready() && render::page_shown(Page::LocalSend) {
                    self.page = Page::LocalSend;
                    self.hover_in = true;
                    self.notch.open_panel();
                }
                if let Some((title, body, open_dir)) = self.localsend.take_done_banner() {
                    let toast = Toast {
                        app: "LocalSend".into(),
                        title,
                        body,
                        level: None,
                        icon: Some("\u{E72D}"),
                        image: None,
                        open: open_dir.map(|p| p.to_string_lossy().into_owned()),
                        badge: None,
                        choices: Vec::new(),
                        app_id: None,
                        rows: Vec::new(),
                    };
                    self.show_banner(toast, ALERT_MS);
                }
                self.renderer.localsend = self.localsend.snapshot();
                self.kick();
                return Some(LRESULT(0));
            }
            WM_DROPFILES => {
                let hdrop = HDROP(wp.0 as _);
                let count = unsafe { DragQueryFileW(hdrop, u32::MAX, None) };
                let mut paths = Vec::new();
                for i in 0..count {
                    let len = unsafe { DragQueryFileW(hdrop, i, None) };
                    if len > 0 {
                        let mut buf = vec![0u16; len as usize + 1];
                        unsafe { DragQueryFileW(hdrop, i, Some(&mut buf)) };
                        if let Ok(s) = String::from_utf16(&buf[..len as usize]) {
                            paths.push(std::path::PathBuf::from(s));
                        }
                    }
                }
                unsafe { DragFinish(hdrop) };
                if !paths.is_empty() && render::page_shown(Page::LocalSend) {
                    self.page = Page::LocalSend;
                    self.hover_in = true;
                    self.notch.open_panel();
                    self.localsend.set_page_open(true);
                    self.localsend.queue_files(paths);
                    self.renderer.localsend = self.localsend.snapshot();
                    self.kick();
                }
                return Some(LRESULT(0));
            }
            approve::WM_APPROVE => {
                if self.approval.as_ref().is_some_and(|p| self.approve.take_cancelled(p.id)) {
                    self.finish_approval(approve::Answer::Ask);
                }
                self.approve_next();
                return Some(LRESULT(0));
            }
            usage::WM_USAGE if !render::page_shown(Page::Usage) => return Some(LRESULT(0)),
            usage::WM_USAGE => {
                let snap = self.usage.snapshot();
                render::set_usage_apps(snap.mask());
                if !self.usage_tab_chosen || !snap.shown(usage::APPS[self.usage_tab]) {
                    self.usage_tab = (0..usage::APPS.len()).find(|&i| snap.get(usage::APPS[i]).is_some())
                        .or_else(|| (0..usage::APPS.len()).find(|&i| snap.shown(usage::APPS[i]))).unwrap_or(0);
                    self.renderer.usage_tab = self.usage_tab;
                }
                let day = (usage::now_secs() + system::utc_offset_min() * 60).div_euclid(86_400);
                self.usage_alerts.extend(self.usage_watch.check(&snap, day));
                self.renderer.usage = snap;
                self.usage_banner();
                self.kick();
                return Some(LRESULT(0));
            }
            WM_WEATHER => {
                let before = self.wx.place.clone();
                self.wx = self.weather.snapshot();
                if self.wx.place != before {
                    system::save_settings(self.settings());
                }
                if self.awaiting_city && !self.wx.looking {
                    self.awaiting_city = false;
                    if self.wx.not_found.is_none() {
                        self.city_draft.clear();
                        self.end_edit();
                    }
                }
                if !self.animating {
                    self.redraw();
                }
            }
            WM_POWERBROADCAST if wp.0 as u32 == PBT_APMRESUMEAUTOMATIC => self.weather.refresh(),
            WM_DEVICECHANGE => {
                if let Some((change, path)) = usb::parse_message(wp, lp) {
                    self.usb_changed(change, &path);
                }
            }
            WM_TRAY => {
                match (lp.0 & 0xffff) as u32 {
                    WM_LBUTTONUP => self.open_settings(),
                    WM_RBUTTONUP | WM_CONTEXTMENU => self.menu(),
                    _ => {}
                }
            }
            WM_WINDOWPOSCHANGING => {
                let p = self.renderer.placed();
                if p.2 > 0 && p.3 > 0 && lp.0 != 0 {
                    let wp = unsafe { &mut *(lp.0 as *mut WINDOWPOS) };
                    if (wp.flags & SWP_NOMOVE).0 == 0 {
                        wp.x = p.0;
                        wp.y = p.1;
                    }
                    if (wp.flags & SWP_NOSIZE).0 == 0 {
                        wp.cx = p.2;
                        wp.cy = p.3;
                    }
                }
            }
            WM_DISPLAYCHANGE | WM_DPICHANGED | WM_SETTINGCHANGE => {
                self.renderer.system_light = system::windows_light();
                self.relayout(msg != WM_SETTINGCHANGE);
            }
            m if m == self.taskbar_created && m != 0 => self.tray(NIM_ADD),
            _ => return None,
        }
        Some(LRESULT(0))
    }
}

fn about_text(version: &str) -> String {
    let what = tr(
        "Notch kiểu Dynamic Island cho Windows: giờ, pin, nhạc, việc cần làm, thông báo, sức khỏe và banner trạng thái. Viết bằng Rust và Direct2D, không dùng WebView.",
        "A Dynamic Island-style notch for Windows: clock, battery, music, tasks, notifications, health and status banners. Written in Rust and Direct2D, no WebView.",
    );
    format!("PUW Notch {version}\n\n{what}\n\n{REPO_URL}")
}

fn minute_of_day(stamp: u64) -> u32 {
    ((stamp / 100 % 100) * 60 + stamp % 100) as u32
}

fn idle_seconds() -> u32 {
    let mut lii = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
    unsafe {
        if GetLastInputInfo(&mut lii).as_bool() {
            windows::Win32::System::SystemInformation::GetTickCount().wrapping_sub(lii.dwTime) / 1000
        } else {
            0
        }
    }
}

fn app_icon(small: bool) -> HICON {
    unsafe {
        let module = GetModuleHandleW(None).ok().map(HINSTANCE::from);
        let (cx, cy) = if small { (GetSystemMetrics(SM_CXSMICON), GetSystemMetrics(SM_CYSMICON)) } else { (GetSystemMetrics(SM_CXICON), GetSystemMetrics(SM_CYICON)) };
        LoadImageW(module, PCWSTR(1 as _), IMAGE_ICON, cx, cy, LR_DEFAULTCOLOR)
            .map(|h| HICON(h.0))
            .or_else(|_| LoadIconW(None, IDI_APPLICATION))
            .unwrap_or_default()
    }
}

fn status_toast(source: &str, title: String, body: &str, level: Option<f32>, icon: &'static str) -> Toast {
    Toast { app: source.to_string(), title, body: body.to_string(), level, icon: Some(icon), image: None, open: None, badge: None, choices: Vec::new(), app_id: None, rows: Vec::new() }
}

fn is_activity_app(app: &str) -> bool {
    [tr("Tệp", "Files"), tr("Tải xuống", "Download"), tr("Build", "Build")].contains(&app)
}

fn activity_icon(kind: activity::ActivityKind) -> &'static str {
    use activity::ActivityKind::*;
    match kind {
        FileOp => render::ICON_COPY,
        Move => render::ICON_MOVE,
        Delete => render::ICON_TRASH,
        Download => render::ICON_DOWNLOAD,
        Build => render::ICON_BUILD,
    }
}

fn activity_toast(a: &activity::LiveActivity) -> Toast {
    use activity::ActivityKind::*;
    let icon = activity_icon(a.kind);
    let app = match a.kind {
        FileOp | Move | Delete => tr("Tệp", "Files"),
        Download => tr("Tải xuống", "Download"),
        Build => tr("Build", "Build"),
    };
    match (a.kind, a.result) {
        (Download, Some(true)) => {
            let open = a.file.as_ref().map(|f| format!("select:{}", f.display()));
            return Toast { open, ..status_toast(app, tr("Tải xuống hoàn tất", "Download complete").to_string(), &format!("{} · {}", a.title, a.detail), None, render::ICON_DONE) };
        }
        (Build, Some(ok)) => {
            let (what, icon) = if ok { (tr("hoàn tất", "finished"), render::ICON_DONE) } else { (tr("thất bại", "failed"), render::ICON_FAILED) };
            return status_toast(app, format!("{} {what}", a.title), &a.detail, None, icon);
        }
        _ => {}
    }
    let title = match a.kind {
        Download if a.title.is_empty() => tr("Đã dừng tải xuống", "Download stopped").to_string(),
        Download => format!("{}: {}", tr("Đã dừng tải xuống", "Download stopped"), a.title),
        _ => format!("{} {}", tr("Đã kết thúc:", "Ended:"), a.title),
    };
    status_toast(app, title, &a.detail, None, icon)
}

fn focus_toast(done: focus::Done) -> Toast {
    let min = |k: focus::Kind| k.minutes();
    let (title, body) = match (done.ended, done.next) {
        (focus::Kind::Long, _) => (tr("Xong 4 vòng", "4 rounds done").to_string(), tr("Bấm bắt đầu để làm chu kỳ mới", "Press start for a new cycle").to_string()),
        (focus::Kind::Focus, next) => {
            let rest = if next == focus::Kind::Long { tr("Nghỉ dài {0} phút", "Take a {0} min long break") } else { tr("Nghỉ {0} phút", "Take a {0} min break") };
            (fill(tr("Hết {0} phút tập trung", "{0} min of focus done"), &[&min(focus::Kind::Focus)]), fill(rest, &[&min(next)]))
        }
        (_, next) => (tr("Hết giờ nghỉ", "Break is over").to_string(), fill(tr("Sẵn sàng tập trung {0} phút", "Ready for {0} min of focus"), &[&min(next)])),
    };
    status_toast(tr("Tập trung", "Focus"), title, &body, None, render::ICON_REMINDER)
}

fn turned(what: &str, on: bool) -> String {
    fill(if on { tr("Đã bật {0}", "Turned on {0}") } else { tr("Đã tắt {0}", "Turned off {0}") }, &[&what])
}

fn on_off(on: bool) -> &'static str {
    if on { tr("Bật", "On") } else { tr("Tắt", "Off") }
}

fn open_target(target: &str) {
    unsafe {
        let _ = AllowSetForegroundWindow(ASFW_ANY);
        match target.strip_prefix("select:") {
            Some(file) => ShellExecuteW(None, w!("open"), w!("explorer.exe"), &windows::core::HSTRING::from(format!("/select,\"{file}\"")), None, SW_SHOWNORMAL),
            None => ShellExecuteW(None, w!("open"), &windows::core::HSTRING::from(target), None, None, SW_SHOWNORMAL),
        };
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Domain {
    Air,
    Net,
    Bt,
}

fn subject(e: &Event) -> Option<&'static str> {
    match e {
        Event::Airplane(_) => Some("air"),
        Event::Radio(RadioType::Wifi, _) => Some("wifi"),
        Event::Radio(RadioType::Bluetooth, _) => Some("bt"),
        Event::Radio(RadioType::Mobile, _) => Some("mobile"),
        Event::Net(_) => Some("net"),
        Event::Vpn(_) => Some("vpn"),
        Event::Device { .. } | Event::DeviceBattery { .. } => None,
    }
}

fn domain_of(e: &Event) -> Domain {
    match e {
        Event::Airplane(_) => Domain::Air,
        Event::Radio(RadioType::Bluetooth, _) | Event::Device { .. } | Event::DeviceBattery { .. } => Domain::Bt,
        _ => Domain::Net,
    }
}

struct ConnList {
    head: Toast,
    head_row: String,
    rows: Vec<Row>,
    at: Instant,
    single: bool,
    devices_head: bool,
    devices: usize,
    net: Option<Row>,
    vpn: Option<Row>,
    deadline: Instant,
    domain: Domain,
    bt: Option<Row>,
    head_key: Option<&'static str>,
    before: Option<Box<ConnList>>,
}

impl ConnList {
    fn new(head: Toast, head_row: String, rows: Vec<Row>, at: Instant, domain: Domain) -> Self {
        ConnList { head, head_row, rows, at, single: false, devices_head: false, devices: 0, net: None, vpn: None, deadline: at, domain, bt: None, head_key: None, before: None }
    }

    fn take_in(&mut self, old: ConnList, keep_steps: bool) {
        let ConnList { head_row, head_key, rows, at, single, devices_head, net, vpn, deadline, domain, before, .. } = old;
        if let Some(b) = before {
            self.take_in(*b, keep_steps);
        }
        let bt_on_text = row_text(&Event::Radio(RadioType::Bluetooth, true));
        let mut bt_head = domain == Domain::Bt && head_row == bt_on_text;
        let mut told = Vec::new();
        if !single && !devices_head && !bt_head && !head_row.is_empty() {
            told.push(Row::line(head_row, at).keyed(head_key));
        }
        let mut had_device = single;
        for r in rows {
            if r.icon.is_some() {
                had_device |= r.state == RowState::Done;
            } else if r.text == bt_on_text {
                bt_head = true;
            } else {
                told.push(r);
            }
        }
        for r in told {
            if !self.rows.iter().any(|x| x.text == r.text) {
                self.rows.push(r);
            }
        }
        if keep_steps {
            if bt_head || had_device {
                self.bt.get_or_insert_with(|| Row::line(bt_on_text, at));
            }
            self.net = net.or(self.net.take());
            self.vpn = vpn.or(self.vpn.take());
            self.deadline = self.deadline.max(deadline);
        }
    }

    fn rows_shown(&self) -> Vec<Row> {
        let (devices, told): (Vec<Row>, Vec<Row>) = self.rows.iter().cloned().partition(|r| r.icon.is_some());
        told.into_iter().chain(self.bt.iter().cloned()).chain(self.net.iter().cloned()).chain(self.vpn.iter().cloned()).chain(devices).collect()
    }

    fn hushes_devices(&self, now: Instant) -> bool {
        self.domain == Domain::Air && self.fresh(now)
    }

    fn start_devices(&mut self, devices: &[(String, connectivity::DeviceKind)], now: Instant) {
        let missing: Vec<_> = devices.iter().filter(|(name, _)| !self.rows.iter().any(|r| r.icon.is_some() && r.text == *name)).take(MAX_WAIT_DEVICES).collect();
        for (name, kind) in missing {
            let mut row = device_row(name, render::device_icon(*kind), None, now);
            row.state = RowState::Wait;
            self.rows.push(row);
        }
        if !devices.is_empty() {
            self.deadline = now + Duration::from_millis(WAIT_MAX_MS as u64);
        }
    }

    fn start_waiting(&mut self, vpn_expected: bool, now: Instant) {
        if self.net.is_none() {
            self.net = Some(Row::step(tr("Kết nối mạng", "Network connection").to_string(), RowState::Wait, now));
        }
        if self.vpn.is_none() && vpn_expected {
            let state = if self.net.as_ref().is_some_and(|n| n.state == RowState::Done) { RowState::Wait } else { RowState::Todo };
            self.vpn = Some(Row::step("VPN".to_string(), state, now));
        }
        self.deadline = now + Duration::from_millis(WAIT_MAX_MS as u64);
    }

    fn pending(&self) -> bool {
        self.net.iter().chain(self.vpn.iter()).any(|r| matches!(r.state, RowState::Wait | RowState::Todo))
            || self.rows.iter().any(|r| r.icon.is_some() && r.state == RowState::Wait)
    }

    fn life_ms(&self, now: Instant) -> u32 {
        if self.pending() {
            (self.deadline.saturating_duration_since(now).as_millis() as u32).saturating_add(1500)
        } else {
            ALERT_MS
        }
    }

    fn done_coming_back(&self, e: &Event, now: Instant) -> bool {
        let awaiting_radios = self.net.is_none() && now.saturating_duration_since(self.at) < Duration::from_millis(RADIOS_MS as u64);
        matches!(e, Event::Radio(..)) && self.domain == Domain::Air && !self.pending() && !awaiting_radios && self.head_row == row_text(&Event::Airplane(false))
    }

    fn fresh(&self, now: Instant) -> bool {
        if self.pending() { now < self.deadline } else { now.saturating_duration_since(self.at) < Duration::from_millis(ALERT_MS as u64) }
    }

    fn expire(&mut self, now: Instant) -> bool {
        if !self.pending() || now < self.deadline {
            return false;
        }
        if self.net.as_ref().is_some_and(|n| n.state == RowState::Wait) {
            self.net = Some(Row::step(tr("Không kết nối được", "Could not connect").to_string(), RowState::Failed, now));
        }
        if self.vpn.as_ref().is_some_and(|v| v.state != RowState::Done) {
            self.vpn = None;
        }
        self.rows.retain(|r| !(r.icon.is_some() && r.state == RowState::Wait));
        self.at = now;
        true
    }

    fn step_event(&mut self, e: &Event, now: Instant) -> bool {
        match e {
            Event::Net(Net::Offline) if self.net.as_ref().is_some_and(|n| n.state != RowState::Done) => true,
            Event::Vpn(false) if self.vpn.as_ref().is_some_and(|v| v.state != RowState::Done) => true,
            Event::Net(Net::Online { .. }) if self.net.is_some() => {
                self.rows.retain(|r| r.key != Some("net"));
                self.net = Some(Row::line(row_text(e), now));
                if let Some(v) = self.vpn.as_mut().filter(|v| v.state == RowState::Todo) {
                    (v.state, v.at) = (RowState::Wait, now);
                }
                true
            }
            Event::Net(Net::Limited { .. }) if self.net.as_ref().is_some_and(|n| n.state == RowState::Wait) => {
                self.net = Some(Row::step(row_text(e), RowState::Failed, now));
                self.vpn = None;
                true
            }
            Event::Vpn(true) if self.vpn.is_some() || self.net.is_some() => {
                self.rows.retain(|r| r.key != Some("vpn"));
                self.vpn = Some(Row::line(row_text(e), now));
                true
            }
            Event::Radio(RadioType::Bluetooth, true) if self.domain == Domain::Air => {
                self.bt.get_or_insert_with(|| Row::line(row_text(e), now));
                true
            }
            Event::Radio(RadioType::Wifi, false) => {
                (self.net, self.vpn) = (None, None);
                self.rows.retain(|r| r.key != Some("net"));
                false
            }
            _ => false,
        }
    }

    fn takes_devices(&self) -> bool {
        self.devices_head || (self.domain == Domain::Bt && self.rows.iter().any(|r| r.icon.is_some()))
    }
}

const WAIT_MAX_MS: u32 = 15_000;
const RADIOS_MS: u32 = 3_000;

const MAX_ROWS: usize = 8;
const MAX_WAIT_DEVICES: usize = 5;

#[derive(Clone, Copy, Default)]
struct Expect<'a> {
    vpn: bool,
    devices: &'a [(String, connectivity::DeviceKind)],
}

fn devices_title(n: usize) -> String {
    fill(tr("{0} thiết bị Bluetooth", "{0} Bluetooth devices"), &[&n])
}

fn low_battery(value: Option<&str>) -> bool {
    value.and_then(|v| v.trim_end_matches('%').parse::<u8>().ok()).is_some_and(|p| p <= connectivity::LOW_BATTERY)
}

fn device_row(name: &str, icon: &'static str, value: Option<String>, at: Instant) -> Row {
    Row { text: name.to_string(), at, icon: Some(icon), low: low_battery(value.as_deref()), value, state: RowState::Done, key: None }
}

fn device_connected(fresh: Option<ConnList>, e: &Event, now: Instant) -> ConnList {
    let Event::Device { name, kind, battery, .. } = e else { unreachable!("a device event") };
    let value = battery.map(|p| format!("{p}%"));
    match fresh {
        Some(mut l) if l.single => {
            if l.head.title == *name {
                l.head.badge = l.head.badge.take().or(value);
            } else {
                let first = device_row(&l.head.title, l.head.icon.unwrap_or(render::ICON_BT), l.head.badge.clone(), l.at);
                l.rows = vec![first, device_row(name, render::device_icon(*kind), value, now)];
                (l.single, l.devices_head, l.devices) = (false, true, 2);
                l.head_row = String::new();
                l.head = status_toast("Bluetooth", devices_title(2), "", None, render::ICON_BT);
            }
            l.at = now;
            l
        }
        Some(mut l) if l.takes_devices() => {
            match l.rows.iter_mut().find(|r| r.icon.is_some() && r.text == *name) {
                Some(row) => {
                    row.value = value.or(row.value.take());
                    row.low = low_battery(row.value.as_deref());
                    if row.state == RowState::Wait {
                        (row.state, row.at) = (RowState::Done, now);
                    }
                }
                None => {
                    l.devices += 1;
                    if l.rows.len() < MAX_ROWS {
                        l.rows.push(device_row(name, render::device_icon(*kind), value, now));
                    }
                }
            }
            if l.devices_head {
                l.head.title = devices_title(l.devices);
            }
            l.at = now;
            l
        }
        other => ConnList { single: true, before: other.map(Box::new), ..ConnList::new(connection_toast(e.clone()), name.clone(), Vec::new(), now, Domain::Bt) },
    }
}

fn device_battery(l: &mut ConnList, name: &str, percent: u8, now: Instant) -> bool {
    if !l.fresh(now) {
        return false;
    }
    let value = format!("{percent}%");
    if l.single && l.head.title == name {
        l.head.badge = Some(value);
        if percent <= connectivity::LOW_BATTERY {
            l.head.body = tr("Pin yếu, nên sạc", "Low battery, charge soon").to_string();
        }
    } else if let Some(row) = l.rows.iter_mut().find(|r| r.icon.is_some() && r.text == name) {
        row.low = percent <= connectivity::LOW_BATTERY;
        row.value = Some(value);
    } else {
        return false;
    }
    l.at = now;
    true
}

fn row_text(e: &Event) -> String {
    let radio = |name: &str, on: bool| format!("{name} {}", if on { tr("bật", "on") } else { tr("tắt", "off") });
    match e {
        Event::Radio(RadioType::Wifi, on) => radio("Wi-Fi", *on),
        Event::Radio(RadioType::Bluetooth, on) => radio("Bluetooth", *on),
        Event::Radio(RadioType::Mobile, on) => radio(tr("Mạng di động", "Mobile data"), *on),
        Event::Airplane(on) => format!("{} {}", tr("Chế độ máy bay", "Airplane mode"), on_off(*on)),
        Event::Net(Net::Online { name, .. }) => fill(tr("Đã kết nối {0}", "Connected to {0}"), &[&name]),
        Event::Net(Net::Limited { .. }) => tr("Không có internet", "No internet").to_string(),
        Event::Net(Net::Offline) => tr("Mất kết nối mạng", "Disconnected").to_string(),
        Event::Vpn(up) => if *up { tr("VPN kết nối", "VPN connected") } else { tr("VPN tắt", "VPN off") }.to_string(),
        Event::Device { name, .. } | Event::DeviceBattery { name, .. } => name.clone(),
    }
}

fn conn_list_add(prev: Option<ConnList>, e: &Event, now: Instant, expect: Expect) -> ConnList {
    let fresh = prev.filter(|l| l.fresh(now));
    if matches!(e, Event::Device { up: true, .. }) {
        return device_connected(fresh, e, now);
    }
    let domain = domain_of(e);
    match fresh {
        Some(mut l) if !l.single && !matches!(e, Event::Airplane(_)) && (l.domain == domain || (l.domain == Domain::Air && !l.done_coming_back(e, now))) => {
            let key = subject(e);
            let wifi_on = matches!(e, Event::Radio(RadioType::Wifi, true));
            let bt_on = matches!(e, Event::Radio(RadioType::Bluetooth, true));
            if wifi_on {
                l.rows.retain(|r| !matches!(r.key, Some("vpn" | "net")));
            }
            if !l.step_event(e, now) {
                let text = row_text(e);
                if (wifi_on || bt_on) && l.domain != Domain::Air {
                    l.rows.retain(|r| r.key != key);
                    (l.head, l.head_row, l.head_key) = (connection_toast(e.clone()), text, key);
                } else if key.is_some() && key == l.head_key {
                    (l.head, l.head_row) = (connection_toast(e.clone()), text);
                } else if let Some(r) = l.rows.iter_mut().find(|r| key.is_some() && r.key == key) {
                    (r.text, r.at) = (text, now);
                } else if text != l.head_row && !l.rows.iter().any(|r| r.text == text) && l.rows.len() < MAX_ROWS {
                    l.rows.push(Row::line(text, now).keyed(key));
                }
            }
            if wifi_on {
                l.start_waiting(expect.vpn, now);
            }
            if bt_on && l.domain == Domain::Bt && expect.devices.len() >= 2 {
                l.start_devices(expect.devices, now);
            }
            l.at = now;
            l
        }
        prev => {
            let airplane = matches!(e, Event::Airplane(_));
            let fold = prev.as_ref().is_some_and(|l| l.head.icon != Some(render::ICON_AIRPLANE) && (airplane || (l.single && l.domain == domain)));
            let (old, before) = if fold { (prev, None) } else { (None, prev.map(Box::new)) };
            let mut l = match old {
                Some(old) if airplane => {
                    let mut l = ConnList::new(connection_toast(e.clone()), row_text(e), Vec::new(), now, Domain::Air);
                    l.take_in(old, matches!(e, Event::Airplane(false)));
                    l
                }
                Some(old) => {
                    let first = device_row(&old.head.title, old.head.icon.unwrap_or(render::ICON_BT), old.head.badge.clone(), old.at);
                    ConnList::new(connection_toast(e.clone()), row_text(e), vec![first], now, domain)
                }
                None => ConnList::new(connection_toast(e.clone()), row_text(e), Vec::new(), now, domain),
            };
            l.head_key = subject(e);
            l.before = before.filter(|b| b.domain != Domain::Air);
            if matches!(e, Event::Radio(RadioType::Wifi, true)) {
                l.start_waiting(expect.vpn, now);
            }
            if matches!(e, Event::Airplane(true)) && expect.vpn {
                l.rows.push(Row::line(row_text(&Event::Vpn(false)), now).keyed(Some("vpn")));
            }
            if matches!(e, Event::Radio(RadioType::Bluetooth, true)) && expect.devices.len() >= 2 {
                l.start_devices(expect.devices, now);
            }
            l
        }
    }
}

const VPN_LOST: Duration = Duration::from_secs(3);

fn vpn_expected(was: bool, lost: Option<Instant>, e: &Event, list: Option<&ConnList>, now: Instant) -> bool {
    match e {
        Event::Vpn(true) => true,
        Event::Radio(RadioType::Wifi, false) | Event::Airplane(true) | Event::Net(Net::Offline) => was || lost.is_some_and(|t| now.saturating_duration_since(t) < VPN_LOST),
        Event::Vpn(false) => list.is_some_and(|l| l.fresh(now) && matches!(l.head.icon, Some(render::ICON_AIRPLANE | render::ICON_WIFI_OFF))) && was,
        _ => was,
    }
}

fn list_toast(l: &ConnList) -> Toast {
    Toast { rows: l.rows_shown(), ..l.head.clone() }
}

fn connection_toast(e: Event) -> Toast {
    match e {
        Event::Radio(RadioType::Wifi, on) => status_toast("Wi-Fi", turned("Wi-Fi", on), "", None, if on { render::ICON_WIFI } else { render::ICON_WIFI_OFF }),
        Event::Radio(RadioType::Bluetooth, on) => status_toast("Bluetooth", turned("Bluetooth", on), "", None, render::ICON_BT),
        Event::Radio(RadioType::Mobile, on) => status_toast(tr("Mạng di động", "Mobile data"), format!("{} {}", tr("Mạng di động", "Mobile data"), on_off(on)), "", None, render::ICON_MOBILE),
        Event::Airplane(on) => status_toast(tr("Chế độ máy bay", "Airplane mode"), format!("{} {}", tr("Chế độ máy bay", "Airplane mode"), on_off(on)), "", None, render::ICON_AIRPLANE),
        Event::Vpn(up) => status_toast("VPN", if up { tr("VPN đã kết nối", "VPN connected") } else { tr("VPN đã tắt", "VPN off") }.to_string(), "", None, render::ICON_VPN),
        Event::Net(Net::Online { name, wifi }) => {
            let (source, icon) = if wifi { ("Wi-Fi", render::ICON_WIFI) } else { (tr("Mạng", "Network"), render::ICON_ETHERNET) };
            status_toast(source, fill(tr("Đã kết nối {0}", "Connected to {0}"), &[&name]), "", None, icon)
        }
        Event::Net(Net::Limited { name, .. }) => status_toast(tr("Mạng", "Network"), tr("Không có internet", "No internet").to_string(), &name, None, render::ICON_NO_INTERNET),
        Event::Net(Net::Offline) => status_toast(tr("Mạng", "Network"), tr("Mất kết nối mạng", "Disconnected").to_string(), "", None, render::ICON_NO_INTERNET),
        Event::Device { name, kind, up, battery } => {
            let state = if up { tr("Đã kết nối", "Connected") } else { tr("Đã ngắt kết nối", "Disconnected") };
            Toast { badge: battery.map(|p| format!("{p}%")), ..status_toast("Bluetooth", name, state, None, render::device_icon(kind)) }
        }
        Event::DeviceBattery { name, kind, percent } => {
            let state = if percent <= connectivity::LOW_BATTERY { tr("Pin yếu, nên sạc", "Low battery, charge soon") } else { tr("Pin", "Battery") };
            Toast { badge: Some(format!("{percent}%")), ..status_toast("Bluetooth", name, state, None, render::device_icon(kind)) }
        }
    }
}

fn power_toast(e: system::PowerEvent, b: system::Battery) -> Toast {
    use system::PowerEvent::*;
    let battery = |title: &str, body: &str, icon| Toast { badge: Some(format!("{}%", b.percent)), ..status_toast(tr("Pin", "Battery"), title.to_string(), body, None, icon) };
    match e {
        Plugged => battery(tr("Đang sạc", "Charging"), tr("Đã cắm sạc", "Charger connected"), render::ICON_PLUG),
        Unplugged => battery(tr("Đã rút sạc", "Unplugged"), tr("Đang dùng pin", "On battery"), render::ICON_UNPLUG),
        SaverOn => status_toast(tr("Tiết kiệm pin", "Battery saver"), format!("{} {}", tr("Tiết kiệm pin", "Battery saver"), on_off(true)), "", None, render::ICON_SAVER),
        SaverOff => status_toast(tr("Tiết kiệm pin", "Battery saver"), format!("{} {}", tr("Tiết kiệm pin", "Battery saver"), on_off(false)), "", None, render::ICON_SAVER),
        Low => battery(tr("Pin yếu", "Low battery"), tr("Nên cắm sạc", "Plug in soon"), render::ICON_BATTERY_LOW),
        Critical => battery(tr("Pin rất yếu", "Battery critical"), tr("Cắm sạc ngay", "Plug in now"), render::ICON_BATTERY_LOW),
        Full => battery(tr("Đã sạc đầy", "Fully charged"), tr("Có thể rút sạc", "You can unplug"), render::ICON_BATTERY),
    }
}

enum WaitMode {
    Idle,
    Animate(Option<HANDLE>),
    Timed(u32),
}

struct MotionProbe {
    active: bool,
    mode: Mode,
    period_ms: f32,
    gaps_ms: Vec<f32>,
    drops: u32,
}

impl Default for MotionProbe {
    fn default() -> Self {
        Self { active: false, mode: Mode::Collapsed, period_ms: 16.67, gaps_ms: Vec::new(), drops: 0 }
    }
}

impl MotionProbe {
    fn reset(&mut self) {
        self.active = false;
        self.gaps_ms.clear();
        self.drops = 0;
    }

    /// Accumulate frame intervals in memory and emit one summary line when motion settles.
    fn sample(&mut self, moving: bool, gap_s: f32, period_s: Option<f32>, mode: Mode) -> Option<String> {
        if moving {
            if !self.active {
                self.active = true;
                self.mode = mode;
                self.period_ms = period_s.map_or(16.67, |p| p * 1000.0);
                self.gaps_ms.clear();
                self.drops = 0;
                return None;
            }
            self.mode = mode;
            let ms = gap_s * 1000.0;
            self.gaps_ms.push(ms);
            if ms > self.period_ms * 1.5 {
                self.drops += 1;
            }
            return None;
        }
        if !self.active {
            return None;
        }
        let n = self.gaps_ms.len();
        let mode = self.mode;
        let period_ms = self.period_ms;
        let drops = self.drops;
        let out = if n >= 3 {
            self.gaps_ms.sort_by(|a, b| a.total_cmp(b));
            let sum: f32 = self.gaps_ms.iter().sum();
            let avg = sum / n as f32;
            let p95 = self.gaps_ms[((n - 1) * 95) / 100];
            let max = self.gaps_ms[n - 1];
            let hz = (1000.0 / period_ms).round();
            let fps = if avg > 0.0 { 1000.0 / avg } else { 0.0 };
            Some(format!("motion {:?} ({:.0}Hz): {}f, {:.1}fps, avg {:.1}ms, p95 {:.1}ms, max {:.1}ms, drops {}", mode, hz, n, fps, avg, p95, max, drops))
        } else {
            None
        };
        self.reset();
        out
    }
}

fn refresh_period_s() -> Option<f32> {
    let mut info = DWM_TIMING_INFO { cbSize: size_of::<DWM_TIMING_INFO>() as u32, ..Default::default() };
    unsafe { DwmGetCompositionTimingInfo(HWND::default(), &mut info) }.ok()?;
    let (num, den) = (info.rateRefresh.uiNumerator, info.rateRefresh.uiDenominator);
    if num == 0 || den == 0 {
        return None;
    }
    let p = den as f32 / num as f32;
    (1.0 / 360.0..=1.0 / 24.0).contains(&p).then_some(p)
}

fn pace_dt(gap: f32, period: Option<f32>) -> f32 {
    if let Some(p) = period {
        let frames = (gap / p).round().max(1.0);
        if (gap - frames * p).abs() <= p * 0.35 {
            return (frames * p).min(0.05);
        }
    }
    gap.min(0.05)
}

extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg == WM_DESTROY {
        unsafe { PostQuitMessage(0) };
        return LRESULT(0);
    }
    let handled = APP.with(|a| a.try_borrow_mut().ok().and_then(|mut g| g.as_mut().and_then(|app| app.handle(msg, wp, lp))));
    handled.unwrap_or_else(|| unsafe { DefWindowProcW(hwnd, msg, wp, lp) })
}

extern "system" fn alert_wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let handled = APP.with(|a| a.try_borrow_mut().ok().and_then(|mut g| g.as_mut().and_then(|app| app.handle_alert(msg, wp, lp))));
    handled.unwrap_or_else(|| unsafe { DefWindowProcW(hwnd, msg, wp, lp) })
}

extern "system" fn settings_wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let handled = APP.with(|a| a.try_borrow_mut().ok().and_then(|mut g| g.as_mut().and_then(|app| app.handle_settings(msg, wp, lp))));
    handled.unwrap_or_else(|| unsafe { DefWindowProcW(hwnd, msg, wp, lp) })
}

fn main() -> windows::core::Result<()> {
    watchdog();
    std::panic::set_hook(Box::new(|info| system::log(&format!("panic: {info}"))));
    let result = run();
    match &result {
        Ok(()) => system::log("exit"),
        Err(e) => system::log(&format!("failed: {e} ({:?})", e.code())),
    }
    result
}

fn run() -> windows::core::Result<()> {
    unsafe {
        let _mutex = CreateMutexW(None, false, w!("Local\\PuwNotch.SingleInstance"))?;
        if GetLastError() == ERROR_ALREADY_EXISTS {
            system::log("already running, leaving");
            return Ok(());
        }
        system::log_open();
        let cwd = std::env::current_dir().map(|d| d.display().to_string()).unwrap_or_default();
        system::log(&format!("start v{} pid {} cwd {cwd}", env!("CARGO_PKG_VERSION"), std::process::id()));
        system::refresh_autostart();
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let eco = PROCESS_POWER_THROTTLING_STATE { Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION, ControlMask: PROCESS_POWER_THROTTLING_EXECUTION_SPEED, StateMask: 0 };
        let _ = SetProcessInformation(GetCurrentProcess(), ProcessPowerThrottling, &eco as *const _ as *const std::ffi::c_void, size_of::<PROCESS_POWER_THROTTLING_STATE>() as u32);
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);

        let instance: HINSTANCE = GetModuleHandleW(None)?.into();
        let class = w!("PuwNotchWindow");
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(wndproc),
            hInstance: instance,
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            hIcon: app_icon(false),
            hIconSm: app_icon(true),
            lpszClassName: class,
            ..Default::default()
        };
        RegisterClassExW(&wc);
        RegisterClassExW(&WNDCLASSEXW { lpfnWndProc: Some(alert_wndproc), lpszClassName: task_alert::CLASS, ..wc });
        RegisterClassExW(&WNDCLASSEXW { lpfnWndProc: Some(settings_wndproc), lpszClassName: settings_win::CLASS, ..wc });
        let hwnd = CreateWindowExW(
            WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            class,
            w!("PUW Notch"),
            WS_POPUP,
            0,
            0,
            1,
            1,
            None,
            None,
            Some(instance),
            None,
        )?;
        DragAcceptFiles(hwnd, true);
        let _ = ChangeWindowMessageFilterEx(hwnd, WM_DROPFILES, MSGFLT_ALLOW, None);
        let _ = ChangeWindowMessageFilterEx(hwnd, 0x0049, MSGFLT_ALLOW, None); // WM_COPYGLOBALDATA
        let _ = ChangeWindowMessageFilterEx(hwnd, WM_COPYDATA, MSGFLT_ALLOW, None);

        let settings = system::load_settings();
        render::set_pages_on(settings.pages);
        i18n::set_lang(settings.lang);
        let (time, date) = system::clock();
        let mut app = App {
            hwnd,
            notch: Notch::new(settings.minimal),
            renderer: { let mut r = Renderer::new()?; r.style = settings.style; r.glass = settings.glass; r.glass_style = settings.glass_style; r.theme = settings.theme; r.glass_tint = settings.glass_tint; r.glass_blur = settings.glass_blur; r.system_light = system::windows_light(); r },
            scale: 1.0,
            monitor: RECT::default(),
            win: (0, 0, 1, 1),
            monitor_choice: settings.monitor.clone(),
            monitors: Vec::new(),
            monitor_missing: false,
            hidden: false,
            tracking: false,
            hover_in: false,
            animating: false,
            last_frame: Instant::now(),
            taskbar_created: RegisterWindowMessageW(w!("TaskbarCreated")),
            time,
            date,
            battery: system::battery(),
            notifications: notify::Watcher::start(hwnd, settings.notes_cleared),
            banner: None,
            banner_at: Instant::now(),
            banner_swap_at: None,
            banner_paused: false,
            lyrics_open: false,
            usb_last: None,
            last_brightness: None,
            audio: audio::Audio::new(),
            mic_muted: None,
            audio_ticks: 0,
            music: music::Music::start(hwnd),
            usage: usage::Monitor::start(hwnd),
            approve: {
                let server = approve::Server::start(hwnd);
                server.set_enabled(settings.approve);
                if let Some(env) = hooks::Env::real() {
                    hooks::sync_scripts(&env);
                }
                antigravity::watch(server.queue(), server.cancelled(), server.enabled(), hwnd);
                server
            },
            approval: None,
            hook_error: None,
            usage_watch: usage::Watch::default(),
            usage_alerts: Vec::new(),
            conn_queue: Vec::new(),
            conn_busy: false,
            conn_list: None,
            vpn_was_up: false,
            vpn_lost: None,
            usage_tab: 0,
            usage_tab_chosen: false,
            track: None,
            seek_drag: None,
            robot: robot::Robot::default(),
            robot_on: settings.robot,
            style: settings.style,
            robot_at: Instant::now(),
            paused_since: None,
            started: Instant::now(),
            hovered_button: None,
            last_foreground: None,
            rested: 0,
            check_ms: CHECK_MS,
            liquid_fast_until: Instant::now(),
            liquid_polled: Instant::now(),
            focus_mins: 0,
            logged_open: false,
            last_gap_log: None,
            motion: MotionProbe::default(),
            last_slow_tick: None,
            nav_open: false,
            page: Page::Music,
            todo: todo::Todo::load(system::now_stamp()),
            tasks: task::Tasks::load(system::now_stamp()),
            task_sel: None,
            task_pick: (2026, 1),
            task_alert: None,
            settings_win: None,
            task_pending: Vec::new(),
            task_minute: 0,
            task_scroll: 0,
            today: system::today(),
            draft: String::new(),
            editing: false,
            edit_item: None,
            caret: false,
            todo_scroll: 0,
            notes: Vec::new(),
            note_scroll: 0,
            note_pos: 0.0,
            health: health::Health::load(system::today()),
            activity: activity::Watch::new(settings.activity),
            reminder: None,
            task_bubble: None,
            bubble_kind: None,
            bubble_since: Instant::now(),
            focus: Focus::default(),
            settings_open: None,
            page_anim: None,
            icons_morphing: false,
            active_page: None,
            prev_foreground: HWND::default(),
            high_surrogate: None,
            weather: weather::Weather::start(hwnd, settings.place.clone()),
            wx: weather::State { place: settings.place.clone(), ..weather::State::default() },
            city_draft: String::new(),
            awaiting_city: false,
            page_since: Instant::now(),
            chart_since: Instant::now(),
            unit: settings.unit.unwrap_or_else(weather::Unit::automatic),
            unit_chosen: settings.unit.is_some(),
            sun_view: settings.sun_view,
            cal_year: 0,
            cal_month: 0,
            cal_sel: 0,
            cal_lunar: false,
            cal_zone: None,
            cal_zone_at: None,
            localsend: localsend::LocalSend::new(hwnd),
        };
        app.refresh_audio();
        let _ = RegisterPowerSettingNotification(HANDLE(hwnd.0), &status::VIDEO_BRIGHTNESS, DEVICE_NOTIFY_WINDOW_HANDLE);
        status::take_volume_keys(settings.volume_keys);
        status::watch_lock_keys(hwnd);
        connectivity::watch(hwnd);
        usb::register(hwnd);
        app.layout();
        app.redraw();
        app.kick();
        app.tray(NIM_ADD);
        APP.with(|a| *a.borrow_mut() = Some(app));

        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        screen::watch(hwnd);
        SetTimer(Some(hwnd), T_CHECK, CHECK_MS, None);

        let mut msg = MSG::default();
        'main: loop {
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                if msg.message == WM_QUIT {
                    break 'main;
                }
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            let mode = APP.with(|a| a.borrow().as_ref().map_or(WaitMode::Idle, App::wait_mode));
            let ready = match mode {
                WaitMode::Animate(Some(h)) => {
                    let r = MsgWaitForMultipleObjectsEx(Some(&[h]), 50, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
                    r == WAIT_OBJECT_0 || r == WAIT_TIMEOUT
                }
                WaitMode::Animate(None) => {
                    let r = MsgWaitForMultipleObjectsEx(None, 16, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
                    r == WAIT_TIMEOUT
                }
                WaitMode::Timed(ms) => {
                    let r = MsgWaitForMultipleObjectsEx(None, ms, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
                    r == WAIT_TIMEOUT
                }
                WaitMode::Idle => {
                    let _ = MsgWaitForMultipleObjectsEx(None, INFINITE, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
                    false
                }
            };
            if ready {
                APP.with(|a| if let Some(app) = a.borrow_mut().as_mut() { app.on_wait_ready(); });
            }
        }
        let app = APP.with(|a| a.borrow_mut().take());
        if let Some(app) = app {
            app.tray(NIM_DELETE);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn memory_is_trimmed_once_still_and_again_only_after_a_long_while() {
        assert!(!super::trim_due(3, super::PAGE_TRIM_TICKS), "a page still for 1.5 s keeps its memory");
        assert!(super::trim_due(super::PAGE_TRIM_TICKS, super::PAGE_TRIM_TICKS), "a page still for 2 s is trimmed");
        assert!(!super::trim_due(super::PAGE_TRIM_TICKS + 1, super::PAGE_TRIM_TICKS), "only once");
        assert!(super::trim_due(super::RETRIM_TICKS, super::PAGE_TRIM_TICKS), "and again after a minute");
        assert!(!super::trim_due(super::TRIM_TICKS + 1, super::TRIM_TICKS), "back at rest the trim is done at once, so the count starts past it");
        assert!(super::trim_due(super::TRIM_TICKS, super::TRIM_TICKS));
    }

    #[test]
    fn liquid_poll_is_fast_during_burst_and_slow_when_idle() {
        let now = std::time::Instant::now();
        assert_eq!(super::liquid_poll_ms(now, now + std::time::Duration::from_millis(200)), super::LIQUID_FAST_MS);
        assert_eq!(super::liquid_poll_ms(now, now), super::LIQUID_IDLE_MS);
        assert_eq!(super::liquid_poll_ms(now + std::time::Duration::from_millis(1), now), super::LIQUID_IDLE_MS);
    }

    #[test]
    fn pace_dt_snaps_jitter_to_refresh_multiples() {
        let p = 1.0 / 60.0;
        assert!((super::pace_dt(0.015, Some(p)) - p).abs() < 1e-6);
        assert!((super::pace_dt(0.019, Some(p)) - p).abs() < 1e-6);
        assert!((super::pace_dt(0.034, Some(p)) - 2.0 * p).abs() < 1e-6);
        assert!((super::pace_dt(0.004, Some(p)) - 0.004).abs() < 1e-6);
    }
    #[test]
    fn motion_probe_summarizes_frames_and_resets() {
        let mut probe = super::MotionProbe::default();
        let p = Some(1.0 / 60.0);
        // First moving frame after kick() is ignored as frame 0.
        assert!(probe.sample(true, 0.250, p, super::Mode::Expanded).is_none());
        assert!(probe.sample(true, 0.0166, p, super::Mode::Expanded).is_none());
        assert!(probe.sample(true, 0.0167, p, super::Mode::Expanded).is_none());
        assert!(probe.sample(true, 0.0333, p, super::Mode::Expanded).is_none());
        let line = probe.sample(false, 0.0166, p, super::Mode::Expanded).expect("summary expected");
        assert!(line.contains("Expanded (60Hz): 3f"), "got: {line}");
        assert!(line.contains("drops 1"), "got: {line}");
        assert!(probe.sample(false, 0.0166, p, super::Mode::Expanded).is_none());
    }
    #[test]
    fn a_build_ends_with_a_check_or_a_cross_and_others_running_are_counted() {
        let mut a = activity::LiveActivity { kind: activity::ActivityKind::Build, title: "Cargo".into(), detail: "1m 15s".into(), progress: None, result: Some(true), file: None, more: 0 };
        assert_eq!(activity_toast(&a).icon, Some(render::ICON_DONE));
        a.result = Some(false);
        let failed = activity_toast(&a);
        assert_eq!((failed.icon, failed.title.as_str()), (Some(render::ICON_FAILED), format!("Cargo {}", tr("thất bại", "failed")).as_str()));
        a.result = None;
        assert_eq!(activity_toast(&a).icon, Some(render::ICON_BUILD), "exit code unknown: only 'ended'");
        (a.result, a.more) = (None, 2);
        assert!(!activity_toast(&a).title.contains('+'), "an ending counts nothing");
    }

    #[test]
    fn network_events_that_come_together_are_one_banner_with_lines() {
        let t0 = Instant::now();
        let later = |ms: u64| t0 + Duration::from_millis(ms);
        let texts = |l: &ConnList| l.rows.iter().map(|r| r.text.clone()).collect::<Vec<String>>();
        let wifi_off = Event::Radio(RadioType::Wifi, false);
        let l = conn_list_add(None, &wifi_off, t0, Expect::default());
        assert_eq!((l.head.icon, l.rows.len()), (Some(render::ICON_WIFI_OFF), 0), "alone it is the banner it always was");
        let l = conn_list_add(Some(l), &Event::Vpn(false), later(600), Expect::default());
        assert_eq!((l.head.title.as_str(), texts(&l)), (turned("Wi-Fi", false).as_str(), vec![tr("VPN tắt", "VPN off").to_string()]));
        let mut l = conn_list_add(None, &Event::Airplane(true), t0, Expect::default());
        for (ms, e) in [(100, wifi_off.clone()), (200, Event::Radio(RadioType::Bluetooth, false)), (300, Event::Vpn(false)), (400, wifi_off.clone())] {
            l = conn_list_add(Some(l), &e, later(ms), Expect::default());
        }
        assert_eq!(l.head.icon, Some(render::ICON_AIRPLANE));
        assert_eq!(texts(&l), [tr("Wi-Fi tắt", "Wi-Fi off"), tr("Bluetooth tắt", "Bluetooth off"), tr("VPN tắt", "VPN off")]);
        let l = conn_list_add(Some(conn_list_add(None, &wifi_off, t0, Expect::default())), &Event::Airplane(true), later(300), Expect::default());
        assert_eq!((l.head.icon, texts(&l)), (Some(render::ICON_AIRPLANE), vec![tr("Wi-Fi tắt", "Wi-Fi off").to_string()]));
        let l = conn_list_add(Some(l), &Event::Vpn(true), later(300 + ALERT_MS as u64 + 1), Expect::default());
        assert_eq!((l.head.title.as_str(), l.rows.len()), (tr("VPN đã kết nối", "VPN connected"), 0));
    }

    #[test]
    fn a_banner_that_waits_lists_its_steps_and_ticks_them_off() {
        use RowState::*;
        let t0 = Instant::now();
        let at = |ms: u64| t0 + Duration::from_millis(ms);
        let online = Event::Net(Net::Online { name: "JihoonKim".into(), wifi: true });
        let shown = |l: &ConnList| l.rows_shown().into_iter().map(|r| (r.text, r.state)).collect::<Vec<_>>();
        let (net, connected) = (tr("Kết nối mạng", "Network connection").to_string(), "Đã kết nối JihoonKim".to_string());
        let (wifi_on, bt_on, vpn_on) = (tr("Wi-Fi bật", "Wi-Fi on").to_string(), tr("Bluetooth bật", "Bluetooth on").to_string(), tr("VPN kết nối", "VPN connected").to_string());
        let mut l = conn_list_add(None, &Event::Airplane(false), t0, Expect { vpn: true, ..Expect::default() });
        assert!(shown(&l).is_empty() && !l.pending(), "airplane off settles alone first: no network or VPN step yet");
        l = conn_list_add(Some(l), &Event::Radio(RadioType::Wifi, true), at(100), Expect { vpn: true, ..Expect::default() });
        assert_eq!(shown(&l), [(wifi_on.clone(), Done), (net.clone(), Wait), ("VPN".to_string(), Todo)], "the network and VPN steps come with Wi-Fi");
        l = conn_list_add(Some(l), &Event::Radio(RadioType::Bluetooth, true), at(120), Expect { vpn: true, ..Expect::default() });
        assert_eq!(shown(&l), [(wifi_on.clone(), Done), (bt_on.clone(), Done), (net.clone(), Wait), ("VPN".to_string(), Todo)]);
        assert!(l.pending() && l.fresh(at(14_000)) && l.life_ms(at(14_000)) > 1_000);
        l = conn_list_add(Some(l), &online, at(7000), Expect { vpn: true, ..Expect::default() });
        assert_eq!(shown(&l), [(wifi_on.clone(), Done), (bt_on.clone(), Done), (connected.clone(), Done), ("VPN".to_string(), Wait)]);
        l = conn_list_add(Some(l), &Event::Vpn(true), at(9000), Expect { vpn: true, ..Expect::default() });
        assert_eq!(l.head.icon, Some(render::ICON_AIRPLANE), "one banner, not a second one");
        assert!(shown(&l).iter().all(|(_, s)| *s == Done) && shown(&l).last().map(|r| r.0.clone()) == Some(vpn_on.clone()));
        assert!(!l.pending() && l.life_ms(at(9000)) == ALERT_MS);
        assert!(l.fresh(at(9000 + ALERT_MS as u64 - 1)) && !l.fresh(at(9000 + ALERT_MS as u64 + 1)));
        let mut l = conn_list_add(None, &Event::Airplane(false), t0, Expect::default());
        assert!(shown(&l).is_empty());
        l = conn_list_add(Some(l), &online, at(3000), Expect::default());
        assert!(!l.pending());
        assert!(conn_list_add(None, &Event::Radio(RadioType::Wifi, true), t0, Expect::default()).vpn.is_none());
        l = conn_list_add(Some(l), &Event::Vpn(true), at(3500), Expect::default());
        assert_eq!(shown(&l), [(connected.clone(), Done), (vpn_on.clone(), Done)]);
    }

    #[test]
    fn a_step_that_does_not_come_fails_at_the_deadline_and_then_the_banner_ends() {
        use RowState::*;
        let t0 = Instant::now();
        let at = |ms: u64| t0 + Duration::from_millis(ms);
        let shown = |l: &ConnList| l.rows_shown().into_iter().map(|r| (r.text, r.state)).collect::<Vec<_>>();
        let mut l = conn_list_add(None, &Event::Radio(RadioType::Wifi, true), t0, Expect { vpn: true, ..Expect::default() });
        assert!(!l.expire(at(WAIT_MAX_MS as u64 - 1)));
        assert!(l.expire(at(WAIT_MAX_MS as u64)));
        assert_eq!(shown(&l), [(tr("Không kết nối được", "Could not connect").to_string(), Failed)], "the VPN cannot come without it");
        assert!(!l.pending() && l.fresh(at(WAIT_MAX_MS as u64 + ALERT_MS as u64 - 1)) && !l.fresh(at(WAIT_MAX_MS as u64 + ALERT_MS as u64 + 1)));
        let mut l = conn_list_add(None, &Event::Radio(RadioType::Wifi, true), t0, Expect { vpn: true, ..Expect::default() });
        l = conn_list_add(Some(l), &Event::Net(Net::Limited { name: "Cafe".into(), wifi: true }), at(9000), Expect { vpn: true, ..Expect::default() });
        assert_eq!(shown(&l), [(tr("Không có internet", "No internet").to_string(), Failed)]);
        l = conn_list_add(Some(l), &Event::Net(Net::Online { name: "Cafe".into(), wifi: true }), at(12_000), Expect { vpn: true, ..Expect::default() });
        assert_eq!(shown(&l), [("Đã kết nối Cafe".to_string(), Done)]);
        let mut l = conn_list_add(None, &Event::Radio(RadioType::Wifi, true), t0, Expect { vpn: true, ..Expect::default() });
        l = conn_list_add(Some(l), &Event::Radio(RadioType::Wifi, false), at(500), Expect { vpn: true, ..Expect::default() });
        assert!(!l.pending());
    }

    #[test]
    fn devices_that_were_connected_are_listed_and_ticked_off_as_they_connect() {
        use connectivity::DeviceKind::{Gamepad, Headphones, Mouse};
        use RowState::*;
        let t0 = Instant::now();
        let at = |ms: u64| t0 + Duration::from_millis(ms);
        let known = vec![("WH-1000XM5".to_string(), Headphones), ("MX Master 3".to_string(), Mouse), ("Tay cầm".to_string(), Gamepad)];
        let expect = Expect { devices: &known, ..Expect::default() };
        let dev = |name: &str, kind, battery| Event::Device { name: name.into(), kind, up: true, battery };
        let shown = |l: &ConnList| l.rows_shown().into_iter().map(|r| (r.text, r.state, r.value)).collect::<Vec<_>>();
        let mut l = conn_list_add(None, &Event::Radio(RadioType::Bluetooth, true), t0, expect);
        assert!(l.pending() && l.rows_shown().iter().all(|r| r.state == Wait && r.icon.is_some()));
        l = conn_list_add(Some(l), &dev("MX Master 3", Mouse, Some(64)), at(1500), expect);
        l = conn_list_add(Some(l), &dev("WH-1000XM5", Headphones, None), at(2000), expect);
        assert!(device_battery(&mut l, "WH-1000XM5", 80, at(2600)));
        assert_eq!(shown(&l), [("WH-1000XM5".into(), Done, Some("80%".into())), ("MX Master 3".into(), Done, Some("64%".into())), ("Tay cầm".into(), Wait, None)]);
        assert!(l.pending() && l.fresh(at(14_000)), "it stays while one is waited for");
        l = conn_list_add(Some(l), &dev("Tay cầm", Gamepad, Some(18)), at(4000), expect);
        assert!(!l.pending() && l.life_ms(at(4000)) == ALERT_MS, "all connected: the usual time, no more");
        assert!(l.rows_shown().last().is_some_and(|r| r.low));
        let mut l = conn_list_add(None, &Event::Radio(RadioType::Bluetooth, true), t0, expect);
        l = conn_list_add(Some(l), &dev("WH-1000XM5", Headphones, Some(80)), at(1000), expect);
        assert!(l.expire(at(WAIT_MAX_MS as u64)));
        assert_eq!(l.rows_shown().len(), 1);
        assert!(!l.pending());
        let l = conn_list_add(None, &Event::Radio(RadioType::Bluetooth, true), t0, Expect::default());
        assert!(!l.pending() && l.rows_shown().is_empty());
        let many: Vec<_> = (0..8).map(|i| (format!("Thiết bị {i}"), Mouse)).collect();
        let l = conn_list_add(None, &Event::Radio(RadioType::Bluetooth, true), t0, Expect { devices: &many, ..Expect::default() });
        assert_eq!(l.rows_shown().len(), MAX_WAIT_DEVICES);
    }

    #[test]
    fn airplane_off_tells_bluetooth_on_and_leaves_the_devices_out() {
        use connectivity::DeviceKind::{Headphones, Mouse};
        use RowState::*;
        let t0 = Instant::now();
        let at = |ms: u64| t0 + Duration::from_millis(ms);
        let known = vec![("WH-1000XM5".to_string(), Headphones), ("MX Master 3".to_string(), Mouse)];
        let air = Expect { vpn: true, devices: &known };
        let states = |l: &ConnList| l.rows_shown().into_iter().map(|r| (r.text, r.state)).collect::<Vec<_>>();
        let (wifi_on, bt_on, net) = (tr("Wi-Fi bật", "Wi-Fi on").to_string(), tr("Bluetooth bật", "Bluetooth on").to_string(), tr("Kết nối mạng", "Network connection").to_string());
        let mut l = conn_list_add(None, &Event::Airplane(false), t0, air);
        assert!(states(&l).is_empty(), "airplane off alone first: no line waits for the radios or the remembered devices");
        l = conn_list_add(Some(l), &Event::Radio(RadioType::Wifi, true), at(100), air);
        l = conn_list_add(Some(l), &Event::Radio(RadioType::Bluetooth, true), at(120), air);
        assert_eq!(states(&l), [(wifi_on, Done), (bt_on, Done), (net, Wait), ("VPN".to_string(), Todo)]);
        assert!(l.hushes_devices(at(500)), "devices that come back while it shows are not told");
        l = conn_list_add(Some(l), &Event::Net(Net::Online { name: "W".into(), wifi: true }), at(2000), air);
        l = conn_list_add(Some(l), &Event::Vpn(true), at(2500), air);
        assert!(!l.pending() && l.hushes_devices(at(2500 + ALERT_MS as u64 - 1)));
        assert!(!l.hushes_devices(at(2500 + ALERT_MS as u64)), "once it is gone a device has its own banner again");
        let bt = conn_list_add(None, &Event::Radio(RadioType::Bluetooth, true), t0, Expect::default());
        assert!(!bt.hushes_devices(t0), "only the airplane banner keeps the devices out");
    }

    #[test]
    fn many_devices_back_after_airplane_mode_are_left_out_while_it_shows_then_one_list() {
        use connectivity::DeviceKind::{Headphones, Keyboard, Mouse};
        let t0 = Instant::now();
        let at = |ms: u64| t0 + Duration::from_millis(ms);
        let air = Expect { vpn: true, devices: &[] };
        let dev = |n: &str, k| Event::Device { name: n.into(), kind: k, up: true, battery: Some(70) };
        let names = [("Tai nghe", Headphones), ("Chuột", Mouse), ("Bàn phím", Keyboard), ("Loa", Headphones), ("Bút", Mouse), ("Tay cầm", Mouse)];
        let mut l = conn_list_add(None, &Event::Airplane(false), t0, air);
        for (ms, e) in [(1000, Event::Radio(RadioType::Wifi, true)), (1300, Event::Radio(RadioType::Bluetooth, true))] {
            l = conn_list_add(Some(l), &e, at(ms), air);
        }
        let rows_before = l.rows_shown().len();
        for i in 0..3 {
            assert!(l.hushes_devices(at(2000 + 1000 * i)), "a device that comes back while the airplane banner shows is left out");
        }
        assert_eq!(l.rows_shown().len(), rows_before, "the airplane list does not grow with the devices");
        for (ms, e) in [(6000, Event::Net(Net::Online { name: "W".into(), wifi: true })), (6300, Event::Vpn(true))] {
            l = conn_list_add(Some(l), &e, at(ms), air);
        }
        assert!(!l.pending());
        let end = at(6300 + ALERT_MS as u64);
        assert!(!l.hushes_devices(end), "once the airplane banner is over the devices are told again");
        let mut next: Option<ConnList> = None;
        for (i, (name, kind)) in names.iter().enumerate() {
            next = Some(conn_list_add(next.take(), &dev(name, *kind), end + Duration::from_millis(1000 * i as u64), Expect::default()));
        }
        let list = next.unwrap();
        assert_eq!((list.domain, list.devices_head, list.devices), (Domain::Bt, true, names.len()), "six devices in a row are one list that counts them");
        assert!(list.rows_shown().len() <= MAX_ROWS);
        assert_eq!(list.head.title, devices_title(names.len()));
    }

    #[test]
    fn airplane_off_is_one_list_whatever_order_the_events_come_in() {
        use connectivity::DeviceKind::{Gamepad, Headphones, Keyboard, Mouse};
        let t0 = Instant::now();
        let known = vec![("Tai nghe".to_string(), Headphones), ("Chuột".to_string(), Mouse), ("Bàn phím".to_string(), Keyboard), ("Tay cầm".to_string(), Gamepad)];
        let expect = Expect { vpn: true, devices: &known };
        let dev = |n: &str, k| Event::Device { name: n.into(), kind: k, up: true, battery: Some(70) };
        let online = Event::Net(Net::Online { name: "W".into(), wifi: true });
        let wifi = || Event::Radio(RadioType::Wifi, true);
        let bt = || Event::Radio(RadioType::Bluetooth, true);
        let orders: Vec<Vec<Event>> = vec![
            vec![Event::Airplane(false), wifi(), bt(), dev("Tai nghe", Headphones), dev("Chuột", Mouse), dev("Bàn phím", Keyboard), dev("Tay cầm", Gamepad), online.clone(), Event::Vpn(true)],
            vec![dev("Tai nghe", Headphones), dev("Chuột", Mouse), bt(), wifi(), Event::Airplane(false), dev("Bàn phím", Keyboard), dev("Tay cầm", Gamepad), online.clone(), Event::Vpn(true)],
            vec![bt(), dev("Tai nghe", Headphones), Event::Airplane(false), dev("Chuột", Mouse), dev("Bàn phím", Keyboard), dev("Tay cầm", Gamepad), wifi(), online.clone(), Event::Vpn(true)],
            vec![dev("Tai nghe", Headphones), dev("Chuột", Mouse), Event::Airplane(false), wifi(), bt(), dev("Bàn phím", Keyboard), dev("Tay cầm", Gamepad), online.clone(), Event::Vpn(true)],
            vec![wifi(), dev("Tai nghe", Headphones), dev("Chuột", Mouse), Event::Airplane(false), bt(), dev("Bàn phím", Keyboard), dev("Tay cầm", Gamepad), online, Event::Vpn(true)],
        ];
        for (n, events) in orders.iter().enumerate() {
            let mut l: Option<ConnList> = None;
            for (i, e) in events.iter().enumerate() {
                let now = t0 + Duration::from_millis(100 * i as u64);
                if matches!(e, Event::Device { .. }) && l.as_ref().is_some_and(|l| l.hushes_devices(now)) {
                    continue;
                }
                l = Some(conn_list_add(l.take(), e, now, expect));
            }
            let l = l.unwrap();
            let rows = l.rows_shown();
            assert_eq!(l.head.icon, Some(render::ICON_AIRPLANE), "order {n}");
            let texts: Vec<String> = rows.iter().map(|r| r.text.clone()).collect();
            let expected = [
                tr("Wi-Fi bật", "Wi-Fi on").to_string(),
                tr("Bluetooth bật", "Bluetooth on").to_string(),
                "Đã kết nối W".to_string(),
                tr("VPN kết nối", "VPN connected").to_string(),
            ];
            assert_eq!(texts, expected, "order {n}");
            assert!(rows.iter().all(|r| r.state == RowState::Done && r.icon.is_none()) && !l.pending(), "order {n}: {rows:?}");
        }
    }

    #[test]
    fn wifi_bluetooth_and_airplane_each_have_their_own_banner_and_airplane_takes_the_others() {
        use connectivity::DeviceKind::Mouse;
        let t0 = Instant::now();
        let at = |ms: u64| t0 + Duration::from_millis(ms);
        let none = Expect::default();
        let dev = Event::Device { name: "Chuột".into(), kind: Mouse, up: true, battery: Some(64) };
        let wifi = conn_list_add(None, &Event::Radio(RadioType::Wifi, false), t0, none);
        let wifi = conn_list_add(Some(wifi), &Event::Vpn(false), at(100), none);
        assert_eq!((wifi.domain, wifi.rows.len()), (Domain::Net, 1));
        let bt = conn_list_add(Some(wifi), &Event::Radio(RadioType::Bluetooth, true), at(200), none);
        assert_eq!((bt.domain, bt.head.icon, bt.rows_shown().len()), (Domain::Bt, Some(render::ICON_BT), 0));
        let wifi_on = conn_list_add(Some(bt), &Event::Radio(RadioType::Wifi, true), at(300), none);
        assert_eq!(wifi_on.domain, Domain::Net);
        let one = conn_list_add(None, &dev, t0, none);
        assert!(one.single && one.head.badge.as_deref() == Some("64%"));
        let next = conn_list_add(Some(one), &Event::Net(Net::Online { name: "W".into(), wifi: true }), at(100), none);
        assert_eq!((next.domain, next.rows.len(), next.single), (Domain::Net, 0, false));
        let mut air = conn_list_add(None, &Event::Airplane(true), t0, none);
        for e in [Event::Radio(RadioType::Wifi, false), Event::Radio(RadioType::Bluetooth, false), Event::Vpn(false)] {
            air = conn_list_add(Some(air), &e, at(100), none);
        }
        assert_eq!((air.domain, air.rows_shown().len()), (Domain::Air, 3));
    }

    #[test]
    fn one_bluetooth_device_is_the_banner_with_the_battery_large_two_or_more_a_list() {
        use connectivity::DeviceKind::{Headphones, Mouse};
        let t0 = Instant::now();
        let at = |ms: u64| t0 + Duration::from_millis(ms);
        let one = vec![("UGREEN".to_string(), Headphones)];
        let two = vec![("UGREEN".to_string(), Headphones), ("Chuột".to_string(), Mouse)];
        let dev = |n: &str, k, b| Event::Device { name: n.into(), kind: k, up: true, battery: b };
        let e1 = Expect { devices: &one, ..Expect::default() };
        let l = conn_list_add(None, &Event::Radio(RadioType::Bluetooth, true), t0, e1);
        assert!(!l.pending() && l.rows_shown().is_empty());
        let l = conn_list_add(Some(l), &dev("UGREEN", Headphones, Some(80)), at(1000), e1);
        assert!(l.single && l.head.title == "UGREEN" && l.head.badge.as_deref() == Some("80%") && l.rows_shown().is_empty());
        let mut l = conn_list_add(None, &Event::Radio(RadioType::Bluetooth, true), t0, e1);
        l = conn_list_add(Some(l), &dev("UGREEN", Headphones, None), at(1000), e1);
        assert!(device_battery(&mut l, "UGREEN", 80, at(1500)) && l.head.badge.as_deref() == Some("80%"));
        let e2 = Expect { devices: &two, ..Expect::default() };
        let mut l = conn_list_add(None, &Event::Radio(RadioType::Bluetooth, true), t0, e2);
        assert!(l.pending() && l.rows_shown().len() == 2);
        l = conn_list_add(Some(l), &dev("UGREEN", Headphones, Some(80)), at(1000), e2);
        assert!(!l.single && l.rows_shown().iter().filter(|r| r.state == RowState::Done).count() == 1);
    }

    #[test]
    fn switched_off_and_on_again_quickly_is_just_on() {
        use RowState::*;
        let t0 = Instant::now();
        let at = |ms: u64| t0 + Duration::from_millis(ms);
        let vpn = Expect { vpn: true, ..Expect::default() };
        let shown = |l: &ConnList| l.rows_shown().into_iter().map(|r| (r.text, r.state)).collect::<Vec<_>>();
        let mut l = conn_list_add(None, &Event::Radio(RadioType::Bluetooth, false), t0, Expect::default());
        l = conn_list_add(Some(l), &Event::Radio(RadioType::Bluetooth, true), at(300), Expect::default());
        assert_eq!(l.head.title, turned("Bluetooth", true));
        assert!(l.rows_shown().is_empty());
        let mut l = conn_list_add(None, &Event::Radio(RadioType::Wifi, false), t0, vpn);
        l = conn_list_add(Some(l), &Event::Vpn(false), at(100), vpn);
        l = conn_list_add(Some(l), &Event::Radio(RadioType::Wifi, true), at(400), vpn);
        assert_eq!(l.head.title, turned("Wi-Fi", true));
        assert_eq!(shown(&l), [(tr("Kết nối mạng", "Network connection").to_string(), Wait), ("VPN".to_string(), Todo)]);
        l = conn_list_add(Some(l), &Event::Net(Net::Online { name: "W".into(), wifi: true }), at(2000), vpn);
        l = conn_list_add(Some(l), &Event::Vpn(true), at(3000), vpn);
        assert!(!l.pending() && shown(&l).iter().all(|(_, s)| *s == Done));
        let mut l = conn_list_add(None, &Event::Net(Net::Offline), t0, vpn);
        for (ms, e) in [(100, Event::Vpn(false)), (200, Event::Radio(RadioType::Wifi, false)), (300, Event::Radio(RadioType::Wifi, true))] {
            l = conn_list_add(Some(l), &e, at(ms), vpn);
        }
        assert_eq!(l.head.title, turned("Wi-Fi", true));
        assert_eq!(shown(&l), [(tr("Kết nối mạng", "Network connection").to_string(), Wait), ("VPN".to_string(), Todo)]);
        let mut l = conn_list_add(None, &Event::Radio(RadioType::Wifi, true), t0, vpn);
        l = conn_list_add(Some(l), &Event::Net(Net::Online { name: "W".into(), wifi: true }), at(1000), vpn);
        l = conn_list_add(Some(l), &Event::Radio(RadioType::Wifi, false), at(2000), vpn);
        assert_eq!(l.head.title, turned("Wi-Fi", false));
        assert!(l.rows_shown().is_empty());
    }

    #[test]
    fn a_radio_switched_after_airplane_mode_is_done_has_its_own_banner() {
        let t0 = Instant::now();
        let at = |ms: u64| t0 + Duration::from_millis(ms);
        let vpn = Expect { vpn: true, ..Expect::default() };
        let mut l = conn_list_add(None, &Event::Airplane(false), t0, vpn);
        for (ms, e) in [(100, Event::Radio(RadioType::Wifi, true)), (200, Event::Radio(RadioType::Bluetooth, true)), (1000, Event::Net(Net::Online { name: "W".into(), wifi: true })), (1500, Event::Vpn(true))] {
            l = conn_list_add(Some(l), &e, at(ms), vpn);
        }
        assert!(!l.pending() && l.domain == Domain::Air);
        let w = conn_list_add(Some(l), &Event::Radio(RadioType::Wifi, false), at(2000), vpn);
        assert_eq!((w.domain, w.head.title.clone()), (Domain::Net, turned("Wi-Fi", false)));
        let b = conn_list_add(Some(w), &Event::Radio(RadioType::Bluetooth, false), at(2200), vpn);
        assert_eq!(b.domain, Domain::Bt);
        let l = conn_list_add(None, &Event::Airplane(false), t0, vpn);
        let l = conn_list_add(Some(l), &Event::Radio(RadioType::Wifi, true), at(100), vpn);
        assert_eq!(l.domain, Domain::Air);
    }

    #[test]
    fn offline_and_vpn_off_told_late_while_wifi_comes_on_leave_no_old_lines() {
        let t0 = Instant::now();
        let at = |ms: u64| t0 + Duration::from_millis(ms);
        let vpn = Expect { vpn: true, ..Expect::default() };
        let online = Event::Net(Net::Online { name: "W".into(), wifi: true });
        let mut l = conn_list_add(None, &Event::Radio(RadioType::Wifi, true), t0, vpn);
        for (ms, e) in [(100, Event::Net(Net::Offline)), (200, Event::Vpn(false)), (3000, online.clone()), (4000, Event::Vpn(true))] {
            l = conn_list_add(Some(l), &e, at(ms), vpn);
        }
        let texts: Vec<String> = l.rows_shown().into_iter().map(|r| r.text).collect();
        assert_eq!(texts, vec![row_text(&online), row_text(&Event::Vpn(true))]);
        let mut l = conn_list_add(None, &Event::Radio(RadioType::Wifi, true), t0, vpn);
        l = conn_list_add(Some(l), &online, at(100), vpn);
        l = conn_list_add(Some(l), &Event::Vpn(true), at(200), vpn);
        l = conn_list_add(Some(l), &Event::Vpn(false), at(300), vpn);
        assert!(l.rows_shown().iter().any(|r| r.text == row_text(&Event::Vpn(false))), "a VPN that really drops after it was up is still told");
    }

    #[test]
    fn a_step_told_again_after_it_is_done_is_not_a_second_line() {
        let t0 = Instant::now();
        let at = |ms: u64| t0 + Duration::from_millis(ms);
        let vpn = Expect { vpn: true, ..Expect::default() };
        let online = Event::Net(Net::Online { name: "W".into(), wifi: true });
        for start in [Event::Radio(RadioType::Wifi, true), Event::Airplane(false)] {
            let mut l = conn_list_add(None, &start, t0, vpn);
            for (ms, e) in [(500, &online), (900, &Event::Vpn(true)), (1000, &online), (1100, &Event::Vpn(true)), (1200, &Event::Radio(RadioType::Wifi, true)), (1300, &online)] {
                l = conn_list_add(Some(l), e, at(ms), vpn);
            }
            let texts: Vec<String> = l.rows_shown().into_iter().map(|r| r.text).filter(|t| t.starts_with("Đã kết nối") || t.contains("VPN")).collect();
            assert_eq!(texts.len(), 2, "{texts:?}");
        }
    }

    #[test]
    fn airplane_mode_on_tells_the_vpn_off_even_when_it_was_down_already() {
        let t0 = Instant::now();
        let vpn = Expect { vpn: true, ..Expect::default() };
        let texts = |l: &ConnList| l.rows_shown().into_iter().map(|r| r.text).collect::<Vec<_>>();
        let vpn_off = row_text(&Event::Vpn(false));
        let mut l = conn_list_add(None, &Event::Airplane(false), t0, vpn);
        l = conn_list_add(Some(l), &Event::Airplane(true), t0 + Duration::from_millis(300), vpn);
        assert_eq!(texts(&l).iter().filter(|t| **t == vpn_off).count(), 1);
        l = conn_list_add(Some(l), &Event::Vpn(false), t0 + Duration::from_millis(500), vpn);
        assert_eq!(texts(&l).iter().filter(|t| **t == vpn_off).count(), 1);
        let l = conn_list_add(None, &Event::Airplane(true), t0, Expect::default());
        assert!(!texts(&l).contains(&vpn_off));
    }

    #[test]
    fn a_vpn_is_expected_back_only_when_it_went_down_with_the_network() {
        let t0 = Instant::now();
        let vpn_up = Event::Vpn(true);
        assert!(vpn_expected(false, None, &vpn_up, None, t0), "it came up: expected from now on");
        let wifi_off = conn_list_add(None, &Event::Radio(RadioType::Wifi, false), t0, Expect { vpn: true, ..Expect::default() });
        assert!(vpn_expected(true, None, &Event::Vpn(false), Some(&wifi_off), t0));
        assert!(!vpn_expected(true, None, &Event::Vpn(false), None, t0));
        let other = conn_list_add(None, &Event::Net(Net::Offline), t0, Expect { vpn: true, ..Expect::default() });
        assert!(!vpn_expected(true, None, &Event::Vpn(false), Some(&other), t0));
        assert!(vpn_expected(true, None, &Event::Radio(RadioType::Wifi, true), None, t0), "other events change nothing");
        assert!(vpn_expected(false, Some(t0), &Event::Radio(RadioType::Wifi, false), None, t0 + Duration::from_secs(1)));
        assert!(!vpn_expected(false, Some(t0), &Event::Radio(RadioType::Wifi, false), None, t0 + Duration::from_secs(10)));
    }

    #[test]
    fn bluetooth_devices_are_one_banner_that_becomes_a_list() {
        use connectivity::DeviceKind::{Headphones, Mouse};
        let t0 = Instant::now();
        let at = |ms: u64| t0 + Duration::from_millis(ms);
        let dev = |name: &str, kind, battery| Event::Device { name: name.into(), kind, up: true, battery };
        let mut l = conn_list_add(None, &dev("WH-1000XM5", Headphones, None), t0, Expect::default());
        assert_eq!((l.head.title.as_str(), l.head.badge.clone(), l.rows.len()), ("WH-1000XM5", None, 0));
        assert!(device_battery(&mut l, "WH-1000XM5", 80, at(700)));
        assert_eq!(l.head.badge.as_deref(), Some("80%"));
        let l = conn_list_add(Some(l), &dev("MX Master 3", Mouse, Some(64)), at(2800), Expect::default());
        assert_eq!(l.head.title, devices_title(2));
        let lines: Vec<_> = l.rows.iter().map(|r| (r.text.as_str(), r.value.as_deref(), r.icon.is_some())).collect();
        assert_eq!(lines, [("WH-1000XM5", Some("80%"), true), ("MX Master 3", Some("64%"), true)]);
        let mut l = l;
        assert!(device_battery(&mut l, "MX Master 3", 18, at(3000)) && l.rows[1].low && !l.rows[0].low);
        assert!(!device_battery(&mut l, "Tay cầm", 50, at(3100)));
        assert!(!device_battery(&mut l, "MX Master 3", 18, at(3000 + ALERT_MS as u64 + 1)), "its banner has gone");
        let mut l = conn_list_add(None, &Event::Radio(RadioType::Bluetooth, true), t0, Expect::default());
        for i in 0..8u64 {
            l = conn_list_add(Some(l), &dev(&format!("Thiết bị {i}"), Mouse, Some(50)), at(100 * i), Expect::default());
        }
        assert_eq!((l.head.icon, l.rows.len(), l.devices), (Some(render::ICON_BT), MAX_ROWS, 8));
        let wifi = conn_list_add(None, &Event::Radio(RadioType::Wifi, false), t0, Expect::default());
        let l = conn_list_add(Some(wifi), &dev("Chuột", Mouse, Some(70)), at(200), Expect::default());
        assert_eq!((l.head.title.as_str(), l.rows.len(), l.single), ("Chuột", 0, true));
    }

    #[test]
    fn a_finished_download_opens_its_folder_with_the_file_selected_on_click() {
        let a = activity::LiveActivity { kind: activity::ActivityKind::Download, title: "model.gguf".into(), detail: "1 MB".into(), progress: None, result: Some(true), file: Some(r"E:\Download\model.gguf".into()), more: 0 };
        assert_eq!(activity_toast(&a).open.as_deref(), Some(r"select:E:\Download\model.gguf"));
    }

    #[test]
    fn a_download_banner_names_the_file_and_ends_with_a_tick() {
        let mut a = activity::LiveActivity { kind: activity::ActivityKind::Download, title: String::new(), detail: "196.6 MB".into(), progress: None, result: None, file: None, more: 0 };
        assert_eq!(activity_toast(&a).title, tr("Đã dừng tải xuống", "Download stopped"));
        a.title = "model.gguf".into();
        assert_eq!(activity_toast(&a).title, format!("{}: model.gguf", tr("Đã dừng tải xuống", "Download stopped")));
        assert_eq!(activity_toast(&a).icon, Some(render::ICON_DOWNLOAD), "vanished without a file: no tick");
        a.result = Some(true);
        let done = activity_toast(&a);
        assert_eq!((done.title.as_str(), done.icon), (tr("Tải xuống hoàn tất", "Download complete"), Some(render::ICON_DONE)));
        assert_eq!(done.body, "model.gguf · 196.6 MB");
    }

    use super::*;

    #[test]
    fn seek_drag_previews_clamps_and_cancels_when_the_track_changes() {
        let track = music::Track { source_id: "player".into(), title: "Song".into(), art_key: 7,
            duration_ms: 120_000, can_seek: true, playing: true, ..Default::default() };
        let mut drag = SeekDrag::new(&track).unwrap();
        for wide in [false, true] {
            for scale in [1.0, 1.5, 2.0] {
                let cx = 410.0 * scale;
                let bar = render::seek_bar(cx, scale, wide);
                drag.update(cx, scale, (bar.left + bar.right) / 2.0, wide);
                assert_eq!(drag.track.position_ms(), 60_000);
                assert!(drag.track.playing && drag.track.at.is_none());
                drag.update(cx, scale, bar.left - 100.0, wide);
                assert_eq!(drag.track.position_ms(), 0);
                drag.update(cx, scale, bar.right + 100.0, wide);
                assert_eq!(drag.track.position_ms(), 120_000);
            }
        }
        assert!(drag.current(Some(&track)));
        let mut changed = track.clone();
        changed.art_key += 1;
        assert!(!drag.current(Some(&changed)));
        changed = track.clone();
        changed.source_id = "other player".into();
        assert!(!drag.current(Some(&changed)));
        changed = track.clone();
        changed.can_seek = false;
        assert!(!drag.current(Some(&changed)));
        assert!(SeekDrag::new(&changed).is_none());
        assert!(!drag.current(None));
    }

    #[test]
    fn about_text_names_the_app_its_version_and_where_to_get_it() {
        for text in [about_text("1.0.10")] {
            assert!(text.starts_with("PUW Notch 1.0.10\n"), "{text}");
            assert!(text.contains(REPO_URL) && text.contains("Rust"), "{text}");
            assert!(!text.contains("Nusa"), "{text}");
        }
        assert_ne!(about_text("1.0.10"), about_text("1.0.11"));
    }

    #[test]
    fn destroy_posts_quit_while_app_is_borrowed() {
        unsafe {
            let instance: HINSTANCE = GetModuleHandleW(None).unwrap().into();
            let class = w!("PuwNotchShutdownTest");
            let wc = WNDCLASSEXW {
                cbSize: size_of::<WNDCLASSEXW>() as u32,
                lpfnWndProc: Some(wndproc),
                hInstance: instance,
                lpszClassName: class,
                ..Default::default()
            };
            assert_ne!(RegisterClassExW(&wc), 0);
            let hwnd = CreateWindowExW(WINDOW_EX_STYLE::default(), class, w!(""),
                WS_POPUP, 0, 0, 1, 1, None, None, Some(instance), None).unwrap();
            APP.with(|app| {
                let _busy = app.borrow_mut();
                DestroyWindow(hwnd).unwrap();
            });
            assert!(!IsWindow(Some(hwnd)).as_bool());
            let mut msg = MSG::default();
            let quit = PeekMessageW(&mut msg, None, WM_QUIT, WM_QUIT, PM_REMOVE).as_bool();
            UnregisterClassW(class, Some(instance)).unwrap();
            assert!(quit, "destroying the window must stop the message loop");
            assert_eq!(msg.wParam.0, 0);
        }
    }
}
