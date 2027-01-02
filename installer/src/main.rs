#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod install;
#[path = "../../src/i18n/lang.rs"]
mod lang;
mod shortcut;
mod words;

use install::{
    default_install_dir, is_elevated, launch_installed_app, needs_elevation, perform_install,
    perform_uninstall, relaunch_elevated, InstallOptions, APP_NAME, APP_VERSION,
};
use lang::Lang;
use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::Mutex;
use windows::core::{w, PCWSTR};
use words::{words, Words};
use windows::Win32::Foundation::{D2DERR_RECREATE_TARGET, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_IGNORE, D2D1_COLOR_F, D2D1_FIGURE_BEGIN_HOLLOW, D2D1_FIGURE_END_OPEN,
    D2D1_PIXEL_FORMAT, D2D_RECT_F, D2D_SIZE_U,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1CreateFactory, ID2D1Factory, ID2D1HwndRenderTarget, ID2D1SolidColorBrush,
    ID2D1StrokeStyle, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_CAP_STYLE_ROUND,
    D2D1_DRAW_TEXT_OPTIONS_CLIP, D2D1_FACTORY_TYPE_SINGLE_THREADED,
    D2D1_HWND_RENDER_TARGET_PROPERTIES, D2D1_LINE_JOIN_ROUND, D2D1_PRESENT_OPTIONS_NONE,
    D2D1_RENDER_TARGET_PROPERTIES, D2D1_RENDER_TARGET_TYPE_DEFAULT, D2D1_ROUNDED_RECT,
    D2D1_STROKE_STYLE_PROPERTIES, D2D1_TEXT_ANTIALIAS_MODE_CLEARTYPE,
};
use windows::Win32::Graphics::DirectWrite::{
    DWriteCreateFactory, IDWriteFactory, IDWriteTextFormat, DWRITE_FACTORY_TYPE_SHARED,
    DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT_NORMAL,
    DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
    DWRITE_PARAGRAPH_ALIGNMENT_NEAR, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING,
    DWRITE_TRIMMING, DWRITE_TRIMMING_GRANULARITY_CHARACTER, DWRITE_WORD_WRAPPING_NO_WRAP,
    DWRITE_WORD_WRAPPING_WRAP,
};
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::{BeginPaint, EndPaint, InvalidateRect, PAINTSTRUCT};
use windows_numerics::Vector2;
use windows::Win32::System::DataExchange::{CloseClipboard, GetClipboardData, OpenClipboard};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Memory::{GlobalLock, GlobalUnlock};
use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
use windows::Win32::UI::HiDpi::{
    AdjustWindowRectExForDpi, GetDpiForWindow, GetSystemMetricsForDpi,
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT};
use windows::Win32::UI::WindowsAndMessaging::*;

const WM_MOUSELEAVE: u32 = 0x02A3;
const WM_AUTO_RUN: u32 = WM_APP + 1;
const WM_WORK_DONE: u32 = WM_APP + 2;
const WIN_W: f32 = 540.0;
const LANG_BTN: RectF = rect(WIN_W - 22.0 - 136.0, 20.0, WIN_W - 22.0, 50.0);
const LANG_ROW_H: f32 = 30.0;
const LANG_PAD: f32 = 4.0;
const ICON_GLOBE: &str = "\u{E774}";
const ICON_CHEVRON: &str = "\u{E70D}";
const ICON_CHECK: &str = "\u{E73E}";

const LANG_VISIBLE: usize = 6;

const fn lang_menu_rect() -> RectF {
    let top = LANG_BTN.bottom + 4.0;
    let visible = if Lang::MENU.len() < LANG_VISIBLE { Lang::MENU.len() } else { LANG_VISIBLE };
    rect(LANG_BTN.left, top, LANG_BTN.right, top + LANG_PAD * 2.0 + LANG_ROW_H * visible as f32)
}

fn lang_max_scroll() -> f32 {
    Lang::MENU.len().saturating_sub(LANG_VISIBLE) as f32 * LANG_ROW_H
}

fn lang_row_rect(row: usize, scroll: f32) -> RectF {
    let menu = lang_menu_rect();
    let bar_room = if lang_max_scroll() > 0.0 { 5.0 } else { 0.0 };
    let top = menu.top + LANG_PAD + row as f32 * LANG_ROW_H - scroll;
    rect(menu.left + LANG_PAD, top, menu.right - LANG_PAD - bar_room, top + LANG_ROW_H)
}

const fn win_height(mode: Mode) -> f32 {
    match mode {
        Mode::Install => 496.0,
        Mode::Uninstall => 366.0,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Install,
    Uninstall,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    Ready,
    Busy,
    Done,
    Failed,
}

enum WorkResult {
    Install(Result<PathBuf, String>),
    Uninstall(Result<(), String>),
}

static WORK_RESULT: Mutex<Option<WorkResult>> = Mutex::new(None);

enum Note {
    Quiet,
    Working,
    Finished(String),
    Failed(String),
    UacCancelled(String),
}

enum PrimaryAction {
    None,
    FinishAndClose(Option<PathBuf>),
    Elevate(String),
    RunInstall(InstallOptions),
    RunUninstall(PathBuf),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Hit {
    LangButton,
    LangPick(Lang),
    PathInput,
    Browse,
    ChkStartup,
    ChkStartMenu,
    ChkDesktop,
    ChkLaunch,
    Primary,
    Cancel,
}

struct CliArgs {
    mode: Mode,
    auto_run: bool,
    lang: Lang,
    dir: Option<PathBuf>,
    startup: bool,
    start_menu: bool,
    desktop: bool,
    launch: bool,
}

impl CliArgs {
    fn parse() -> Self {
        let self_is_uninstaller = std::env::current_exe()
            .ok()
            .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()))
            .map(|n| n.contains("uninstall"))
            .unwrap_or(false);
        let args: Vec<String> = std::env::args().skip(1).collect();
        Self::parse_from(self_is_uninstaller, &args)
    }

    fn parse_from(self_is_uninstaller: bool, args: &[String]) -> Self {
        let mut out = CliArgs {
            mode: if self_is_uninstaller { Mode::Uninstall } else { Mode::Install },
            auto_run: false,
            lang: Lang::Vi,
            dir: None,
            startup: true,
            start_menu: true,
            desktop: true,
            launch: true,
        };
        let mut i = 0;
        while i < args.len() {
            match args[i].as_str() {
                "--uninstall" => out.mode = Mode::Uninstall,
                "--auto-install" => {
                    out.mode = Mode::Install;
                    out.auto_run = true;
                }
                "--auto-uninstall" => {
                    out.mode = Mode::Uninstall;
                    out.auto_run = true;
                }
                "--dir" if i + 1 < args.len() => {
                    i += 1;
                    out.dir = Some(PathBuf::from(&args[i]));
                }
                "--startup=0" => out.startup = false,
                "--startup=1" => out.startup = true,
                "--startmenu=0" => out.start_menu = false,
                "--startmenu=1" => out.start_menu = true,
                "--desktop=0" => out.desktop = false,
                "--desktop=1" => out.desktop = true,
                "--launch=0" => out.launch = false,
                "--launch=1" => out.launch = true,
                other => {
                    if let Some(lang) = other.strip_prefix("--").and_then(Lang::from_tag) {
                        out.lang = lang;
                    }
                }
            }
            i += 1;
        }
        out
    }
}

fn build_elevate_args(mode: Mode, lang: Lang, opts: &InstallOptions) -> String {
    let lang = lang.tag();
    let raw_dir = opts.install_dir.display().to_string().replace('"', "");
    let trimmed = raw_dir.trim_end_matches('\\');
    let dir_escaped = if trimmed.ends_with(':') {
        format!("{trimmed}\\\\")
    } else {
        trimmed.to_string()
    };
    match mode {
        Mode::Install => format!(
            "--auto-install --{lang} --dir \"{dir_escaped}\" --startup={} --startmenu={} --desktop={} --launch={}",
            opts.enable_startup_task as u8,
            opts.create_start_menu as u8,
            opts.create_desktop as u8,
            opts.launch_after as u8
        ),
        Mode::Uninstall => format!("--auto-uninstall --{lang} --dir \"{dir_escaped}\""),
    }
}

fn is_windows_dark_mode() -> bool {
    let mut val = 1u32;
    let mut size = size_of::<u32>() as u32;
    let ok = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"),
            w!("AppsUseLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some((&mut val as *mut u32).cast()),
            Some(&mut size),
        )
    };
    ok.is_ok() && val == 0
}

const fn rgb(r: u8, g: u8, b: u8) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: r as f32 / 255.0,
        g: g as f32 / 255.0,
        b: b as f32 / 255.0,
        a: 1.0,
    }
}

#[derive(Clone, Copy)]
struct RectF {
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
}

const fn rect(l: f32, t: f32, r: f32, b: f32) -> RectF {
    RectF {
        left: l,
        top: t,
        right: r,
        bottom: b,
    }
}

impl From<RectF> for D2D_RECT_F {
    fn from(r: RectF) -> Self {
        Self {
            left: r.left,
            top: r.top,
            right: r.right,
            bottom: r.bottom,
        }
    }
}

fn contains(r: RectF, x: f32, y: f32) -> bool {
    x >= r.left && x <= r.right && y >= r.top && y <= r.bottom
}

#[derive(Clone, Copy)]
enum TextStyle {
    Title,
    Bold,
    Body,
    Small,
    Btn,
    Icon,
}

struct Formats {
    title: IDWriteTextFormat,
    bold: IDWriteTextFormat,
    body: IDWriteTextFormat,
    small: IDWriteTextFormat,
    btn: IDWriteTextFormat,
    icon: IDWriteTextFormat,
}

impl Formats {
    fn new(dwrite: &IDWriteFactory, lang: Lang) -> Self {
        unsafe {
            let mk_fmt = |family: PCWSTR, size: f32, bold: bool, centered: bool, wrap: bool| -> IDWriteTextFormat {
                let weight = if bold {
                    DWRITE_FONT_WEIGHT_SEMI_BOLD
                } else {
                    DWRITE_FONT_WEIGHT_NORMAL
                };
                let fmt = dwrite
                    .CreateTextFormat(
                        family,
                        None,
                        weight,
                        DWRITE_FONT_STYLE_NORMAL,
                        DWRITE_FONT_STRETCH_NORMAL,
                        size,
                        lang.locale(),
                    )
                    .expect("CreateTextFormat failed");
                let _ = fmt.SetTextAlignment(if centered {
                    DWRITE_TEXT_ALIGNMENT_CENTER
                } else {
                    DWRITE_TEXT_ALIGNMENT_LEADING
                });
                let _ = fmt.SetParagraphAlignment(if centered {
                    DWRITE_PARAGRAPH_ALIGNMENT_CENTER
                } else {
                    DWRITE_PARAGRAPH_ALIGNMENT_NEAR
                });
                let _ = fmt.SetWordWrapping(if wrap {
                    DWRITE_WORD_WRAPPING_WRAP
                } else {
                    DWRITE_WORD_WRAPPING_NO_WRAP
                });
                if !wrap && !centered {
                    if let Ok(ellipsis) = dwrite.CreateEllipsisTrimmingSign(&fmt) {
                        let _ = fmt.SetTrimming(
                            &DWRITE_TRIMMING {
                                granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                                delimiter: 0,
                                delimiterCount: 0,
                            },
                            Some(&ellipsis),
                        );
                    }
                }
                fmt
            };

            let ui = w!("Segoe UI");
            Self {
                title: mk_fmt(ui, 20.0, true, false, false),
                bold: mk_fmt(ui, 13.0, true, false, false),
                body: mk_fmt(ui, 13.0, false, false, false),
                small: mk_fmt(ui, 11.5, false, false, true),
                btn: mk_fmt(ui, 13.0, true, true, false),
                icon: mk_fmt(w!("Segoe MDL2 Assets"), 12.0, false, true, false),
            }
        }
    }
}

struct D2dGfx {
    d2d: ID2D1Factory,
    dwrite: IDWriteFactory,
    rt: ID2D1HwndRenderTarget,
    brush: ID2D1SolidColorBrush,
    round_stroke: ID2D1StrokeStyle,
    formats: Formats,
}

impl D2dGfx {
    fn new(hwnd: HWND, px_w: i32, px_h: i32, dpi: f32, lang: Lang) -> Self {
        unsafe {
            let d2d: ID2D1Factory =
                D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)
                    .expect("D2D1CreateFactory failed");
            let dwrite: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)
                .expect("DWriteCreateFactory failed");
            let round_stroke = d2d
                .CreateStrokeStyle(
                    &D2D1_STROKE_STYLE_PROPERTIES {
                        startCap: D2D1_CAP_STYLE_ROUND,
                        endCap: D2D1_CAP_STYLE_ROUND,
                        lineJoin: D2D1_LINE_JOIN_ROUND,
                        ..Default::default()
                    },
                    None,
                )
                .expect("CreateStrokeStyle failed");

            let (rt, brush) = Self::create_target(&d2d, hwnd, px_w, px_h, dpi);
            Self {
                d2d,
                rt,
                brush,
                round_stroke,
                formats: Formats::new(&dwrite, lang),
                dwrite,
            }
        }
    }

    fn create_target(
        d2d: &ID2D1Factory,
        hwnd: HWND,
        px_w: i32,
        px_h: i32,
        dpi: f32,
    ) -> (ID2D1HwndRenderTarget, ID2D1SolidColorBrush) {
        unsafe {
            let props = D2D1_RENDER_TARGET_PROPERTIES {
                r#type: D2D1_RENDER_TARGET_TYPE_DEFAULT,
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_IGNORE,
                },
                dpiX: dpi,
                dpiY: dpi,
                ..Default::default()
            };
            let hwnd_props = D2D1_HWND_RENDER_TARGET_PROPERTIES {
                hwnd,
                pixelSize: D2D_SIZE_U {
                    width: px_w.max(1) as u32,
                    height: px_h.max(1) as u32,
                },
                presentOptions: D2D1_PRESENT_OPTIONS_NONE,
            };
            let rt = d2d
                .CreateHwndRenderTarget(&props, &hwnd_props)
                .expect("CreateHwndRenderTarget failed");
            rt.SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
            rt.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_CLEARTYPE);
            let brush = rt
                .CreateSolidColorBrush(&rgb(255, 255, 255), None)
                .expect("CreateSolidColorBrush failed");
            (rt, brush)
        }
    }

    fn recreate(&mut self, hwnd: HWND, px_w: i32, px_h: i32, dpi: f32) {
        let (rt, brush) = Self::create_target(&self.d2d, hwnd, px_w, px_h, dpi);
        self.rt = rt;
        self.brush = brush;
    }

    fn resize(&mut self, px_w: i32, px_h: i32, dpi: f32) {
        unsafe {
            self.rt.SetDpi(dpi, dpi);
            let _ = self.rt.Resize(&D2D_SIZE_U {
                width: px_w.max(1) as u32,
                height: px_h.max(1) as u32,
            });
        }
    }

    fn text(&self, s: &str, style: TextStyle, r: RectF, c: D2D1_COLOR_F) {
        let wide: Vec<u16> = s.encode_utf16().collect();
        let fmt = match style {
            TextStyle::Title => &self.formats.title,
            TextStyle::Bold => &self.formats.bold,
            TextStyle::Body => &self.formats.body,
            TextStyle::Small => &self.formats.small,
            TextStyle::Btn => &self.formats.btn,
            TextStyle::Icon => &self.formats.icon,
        };
        unsafe {
            self.brush.SetColor(&c);
            self.rt.DrawText(
                &wide,
                fmt,
                &D2D_RECT_F::from(r),
                &self.brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                Default::default(),
            );
        }
    }

    fn fill_rrect(&self, r: RectF, rad: f32, c: D2D1_COLOR_F) {
        let rr = D2D1_ROUNDED_RECT {
            rect: r.into(),
            radiusX: rad,
            radiusY: rad,
        };
        unsafe {
            self.brush.SetColor(&c);
            self.rt.FillRoundedRectangle(&rr, &self.brush);
        }
    }

    fn stroke_rrect(&self, r: RectF, rad: f32, c: D2D1_COLOR_F, w: f32) {
        let inset = w * 0.5;
        let rr = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: r.left + inset,
                top: r.top + inset,
                right: r.right - inset,
                bottom: r.bottom - inset,
            },
            radiusX: rad,
            radiusY: rad,
        };
        unsafe {
            self.brush.SetColor(&c);
            self.rt.DrawRoundedRectangle(&rr, &self.brush, w, None);
        }
    }

    fn checkmark(&self, box_r: RectF, c: D2D1_COLOR_F) {
        unsafe {
            if let Ok(geo) = self.d2d.CreatePathGeometry() {
                if let Ok(sink) = geo.Open() {
                    let p1 = Vector2 {
                        X: box_r.left + 3.8,
                        Y: box_r.top + 8.3,
                    };
                    let p2 = Vector2 {
                        X: box_r.left + 6.8,
                        Y: box_r.top + 11.4,
                    };
                    let p3 = Vector2 {
                        X: box_r.left + 12.4,
                        Y: box_r.top + 5.0,
                    };
                    sink.BeginFigure(p1, D2D1_FIGURE_BEGIN_HOLLOW);
                    sink.AddLine(p2);
                    sink.AddLine(p3);
                    sink.EndFigure(D2D1_FIGURE_END_OPEN);
                    let _ = sink.Close();
                    self.brush.SetColor(&c);
                    self.rt
                        .DrawGeometry(&geo, &self.brush, 1.85, Some(&self.round_stroke));
                }
            }
        }
    }
}

struct App {
    hwnd: HWND,
    dpi: f32,
    px_w: i32,
    px_h: i32,
    gfx: D2dGfx,
    mode: Mode,
    lang: Lang,
    lang_open: bool,
    lang_scroll: f32,
    dark: bool,
    elevated: bool,
    install_dir: PathBuf,
    path_text: String,
    editing_path: bool,
    enable_startup_task: bool,
    create_start_menu: bool,
    create_desktop: bool,
    launch_after: bool,
    status: Status,
    note: Note,
    installed_exe: Option<PathBuf>,
    hovered: Option<Hit>,
    tracking: bool,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

impl App {
    fn win_h(&self) -> f32 {
        win_height(self.mode)
    }

    fn options(&self) -> InstallOptions {
        InstallOptions {
            install_dir: self.install_dir.clone(),
            create_start_menu: self.create_start_menu,
            create_desktop: self.create_desktop,
            enable_startup_task: self.enable_startup_task,
            launch_after: self.launch_after,
        }
    }

    fn words(&self) -> &'static Words {
        words(self.lang)
    }

    fn note_text(&self) -> String {
        let t = self.words();
        match &self.note {
            Note::Quiet => String::new(),
            Note::Working if self.mode == Mode::Install => t.installing_wait.into(),
            Note::Working => t.uninstalling_wait.into(),
            Note::Finished(dir) if self.mode == Mode::Install => {
                t.installed.replace("{app}", &format!("{APP_NAME} v{APP_VERSION}")).replace("{dir}", dir)
            }
            Note::Finished(_) => t.uninstalled.into(),
            Note::Failed(err) => err.clone(),
            Note::UacCancelled(err) => t.uac_cancelled.replace("{err}", err),
        }
    }

    fn layout_hits(&self) -> Vec<(Hit, RectF)> {
        if self.status == Status::Busy {
            return Vec::new();
        }
        let mut out = vec![(Hit::LangButton, LANG_BTN)];
        if self.lang_open {
            let menu = lang_menu_rect();
            let top_clip = menu.top + LANG_PAD;
            let bot_clip = menu.bottom - LANG_PAD;
            for (row, l) in Lang::MENU.into_iter().enumerate() {
                let mut r = lang_row_rect(row, self.lang_scroll);
                if r.top < top_clip { r.top = top_clip; }
                if r.bottom > bot_clip { r.bottom = bot_clip; }
                if r.bottom > r.top {
                    out.push((Hit::LangPick(l), r));
                }
            }
            return out;
        }
        if self.mode == Mode::Install {
            out.push((Hit::PathInput, rect(36.0, 114.0, WIN_W - 160.0, 144.0)));
            out.push((Hit::Browse, rect(WIN_W - 152.0, 114.0, WIN_W - 36.0, 144.0)));
            out.push((Hit::ChkStartup, rect(36.0, 154.0, WIN_W - 36.0, 178.0)));
            out.push((Hit::ChkStartMenu, rect(36.0, 180.0, WIN_W - 36.0, 204.0)));
            out.push((Hit::ChkDesktop, rect(36.0, 206.0, WIN_W - 36.0, 230.0)));
            out.push((Hit::ChkLaunch, rect(36.0, 232.0, WIN_W - 36.0, 256.0)));
        }
        let by = self.win_h() - 22.0 - 34.0;
        if self.status == Status::Done {
            out.push((Hit::Primary, rect(WIN_W - 22.0 - 116.0, by, WIN_W - 22.0, by + 34.0)));
        } else {
            out.push((Hit::Cancel, rect(WIN_W - 22.0 - 92.0, by, WIN_W - 22.0, by + 34.0)));
            out.push((
                Hit::Primary,
                rect(WIN_W - 22.0 - 92.0 - 10.0 - 138.0, by, WIN_W - 22.0 - 92.0 - 10.0, by + 34.0),
            ));
        }
        out
    }

    fn hit_at(&self, px_x: i32, px_y: i32) -> Option<Hit> {
        let (x, y) = (px_x as f32 * 96.0 / self.dpi, px_y as f32 * 96.0 / self.dpi);
        self.layout_hits()
            .into_iter()
            .find(|(_, r)| contains(*r, x, y))
            .map(|(h, _)| h)
    }

    fn repaint(&self) {
        unsafe {
            let _ = InvalidateRect(Some(self.hwnd), None, false);
        }
    }

    fn draw(&mut self) {
        let (bg, card, border, input_bg, btn_bg, btn_hov, text_pri, text_sec, accent, accent_hov, warn_col, ok_col, err_col) =
            if self.dark {
                (
                    rgb(24, 24, 24),
                    rgb(35, 35, 35),
                    rgb(58, 58, 58),
                    rgb(28, 28, 28),
                    rgb(48, 48, 48),
                    rgb(62, 62, 62),
                    rgb(243, 243, 243),
                    rgb(168, 168, 168),
                    rgb(76, 194, 255),
                    rgb(104, 206, 255),
                    rgb(252, 200, 90),
                    rgb(108, 214, 134),
                    rgb(255, 110, 110),
                )
            } else {
                (
                    rgb(243, 243, 243),
                    rgb(255, 255, 255),
                    rgb(220, 220, 220),
                    rgb(249, 249, 249),
                    rgb(240, 240, 240),
                    rgb(228, 228, 228),
                    rgb(24, 24, 24),
                    rgb(96, 96, 96),
                    rgb(0, 103, 192),
                    rgb(18, 118, 206),
                    rgb(176, 104, 0),
                    rgb(20, 130, 56),
                    rgb(196, 43, 28),
                )
            };
        let accent_ink = if self.dark { rgb(12, 18, 24) } else { rgb(255, 255, 255) };

        let t = self.words();
        let g = &self.gfx;
        unsafe {
            g.rt.BeginDraw();
            g.rt.Clear(Some(&bg));
        }

        // Header
        g.text(&format!("{APP_NAME} v{APP_VERSION} Setup"), TextStyle::Title, rect(22.0, 18.0, LANG_BTN.left - 10.0, 46.0), text_pri);
        let sub = if self.mode == Mode::Install { t.sub_install } else { t.sub_uninstall };
        g.text(sub, TextStyle::Small, rect(22.0, 46.0, LANG_BTN.left - 10.0, 66.0), text_sec);

        let lit = self.lang_open || self.hovered == Some(Hit::LangButton);
        g.fill_rrect(LANG_BTN, 6.0, if lit { btn_hov } else { btn_bg });
        g.stroke_rrect(LANG_BTN, 6.0, border, 1.0);
        g.text(ICON_GLOBE, TextStyle::Icon, rect(LANG_BTN.left + 8.0, LANG_BTN.top, LANG_BTN.left + 28.0, LANG_BTN.bottom), text_pri);
        g.text(self.lang.name(), TextStyle::Btn, rect(LANG_BTN.left + 28.0, LANG_BTN.top, LANG_BTN.right - 28.0, LANG_BTN.bottom), text_pri);
        g.text(ICON_CHEVRON, TextStyle::Icon, rect(LANG_BTN.right - 28.0, LANG_BTN.top, LANG_BTN.right - 8.0, LANG_BTN.bottom), text_pri);

        // Card 1: Folder + options
        let card1_b = if self.mode == Mode::Install { 268.0 } else { 140.0 };
        let card1 = rect(22.0, 76.0, WIN_W - 22.0, card1_b);
        g.fill_rrect(card1, 8.0, card);
        g.stroke_rrect(card1, 8.0, border, 1.0);

        if self.mode == Mode::Install {
            g.text(
                t.folder_label,
                TextStyle::Bold,
                rect(36.0, 90.0, 360.0, 110.0),
                text_pri,
            );
            // Path display + Browse button
            let path_r = rect(36.0, 114.0, WIN_W - 160.0, 144.0);
            g.fill_rrect(path_r, 6.0, input_bg);
            let path_border = if self.editing_path || self.hovered == Some(Hit::PathInput) {
                accent
            } else {
                border
            };
            let path_bw = if self.editing_path { 1.5 } else { 1.0 };
            g.stroke_rrect(path_r, 6.0, path_border, path_bw);
            let shown_path = if self.editing_path {
                format!("{}|", self.path_text)
            } else {
                self.path_text.clone()
            };
            g.text(
                &shown_path,
                TextStyle::Body,
                rect(path_r.left + 10.0, path_r.top + 6.5, path_r.right - 8.0, path_r.bottom - 4.0),
                text_pri,
            );
            let browse_r = rect(WIN_W - 152.0, 114.0, WIN_W - 36.0, 144.0);
            g.fill_rrect(browse_r, 6.0, if self.hovered == Some(Hit::Browse) { btn_hov } else { btn_bg });
            g.stroke_rrect(browse_r, 6.0, border, 1.0);
            g.text(t.browse, TextStyle::Btn, browse_r, text_pri);

            let checkboxes = [
                (
                    Hit::ChkStartup,
                    154.0,
                    self.enable_startup_task,
                    t.startup,
                ),
                (
                    Hit::ChkStartMenu,
                    180.0,
                    self.create_start_menu,
                    t.start_menu,
                ),
                (
                    Hit::ChkDesktop,
                    206.0,
                    self.create_desktop,
                    t.desktop,
                ),
                (
                    Hit::ChkLaunch,
                    232.0,
                    self.launch_after,
                    t.launch,
                ),
            ];
            for (hit, y, checked, label) in checkboxes {
                let box_r = rect(36.0, y + 3.0, 52.0, y + 19.0);
                if checked {
                    g.fill_rrect(box_r, 4.0, accent);
                    g.checkmark(box_r, accent_ink);
                } else {
                    g.fill_rrect(box_r, 4.0, input_bg);
                    g.stroke_rrect(box_r, 4.0, if self.hovered == Some(hit) { accent } else { border }, 1.2);
                }
                g.text(label, TextStyle::Body, rect(62.0, y + 3.0, WIN_W - 36.0, y + 22.0), text_pri);
            }
        } else {
            g.text(
                t.sub_uninstall,
                TextStyle::Bold,
                rect(36.0, 90.0, WIN_W - 36.0, 110.0),
                text_pri,
            );
            g.text(
                &format!("{}: {}", t.folder, self.install_dir.display()),
                TextStyle::Small,
                rect(36.0, 112.0, WIN_W - 36.0, 132.0),
                text_sec,
            );
        }

        // Card 2: Permissions & system changes
        let opts = self.options();
        let need_uac = match self.mode {
            Mode::Install => needs_elevation(&opts),
            Mode::Uninstall => true,
        };
        let c2_top = card1_b + 10.0;
        let c2_bot = c2_top + 96.0;
        let card2 = rect(22.0, c2_top, WIN_W - 22.0, c2_bot);
        g.fill_rrect(card2, 8.0, card);
        g.stroke_rrect(card2, 8.0, border, 1.0);

        g.text(
            t.changes,
            TextStyle::Bold,
            rect(36.0, c2_top + 10.0, WIN_W - 36.0, c2_top + 28.0),
            text_pri,
        );
        let (uac_txt, uac_col) = if self.elevated {
            (t.uac_granted, ok_col)
        } else if need_uac {
            (
                t.uac_prompt,
                warn_col,
            )
        } else {
            (
                t.uac_none,
                ok_col,
            )
        };
        g.text(uac_txt, TextStyle::Small, rect(36.0, c2_top + 31.0, WIN_W - 36.0, c2_top + 48.0), uac_col);

        let detail_txt = match self.mode {
            Mode::Install => format!("{}\n{}", if self.enable_startup_task { t.task_yes } else { t.task_no }, t.registered),
            Mode::Uninstall => format!("{}\n{}", t.removes, t.keeps),
        };
        g.text(&detail_txt, TextStyle::Small, rect(36.0, c2_top + 50.0, WIN_W - 36.0, c2_bot - 6.0), text_sec);

        // Footer note & status message
        g.text(
            t.unsigned,
            TextStyle::Small,
            rect(22.0, c2_bot + 8.0, WIN_W - 22.0, c2_bot + 24.0),
            text_sec,
        );

        let note = self.note_text();
        if !note.is_empty() {
            let col = match self.status {
                Status::Done => accent,
                Status::Failed => err_col,
                Status::Ready | Status::Busy => text_sec,
            };
            g.text(&note, TextStyle::Small, rect(22.0, c2_bot + 28.0, WIN_W - 22.0, self.win_h() - 62.0), col);
        }

        // Bottom buttons
        let by = self.win_h() - 22.0 - 34.0;
        if self.status == Status::Done {
            let fin_r = rect(WIN_W - 22.0 - 116.0, by, WIN_W - 22.0, by + 34.0);
            g.fill_rrect(fin_r, 6.0, if self.hovered == Some(Hit::Primary) { accent_hov } else { accent });
            g.text(t.finish, TextStyle::Btn, fin_r, accent_ink);
        } else if self.status == Status::Busy {
            let busy_r = rect(WIN_W - 22.0 - 148.0, by, WIN_W - 22.0, by + 34.0);
            g.fill_rrect(busy_r, 6.0, btn_bg);
            g.stroke_rrect(busy_r, 6.0, border, 1.0);
            let busy_txt = if self.mode == Mode::Install { t.installing } else { t.uninstalling };
            g.text(busy_txt, TextStyle::Btn, busy_r, text_sec);
        } else {
            let pri_r = rect(WIN_W - 22.0 - 92.0 - 10.0 - 138.0, by, WIN_W - 22.0 - 92.0 - 10.0, by + 34.0);
            g.fill_rrect(pri_r, 6.0, if self.hovered == Some(Hit::Primary) { accent_hov } else { accent });
            let verb = if self.mode == Mode::Install { t.install } else { t.uninstall };
            let pri_txt = if need_uac && !self.elevated { format!("{verb} (UAC)") } else { verb.to_string() };
            g.text(&pri_txt, TextStyle::Btn, pri_r, accent_ink);

            let can_r = rect(WIN_W - 22.0 - 92.0, by, WIN_W - 22.0, by + 34.0);
            g.fill_rrect(can_r, 6.0, if self.hovered == Some(Hit::Cancel) { btn_hov } else { btn_bg });
            g.stroke_rrect(can_r, 6.0, border, 1.0);
            g.text(t.close, TextStyle::Btn, can_r, text_pri);
        }

        if self.lang_open {
            let menu = lang_menu_rect();
            g.fill_rrect(menu, 8.0, card);
            g.stroke_rrect(menu, 8.0, border, 1.0);
            let clip = D2D_RECT_F {
                left: menu.left + 1.0,
                top: menu.top + LANG_PAD,
                right: menu.right - 1.0,
                bottom: menu.bottom - LANG_PAD,
            };
            unsafe { g.rt.PushAxisAlignedClip(&clip, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE) };
            for (row, l) in Lang::MENU.into_iter().enumerate() {
                let r = lang_row_rect(row, self.lang_scroll);
                if r.bottom <= clip.top || r.top >= clip.bottom {
                    continue;
                }
                if self.hovered == Some(Hit::LangPick(l)) {
                    g.fill_rrect(r, 5.0, btn_hov);
                } else if l == self.lang {
                    g.fill_rrect(r, 5.0, btn_bg);
                }
                g.text(l.name(), TextStyle::Body, rect(r.left + 10.0, r.top + 6.0, r.right - 26.0, r.bottom), text_pri);
                if l == self.lang {
                    g.text(ICON_CHECK, TextStyle::Icon, rect(r.right - 26.0, r.top, r.right - 4.0, r.bottom), text_pri);
                }
            }
            unsafe { g.rt.PopAxisAlignedClip() };
            let max_s = lang_max_scroll();
            if max_s > 0.0 {
                let track_top = menu.top + 6.0;
                let track_h = menu.bottom - menu.top - 12.0;
                let thumb_h = (track_h * track_h / (track_h + max_s)).max(24.0);
                let top = track_top + (track_h - thumb_h) * (self.lang_scroll / max_s);
                g.fill_rrect(rect(menu.right - 5.0, top, menu.right - 2.0, top + thumb_h), 1.5, text_sec);
            }
        }

        let end_res = unsafe { g.rt.EndDraw(None, None) };
        if let Err(err) = end_res {
            if err.code() == D2DERR_RECREATE_TARGET {
                self.gfx.recreate(self.hwnd, self.px_w, self.px_h, self.dpi);
                self.repaint();
            }
        }
    }

    fn prepare_primary(&mut self) -> PrimaryAction {
        if self.status == Status::Busy {
            return PrimaryAction::None;
        }
        if self.status == Status::Done {
            let exe = if self.mode == Mode::Install && self.launch_after {
                self.installed_exe.clone()
            } else {
                None
            };
            return PrimaryAction::FinishAndClose(exe);
        }
        let opts = self.options();
        let need_uac = match self.mode {
            Mode::Install => needs_elevation(&opts),
            Mode::Uninstall => true,
        };
        if need_uac && !self.elevated {
            let args = build_elevate_args(self.mode, self.lang, &opts);
            return PrimaryAction::Elevate(args);
        }

        self.status = Status::Busy;
        self.hovered = None;
        self.note = Note::Working;
        self.repaint();

        match self.mode {
            Mode::Install => PrimaryAction::RunInstall(opts),
            Mode::Uninstall => PrimaryAction::RunUninstall(opts.install_dir),
        }
    }

    fn apply_work_result(&mut self, res: WorkResult) {
        match res {
            WorkResult::Install(Ok(exe)) => {
                let installed_dir = exe
                    .parent()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| self.install_dir.display().to_string());
                self.installed_exe = Some(exe);
                self.status = Status::Done;
                self.note = Note::Finished(installed_dir);
            }
            WorkResult::Install(Err(err)) => {
                self.status = Status::Failed;
                self.note = Note::Failed(err);
            }
            WorkResult::Uninstall(Ok(())) => {
                self.status = Status::Done;
                self.note = Note::Finished(String::new());
            }
            WorkResult::Uninstall(Err(err)) => {
                self.status = Status::Failed;
                self.note = Note::Failed(err);
            }
        }
        self.repaint();
    }

    fn set_path_from_text(&mut self) {
        let trimmed = self.path_text.trim();
        if !trimmed.is_empty() {
            self.install_dir = PathBuf::from(trimmed);
        }
    }

    fn close_lang_menu(&mut self) -> bool {
        let was_open = std::mem::take(&mut self.lang_open);
        self.lang_scroll = 0.0;
        if was_open {
            self.hovered = None;
            self.repaint();
        }
        was_open
    }

    fn on_char(&mut self, ch: char) {
        if ch == '\u{1B}' && self.close_lang_menu() {
            return;
        }
        if !self.editing_path || self.status == Status::Busy || self.status == Status::Done {
            return;
        }
        match ch {
            '\u{08}' => {
                self.path_text.pop();
                self.set_path_from_text();
            }
            '\u{7F}' => {
                // Ctrl+Backspace: clear entire path
                self.path_text.clear();
            }
            '\r' | '\u{1B}' => {
                self.editing_path = false;
                if self.path_text.trim().is_empty() {
                    self.path_text = self.install_dir.display().to_string();
                } else {
                    self.set_path_from_text();
                    self.path_text = self.install_dir.display().to_string();
                }
            }
            '\u{16}' => {
                // Ctrl+V paste
                if let Some(clip) = read_clipboard_text(self.hwnd) {
                    let clean: String = clip
                        .chars()
                        .filter(|c| !c.is_control() && *c != '"')
                        .collect();
                    if !clean.is_empty() {
                        if self.path_text == self.install_dir.display().to_string() {
                            self.path_text = clean;
                        } else {
                            self.path_text.push_str(&clean);
                        }
                        self.set_path_from_text();
                    }
                }
            }
            c if !c.is_control() && c != '"' => {
                self.path_text.push(c);
                self.set_path_from_text();
            }
            _ => return,
        }
        self.repaint();
    }

    fn on_click(&mut self, hit: Hit) -> PrimaryAction {
        if hit != Hit::PathInput && self.editing_path {
            self.editing_path = false;
            if self.path_text.trim().is_empty() {
                self.path_text = self.install_dir.display().to_string();
            } else {
                self.set_path_from_text();
                self.path_text = self.install_dir.display().to_string();
            }
        }
        match hit {
            Hit::LangButton => {
                self.lang_open = !self.lang_open;
                self.lang_scroll = 0.0;
            }
            Hit::LangPick(lang) => {
                self.lang = lang;
                self.gfx.formats = Formats::new(&self.gfx.dwrite, lang);
                self.close_lang_menu();
            }
            Hit::PathInput => {
                if self.status != Status::Done && self.status != Status::Busy {
                    self.editing_path = true;
                }
            }
            Hit::Browse => return PrimaryAction::None,
            Hit::ChkStartup => self.enable_startup_task = !self.enable_startup_task,
            Hit::ChkStartMenu => self.create_start_menu = !self.create_start_menu,
            Hit::ChkDesktop => self.create_desktop = !self.create_desktop,
            Hit::ChkLaunch => self.launch_after = !self.launch_after,
            Hit::Primary => return self.prepare_primary(),
            Hit::Cancel => {
                unsafe { let _ = PostMessageW(Some(self.hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)); }
                return PrimaryAction::None;
            }
        }
        self.repaint();
        PrimaryAction::None
    }
}

fn read_clipboard_text(hwnd: HWND) -> Option<String> {
    const CF_UNICODETEXT: u32 = 13;
    unsafe {
        if OpenClipboard(Some(hwnd)).is_err() {
            return None;
        }
        let result = (|| {
            let handle = GetClipboardData(CF_UNICODETEXT).ok()?;
            let hglobal = windows::Win32::Foundation::HGLOBAL(handle.0);
            let ptr = GlobalLock(hglobal) as *const u16;
            if ptr.is_null() {
                return None;
            }
            let mut len = 0usize;
            while len < 4096 && *ptr.add(len) != 0 {
                len += 1;
            }
            let slice = std::slice::from_raw_parts(ptr, len);
            let s = String::from_utf16_lossy(slice);
            let _ = GlobalUnlock(hglobal);
            Some(s)
        })();
        let _ = CloseClipboard();
        result
    }
}

fn execute_primary_action(hwnd: HWND, action: PrimaryAction) {
    match action {
        PrimaryAction::None => {}
        PrimaryAction::FinishAndClose(exe) => {
            if let Some(exe) = exe {
                launch_installed_app(&exe);
            }
            unsafe {
                let _ = PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
            }
        }
        PrimaryAction::Elevate(args) => match relaunch_elevated(&args) {
            Ok(()) => unsafe {
                let _ = PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
            },
            Err(err) => {
                APP.with(|a| {
                    if let Ok(mut guard) = a.try_borrow_mut() {
                        if let Some(app) = guard.as_mut() {
                            app.status = Status::Failed;
                            app.note = Note::UacCancelled(err);
                            app.repaint();
                        }
                    }
                });
            }
        },
        PrimaryAction::RunInstall(opts) => {
            let hwnd_raw = hwnd.0 as isize;
            std::thread::spawn(move || {
                let res = perform_install(&opts);
                if let Ok(mut slot) = WORK_RESULT.lock() {
                    *slot = Some(WorkResult::Install(res));
                }
                unsafe {
                    let _ = PostMessageW(
                        Some(HWND(hwnd_raw as *mut core::ffi::c_void)),
                        WM_WORK_DONE,
                        WPARAM(0),
                        LPARAM(0),
                    );
                }
            });
        }
        PrimaryAction::RunUninstall(dir) => {
            let hwnd_raw = hwnd.0 as isize;
            std::thread::spawn(move || {
                let res = perform_uninstall(&dir);
                if let Ok(mut slot) = WORK_RESULT.lock() {
                    *slot = Some(WorkResult::Uninstall(res));
                }
                unsafe {
                    let _ = PostMessageW(
                        Some(HWND(hwnd_raw as *mut core::ffi::c_void)),
                        WM_WORK_DONE,
                        WPARAM(0),
                        LPARAM(0),
                    );
                }
            });
        }
    }
}

extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            unsafe {
                let mut ps = PAINTSTRUCT::default();
                let _ = BeginPaint(hwnd, &mut ps);
                APP.with(|a| {
                    if let Ok(mut guard) = a.try_borrow_mut() {
                        if let Some(app) = guard.as_mut() {
                            app.draw();
                        }
                    }
                });
                let _ = EndPaint(hwnd, &ps);
            }
            LRESULT(0)
        }
        WM_ERASEBKGND => LRESULT(1),
        WM_MOUSEMOVE => {
            let x = (lp.0 & 0xFFFF) as i16 as i32;
            let y = ((lp.0 >> 16) & 0xFFFF) as i16 as i32;
            APP.with(|a| {
                if let Ok(mut guard) = a.try_borrow_mut() {
                    if let Some(app) = guard.as_mut() {
                        if !app.tracking {
                            let mut tme = TRACKMOUSEEVENT {
                                cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                                dwFlags: TME_LEAVE,
                                hwndTrack: hwnd,
                                dwHoverTime: 0,
                            };
                            app.tracking = unsafe { TrackMouseEvent(&mut tme) }.is_ok();
                        }
                        let h = app.hit_at(x, y);
                        if h != app.hovered {
                            app.hovered = h;
                            app.repaint();
                        }
                    }
                }
            });
            LRESULT(0)
        }
        WM_MOUSELEAVE => {
            APP.with(|a| {
                if let Ok(mut guard) = a.try_borrow_mut() {
                    if let Some(app) = guard.as_mut() {
                        app.tracking = false;
                        if app.hovered.take().is_some() {
                            app.repaint();
                        }
                    }
                }
            });
            LRESULT(0)
        }
        WM_SETCURSOR => {
            let hov = APP.with(|a| {
                a.try_borrow()
                    .ok()
                    .and_then(|g| g.as_ref().and_then(|app| app.hovered))
            });
            if let Some(h) = hov {
                if (lp.0 & 0xFFFF) as u32 == HTCLIENT {
                    let cur_id = if h == Hit::PathInput { IDC_IBEAM } else { IDC_HAND };
                    unsafe {
                        if let Ok(cur) = LoadCursorW(None, cur_id) {
                            SetCursor(Some(cur));
                            return LRESULT(1);
                        }
                    }
                }
            }
            unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
        }
        WM_MOUSEWHEEL => {
            let notches = ((wp.0 >> 16) & 0xFFFF) as i16 as f32 / 120.0;
            APP.with(|a| {
                if let Ok(mut guard) = a.try_borrow_mut() {
                    if let Some(app) = guard.as_mut() {
                        if app.lang_open {
                            app.lang_scroll = (app.lang_scroll - notches * LANG_ROW_H).clamp(0.0, lang_max_scroll());
                            app.repaint();
                        }
                    }
                }
            });
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let x = (lp.0 & 0xFFFF) as i16 as i32;
            let y = ((lp.0 >> 16) & 0xFFFF) as i16 as i32;
            let hit = APP.with(|a| {
                a.try_borrow()
                    .ok()
                    .and_then(|g| g.as_ref().and_then(|app| app.hit_at(x, y)))
            });
            if let Some(h) = hit {
                if h == Hit::Browse {
                    let info = APP.with(|a| {
                        a.try_borrow_mut().ok().and_then(|mut g| {
                            g.as_mut().map(|app| {
                                app.editing_path = false;
                                (app.hwnd, app.install_dir.clone(), app.words().choose_folder)
                            })
                        })
                    });
                    if let Some((owner, cur_dir, title)) = info {
                        if let Some(chosen) = shortcut::pick_folder(Some(owner), &cur_dir, title) {
                            APP.with(|a| {
                                if let Ok(mut guard) = a.try_borrow_mut() {
                                    if let Some(app) = guard.as_mut() {
                                        app.path_text = chosen.display().to_string();
                                        app.install_dir = chosen;
                                        app.repaint();
                                    }
                                }
                            });
                        }
                    }
                } else {
                    let action = APP.with(|a| {
                        a.try_borrow_mut()
                            .ok()
                            .and_then(|mut g| g.as_mut().map(|app| app.on_click(h)))
                            .unwrap_or(PrimaryAction::None)
                    });
                    execute_primary_action(hwnd, action);
                }
            } else {
                APP.with(|a| {
                    if let Ok(mut guard) = a.try_borrow_mut() {
                        if let Some(app) = guard.as_mut() {
                            app.close_lang_menu();
                            if app.editing_path {
                                app.editing_path = false;
                                if app.path_text.trim().is_empty() {
                                    app.path_text = app.install_dir.display().to_string();
                                } else {
                                    app.set_path_from_text();
                                    app.path_text = app.install_dir.display().to_string();
                                }
                                app.repaint();
                            }
                        }
                    }
                });
            }
            LRESULT(0)
        }
        WM_CHAR => {
            if let Some(ch) = char::from_u32(wp.0 as u32) {
                APP.with(|a| {
                    if let Ok(mut guard) = a.try_borrow_mut() {
                        if let Some(app) = guard.as_mut() {
                            app.on_char(ch);
                        }
                    }
                });
            }
            LRESULT(0)
        }
        WM_AUTO_RUN => {
            let action = APP.with(|a| {
                a.try_borrow_mut()
                    .ok()
                    .and_then(|mut g| g.as_mut().map(|app| app.prepare_primary()))
                    .unwrap_or(PrimaryAction::None)
            });
            execute_primary_action(hwnd, action);
            LRESULT(0)
        }
        WM_WORK_DONE => {
            if let Some(res) = WORK_RESULT.lock().ok().and_then(|mut slot| slot.take()) {
                APP.with(|a| {
                    if let Ok(mut guard) = a.try_borrow_mut() {
                        if let Some(app) = guard.as_mut() {
                            app.apply_work_result(res);
                        }
                    }
                });
            }
            LRESULT(0)
        }
        WM_DPICHANGED => {
            let new_dpi = ((wp.0 & 0xFFFF) as u32).max(96) as f32;
            let suggested = lp.0 as *const RECT;
            APP.with(|a| {
                if let Ok(mut guard) = a.try_borrow_mut() {
                    if let Some(app) = guard.as_mut() {
                        app.dpi = new_dpi;
                        app.px_w = (WIN_W * new_dpi / 96.0).round() as i32;
                        app.px_h = (app.win_h() * new_dpi / 96.0).round() as i32;
                        app.gfx.resize(app.px_w, app.px_h, new_dpi);
                        if !suggested.is_null() {
                            let r = unsafe { *suggested };
                            let _ = unsafe {
                                SetWindowPos(
                                    hwnd,
                                    None,
                                    r.left,
                                    r.top,
                                    r.right - r.left,
                                    r.bottom - r.top,
                                    SWP_NOZORDER | SWP_NOACTIVATE,
                                )
                            };
                        }
                        app.repaint();
                    }
                }
            });
            LRESULT(0)
        }
        WM_CLOSE => {
            let busy = APP.with(|a| {
                a.try_borrow()
                    .ok()
                    .and_then(|g| g.as_ref().map(|app| app.status == Status::Busy))
                    .unwrap_or(false)
            });
            if busy {
                return LRESULT(0);
            }
            unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
        }
        WM_DESTROY => {
            APP.with(|a| {
                if let Ok(mut guard) = a.try_borrow_mut() {
                    guard.take();
                }
            });
            unsafe { PostQuitMessage(0) };
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
    }
}

fn main() {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
    let cli = CliArgs::parse();
    let dark = is_windows_dark_mode();
    let win_h = win_height(cli.mode);

    unsafe {
        let hinst = GetModuleHandleW(None).unwrap_or_default();
        let class = w!("PuwNotchSetupGDI");
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(wndproc),
            hInstance: hinst.into(),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hIcon: LoadIconW(Some(hinst.into()), PCWSTR(1 as *const u16)).unwrap_or_default(),
            lpszClassName: class,
            ..Default::default()
        };
        RegisterClassExW(&wc);

        let title = windows::core::HSTRING::from(format!("{APP_NAME} v{APP_VERSION} Setup"));
        let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            class,
            &title,
            style,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            WIN_W as i32,
            win_h as i32,
            None,
            None,
            Some(hinst.into()),
            None,
        )
        .expect("CreateWindowExW failed");

        let dark_flag = dark as i32;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            (&dark_flag as *const i32).cast(),
            size_of::<i32>() as u32,
        );

        let dpi_u32 = GetDpiForWindow(hwnd).max(96);
        let dpi = dpi_u32 as f32;
        let px_w = (WIN_W * dpi / 96.0).round() as i32;
        let px_h = (win_h * dpi / 96.0).round() as i32;
        let mut wr = RECT {
            left: 0,
            top: 0,
            right: px_w,
            bottom: px_h,
        };
        let _ = AdjustWindowRectExForDpi(&mut wr, style, false, WINDOW_EX_STYLE::default(), dpi_u32);
        let ww = wr.right - wr.left;
        let wh = wr.bottom - wr.top;
        let sx = (GetSystemMetricsForDpi(SM_CXSCREEN, dpi_u32) - ww) / 2;
        let sy = (GetSystemMetricsForDpi(SM_CYSCREEN, dpi_u32) - wh) / 2;
        let _ = SetWindowPos(hwnd, None, sx.max(0), sy.max(0), ww, wh, SWP_NOZORDER);

        let gfx = D2dGfx::new(hwnd, px_w, px_h, dpi, cli.lang);
        let initial_dir = cli.dir.unwrap_or_else(|| {
            if cli.mode == Mode::Uninstall {
                std::env::current_exe()
                    .ok()
                    .and_then(|p| p.parent().map(|d| d.to_path_buf()))
                    .unwrap_or_else(default_install_dir)
            } else {
                default_install_dir()
            }
        });

        let path_text = initial_dir.display().to_string();
        let app = App {
            hwnd,
            dpi,
            px_w,
            px_h,
            gfx,
            mode: cli.mode,
            lang: cli.lang,
            lang_open: false,
            lang_scroll: 0.0,
            dark,
            elevated: is_elevated(),
            install_dir: initial_dir,
            path_text,
            editing_path: false,
            enable_startup_task: cli.startup,
            create_start_menu: cli.start_menu,
            create_desktop: cli.desktop,
            launch_after: cli.launch,
            status: Status::Ready,
            note: Note::Quiet,
            installed_exe: None,
            hovered: None,
            tracking: false,
        };
        APP.with(|a| *a.borrow_mut() = Some(app));

        let _ = ShowWindow(hwnd, SW_SHOW);
        if cli.auto_run {
            let _ = PostMessageW(Some(hwnd), WM_AUTO_RUN, WPARAM(0), LPARAM(0));
        }

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elevate_args_strip_trailing_backslash_and_quotes() {
        let opts = InstallOptions {
            install_dir: PathBuf::from(r"C:\Program Files\PUW Notch\"),
            create_start_menu: true,
            create_desktop: false,
            enable_startup_task: true,
            launch_after: true,
        };
        let args = build_elevate_args(Mode::Install, Lang::Vi, &opts);
        assert_eq!(
            args,
            r#"--auto-install --vi --dir "C:\Program Files\PUW Notch" --startup=1 --startmenu=1 --desktop=0 --launch=1"#
        );
    }

    #[test]
    fn cli_args_parse_auto_install_flags() {
        let raw: Vec<String> = [
            "--auto-install",
            "--en",
            "--dir",
            r"C:\Program Files\PUW Notch",
            "--startup=0",
            "--startmenu=1",
            "--desktop=0",
            "--launch=1",
        ]
        .into_iter()
        .map(String::from)
        .collect();
        let parsed = CliArgs::parse_from(false, &raw);
        assert!(parsed.mode == Mode::Install);
        assert!(parsed.auto_run);
        assert!(parsed.lang == Lang::En);
        assert_eq!(parsed.dir, Some(PathBuf::from(r"C:\Program Files\PUW Notch")));
        assert!(!parsed.startup);
        assert!(parsed.start_menu);
        assert!(!parsed.desktop);
        assert!(parsed.launch);
    }

    #[test]
    fn every_language_survives_the_elevated_restart() {
        let opts = InstallOptions {
            install_dir: PathBuf::from(r"D:\Apps"),
            create_start_menu: true,
            create_desktop: true,
            enable_startup_task: true,
            launch_after: true,
        };
        for lang in Lang::MENU {
            let args: Vec<String> = build_elevate_args(Mode::Install, lang, &opts).split(' ').map(String::from).collect();
            assert!(CliArgs::parse_from(false, &args).lang == lang, "{}", lang.tag());
        }
    }

    #[test]
    fn every_text_fits_the_line_it_is_drawn_on() {
        let dwrite: IDWriteFactory = unsafe { DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED) }.unwrap();
        for lang in Lang::MENU {
            let (f, t) = (Formats::new(&dwrite, lang), words(lang));
            let width = |s: &str, fmt: &IDWriteTextFormat| unsafe {
                let units: Vec<u16> = s.encode_utf16().collect();
                let layout = dwrite.CreateTextLayout(&units, fmt, 4000.0, 100.0).unwrap();
                let mut m = Default::default();
                layout.GetMetrics(&mut m).unwrap();
                m.width
            };
            let card = WIN_W - 72.0;
            let header = LANG_BTN.left - 32.0;
            let uac = |verb: &str| format!("{verb} (UAC)");
            let fits = |s: &str, fmt: &IDWriteTextFormat, room: f32| {
                let w = width(s, fmt);
                assert!(w <= room, "{}: {s:?} is {w} wide, room {room}", lang.tag());
            };
            for s in [t.sub_install, t.sub_uninstall] {
                fits(s, &f.small, header);
            }
            for s in [t.uac_granted, t.uac_prompt, t.uac_none, t.task_yes, t.task_no, t.registered, t.removes, t.keeps] {
                fits(s, &f.small, card);
            }
            fits(t.unsigned, &f.small, WIN_W - 44.0);
            for s in [t.startup, t.start_menu, t.desktop, t.launch] {
                fits(s, &f.body, WIN_W - 98.0);
            }
            fits(t.browse, &f.btn, 108.0);
            fits(t.close, &f.btn, 84.0);
            fits(t.finish, &f.btn, 108.0);
            fits(&uac(t.install), &f.btn, 130.0);
            fits(&uac(t.uninstall), &f.btn, 130.0);
            fits(t.installing, &f.btn, 140.0);
            fits(t.uninstalling, &f.btn, 140.0);
            fits(lang.name(), &f.btn, 80.0);
        }
        assert!(lang_menu_rect().bottom <= win_height(Mode::Uninstall) - 12.0);
    }
}
