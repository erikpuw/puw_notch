use std::cell::RefCell;
use std::ffi::c_void;

use windows::core::{w, BOOL, GUID, PCSTR};
use windows::Win32::Foundation::{HINSTANCE, HMODULE, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::HBRUSH;
use windows::Win32::Graphics::Imaging::{GUID_WICPixelFormat32bppBGRA, GUID_WICPixelFormat32bppRGBA};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress, LoadLibraryW};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, RegisterClassW, SetLayeredWindowAttributes,
    SetWindowPos, ShowWindow, LWA_ALPHA, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOZORDER,
    SW_SHOWNOACTIVATE, WNDCLASSW, WS_CHILD, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    WS_EX_TRANSPARENT, WS_POPUP, WS_VISIBLE,
};

const MW_FILTERMODE_EXCLUDE: u32 = 0;

#[repr(C)]
#[derive(Clone, Copy)]
struct MagImageHeader {
    width: u32,
    height: u32,
    format: GUID,
    stride: u32,
    offset: u32,
    cb_size: usize,
}

type MagImageScalingCallback = unsafe extern "system" fn(
    hwnd: HWND,
    srcdata: *mut c_void,
    srcheader: MagImageHeader,
    destdata: *mut c_void,
    destheader: MagImageHeader,
    unclipped: RECT,
    clipped: RECT,
    dirty: RECT,
) -> BOOL;

type FnMagInitialize = unsafe extern "system" fn() -> BOOL;
type FnMagUninitialize = unsafe extern "system" fn() -> BOOL;
type FnMagSetWindowSource = unsafe extern "system" fn(HWND, RECT) -> BOOL;
type FnMagSetWindowFilterList = unsafe extern "system" fn(HWND, u32, i32, *mut HWND) -> BOOL;
type FnMagSetImageScalingCallback =
    unsafe extern "system" fn(HWND, Option<MagImageScalingCallback>) -> BOOL;

struct CaptureScratch {
    w: u32,
    h: u32,
    bgra: Vec<u8>,
    got_frame: bool,
}

thread_local! {
    static SCRATCH: RefCell<CaptureScratch> = const {
        RefCell::new(CaptureScratch { w: 0, h: 0, bgra: Vec::new(), got_frame: false })
    };
}

unsafe extern "system" fn host_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wp: WPARAM,
    lp: LPARAM,
) -> LRESULT {
    DefWindowProcW(hwnd, msg, wp, lp)
}

unsafe extern "system" fn mag_callback(
    _hwnd: HWND,
    srcdata: *mut c_void,
    srcheader: MagImageHeader,
    _destdata: *mut c_void,
    _destheader: MagImageHeader,
    _unclipped: RECT,
    _clipped: RECT,
    _dirty: RECT,
) -> BOOL {
    if srcdata.is_null() || srcheader.width == 0 || srcheader.height == 0 {
        return BOOL(0);
    }
    let w = srcheader.width as usize;
    let h = srcheader.height as usize;
    let stride = (srcheader.stride as usize).max(w * 4);
    let swap_rb = srcheader.format == GUID_WICPixelFormat32bppRGBA;
    let is_bgra = srcheader.format == GUID_WICPixelFormat32bppBGRA;
    if !swap_rb && !is_bgra {
        return BOOL(0);
    }
    let src_ptr = (srcdata as *const u8).add(srcheader.offset as usize);
    SCRATCH.with(|cell| {
        let mut s = cell.borrow_mut();
        s.w = srcheader.width;
        s.h = srcheader.height;
        s.bgra.resize(w * h * 4, 0);
        for y in 0..h {
            let src_row = std::slice::from_raw_parts(src_ptr.add(y * stride), w * 4);
            let dst_row = &mut s.bgra[y * w * 4..(y + 1) * w * 4];
            if swap_rb {
                for (d, sp) in dst_row.chunks_exact_mut(4).zip(src_row.chunks_exact(4)) {
                    d[0] = sp[2];
                    d[1] = sp[1];
                    d[2] = sp[0];
                    d[3] = 255;
                }
            } else {
                dst_row.copy_from_slice(src_row);
            }
        }
        s.got_frame = true;
    });
    BOOL(1)
}

pub(super) struct MagCapture {
    _lib: HMODULE,
    uninit: FnMagUninitialize,
    set_source: FnMagSetWindowSource,
    set_filter: FnMagSetWindowFilterList,
    set_cb: FnMagSetImageScalingCallback,
    host: HWND,
    mag: HWND,
    size: (i32, i32),
    excluded: HWND,
}

impl MagCapture {
    pub(super) fn new(exclude_hwnd: HWND, w: i32, h: i32) -> Option<Self> {
        unsafe {
            let lib = LoadLibraryW(w!("Magnification.dll")).ok()?;
            let init: FnMagInitialize =
                std::mem::transmute(GetProcAddress(lib, PCSTR(b"MagInitialize\0".as_ptr()))?);
            let uninit: FnMagUninitialize =
                std::mem::transmute(GetProcAddress(lib, PCSTR(b"MagUninitialize\0".as_ptr()))?);
            let set_source: FnMagSetWindowSource =
                std::mem::transmute(GetProcAddress(lib, PCSTR(b"MagSetWindowSource\0".as_ptr()))?);
            let set_filter: FnMagSetWindowFilterList = std::mem::transmute(GetProcAddress(
                lib,
                PCSTR(b"MagSetWindowFilterList\0".as_ptr()),
            )?);
            let set_cb: FnMagSetImageScalingCallback = std::mem::transmute(GetProcAddress(
                lib,
                PCSTR(b"MagSetImageScalingCallback\0".as_ptr()),
            )?);

            if !init().as_bool() {
                return None;
            }

            let hinst: HINSTANCE = GetModuleHandleW(None).ok()?.into();
            let class_name = w!("PuwNotchMagHost");
            let wc = WNDCLASSW {
                lpfnWndProc: Some(host_wnd_proc),
                hInstance: hinst,
                lpszClassName: class_name,
                hbrBackground: HBRUSH::default(),
                ..Default::default()
            };
            let _ = RegisterClassW(&wc);

            let w = w.max(1);
            let h = h.max(1);
            let host = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                class_name,
                w!(""),
                WS_POPUP,
                0,
                0,
                w,
                h,
                None,
                None,
                Some(hinst),
                None,
            )
            .ok()?;
            let _ = SetLayeredWindowAttributes(host, windows::Win32::Foundation::COLORREF(0), 0, LWA_ALPHA);
            let _ = ShowWindow(host, SW_SHOWNOACTIVATE);

            let mag = CreateWindowExW(
                Default::default(),
                w!("Magnifier"),
                w!(""),
                WS_CHILD | WS_VISIBLE,
                0,
                0,
                w,
                h,
                Some(host),
                None,
                Some(hinst),
                None,
            )
            .ok()?;

            if !set_cb(mag, Some(mag_callback)).as_bool() {
                let _ = DestroyWindow(host);
                let _ = uninit();
                return None;
            }

            let mut list = [exclude_hwnd, host];
            let _ = set_filter(mag, MW_FILTERMODE_EXCLUDE, list.len() as i32, list.as_mut_ptr());

            Some(Self {
                _lib: lib,
                uninit,
                set_source,
                set_filter,
                set_cb,
                host,
                mag,
                size: (w, h),
                excluded: exclude_hwnd,
            })
        }
    }

    pub(super) fn capture(
        &mut self,
        exclude_hwnd: HWND,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        out_bgra: &mut Vec<u8>,
    ) -> Option<(u32, u32)> {
        let w = w.max(1);
        let h = h.max(1);
        unsafe {
            if self.size != (w, h) {
                let _ = SetWindowPos(self.host, None, 0, 0, w, h, SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE);
                let _ = SetWindowPos(self.mag, None, 0, 0, w, h, SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE);
                self.size = (w, h);
            }
            if self.excluded != exclude_hwnd {
                let mut list = [exclude_hwnd, self.host];
                let _ = (self.set_filter)(self.mag, MW_FILTERMODE_EXCLUDE, list.len() as i32, list.as_mut_ptr());
                self.excluded = exclude_hwnd;
            }
            SCRATCH.with(|cell| cell.borrow_mut().got_frame = false);
            let rc = RECT { left: x, top: y, right: x + w, bottom: y + h };
            if !(self.set_source)(self.mag, rc).as_bool() {
                return None;
            }
            SCRATCH.with(|cell| {
                let s = cell.borrow();
                if !s.got_frame || s.w == 0 || s.h == 0 {
                    return None;
                }
                out_bgra.clear();
                out_bgra.extend_from_slice(&s.bgra);
                Some((s.w, s.h))
            })
        }
    }
}

impl Drop for MagCapture {
    fn drop(&mut self) {
        unsafe {
            let _ = (self.set_cb)(self.mag, None);
            let _ = DestroyWindow(self.host);
            let _ = (self.uninit)();
        }
    }
}
