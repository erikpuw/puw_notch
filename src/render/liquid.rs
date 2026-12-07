use std::time::{Duration, Instant};

use windows::core::{Interface, Result, PCSTR};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::UI::WindowsAndMessaging::{SetWindowDisplayAffinity, WDA_EXCLUDEFROMCAPTURE, WDA_NONE};
use windows::Win32::Graphics::Direct3D::Fxc::D3DCompile;
use windows::Win32::Graphics::Direct3D::{ID3DBlob, D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST};
use windows::Win32::Graphics::Direct3D11::{
    ID3D11BlendState, ID3D11Buffer, ID3D11Device, ID3D11DeviceContext, ID3D11PixelShader,
    ID3D11RasterizerState, ID3D11RenderTargetView, ID3D11SamplerState, ID3D11ShaderResourceView,
    ID3D11Texture2D, ID3D11VertexShader, D3D11_BIND_CONSTANT_BUFFER, D3D11_BIND_RENDER_TARGET,
    D3D11_BIND_SHADER_RESOURCE, D3D11_BLEND_DESC, D3D11_BOX, D3D11_BUFFER_DESC,
    D3D11_COLOR_WRITE_ENABLE_ALL, D3D11_COMPARISON_NEVER, D3D11_CPU_ACCESS_WRITE,
    D3D11_CULL_NONE, D3D11_FILL_SOLID, D3D11_FILTER_MIN_MAG_MIP_LINEAR, D3D11_MAPPED_SUBRESOURCE,
    D3D11_MAP_WRITE_DISCARD, D3D11_RASTERIZER_DESC, D3D11_RENDER_TARGET_BLEND_DESC,
    D3D11_SAMPLER_DESC, D3D11_TEXTURE2D_DESC, D3D11_TEXTURE_ADDRESS_CLAMP, D3D11_USAGE_DEFAULT,
    D3D11_USAGE_DYNAMIC, D3D11_VIEWPORT,
};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC};
use windows::Win32::Graphics::Dxgi::{
    IDXGIDevice, IDXGIOutput1, IDXGIOutputDuplication, IDXGIResource, IDXGISwapChain1,
    DXGI_ERROR_ACCESS_LOST, DXGI_ERROR_WAIT_TIMEOUT, DXGI_OUTDUPL_FRAME_INFO,
};

const HLSL_SRC: &str = r#"
Texture2D bgTex : register(t0);
Texture2D prevTex : register(t1);
SamplerState bgSamp : register(s0);

cbuffer Params : register(b0) {
    float2 canvas_size;
    float2 notch_origin;
    float2 notch_size;
    float radius;
    float ear;
    float scale;
    float blur_sigma;
    float tint_alpha;
    float is_pill;
    float is_light;
    float open_amt;
    float2 blur_dir;
    float fade;
    float reveal;
    float2 pad_;
};

struct VSOut {
    float4 pos : SV_POSITION;
    float2 uv  : TEXCOORD0;
};

VSOut vs_main(uint id : SV_VertexID) {
    VSOut o;
    float2 uv = float2((id << 1) & 2, id & 2);
    o.pos = float4(uv * float2(2.0, -2.0) + float2(-1.0, 1.0), 0.0, 1.0);
    o.uv = uv;
    return o;
}

// Separable 9-tap Gaussian blur (uses hardware bilinear filtering on half-res target)
float4 ps_blur(VSOut inp) : SV_TARGET {
    static const float OFF[5] = { 0.0, 1.38461538, 3.23076923, 5.10, 7.0 };
    static const float W[5]   = { 0.20, 0.25, 0.10, 0.038, 0.012 };
    float3 acc = bgTex.SampleLevel(bgSamp, clamp(inp.uv, 0.001, 0.999), 0).rgb * W[0];
    [unroll]
    for (int i = 1; i < 5; ++i) {
        float2 d = blur_dir * OFF[i];
        acc += bgTex.SampleLevel(bgSamp, clamp(inp.uv + d, 0.001, 0.999), 0).rgb * W[i];
        acc += bgTex.SampleLevel(bgSamp, clamp(inp.uv - d, 0.001, 0.999), 0).rgb * W[i];
    }
    return float4(acc, 1.0);
}

float4 ps_mix(VSOut inp) : SV_TARGET {
    float3 a = prevTex.SampleLevel(bgSamp, inp.uv, 0).rgb;
    float3 b = bgTex.SampleLevel(bgSamp, inp.uv, 0).rgb;
    return float4(lerp(a, b, fade), 1.0);
}

float sdNotch(float2 lp) {
    float2 half_sz = notch_size * 0.5;
    float2 pos = lp - half_sz;
    if (is_pill > 0.5) {
        float r = min(radius, min(half_sz.x, half_sz.y));
        float2 q = abs(pos) - half_sz + r;
        return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
    } else {
        float r_y = (lp.y > half_sz.y) ? min(radius, min(half_sz.x, half_sz.y)) : 0.0;
        float2 q = abs(pos) - half_sz + r_y;
        float d_body = length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r_y;
        if (ear > 0.5) {
            float ax = abs(pos.x);
            float2 c = float2(half_sz.x + ear, ear);
            float d_arc = ear - length(float2(ax - c.x, lp.y - c.y));
            float d_ear = max(d_arc, max(-lp.y, max(lp.y - ear, ax - (half_sz.x + ear))));
            return min(d_body, d_ear);
        }
        return d_body;
    }
}

float3 saturateColor(float3 c, float sat) {
    float luma = dot(c, float3(0.2126, 0.7152, 0.0722));
    return saturate(lerp(float3(luma, luma, luma), c, sat));
}

float4 glass_px(VSOut inp) {
    float2 p = inp.uv * canvas_size;
    float2 lp = p - notch_origin;
    float sdf = sdNotch(lp);

    // Exact 1px linear SDF coverage (no fwidth 2x2 quad stepping, no hard threshold branch)
    float mask = saturate(0.5 - sdf);
    float sh_top = (is_pill > 0.5) ? 1.0 : smoothstep(0.0, (ear + 8.0) * scale, lp.y);

    // Pure outside pixel: smooth drop shadow only
    if (mask <= 0.0001) {
        if (open_amt > 0.001 && sh_top > 0.001) {
            float sh_d = sdNotch(lp - float2(0.0, 2.0 * scale));
            float max_sh = 13.0 * scale;
            if (sh_d < max_sh) {
                float t = 1.0 - max(sh_d, 0.0) / max_sh;
                float a = t * t * 0.13 * open_amt * sh_top;
                return float4(0.0, 0.0, 0.0, a);
            }
        }
        return float4(0.0, 0.0, 0.0, 0.0);
    }

    // Analytic SDF gradient for smooth per-pixel surface normal
    float eps = max(0.75 * scale, 0.75);
    float2 grad = float2(
        sdNotch(lp + float2(eps, 0.0)) - sdNotch(lp - float2(eps, 0.0)),
        sdNotch(lp + float2(0.0, eps)) - sdNotch(lp - float2(0.0, eps))
    );
    float glen = length(grad);
    float2 nrm = (glen > 1e-4) ? (grad / glen) : float2(0.0, 1.0);

    // Optical curved-lens refraction near the perimeter
    float dist_in = max(-sdf, 0.0);
    float bezel = clamp(min(notch_size.x, notch_size.y) * 0.24, 14.0 * scale, 34.0 * scale);
    float edge_t = 1.0 - saturate(dist_in / bezel);

    // For Ears (flush against top screen edge), fade out top-edge refraction and rim
    float top_mask = (is_pill > 0.5) ? 1.0 : smoothstep(0.0, 16.0 * scale, lp.y);

    // Convex glass refraction profile: pulls outer desktop pixels inward along -normal
    float bend = pow(edge_t, 2.0) * top_mask;
    float refract_px = 18.0 * scale;
    float2 disp_uv = (-nrm * bend * refract_px) / canvas_size;

    // 1 to 3 fast texture fetches from the pre-blurred (or sharp at 0%) background texture
    float3 col;
    if (bend > 0.015) {
        float2 uv_r = clamp(inp.uv + disp_uv * 0.88, 0.001, 0.999);
        float2 uv_g = clamp(inp.uv + disp_uv * 1.00, 0.001, 0.999);
        float2 uv_b = clamp(inp.uv + disp_uv * 1.14, 0.001, 0.999);
        col = float3(
            bgTex.SampleLevel(bgSamp, uv_r, 0).r,
            bgTex.SampleLevel(bgSamp, uv_g, 0).g,
            bgTex.SampleLevel(bgSamp, uv_b, 0).b
        );
    } else {
        col = bgTex.SampleLevel(bgSamp, clamp(inp.uv, 0.001, 0.999), 0).rgb;
    }

    // Natural glass vibrancy from the real background behind the notch
    col = saturateColor(col, 1.42);

    // Dark veil driven strictly by user's Settings (Theme + Dark veil slider)
    col = lerp(col, float3(0.0, 0.0, 0.0), saturate(tint_alpha));

    // Subtle top specular gleam (Pill only — never illuminates the top screen edge on Ears)
    if (is_pill > 0.5) {
        float2 rel = (lp - float2(notch_size.x * 0.5, 0.0)) / float2(notch_size.x * 0.52, max(notch_size.y * 0.16, 7.0 * scale));
        float gleam = saturate(1.0 - dot(rel, rel));
        float gleam_a = (is_light > 0.5) ? 0.14 : 0.08;
        col = lerp(col, float3(1.0, 1.0, 1.0), gleam * gleam * gleam_a);
    }

    // Blend smoothly with outer drop shadow on the anti-aliased boundary pixel
    // (The crisp 1.0px diagonal specular rim is drawn by Direct2D analytic AA on top so corners have zero dots)
    float4 glass_pm = float4(col * mask, mask);
    if (mask < 0.999 && open_amt > 0.001 && sh_top > 0.001) {
        float sh_d = sdNotch(lp - float2(0.0, 2.0 * scale));
        float max_sh = 13.0 * scale;
        float t = saturate(1.0 - max(sh_d, 0.0) / max_sh);
        float sh_a = t * t * 0.13 * open_amt * sh_top;
        float4 sh_pm = float4(0.0, 0.0, 0.0, sh_a);
        return glass_pm + sh_pm * (1.0 - mask);
    }
    return glass_pm;
}

float4 ps_main(VSOut inp) : SV_TARGET {
    return glass_px(inp) * reveal;
}
"#;

#[repr(C)]
#[derive(Clone, Copy)]
struct ShaderParams {
    canvas_size: [f32; 2],
    notch_origin: [f32; 2],
    notch_size: [f32; 2],
    radius: f32,
    ear: f32,
    scale: f32,
    blur_sigma: f32,
    tint_alpha: f32,
    is_pill: f32,
    is_light: f32,
    open_amt: f32,
    blur_dir: [f32; 2],
    fade: f32,
    reveal: f32,
    pad: [f32; 2],
}

const BACKDROP_FADE: Duration = Duration::from_millis(160);
const GLASS_REVEAL: Duration = Duration::from_millis(220);
const WINDOW_CHANGE_SETTLE: Duration = Duration::from_millis(400);

fn eased_progress(start: Option<Instant>, span: Duration) -> f32 {
    let t = start.map_or(1.0, |at| (at.elapsed().as_secs_f32() / span.as_secs_f32()).min(1.0));
    t * t * (3.0 - 2.0 * t)
}

#[derive(Clone, Copy)]
pub(super) struct LiquidParams {
    pub hwnd: HWND,
    pub screen_x: i32,
    pub screen_y: i32,
    pub canvas_w: i32,
    pub canvas_h: i32,
    pub notch_l: f32,
    pub notch_gy: f32,
    pub notch_w: f32,
    pub notch_h: f32,
    pub radius: f32,
    pub ear: f32,
    pub scale: f32,
    pub blur_sigma: f32,
    pub tint_alpha: f32,
    pub is_pill: bool,
    pub is_light: bool,
    pub open: f32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum CaptureStatus {
    Updated,
    Reused,
    Pending,
    Unavailable,
}

struct OutputDup {
    dup: IDXGIOutputDuplication,
    rect: (i32, i32, i32, i32),
}

struct BlurTarget {
    tex: ID3D11Texture2D,
    rtv: ID3D11RenderTargetView,
    srv: ID3D11ShaderResourceView,
}

pub(super) struct LiquidPass {
    vs: ID3D11VertexShader,
    ps_blur: ID3D11PixelShader,
    ps_mix: ID3D11PixelShader,
    ps: ID3D11PixelShader,
    cbuf: ID3D11Buffer,
    sampler: ID3D11SamplerState,
    blend: ID3D11BlendState,
    raster: ID3D11RasterizerState,
    bg_tex: Option<ID3D11Texture2D>,
    bg_srv: Option<ID3D11ShaderResourceView>,
    bg_size: (u32, u32),
    prev: Option<BlurTarget>,
    mixed: Option<BlurTarget>,
    fade_start: Option<Instant>,
    reveal_start: Option<Instant>,
    blur_a: Option<BlurTarget>,
    blur_b: Option<BlurTarget>,
    blur_size: (u32, u32),
    dup: Option<OutputDup>,
    dirty_buf: Vec<RECT>,
    has_frame: bool,
    last_rect: (i32, i32, i32, i32),
    excluded_since: Option<Instant>,
    echo_until: Instant,
    retry_after: Option<Instant>,
    recapture_at: Option<Instant>,
}

fn compile_shader(entry: &str, target: &str) -> Result<ID3DBlob> {
    let entry_c = std::ffi::CString::new(entry).unwrap();
    let target_c = std::ffi::CString::new(target).unwrap();
    let mut code: Option<ID3DBlob> = None;
    let mut errs: Option<ID3DBlob> = None;
    let res = unsafe {
        D3DCompile(
            HLSL_SRC.as_ptr() as _,
            HLSL_SRC.len(),
            None,
            None,
            None,
            PCSTR(entry_c.as_ptr() as *const u8),
            PCSTR(target_c.as_ptr() as *const u8),
            0,
            0,
            &mut code,
            Some(&mut errs),
        )
    };
    if let Err(e) = res {
        if let Some(blob) = errs {
            let msg = unsafe {
                let ptr = blob.GetBufferPointer() as *const u8;
                let len = blob.GetBufferSize();
                String::from_utf8_lossy(std::slice::from_raw_parts(ptr, len)).into_owned()
            };
            crate::system::log(&format!("liquid HLSL {entry} error: {msg}"));
        }
        return Err(e);
    }
    code.ok_or_else(|| windows::core::Error::from(windows::Win32::Foundation::E_FAIL))
}

fn make_blur_target(d3d: &ID3D11Device, w: u32, h: u32) -> Result<BlurTarget> {
    let desc = D3D11_TEXTURE2D_DESC {
        Width: w.max(1),
        Height: h.max(1),
        MipLevels: 1,
        ArraySize: 1,
        Format: DXGI_FORMAT_B8G8R8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Usage: D3D11_USAGE_DEFAULT,
        BindFlags: (D3D11_BIND_RENDER_TARGET | D3D11_BIND_SHADER_RESOURCE).0 as u32,
        ..Default::default()
    };
    unsafe {
        let mut tex = None;
        d3d.CreateTexture2D(&desc, None, Some(&mut tex))?;
        let tex = tex.ok_or_else(|| windows::core::Error::from(windows::Win32::Foundation::E_FAIL))?;
        let mut rtv = None;
        d3d.CreateRenderTargetView(&tex, None, Some(&mut rtv))?;
        let rtv = rtv.ok_or_else(|| windows::core::Error::from(windows::Win32::Foundation::E_FAIL))?;
        let mut srv = None;
        d3d.CreateShaderResourceView(&tex, None, Some(&mut srv))?;
        let srv = srv.ok_or_else(|| windows::core::Error::from(windows::Win32::Foundation::E_FAIL))?;
        Ok(BlurTarget { tex, rtv, srv })
    }
}

fn rects_intersect(a: &RECT, l: i32, t: i32, r: i32, b: i32) -> bool {
    a.left < r && a.right > l && a.top < b && a.bottom > t
}

impl LiquidPass {
    pub(super) fn new(d3d: &ID3D11Device) -> Result<Self> {
        let vs_blob = compile_shader("vs_main", "vs_4_0")?;
        let blur_blob = compile_shader("ps_blur", "ps_4_0")?;
        let mix_blob = compile_shader("ps_mix", "ps_4_0")?;
        let ps_blob = compile_shader("ps_main", "ps_4_0")?;
        unsafe {
            let blob_bytes = |b: &ID3DBlob| {
                std::slice::from_raw_parts(b.GetBufferPointer() as *const u8, b.GetBufferSize())
            };
            let mut vs = None;
            d3d.CreateVertexShader(blob_bytes(&vs_blob), None, Some(&mut vs))?;
            let vs = vs.ok_or_else(|| windows::core::Error::from(windows::Win32::Foundation::E_FAIL))?;

            let mut ps_blur = None;
            d3d.CreatePixelShader(blob_bytes(&blur_blob), None, Some(&mut ps_blur))?;
            let ps_blur = ps_blur.ok_or_else(|| windows::core::Error::from(windows::Win32::Foundation::E_FAIL))?;

            let mut ps_mix = None;
            d3d.CreatePixelShader(blob_bytes(&mix_blob), None, Some(&mut ps_mix))?;
            let ps_mix = ps_mix.ok_or_else(|| windows::core::Error::from(windows::Win32::Foundation::E_FAIL))?;

            let mut ps = None;
            d3d.CreatePixelShader(blob_bytes(&ps_blob), None, Some(&mut ps))?;
            let ps = ps.ok_or_else(|| windows::core::Error::from(windows::Win32::Foundation::E_FAIL))?;

            let cbuf_desc = D3D11_BUFFER_DESC {
                ByteWidth: std::mem::size_of::<ShaderParams>() as u32,
                Usage: D3D11_USAGE_DYNAMIC,
                BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32,
                CPUAccessFlags: D3D11_CPU_ACCESS_WRITE.0 as u32,
                ..Default::default()
            };
            let mut cbuf = None;
            d3d.CreateBuffer(&cbuf_desc, None, Some(&mut cbuf))?;
            let cbuf = cbuf.ok_or_else(|| windows::core::Error::from(windows::Win32::Foundation::E_FAIL))?;

            let samp_desc = D3D11_SAMPLER_DESC {
                Filter: D3D11_FILTER_MIN_MAG_MIP_LINEAR,
                AddressU: D3D11_TEXTURE_ADDRESS_CLAMP,
                AddressV: D3D11_TEXTURE_ADDRESS_CLAMP,
                AddressW: D3D11_TEXTURE_ADDRESS_CLAMP,
                ComparisonFunc: D3D11_COMPARISON_NEVER,
                MaxLOD: f32::MAX,
                ..Default::default()
            };
            let mut sampler = None;
            d3d.CreateSamplerState(&samp_desc, Some(&mut sampler))?;
            let sampler = sampler.ok_or_else(|| windows::core::Error::from(windows::Win32::Foundation::E_FAIL))?;

            let mut blend_desc = D3D11_BLEND_DESC::default();
            blend_desc.RenderTarget[0] = D3D11_RENDER_TARGET_BLEND_DESC {
                BlendEnable: false.into(),
                RenderTargetWriteMask: D3D11_COLOR_WRITE_ENABLE_ALL.0 as u8,
                ..Default::default()
            };
            let mut blend = None;
            d3d.CreateBlendState(&blend_desc, Some(&mut blend))?;
            let blend = blend.ok_or_else(|| windows::core::Error::from(windows::Win32::Foundation::E_FAIL))?;

            let rast_desc = D3D11_RASTERIZER_DESC {
                FillMode: D3D11_FILL_SOLID,
                CullMode: D3D11_CULL_NONE,
                DepthClipEnable: false.into(),
                ..Default::default()
            };
            let mut raster = None;
            d3d.CreateRasterizerState(&rast_desc, Some(&mut raster))?;
            let raster = raster.ok_or_else(|| windows::core::Error::from(windows::Win32::Foundation::E_FAIL))?;

            Ok(Self {
                vs,
                ps_blur,
                ps_mix,
                ps,
                cbuf,
                sampler,
                blend,
                raster,
                bg_tex: None,
                bg_srv: None,
                bg_size: (0, 0),
                prev: None,
                mixed: None,
                fade_start: None,
                reveal_start: None,
                blur_a: None,
                blur_b: None,
                blur_size: (0, 0),
                dup: None,
                dirty_buf: Vec::new(),
                has_frame: false,
                last_rect: (0, 0, 0, 0),
                excluded_since: None,
                echo_until: Instant::now(),
                retry_after: None,
                recapture_at: None,
            })
        }
    }

    /// Call after `swap.Present()`: desktop frames that arrive right after are our own drawing, not a backdrop change.
    pub(super) fn note_presented(&mut self) {
        self.echo_until = Instant::now() + Duration::from_millis(80);
    }

    fn ensure_textures(&mut self, d3d: &ID3D11Device, w: u32, h: u32) -> Result<()> {
        if self.bg_tex.is_none() || self.bg_size != (w, h) {
            let desc = D3D11_TEXTURE2D_DESC {
                Width: w.max(1),
                Height: h.max(1),
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                Usage: D3D11_USAGE_DEFAULT,
                BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
                ..Default::default()
            };
            unsafe {
                let mut tex = None;
                d3d.CreateTexture2D(&desc, None, Some(&mut tex))?;
                let tex = tex.ok_or_else(|| windows::core::Error::from(windows::Win32::Foundation::E_FAIL))?;
                let mut srv = None;
                d3d.CreateShaderResourceView(&tex, None, Some(&mut srv))?;
                let srv = srv.ok_or_else(|| windows::core::Error::from(windows::Win32::Foundation::E_FAIL))?;
                self.bg_tex = Some(tex);
                self.bg_srv = Some(srv);
                self.bg_size = (w, h);
                self.has_frame = false;
            }
            self.prev = Some(make_blur_target(d3d, w, h)?);
            self.mixed = Some(make_blur_target(d3d, w, h)?);
            self.fade_start = None;
        }
        let bw = (w / 2).max(1);
        let bh = (h / 2).max(1);
        if self.blur_a.is_none() || self.blur_size != (bw, bh) {
            self.blur_a = Some(make_blur_target(d3d, bw, bh)?);
            self.blur_b = Some(make_blur_target(d3d, bw, bh)?);
            self.blur_size = (bw, bh);
        }
        Ok(())
    }

    fn ensure_duplication(&mut self, d3d: &ID3D11Device, cx: i32, cy: i32) -> bool {
        if let Some(d) = &self.dup {
            let (l, t, r, b) = d.rect;
            if cx >= l && cx < r && cy >= t && cy < b {
                return true;
            }
            self.dup = None;
            self.has_frame = false;
        }
        if self.retry_after.is_some_and(|t| Instant::now() < t) {
            return false;
        }
        let created = unsafe {
            (|| -> Result<OutputDup> {
                let dxgi: IDXGIDevice = d3d.cast()?;
                let adapter = dxgi.GetAdapter()?;
                let mut fallback = None;
                let mut i = 0u32;
                while let Ok(out) = adapter.EnumOutputs(i) {
                    if let Ok(desc) = out.GetDesc() {
                        let rc = desc.DesktopCoordinates;
                        let r = (rc.left, rc.top, rc.right, rc.bottom);
                        if cx >= r.0 && cx < r.2 && cy >= r.1 && cy < r.3 {
                            let out1: IDXGIOutput1 = out.cast()?;
                            let dup = out1.DuplicateOutput(d3d)?;
                            return Ok(OutputDup { dup, rect: r });
                        }
                        if fallback.is_none() {
                            fallback = Some((out, r));
                        }
                    }
                    i += 1;
                }
                let (out, r) = fallback.ok_or_else(|| windows::core::Error::from(windows::Win32::Foundation::E_FAIL))?;
                let out1: IDXGIOutput1 = out.cast()?;
                let dup = out1.DuplicateOutput(d3d)?;
                Ok(OutputDup { dup, rect: r })
            })()
        };
        match created {
            Ok(d) => {
                self.dup = Some(d);
                self.retry_after = None;
                true
            }
            Err(_) => {
                self.retry_after = Some(Instant::now() + Duration::from_millis(1200));
                false
            }
        }
    }

    /// Copies the notch rectangle out of a duplicated desktop frame into `bg_tex`.
    fn copy_region(
        d3d: &ID3D11Device,
        res: &IDXGIResource,
        bg_tex: &ID3D11Texture2D,
        ox: i32,
        oy: i32,
        w: i32,
        h: i32,
    ) -> bool {
        let (Ok(desktop_tex), Ok(ctx)) = (res.cast::<ID3D11Texture2D>(), (unsafe { d3d.GetImmediateContext() })) else {
            return false;
        };
        let mut desc = D3D11_TEXTURE2D_DESC::default();
        unsafe { desktop_tex.GetDesc(&mut desc) };
        let src_l = ox.max(0);
        let src_t = oy.max(0);
        let src_r = (ox + w).min(desc.Width as i32);
        let src_b = (oy + h).min(desc.Height as i32);
        if src_r <= src_l || src_b <= src_t {
            return false;
        }
        let src_box = D3D11_BOX { left: src_l as u32, top: src_t as u32, front: 0, right: src_r as u32, bottom: src_b as u32, back: 1 };
        unsafe {
            ctx.CopySubresourceRegion(bg_tex, 0, (src_l - ox).max(0) as u32, (src_t - oy).max(0) as u32, 0, &desktop_tex, 0, Some(&src_box));
        }
        true
    }

    /// Saves the backdrop on screen right now (mid-fade blend included) as the starting image of the next fade.
    fn keep_shown_backdrop(d3d: &ID3D11Device, bg_tex: &ID3D11Texture2D, prev: Option<&BlurTarget>, mid_fade: Option<&BlurTarget>) {
        let (Some(prev), Ok(ctx)) = (prev, unsafe { d3d.GetImmediateContext() }) else {
            return;
        };
        let source: &ID3D11Texture2D = mid_fade.map_or(bg_tex, |m| &m.tex);
        unsafe { ctx.CopyResource(&prev.tex, source) };
    }

    /// Another window was minimized, restored, focused or moved: our own redraws may have hidden that change
    /// from dirty-rect tracking, so take a fresh backdrop once the window animation has settled.
    pub(super) fn recapture_soon(&mut self) {
        self.recapture_at = Some(Instant::now() + WINDOW_CHANGE_SETTLE);
    }

    /// True while a new backdrop is fading in or the glass is still appearing, so frames must keep coming.
    pub(super) fn transitioning(&self) -> bool {
        eased_progress(self.fade_start, BACKDROP_FADE) < 1.0 || eased_progress(self.reveal_start, GLASS_REVEAL) < 1.0
    }

    fn set_affinity(&mut self, hwnd: HWND, excluded: bool) {
        unsafe {
            let _ = SetWindowDisplayAffinity(hwnd, if excluded { WDA_EXCLUDEFROMCAPTURE } else { WDA_NONE });
        }
        self.excluded_since = excluded.then(Instant::now);
    }

    /// Makes sure the notch is visible to screenshot and recording tools (e.g. after leaving Liquid Glass).
    pub(super) fn restore_affinity(&mut self, hwnd: HWND) {
        if self.excluded_since.is_some() {
            self.set_affinity(hwnd, false);
        }
    }

    /// True when a fresh desktop frame changed pixels under the notch that were not caused by our own drawing.
    fn backdrop_changed(&mut self, ox: i32, oy: i32, w: i32, h: i32) -> bool {
        let Some(out) = &self.dup else {
            return false;
        };
        let mut info = DXGI_OUTDUPL_FRAME_INFO::default();
        let mut res: Option<IDXGIResource> = None;
        match unsafe { out.dup.AcquireNextFrame(0, &mut info, &mut res) } {
            Ok(()) => {
                let mut touches = info.LastPresentTime != 0 && Instant::now() >= self.echo_until;
                if touches && info.TotalMetadataBufferSize > 0 {
                    let max_rects = (info.TotalMetadataBufferSize as usize / std::mem::size_of::<RECT>()).max(1);
                    if self.dirty_buf.len() < max_rects {
                        self.dirty_buf.resize(max_rects, RECT::default());
                    }
                    let mut req_bytes = 0u32;
                    let ok = unsafe {
                        out.dup.GetFrameDirtyRects(
                            (self.dirty_buf.len() * std::mem::size_of::<RECT>()) as u32,
                            self.dirty_buf.as_mut_ptr(),
                            &mut req_bytes,
                        )
                    };
                    let count = if ok.is_ok() { (req_bytes as usize) / std::mem::size_of::<RECT>() } else { 0 };
                    if count > 0 {
                        touches = self.dirty_buf[..count].iter().any(|rc| rects_intersect(rc, ox, oy, ox + w, oy + h));
                    }
                }
                unsafe { let _ = out.dup.ReleaseFrame(); }
                touches
            }
            Err(e) if e.code() == DXGI_ERROR_WAIT_TIMEOUT => false,
            Err(e) => {
                let wait = if e.code() == DXGI_ERROR_ACCESS_LOST { 500 } else { 1500 };
                self.dup = None;
                self.retry_after = Some(Instant::now() + Duration::from_millis(wait));
                false
            }
        }
    }

    /// Lets the window stay visible to screenshot tools at all times. It is hidden from capture only for the
    /// few frames needed to grab a clean backdrop (the notch itself never feeds back into its own glass).
    pub(super) fn capture_region(
        &mut self,
        d3d: &ID3D11Device,
        hwnd: HWND,
        screen_x: i32,
        screen_y: i32,
        w: i32,
        h: i32,
    ) -> CaptureStatus {
        if w <= 0 || h <= 0 || self.ensure_textures(d3d, w as u32, h as u32).is_err() {
            return CaptureStatus::Unavailable;
        }
        let cached = if self.has_frame { CaptureStatus::Reused } else { CaptureStatus::Pending };
        if !self.ensure_duplication(d3d, screen_x + w / 2, screen_y + h / 2) {
            self.restore_affinity(hwnd);
            return if self.has_frame { CaptureStatus::Reused } else { CaptureStatus::Unavailable };
        }
        let Some(rect) = self.dup.as_ref().map(|d| d.rect) else {
            return cached;
        };
        let (ox, oy) = (screen_x - rect.0, screen_y - rect.1);

        let Some(since) = self.excluded_since else {
            let moved = (screen_x, screen_y, w, h) != self.last_rect;
            let due = self.recapture_at.is_some_and(|at| Instant::now() >= at);
            if !self.has_frame || moved || due || self.backdrop_changed(ox, oy, w, h) {
                self.recapture_at = None;
                self.set_affinity(hwnd, true);
            }
            return cached;
        };

        // The window is hidden from capture: give DWM a couple of frames, then take the newest backdrop frame.
        if since.elapsed() < Duration::from_millis(45) {
            return cached;
        }
        let mut got = false;
        let fading = eased_progress(self.fade_start, BACKDROP_FADE) < 1.0;
        if let (Some(out), Some(bg_tex)) = (&self.dup, &self.bg_tex) {
            loop {
                let mut info = DXGI_OUTDUPL_FRAME_INFO::default();
                let mut res: Option<IDXGIResource> = None;
                if unsafe { out.dup.AcquireNextFrame(0, &mut info, &mut res) }.is_err() {
                    break;
                }
                if let Some(r) = &res {
                    if !got && self.has_frame {
                        Self::keep_shown_backdrop(d3d, bg_tex, self.prev.as_ref(), self.mixed.as_ref().filter(|_| fading));
                    }
                    got |= Self::copy_region(d3d, r, bg_tex, ox, oy, w, h);
                }
                unsafe { let _ = out.dup.ReleaseFrame(); }
            }
        }
        if !got && since.elapsed() < Duration::from_millis(250) {
            return cached;
        }
        self.set_affinity(hwnd, false);
        self.echo_until = Instant::now() + Duration::from_millis(160);
        if got {
            if self.has_frame {
                self.fade_start = Some(Instant::now());
            } else {
                self.reveal_start = Some(Instant::now());
            }
            self.has_frame = true;
            self.last_rect = (screen_x, screen_y, w, h);
            return CaptureStatus::Updated;
        }
        cached
    }

    fn upload_params(&self, ctx: &ID3D11DeviceContext, params: &ShaderParams) -> Result<()> {
        unsafe {
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            ctx.Map(&self.cbuf, 0, D3D11_MAP_WRITE_DISCARD, 0, Some(&mut mapped))?;
            std::ptr::copy_nonoverlapping(params, mapped.pData as *mut ShaderParams, 1);
            ctx.Unmap(&self.cbuf, 0);
        }
        Ok(())
    }

    pub(super) fn render(
        &mut self,
        d3d: &ID3D11Device,
        swap: &IDXGISwapChain1,
        p: LiquidParams,
    ) -> Result<Option<f32>> {
        let status = self.capture_region(d3d, p.hwnd, p.screen_x, p.screen_y, p.canvas_w, p.canvas_h);
        if status == CaptureStatus::Unavailable {
            return Ok(None);
        }
        let Some(bg_srv) = self.bg_srv.clone() else {
            return Ok(None);
        };
        let reveal = if self.has_frame { eased_progress(self.reveal_start, GLASS_REVEAL) } else { 0.0 };
        let fade = eased_progress(self.fade_start, BACKDROP_FADE);
        if fade >= 1.0 {
            self.fade_start = None;
        }
        unsafe {
            let ctx: ID3D11DeviceContext = d3d.GetImmediateContext()?;
            let back: ID3D11Texture2D = swap.GetBuffer(0)?;
            let mut rtv: Option<ID3D11RenderTargetView> = None;
            d3d.CreateRenderTargetView(&back, None, Some(&mut rtv))?;
            let rtv = rtv.ok_or_else(|| windows::core::Error::from(windows::Win32::Foundation::E_FAIL))?;

            let mut params = ShaderParams {
                canvas_size: [p.canvas_w as f32, p.canvas_h as f32],
                notch_origin: [p.notch_l, p.notch_gy],
                notch_size: [p.notch_w, p.notch_h],
                radius: p.radius,
                ear: p.ear,
                scale: p.scale,
                blur_sigma: p.blur_sigma,
                tint_alpha: p.tint_alpha,
                is_pill: if p.is_pill { 1.0 } else { 0.0 },
                is_light: if p.is_light { 1.0 } else { 0.0 },
                open_amt: p.open,
                blur_dir: [0.0, 0.0],
                fade,
                reveal,
                pad: [0.0, 0.0],
            };

            ctx.RSSetState(&self.raster);
            ctx.OMSetBlendState(&self.blend, None, 0xFFFFFFFF);
            ctx.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            ctx.IASetInputLayout(None);
            ctx.VSSetShader(&self.vs, None);
            ctx.PSSetConstantBuffers(0, Some(&[Some(self.cbuf.clone())]));
            ctx.PSSetSamplers(0, Some(&[Some(self.sampler.clone())]));

            let backdrop = match (&self.prev, &self.mixed) {
                (Some(prev), Some(mixed)) if self.fade_start.is_some() => {
                    ctx.RSSetViewports(Some(&[D3D11_VIEWPORT { TopLeftX: 0.0, TopLeftY: 0.0, Width: p.canvas_w as f32, Height: p.canvas_h as f32, MinDepth: 0.0, MaxDepth: 1.0 }]));
                    ctx.PSSetShader(&self.ps_mix, None);
                    self.upload_params(&ctx, &params)?;
                    ctx.PSSetShaderResources(0, Some(&[None, None]));
                    ctx.OMSetRenderTargets(Some(&[Some(mixed.rtv.clone())]), None);
                    ctx.PSSetShaderResources(0, Some(&[Some(bg_srv.clone()), Some(prev.srv.clone())]));
                    ctx.Draw(3, 0);
                    ctx.PSSetShaderResources(0, Some(&[None, None]));
                    mixed.srv.clone()
                }
                _ => bg_srv,
            };

            // Separable half-res Gaussian blur passes driven 1:1 by blur_sigma (0 = skipped, sharp glass)
            let final_srv = if p.blur_sigma >= 0.25 {
                if let (Some(ba), Some(bb)) = (&self.blur_a, &self.blur_b) {
                    let (bw, bh) = self.blur_size;
                    let bvp = D3D11_VIEWPORT {
                        TopLeftX: 0.0,
                        TopLeftY: 0.0,
                        Width: bw as f32,
                        Height: bh as f32,
                        MinDepth: 0.0,
                        MaxDepth: 1.0,
                    };
                    ctx.RSSetViewports(Some(&[bvp]));
                    ctx.PSSetShader(&self.ps_blur, None);

                    // 1 pair (H+V) for light/medium blur, 2 pairs for heavy blur (> 8.0) -> smooth & fast
                    let passes = if p.blur_sigma > 8.0 { 2 } else { 1 };
                    let radius_scale = (p.blur_sigma / (passes as f32 * 4.5)).max(0.2);
                    let dx = radius_scale / bw as f32;
                    let dy = radius_scale / bh as f32;

                    for pass_i in 0..passes {
                        let src = if pass_i == 0 { &backdrop } else { &bb.srv };
                        params.blur_dir = [dx, 0.0];
                        self.upload_params(&ctx, &params)?;
                        ctx.PSSetShaderResources(0, Some(&[None]));
                        ctx.OMSetRenderTargets(Some(&[Some(ba.rtv.clone())]), None);
                        ctx.PSSetShaderResources(0, Some(&[Some(src.clone())]));
                        ctx.Draw(3, 0);

                        params.blur_dir = [0.0, dy];
                        self.upload_params(&ctx, &params)?;
                        ctx.PSSetShaderResources(0, Some(&[None]));
                        ctx.OMSetRenderTargets(Some(&[Some(bb.rtv.clone())]), None);
                        ctx.PSSetShaderResources(0, Some(&[Some(ba.srv.clone())]));
                        ctx.Draw(3, 0);
                    }
                    &bb.srv
                } else {
                    &backdrop
                }
            } else {
                &backdrop
            };

            // Final refraction composite pass (only 1..3 texture fetches per pixel!)
            let vp = D3D11_VIEWPORT {
                TopLeftX: 0.0,
                TopLeftY: 0.0,
                Width: p.canvas_w as f32,
                Height: p.canvas_h as f32,
                MinDepth: 0.0,
                MaxDepth: 1.0,
            };
            ctx.RSSetViewports(Some(&[vp]));
            params.blur_dir = [0.0, 0.0];
            self.upload_params(&ctx, &params)?;
            ctx.PSSetShaderResources(0, Some(&[None]));
            ctx.OMSetRenderTargets(Some(&[Some(rtv.clone())]), None);
            ctx.PSSetShader(&self.ps, None);
            ctx.PSSetShaderResources(0, Some(&[Some(final_srv.clone())]));
            ctx.Draw(3, 0);

            // Unbind RTV and SRV so Direct2D can draw UI content cleanly on top
            ctx.PSSetShaderResources(0, Some(&[None]));
            ctx.OMSetRenderTargets(None, None);
        }
        Ok(Some(reveal))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn liquid_hlsl_shaders_compile_cleanly() {
        let vs = compile_shader("vs_main", "vs_4_0").expect("vs_main should compile");
        let blur = compile_shader("ps_blur", "ps_4_0").expect("ps_blur should compile");
        let mix = compile_shader("ps_mix", "ps_4_0").expect("ps_mix should compile");
        let ps = compile_shader("ps_main", "ps_4_0").expect("ps_main should compile");
        unsafe {
            assert!(vs.GetBufferSize() > 0);
            assert!(blur.GetBufferSize() > 0);
            assert!(mix.GetBufferSize() > 0);
            assert!(ps.GetBufferSize() > 0);
        }
    }

    #[test]
    fn shader_params_fill_whole_constant_registers() {
        assert_eq!(std::mem::size_of::<ShaderParams>() % 16, 0);
    }

    #[test]
    fn transitions_ease_from_zero_to_one() {
        assert_eq!(eased_progress(None, BACKDROP_FADE), 1.0);
        let fresh = eased_progress(Some(Instant::now()), GLASS_REVEAL);
        assert!(fresh < 0.05, "a transition that just started shows almost nothing: {fresh}");
        let done = eased_progress(Some(Instant::now() - GLASS_REVEAL * 2), GLASS_REVEAL);
        assert_eq!(done, 1.0);
    }
}
