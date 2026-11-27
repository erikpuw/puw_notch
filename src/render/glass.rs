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
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_BORDER_MODE_HARD, D2D1_COLOR_F, D2D1_COLORMATRIX_ALPHA_MODE_PREMULTIPLIED,
    D2D1_COMPOSITE_MODE_SOURCE_OVER,
};
use windows::Win32::Graphics::Direct2D::{
    CLSID_D2D1ColorMatrix, CLSID_D2D1Composite, CLSID_D2D1GaussianBlur,
    D2D1_COLORMATRIX_PROP_ALPHA_MODE, D2D1_COLORMATRIX_PROP_CLAMP_OUTPUT,
    D2D1_COLORMATRIX_PROP_COLOR_MATRIX, D2D1_COMPOSITE_PROP_MODE,
    D2D1_GAUSSIANBLUR_OPTIMIZATION_BALANCED, D2D1_GAUSSIANBLUR_PROP_BORDER_MODE,
    D2D1_GAUSSIANBLUR_PROP_OPTIMIZATION, D2D1_GAUSSIANBLUR_PROP_STANDARD_DEVIATION,
    ID2D1Factory, ID2D1Geometry, ID2D1PathGeometry,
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

/// No fixed dark veil over the frosted backdrop (matches the puwbar Frosted taskbar pill, which is lit instead of smoked).
pub(super) const PAGE_GLASS_ALPHA: f32 = 0.0;

/// Dark theme: an extra black layer over the glass so it reads as dark while the backdrop still shows through.
pub(super) const DARK_GLASS_ALPHA: f32 = 0.30;

/// Light theme: a white veil whose strength falls as the backdrop gets brighter, so dark text stays readable on a dark desktop.
const LIGHT_BASE: f32 = 0.70;
const LIGHT_SLOPE: f32 = 0.45;

/// Gaussian blur of the sharp desktop behind the window.
const BLUR: f32 = 10.0;

/// Auto-contrast: the veil is 0 below the threshold luma and deepens above it so white text stays crisp.
const CONTRAST_SLOPE: f32 = 0.95;
const CONTRAST_THRESHOLD: f32 = 0.30;

/// One gradient stop: position along the line, white (1.0) or black (0.0), and alpha.
pub(super) type Stop = (f32, f32, f32);

pub(super) const SHEEN: [Stop; 6] = [(0.00, 1.0, 0.12), (0.07, 1.0, 0.03), (0.18, 1.0, 0.0), (0.55, 0.0, 0.039), (0.85, 0.0, 0.031), (1.00, 1.0, 0.078)];
pub(super) const RIM: [Stop; 6] = [(0.00, 1.0, 0.25), (0.12, 1.0, 0.12), (0.40, 0.0, 0.141), (0.75, 0.0, 0.110), (0.92, 1.0, 0.10), (1.00, 1.0, 0.20)];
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

pub(super) fn page_bg_alpha(panel_ok: bool, open: f32, glass_active: bool, glass_alpha: f32) -> f32 {
    if !panel_ok || !glass_active || open <= 0.0 {
        return 1.0;
    }
    1.0 - (1.0 - glass_alpha) * open.clamp(0.0, 1.0)
}

/// Lifts muted neutral grey text (`0.18..0.99`) to translucent white over frosted glass so
/// secondary labels and out-of-month calendar dates stay legible, while leaving dark-on-white
/// pill text (`< 0.18`) and colored accents untouched.
pub(super) fn vibrant_text(c: D2D1_COLOR_F, on_glass: bool) -> D2D1_COLOR_F {
    if !on_glass {
        return c;
    }
    let neutral = (c.r - c.g).abs() < 0.02 && (c.g - c.b).abs() < 0.02;
    if neutral && super::light_ink() > 0.5 {
        return if c.r > 0.01 && c.r <= 0.82 { D2D1_COLOR_F { r: 0.0, g: 0.0, b: 0.0, a: (0.42 + 0.58 * (1.0 - c.r)).min(1.0) * c.a } } else { c };
    }
    if neutral && c.r >= 0.18 && c.r < 0.99 {
        D2D1_COLOR_F { r: 1.0, g: 1.0, b: 1.0, a: (0.42 + 0.58 * c.r).min(1.0) * c.a }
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
struct ColorMatrixEffect {
    name: RefCell<HSTRING>,
    matrix: [f32; 20],
    source: IGraphicsEffectSource,
}

impl ColorMatrixEffect {
    fn light_veil(base: f32, slope: f32, source: IGraphicsEffectSource) -> Self {
        let mut matrix = [0.0f32; 20];
        matrix[3] = -slope * 0.2126;
        matrix[7] = -slope * 0.7152;
        matrix[11] = -slope * 0.0722;
        matrix[16] = 1.0;
        matrix[17] = 1.0;
        matrix[18] = 1.0;
        matrix[19] = base;
        Self { name: RefCell::new(HSTRING::from("Luma")), matrix, source }
    }

    fn luma_veil(slope: f32, threshold: f32, source: IGraphicsEffectSource) -> Self {
        let mut matrix = [0.0f32; 20];
        matrix[3] = slope * 0.2126;
        matrix[7] = slope * 0.7152;
        matrix[11] = slope * 0.0722;
        matrix[19] = -slope * threshold;
        Self { name: RefCell::new(HSTRING::from("Luma")), matrix, source }
    }
}

impl IGraphicsEffectSource_Impl for ColorMatrixEffect_Impl {}

impl IGraphicsEffect_Impl for ColorMatrixEffect_Impl {
    fn Name(&self) -> Result<HSTRING> {
        Ok(self.name.borrow().clone())
    }
    fn SetName(&self, name: &HSTRING) -> Result<()> {
        *self.name.borrow_mut() = name.clone();
        Ok(())
    }
}

impl IGraphicsEffectD2D1Interop_Impl for ColorMatrixEffect_Impl {
    fn GetEffectId(&self) -> Result<windows::core::GUID> {
        Ok(CLSID_D2D1ColorMatrix)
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
            i if i == D2D1_COLORMATRIX_PROP_COLOR_MATRIX.0 as u32 => {
                PropertyValue::CreateSingleArray(&self.matrix)?
            }
            i if i == D2D1_COLORMATRIX_PROP_ALPHA_MODE.0 as u32 => {
                PropertyValue::CreateUInt32(D2D1_COLORMATRIX_ALPHA_MODE_PREMULTIPLIED.0 as u32)?
            }
            i if i == D2D1_COLORMATRIX_PROP_CLAMP_OUTPUT.0 as u32 => {
                PropertyValue::CreateBoolean(true)?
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
struct CompositeEffect {
    name: RefCell<HSTRING>,
    src0: IGraphicsEffectSource,
    src1: IGraphicsEffectSource,
}

impl IGraphicsEffectSource_Impl for CompositeEffect_Impl {}

impl IGraphicsEffect_Impl for CompositeEffect_Impl {
    fn Name(&self) -> Result<HSTRING> {
        Ok(self.name.borrow().clone())
    }
    fn SetName(&self, name: &HSTRING) -> Result<()> {
        *self.name.borrow_mut() = name.clone();
        Ok(())
    }
}

impl IGraphicsEffectD2D1Interop_Impl for CompositeEffect_Impl {
    fn GetEffectId(&self) -> Result<windows::core::GUID> {
        Ok(CLSID_D2D1Composite)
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
        if index == D2D1_COMPOSITE_PROP_MODE.0 as u32 {
            PropertyValue::CreateUInt32(D2D1_COMPOSITE_MODE_SOURCE_OVER.0 as u32)?.cast()
        } else {
            Err(E_INVALIDARG.into())
        }
    }

    fn GetSource(&self, index: u32) -> Result<IGraphicsEffectSource> {
        match index {
            0 => Ok(self.src0.clone()),
            1 => Ok(self.src1.clone()),
            _ => Err(E_INVALIDARG.into()),
        }
    }

    fn GetSourceCount(&self) -> Result<u32> {
        Ok(2)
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
    content: SpriteVisual,
    dark_brush: CompositionEffectBrush,
    light_brush: CompositionEffectBrush,
    light: bool,
    active: bool,
}

impl GlassSurface {
    pub(super) fn new(hwnd: HWND, swap: &IDXGISwapChain1, w: i32, h: i32, shift: i32) -> Result<Self> {
        ensure_dispatcher()?;
        let compositor = Compositor::new()?;
        let desktop: ICompositorDesktopInterop = compositor.cast()?;
        let target = unsafe { desktop.CreateDesktopWindowTarget(hwnd, true)? };
        let interop: ICompositorInterop = compositor.cast()?;
        let comp_surface = unsafe { interop.CreateCompositionSurfaceForSwapChain(swap)? };

        let root = compositor.CreateContainerVisual()?;
        let size = Vector2 { X: w as f32, Y: h as f32 };
        root.SetSize(size)?;
        root.SetOffset(Vector3 { X: -(shift as f32), Y: 0.0, Z: 0.0 })?;

        let backdrop = compositor.CreateSpriteVisual()?;
        backdrop.SetSize(size)?;
        backdrop.SetOpacity(0.0)?;
        let dark_brush = Self::make_backdrop_brush(&compositor, false)?;
        let light_brush = Self::make_backdrop_brush(&compositor, true)?;
        backdrop.SetBrush(&dark_brush)?;

        let content = compositor.CreateSpriteVisual()?;
        content.SetSize(size)?;
        let surface_brush = compositor.CreateSurfaceBrushWithSurface(&comp_surface)?;
        surface_brush.SetStretch(CompositionStretch::None)?;
        content.SetBrush(&surface_brush)?;

        let children = root.Children()?;
        children.InsertAtTop(&backdrop)?;
        children.InsertAtTop(&content)?;
        target.SetRoot(&root)?;

        Ok(Self { compositor, _target: target, root, backdrop, content, dark_brush, light_brush, light: false, active: false })
    }

    fn clip_for(&self, shape: &ID2D1PathGeometry, gy: f32) -> Result<CompositionGeometricClip> {
        let source: IGeometrySource2D = PathSource(shape.clone()).into();
        let path = CompositionPath::Create(&source)?;
        let geom = self.compositor.CreatePathGeometryWithPath(&path)?;
        let clip = self.compositor.CreateGeometricClipWithGeometry(&geom)?;
        clip.SetOffset(Vector2 { X: 0.0, Y: gy })?;
        Ok(clip)
    }

    fn make_backdrop_brush(compositor: &Compositor, light: bool) -> Result<CompositionEffectBrush> {
        let backdrop_param = || -> Result<IGraphicsEffectSource> {
            CompositionEffectSourceParameter::Create(&HSTRING::from("Backdrop"))?.cast()
        };
        let blur: IGraphicsEffectSource = GaussianBlurEffect {
            name: RefCell::new(HSTRING::from("Blur")),
            blur: BLUR,
            source: backdrop_param()?,
        }
        .into();
        let luma_blur: IGraphicsEffectSource = GaussianBlurEffect {
            name: RefCell::new(HSTRING::from("LumaBlur")),
            blur: BLUR,
            source: backdrop_param()?,
        }
        .into();
        let luma: IGraphicsEffectSource = if light {
            ColorMatrixEffect::light_veil(LIGHT_BASE, LIGHT_SLOPE, luma_blur).into()
        } else {
            ColorMatrixEffect::luma_veil(CONTRAST_SLOPE, CONTRAST_THRESHOLD, luma_blur).into()
        };
        let adaptive: IGraphicsEffect = CompositeEffect {
            name: RefCell::new(HSTRING::from("Adaptive")),
            src0: blur.clone(),
            src1: luma,
        }
        .into();
        let factory = compositor
            .CreateEffectFactory(&adaptive)
            .or_else(|_| compositor.CreateEffectFactory(&blur.cast::<IGraphicsEffect>()?))?;
        let brush = factory.CreateBrush()?;
        let backdrop = compositor.CreateBackdropBrush()?;
        brush.SetSourceParameter(&HSTRING::from("Backdrop"), &backdrop)?;
        Ok(brush)
    }
    pub(super) fn resize(&self, w: i32, h: i32) -> Result<()> {
        let size = Vector2 { X: w as f32, Y: h as f32 };
        self.root.SetSize(size)?;
        self.backdrop.SetSize(size)?;
        self.content.SetSize(size)?;
        Ok(())
    }

    pub(super) fn set_shift(&self, shift: i32) -> Result<()> {
        self.root.SetOffset(Vector3 { X: -(shift as f32), Y: 0.0, Z: 0.0 })
    }

    pub(super) fn sync(&mut self, shape: &ID2D1PathGeometry, gy: f32, opacity: f32, light: bool) -> Result<()> {
        if opacity <= 0.001 {
            if self.active {
                self.backdrop.SetOpacity(0.0)?;
                self.backdrop.SetClip(None)?;
                self.active = false;
            }
            return Ok(());
        }
        if light != self.light {
            self.backdrop.SetBrush(if light { &self.light_brush } else { &self.dark_brush })?;
            self.light = light;
        }
        self.backdrop.SetClip(&self.clip_for(shape, gy)?)?;
        self.backdrop.SetOpacity(opacity.clamp(0.0, 1.0))?;
        self.active = true;
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_glass_only_softens_expanded_pages_and_keeps_pill_and_alert_solid() {
        assert_eq!(page_bg_alpha(false, 1.0, true, PAGE_GLASS_ALPHA), 1.0, "alerts stay solid black");
        assert_eq!(page_bg_alpha(true, 0.0, true, PAGE_GLASS_ALPHA), 1.0, "closed pill stays solid black");
        assert_eq!(page_bg_alpha(true, 1.0, false, PAGE_GLASS_ALPHA), 1.0, "fallback without glass stays solid black");
        assert!((page_bg_alpha(true, 1.0, true, PAGE_GLASS_ALPHA) - PAGE_GLASS_ALPHA).abs() < 1e-5, "open page uses frosted alpha");
        let mid = page_bg_alpha(true, 0.5, true, PAGE_GLASS_ALPHA);
        assert!(mid > PAGE_GLASS_ALPHA && mid < 1.0, "opening animates smoothly: {mid}");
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
        let _ink = super::super::LightInk::set(1.0);
        let dimmed = vibrant_text(D2D1_COLOR_F { r: 0.4, g: 0.4, b: 0.4, a: 1.0 }, true);
        assert_eq!((dimmed.r, dimmed.g, dimmed.b), (0.0, 0.0, 0.0), "light glass turns muted grey ink to dark ink");
    }
}