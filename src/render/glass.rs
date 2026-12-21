use std::cell::RefCell;

use windows::core::{implement, HSTRING, Interface, PCWSTR, Ref, Result};
use windows::Foundation::{IPropertyValue, PropertyValue};
use windows::Graphics::Effects::{IGraphicsEffect, IGraphicsEffect_Impl, IGraphicsEffectSource, IGraphicsEffectSource_Impl};
use windows::Graphics::{IGeometrySource2D, IGeometrySource2D_Impl};
use windows::System::DispatcherQueueController;
use windows::UI::Composition::Desktop::DesktopWindowTarget;
use windows::UI::Composition::{
    CompositionEffectBrush, CompositionEffectSourceParameter, CompositionGeometricClip, CompositionPath, CompositionStretch,
    Compositor, ContainerVisual, SpriteVisual,
};
use windows::Win32::Foundation::{E_INVALIDARG, HWND};
use windows::Win32::Graphics::Direct2D::Common::{D2D1_BORDER_MODE_HARD, D2D1_COLOR_F};
use windows::Win32::Graphics::Direct2D::{
    CLSID_D2D1GaussianBlur, CLSID_D2D1Saturation, D2D1_GAUSSIANBLUR_OPTIMIZATION_BALANCED,
    D2D1_GAUSSIANBLUR_PROP_BORDER_MODE, D2D1_GAUSSIANBLUR_PROP_OPTIMIZATION,
    D2D1_GAUSSIANBLUR_PROP_STANDARD_DEVIATION, D2D1_SATURATION_PROP_SATURATION, ID2D1Factory,
    ID2D1Geometry, ID2D1PathGeometry,
};
use windows::Win32::Graphics::Dxgi::IDXGISwapChain1;
use windows::Win32::System::WinRT::Composition::{ICompositorDesktopInterop, ICompositorInterop};
use windows::Win32::System::WinRT::Graphics::Direct2D::{
    GRAPHICS_EFFECT_PROPERTY_MAPPING, GRAPHICS_EFFECT_PROPERTY_MAPPING_DIRECT,
    IGeometrySource2DInterop, IGeometrySource2DInterop_Impl, IGraphicsEffectD2D1Interop,
    IGraphicsEffectD2D1Interop_Impl,
};
use windows::Win32::System::WinRT::{
    CreateDispatcherQueueController, DispatcherQueueOptions, DQTAT_COM_NONE, DQTYPE_THREAD_CURRENT,
};
use windows_numerics::{Vector2, Vector3};

/// Default dark-veil and blur slider positions (0..=100).
pub(crate) const DEFAULT_GLASS_TINT: u8 = 50;
pub(crate) const DEFAULT_GLASS_BLUR: u8 = 50;

/// Light mode keeps a soft dark veil over the blur (never a white wash); Dark mode sits darker.
const LIGHT_GLASS_MIN: f32 = 0.06;
const LIGHT_GLASS_MAX: f32 = 0.44;
const DARK_GLASS_BOOST: f32 = 0.16;

/// Maximum Gaussian blur sigma at 100% (50% = 10.0, matching the original default).
const MAX_BLUR: f32 = 20.0;

/// Saturation boost for Liquid Glass so the desktop behind stays clear and luminous.
pub(super) const LIQUID_SATURATION: f32 = 1.55;

pub(crate) fn glass_alpha(light: bool, tint: u8) -> f32 {
    let t = (tint.min(100) as f32) / 100.0;
    let base = LIGHT_GLASS_MIN + (LIGHT_GLASS_MAX - LIGHT_GLASS_MIN) * t;
    if light { base } else { (base + DARK_GLASS_BOOST).min(0.85) }
}

pub(crate) fn glass_blur_sigma(blur: u8) -> f32 {
    (blur.min(100) as f32 / 100.0) * MAX_BLUR
}

/// One gradient stop: position along the line, white (1.0) or black (0.0), and alpha.
pub(super) type Stop = (f32, f32, f32);

pub(super) const SHEEN: [Stop; 6] = [(0.00, 1.0, 0.12), (0.07, 1.0, 0.03), (0.18, 1.0, 0.0), (0.55, 0.0, 0.039), (0.85, 0.0, 0.031), (1.00, 1.0, 0.078)];
pub(super) const SHEEN_EARS: [Stop; 6] = [(0.00, 0.0, 0.0), (0.07, 0.0, 0.0), (0.18, 0.0, 0.0), (0.55, 0.0, 0.039), (0.85, 0.0, 0.031), (1.00, 1.0, 0.078)];
pub(super) const RIM: [Stop; 6] = [(0.00, 1.0, 0.25), (0.12, 1.0, 0.12), (0.40, 0.0, 0.141), (0.75, 0.0, 0.110), (0.92, 1.0, 0.10), (1.00, 1.0, 0.20)];
pub(super) const RIM_EARS: [Stop; 6] = [(0.00, 0.0, 0.0), (0.12, 0.0, 0.0), (0.40, 0.0, 0.141), (0.75, 0.0, 0.110), (0.92, 1.0, 0.10), (1.00, 1.0, 0.20)];
pub(super) const RIM_WIDTH: f32 = 1.0;
thread_local! {
    static DISPATCHER: RefCell<Option<DispatcherQueueController>> = const { RefCell::new(None) };
}

fn ensure_dispatcher() -> Result<()> {
    DISPATCHER.with(|cell| {
        if cell.borrow().is_some() {
            return Ok(());
        }
        let opts = DispatcherQueueOptions {
            dwSize: std::mem::size_of::<DispatcherQueueOptions>() as u32,
            threadType: DQTYPE_THREAD_CURRENT,
            apartmentType: DQTAT_COM_NONE,
        };
        // Ignore error if the thread already owns a DispatcherQueue; Compositor::new will validate.
        if let Ok(ctrl) = unsafe { CreateDispatcherQueueController(opts) } {
            *cell.borrow_mut() = Some(ctrl);
        }
        Ok(())
    })
}

pub(super) fn bg_alpha(glass_active: bool, glass_alpha: f32) -> f32 {
    if glass_active { glass_alpha } else { 1.0 }
}

const INK_TO_DARK: f32 = 0.64;
const INK_TO_WHITE: f32 = 0.58;
const INK_FADE_S: f32 = 0.3;
const DARK_INK: f32 = 0.04;
const DARK_GREY_SPAN: f32 = 0.75;
const COLOUR_DEEPENED_FROM: f32 = 0.3;
const DEEP_COLOUR_LUMA: f32 = 0.22;
const SHADOW_ALPHA: f32 = 0.6;

pub(super) fn ink_white(was_white: bool, backdrop: Option<f32>, veil: f32, light: bool) -> bool {
    match backdrop.map(|l| l * (1.0 - veil.clamp(0.0, 1.0))) {
        Some(l) if l > INK_TO_DARK => false,
        Some(l) if l < INK_TO_WHITE => true,
        Some(_) => was_white,
        None => !light,
    }
}

pub(super) fn ink_step(ink: f32, white: bool, dt: f32) -> f32 {
    let goal = if white { 1.0 } else { 0.0 };
    let reach = dt / INK_FADE_S;
    ink + (goal - ink).clamp(-reach, reach)
}

pub(super) fn inked(c: D2D1_COLOR_F, ink: f32) -> D2D1_COLOR_F {
    let neutral = c.r.max(c.g).max(c.b) - c.r.min(c.g).min(c.b) < 0.08;
    let shadow = neutral && c.r.max(c.g).max(c.b) < 0.02 && c.a < SHADOW_ALPHA;
    if ink >= 1.0 || shadow {
        return c;
    }
    let luma_of = |r: f32, g: f32, b: f32| 0.2126 * r + 0.7152 * g + 0.0722 * b;
    let luma = luma_of(c.r, c.g, c.b);
    let flipped = DARK_INK + (1.0 - luma) * DARK_GREY_SPAN;
    let rich = luma_of(c.r.powf(1.8), c.g.powf(1.8), c.b.powf(1.8));
    let deep = (DEEP_COLOUR_LUMA / rich.max(1e-4)).min(1.0);
    let dark = |v: f32| {
        if !neutral && luma >= COLOUR_DEEPENED_FROM {
            v.powf(1.8) * deep
        } else if flipped > luma {
            v + (1.0 - v) * (flipped - luma) / (1.0 - luma)
        } else {
            v * flipped / luma.max(1e-4)
        }
    };
    let toward = |v: f32| dark(v) + (v - dark(v)) * ink;
    D2D1_COLOR_F { r: toward(c.r), g: toward(c.g), b: toward(c.b), a: c.a }
}

/// Lifts muted neutral grey text (`0.18..0.99`) to translucent white over frosted glass so
/// secondary labels and out-of-month calendar dates stay legible, while leaving dark-on-white
/// pill text (`< 0.18`) and colored accents untouched.
pub(super) fn vibrant_text(c: D2D1_COLOR_F, on_glass: bool) -> D2D1_COLOR_F {
    if !on_glass {
        return c;
    }
    let max_c = c.r.max(c.g).max(c.b);
    let min_c = c.r.min(c.g).min(c.b);
    let spread = max_c - min_c;
    if min_c >= 0.18 && max_c < 0.99 && spread < 0.20 {
        let w = 1.0 - ((spread - 0.02) / 0.18).clamp(0.0, 1.0);
        let lifted_a = (0.42 + 0.58 * max_c).min(1.0) * c.a;
        D2D1_COLOR_F {
            r: c.r + (1.0 - c.r) * w,
            g: c.g + (1.0 - c.g) * w,
            b: c.b + (1.0 - c.b) * w,
            a: c.a + (lifted_a - c.a) * w,
        }
    } else {
        c
    }
}

#[implement(IGraphicsEffect, IGraphicsEffectSource, IGraphicsEffectD2D1Interop)]
struct GaussianBlurEffect {
    name: RefCell<HSTRING>,
    blur: f32,
    source: IGraphicsEffectSource,
}

impl IGraphicsEffectSource_Impl for GaussianBlurEffect_Impl {}

impl IGraphicsEffect_Impl for GaussianBlurEffect_Impl {
    fn Name(&self) -> Result<HSTRING> {
        Ok(self.name.borrow().clone())
    }
    fn SetName(&self, name: &HSTRING) -> Result<()> {
        *self.name.borrow_mut() = name.clone();
        Ok(())
    }
}

impl IGraphicsEffectD2D1Interop_Impl for GaussianBlurEffect_Impl {
    fn GetEffectId(&self) -> Result<windows::core::GUID> {
        Ok(CLSID_D2D1GaussianBlur)
    }

    fn GetNamedPropertyMapping(
        &self,
        _name: &PCWSTR,
        _index: *mut u32,
        mapping: *mut GRAPHICS_EFFECT_PROPERTY_MAPPING,
    ) -> Result<()> {
        if !mapping.is_null() {
            unsafe { *mapping = GRAPHICS_EFFECT_PROPERTY_MAPPING_DIRECT };
        }
        Err(E_INVALIDARG.into())
    }

    fn GetPropertyCount(&self) -> Result<u32> {
        Ok(3)
    }

    fn GetProperty(&self, index: u32) -> Result<IPropertyValue> {
        let val = match index {
            i if i == D2D1_GAUSSIANBLUR_PROP_STANDARD_DEVIATION.0 as u32 => {
                PropertyValue::CreateSingle(self.blur)?
            }
            i if i == D2D1_GAUSSIANBLUR_PROP_OPTIMIZATION.0 as u32 => {
                PropertyValue::CreateUInt32(D2D1_GAUSSIANBLUR_OPTIMIZATION_BALANCED.0 as u32)?
            }
            i if i == D2D1_GAUSSIANBLUR_PROP_BORDER_MODE.0 as u32 => {
                PropertyValue::CreateUInt32(D2D1_BORDER_MODE_HARD.0 as u32)?
            }
            _ => return Err(E_INVALIDARG.into()),
        };
        val.cast()
    }

    fn GetSource(&self, index: u32) -> Result<IGraphicsEffectSource> {
        if index == 0 {
            Ok(self.source.clone())
        } else {
            Err(E_INVALIDARG.into())
        }
    }

    fn GetSourceCount(&self) -> Result<u32> {
        Ok(1)
    }
}

#[implement(IGraphicsEffect, IGraphicsEffectSource, IGraphicsEffectD2D1Interop)]
struct SaturationEffect {
    name: RefCell<HSTRING>,
    saturation: f32,
    source: IGraphicsEffectSource,
}

impl IGraphicsEffectSource_Impl for SaturationEffect_Impl {}

impl IGraphicsEffect_Impl for SaturationEffect_Impl {
    fn Name(&self) -> Result<HSTRING> {
        Ok(self.name.borrow().clone())
    }
    fn SetName(&self, name: &HSTRING) -> Result<()> {
        *self.name.borrow_mut() = name.clone();
        Ok(())
    }
}

impl IGraphicsEffectD2D1Interop_Impl for SaturationEffect_Impl {
    fn GetEffectId(&self) -> Result<windows::core::GUID> {
        Ok(CLSID_D2D1Saturation)
    }

    fn GetNamedPropertyMapping(
        &self,
        _name: &PCWSTR,
        _index: *mut u32,
        mapping: *mut GRAPHICS_EFFECT_PROPERTY_MAPPING,
    ) -> Result<()> {
        if !mapping.is_null() {
            unsafe { *mapping = GRAPHICS_EFFECT_PROPERTY_MAPPING_DIRECT };
        }
        Err(E_INVALIDARG.into())
    }

    fn GetPropertyCount(&self) -> Result<u32> {
        Ok(1)
    }

    fn GetProperty(&self, index: u32) -> Result<IPropertyValue> {
        if index == D2D1_SATURATION_PROP_SATURATION.0 as u32 {
            PropertyValue::CreateSingle(self.saturation)?.cast()
        } else {
            Err(E_INVALIDARG.into())
        }
    }

    fn GetSource(&self, index: u32) -> Result<IGraphicsEffectSource> {
        if index == 0 {
            Ok(self.source.clone())
        } else {
            Err(E_INVALIDARG.into())
        }
    }

    fn GetSourceCount(&self) -> Result<u32> {
        Ok(1)
    }
}

#[implement(IGeometrySource2D, IGeometrySource2DInterop)]
struct PathSource(ID2D1PathGeometry);

impl IGeometrySource2D_Impl for PathSource_Impl {}

impl IGeometrySource2DInterop_Impl for PathSource_Impl {
    fn GetGeometry(&self) -> Result<ID2D1Geometry> {
        self.0.cast()
    }

    fn TryGetGeometryUsingFactory(&self, _factory: Ref<'_, ID2D1Factory>) -> Result<ID2D1Geometry> {
        self.0.cast()
    }
}

pub(super) struct GlassSurface {
    compositor: Compositor,
    _target: DesktopWindowTarget,
    root: ContainerVisual,
    backdrop: SpriteVisual,
    _content: SpriteVisual,
    blur_sigma: f32,
    saturation: f32,
    active: bool,
}

impl GlassSurface {
    pub(super) fn new(hwnd: HWND, swap: &IDXGISwapChain1, w: i32, h: i32) -> Result<Self> {
        ensure_dispatcher()?;
        let compositor = Compositor::new()?;
        let desktop: ICompositorDesktopInterop = compositor.cast()?;
        let target = unsafe { desktop.CreateDesktopWindowTarget(hwnd, true)? };
        let interop: ICompositorInterop = compositor.cast()?;
        let comp_surface = unsafe { interop.CreateCompositionSurfaceForSwapChain(swap)? };

        let root = compositor.CreateContainerVisual()?;
        let size = Vector2 { X: w as f32, Y: h as f32 };
        root.SetSize(size)?;

        let blur_sigma = glass_blur_sigma(DEFAULT_GLASS_BLUR);
        let saturation = 1.0;
        let backdrop = compositor.CreateSpriteVisual()?;
        backdrop.SetSize(size)?;
        backdrop.SetOpacity(0.0)?;
        backdrop.SetIsVisible(false)?;
        let brush = Self::make_backdrop_brush(&compositor, blur_sigma, saturation)?;
        backdrop.SetBrush(&brush)?;

        let content = compositor.CreateSpriteVisual()?;
        content.SetSize(size)?;
        let surface_brush = compositor.CreateSurfaceBrushWithSurface(&comp_surface)?;
        surface_brush.SetStretch(CompositionStretch::None)?;
        surface_brush.SetHorizontalAlignmentRatio(0.0)?;
        surface_brush.SetVerticalAlignmentRatio(0.0)?;
        content.SetBrush(&surface_brush)?;

        let children = root.Children()?;
        children.InsertAtTop(&backdrop)?;
        children.InsertAtTop(&content)?;
        target.SetRoot(&root)?;

        Ok(Self { compositor, _target: target, root, backdrop, _content: content, blur_sigma, saturation, active: false })
    }

    pub(super) fn layer(&self, swap: &IDXGISwapChain1, w: i32, h: i32, under_page: bool) -> Result<SpriteVisual> {
        let interop: ICompositorInterop = self.compositor.cast()?;
        let surface = unsafe { interop.CreateCompositionSurfaceForSwapChain(swap)? };
        let visual = self.compositor.CreateSpriteVisual()?;
        visual.SetSize(Vector2 { X: w as f32, Y: h as f32 })?;
        let brush = self.compositor.CreateSurfaceBrushWithSurface(&surface)?;
        brush.SetStretch(CompositionStretch::None)?;
        brush.SetHorizontalAlignmentRatio(0.0)?;
        brush.SetVerticalAlignmentRatio(0.0)?;
        visual.SetBrush(&brush)?;
        let children = self.root.Children()?;
        if under_page {
            children.InsertAbove(&visual, &self.backdrop)?;
        } else {
            children.InsertAtTop(&visual)?;
        }
        Ok(visual)
    }

    pub(super) fn drop_layer(&self, visual: &SpriteVisual) {
        if let Ok(children) = self.root.Children() {
            let _ = children.Remove(visual);
        }
    }

    fn clip_for(&self, shape: &ID2D1PathGeometry, gy: f32) -> Result<CompositionGeometricClip> {
        let source: IGeometrySource2D = PathSource(shape.clone()).into();
        let path = CompositionPath::Create(&source)?;
        let geom = self.compositor.CreatePathGeometryWithPath(&path)?;
        let clip = self.compositor.CreateGeometricClipWithGeometry(&geom)?;
        clip.SetOffset(Vector2 { X: 0.0, Y: gy })?;
        Ok(clip)
    }

    fn make_backdrop_brush(compositor: &Compositor, blur_sigma: f32, saturation: f32) -> Result<CompositionEffectBrush> {
        let backdrop_param: IGraphicsEffectSource =
            CompositionEffectSourceParameter::Create(&HSTRING::from("Backdrop"))?.cast()?;
        let blur_src: IGraphicsEffectSource = GaussianBlurEffect {
            name: RefCell::new(HSTRING::from("Blur")),
            blur: blur_sigma.max(0.0),
            source: backdrop_param,
        }
        .into();
        let effect: IGraphicsEffect = if saturation > 1.01 {
            SaturationEffect {
                name: RefCell::new(HSTRING::from("Sat")),
                saturation,
                source: blur_src.clone(),
            }
            .into()
        } else {
            blur_src.cast()?
        };
        let factory = compositor.CreateEffectFactory(&effect).or_else(|e| {
            crate::system::log(&format!("glass saturation effect fallback: {e}"));
            compositor.CreateEffectFactory(&blur_src.cast::<IGraphicsEffect>()?)
        })?;
        let brush = factory.CreateBrush()?;
        let backdrop = compositor.CreateBackdropBrush()?;
        brush.SetSourceParameter(&HSTRING::from("Backdrop"), &backdrop)?;
        Ok(brush)
    }

    pub(super) fn set_params(&mut self, blur_sigma: f32, saturation: f32) -> Result<()> {
        let sigma = blur_sigma.clamp(0.0, MAX_BLUR);
        let sat = saturation.clamp(1.0, 2.0);
        if (self.blur_sigma - sigma).abs() <= 0.05 && (self.saturation - sat).abs() <= 0.02 {
            return Ok(());
        }
        let brush = Self::make_backdrop_brush(&self.compositor, sigma, sat)?;
        self.backdrop.SetBrush(&brush)?;
        self.blur_sigma = sigma;
        self.saturation = sat;
        Ok(())
    }
    pub(super) fn set_shift(&self, shift: i32) -> Result<()> {
        self.root.SetOffset(Vector3 { X: -(shift as f32), Y: 0.0, Z: 0.0 })
    }

    pub(super) fn sync(&mut self, shape: &ID2D1PathGeometry, gy: f32, opacity: f32) -> Result<()> {
        if opacity <= 0.001 {
            if self.active {
                self.backdrop.SetIsVisible(false)?;
                self.backdrop.SetOpacity(0.0)?;
                self.backdrop.SetClip(None)?;
                self.active = false;
            }
            return Ok(());
        }
        self.backdrop.SetClip(&self.clip_for(shape, gy)?)?;
        self.backdrop.SetOpacity(opacity.clamp(0.0, 1.0))?;
        self.backdrop.SetIsVisible(true)?;
        self.active = true;
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn rgb(r: f32, g: f32, b: f32) -> D2D1_COLOR_F {
        D2D1_COLOR_F { r, g, b, a: 0.7 }
    }

    #[test]
    fn the_ink_turns_dark_over_a_light_backdrop_and_back_with_a_dead_band() {
        assert!(!ink_white(true, Some(0.7), 0.0, false));
        assert!(ink_white(false, Some(0.4), 0.0, true));
        assert!(ink_white(true, Some(0.6), 0.0, true) && !ink_white(false, Some(0.6), 0.0, false), "it keeps its ink between the two marks");
        assert!(!ink_white(true, None, 0.0, true) && ink_white(false, None, 0.0, false), "without a backdrop it follows the theme");
        let desk = Some(0.93);
        assert!(!ink_white(true, desk, glass_alpha(true, DEFAULT_GLASS_TINT), true), "light glass over a light desktop: dark ink");
        assert!(ink_white(false, desk, glass_alpha(false, DEFAULT_GLASS_TINT), false), "the darker glass of the dark tone over the same desktop: white ink");
        assert!(ink_white(false, desk, glass_alpha(true, 100), true), "the heaviest veil keeps white ink");
        assert_eq!(ink_step(1.0, false, 0.15), 0.5, "it fades over 0.3 s");
        assert_eq!(ink_step(0.9, true, 0.15), 1.0);
    }

    #[test]
    fn dark_ink_flips_greys_and_dark_tints_keeps_alpha_deepens_colour_and_leaves_shadows() {
        let white = inked(rgb(1.0, 1.0, 1.0), 0.0);
        assert!((white.r - DARK_INK).abs() < 1e-5 && white.a == 0.7);
        for (r, g, b) in [(0.3, 0.62, 1.0), (0.2, 0.84, 0.29), (1.0, 0.6, 0.2)] {
            let d = inked(rgb(r, g, b), 0.0);
            let l = 0.2126 * d.r + 0.7152 * d.g + 0.0722 * d.b;
            assert!(l <= DEEP_COLOUR_LUMA + 1e-3, "deep enough to stand out on light glass: {l}");
        }
        let blue = inked(rgb(0.3, 0.62, 1.0), 0.0);
        assert!(blue.b > blue.g && blue.g > blue.r, "same hue");
        let track = inked(D2D1_COLOR_F { r: 0.12, g: 0.12, b: 0.12, a: 1.0 }, 0.0);
        let chip_text = inked(D2D1_COLOR_F { r: 0.05, g: 0.05, b: 0.05, a: 1.0 }, 0.0);
        assert!(track.r > 0.6 && chip_text.r > 0.7, "dark fills and the dark text on a white chip turn light: {} {}", track.r, chip_text.r);
        let hairline = inked(rgb(0.28, 0.28, 0.28), 0.0);
        assert!(hairline.r > white.r && hairline.r < track.r, "the order of greys is turned round");
        let shade = D2D1_COLOR_F { r: 0.0, g: 0.0, b: 0.0, a: 0.2 };
        assert_eq!(inked(shade, 0.0), shade, "shadows stay dark");
        let track = inked(rgb(0.04, 0.17, 0.06), 0.0);
        assert!(track.r > 0.6 && track.g > track.r && track.g > track.b, "a dark green track turns into a light green: {track:?}");
        assert_eq!(inked(rgb(0.3, 0.62, 1.0), 1.0), rgb(0.3, 0.62, 1.0), "white ink changes nothing");
    }

    #[test]
    fn glass_applies_to_whole_notch_when_on_and_solid_black_when_off() {
        let a = glass_alpha(true, DEFAULT_GLASS_TINT);
        assert!((bg_alpha(true, a) - a).abs() < 1e-5, "glass on uses translucent veil");
        assert_eq!(bg_alpha(false, a), 1.0, "glass off restores solid black");
    }

    #[test]
    fn glass_alpha_light_has_soft_dark_veil_and_dark_is_darker_across_slider() {
        let l0 = glass_alpha(true, 0);
        let l50 = glass_alpha(true, 50);
        let l100 = glass_alpha(true, 100);
        let d50 = glass_alpha(false, 50);
        assert!(l0 > 0.0 && l0 < l50 && l50 < l100, "light veil scales smoothly: {l0}, {l50}, {l100}");
        assert!(d50 > l50 && d50 < 0.85, "dark mode is darker than light mode while staying translucent: {d50} vs {l50}");
    }

    #[test]
    fn vibrant_text_lifts_muted_grey_on_glass_but_keeps_dark_and_color_intact() {
        let muted = D2D1_COLOR_F { r: 0.4, g: 0.4, b: 0.4, a: 1.0 };
        assert_eq!(vibrant_text(muted, false).r, 0.4, "unchanged off glass");
        let lifted = vibrant_text(muted, true);
        assert_eq!((lifted.r, lifted.g, lifted.b), (1.0, 1.0, 1.0));
        assert!(lifted.a > 0.6 && lifted.a < 0.7);
        let dark = D2D1_COLOR_F { r: 0.05, g: 0.05, b: 0.05, a: 1.0 };
        assert_eq!(vibrant_text(dark, true).r, 0.05, "dark text on white pill stays dark");
        let blue = D2D1_COLOR_F { r: 0.3, g: 0.62, b: 1.0, a: 1.0 };
        assert_eq!(vibrant_text(blue, true).r, 0.3, "accent color stays intact");
    }

    #[test]
    fn vibrant_text_fades_smoothly_across_tint_threshold() {
        let mut prev: Option<D2D1_COLOR_F> = None;
        for step in 0..=50 {
            let level = 1.0 - step as f32 / 50.0;
            let mix = |t: f32| 0.65 + (0.8 + 0.2 * t - 0.65) * level;
            let out = vibrant_text(D2D1_COLOR_F { r: mix(1.0), g: mix(0.0), b: mix(0.0), a: 1.0 }, true);
            if let Some(p) = prev {
                let delta = (out.r - p.r).abs().max((out.g - p.g).abs()).max((out.b - p.b).abs()).max((out.a - p.a).abs());
                assert!(delta < 0.05, "sudden color jump across threshold: {p:?} -> {out:?}");
            }
            prev = Some(out);
        }
    }
}