use std::time::{Duration, Instant};

use windows::core::{Interface, Result, PCSTR};
use windows::Win32::Foundation::RECT;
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
Texture2D bgTex  : register(t0); // Pre-blurred background (or sharp when blur == 0)
Texture2D rawTex : register(t1); // Full-res sharp background for crisp optical rim lensing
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

float4 ps_main(VSOut inp) : SV_TARGET {
    float2 p = inp.uv * canvas_size;
    float2 lp = p - notch_origin;
    float sdf = sdNotch(lp);

    // Dual-layer Apple grounding shadow outside the glass (fits cleanly inside window region)
    float sh_top = (is_pill > 0.5) ? 1.0 : smoothstep(0.0, (ear + 8.0) * scale, lp.y);
    if (sdf > 0.75) {
        if (open_amt > 0.001 && sh_top > 0.001) {
            float sh_tight = sdNotch(lp - float2(0.0, 1.5 * scale));
            float sh_wide  = sdNotch(lp - float2(0.0, 2.5 * scale));
            float t1 = saturate(1.0 - max(sh_tight, 0.0) / (4.5 * scale));
            float t2 = saturate(1.0 - max(sh_wide, 0.0) / (12.0 * scale));
            float a = (t1 * t1 * 0.10 + t2 * t2 * 0.09) * open_amt * sh_top;
            if (a > 0.001) {
                return float4(0.0, 0.0, 0.0, a);
            }
        }
        return float4(0.0, 0.0, 0.0, 0.0);
    }

    float mask = 1.0 - smoothstep(-0.65, 0.65, sdf);
    if (mask <= 0.001) {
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

    // Physical Snell's-law curved glass bezel (thickness scales with slab size, per WWDC25)
    float dist_in = max(-sdf, 0.0);
    float bezel = clamp(min(notch_size.x, notch_size.y) * 0.22, 12.0 * scale, 26.0 * scale);
    float u = saturate(1.0 - dist_in / bezel); // 0 in flat center -> 1 at glass edge

    // For Ears (flush against top screen edge), fade out top-edge lensing and rim
    float top_mask = (is_pill > 0.5) ? 1.0 : smoothstep(0.0, 16.0 * scale, lp.y);

    // Snell's Law refraction through curved glass rim (IOR n = 1.48):
    // Flat inside, bends sharply and smoothly at the curved glass bevel
    float sin_i = clamp(u * u * 0.92, 0.0, 0.95);
    float theta_i = asin(sin_i);
    float theta_t = asin(sin_i / 1.48);
    float snell_bend = saturate(tan(theta_i - theta_t) * 1.65) * top_mask;

    float refract_px = (12.0 + 10.0 * open_amt) * scale;
    float2 disp_uv = (-nrm * snell_bend * refract_px) / canvas_size;

    // Sample pre-blurred core + gentle sharp optical rim (smooth, zero jagged text aliasing)
    float sharp_rim = pow(u, 3.0) * top_mask * 0.28;
    float3 col;
    if (snell_bend > 0.008) {
        float2 uv_r = clamp(inp.uv + disp_uv * 0.92, 0.001, 0.999);
        float2 uv_g = clamp(inp.uv + disp_uv * 1.00, 0.001, 0.999);
        float2 uv_b = clamp(inp.uv + disp_uv * 1.09, 0.001, 0.999);
        float3 blur_c = float3(
            bgTex.SampleLevel(bgSamp, uv_r, 0).r,
            bgTex.SampleLevel(bgSamp, uv_g, 0).g,
            bgTex.SampleLevel(bgSamp, uv_b, 0).b
        );
        float3 raw_c = float3(
            rawTex.SampleLevel(bgSamp, uv_r, 0).r,
            rawTex.SampleLevel(bgSamp, uv_g, 0).g,
            rawTex.SampleLevel(bgSamp, uv_b, 0).b
        );
        col = lerp(blur_c, raw_c, sharp_rim);
    } else {
        col = bgTex.SampleLevel(bgSamp, clamp(inp.uv, 0.001, 0.999), 0).rgb;
    }

    // Natural glass vibrancy (stronger saturation in the clear curved bevel like optical glass)
    col = saturateColor(col, lerp(1.38, 1.62, snell_bend));

    // Dark veil driven by user's Settings; kept slightly clearer in the curved glass rim so edges stay crystalline
    float effective_tint = saturate(tint_alpha) * (1.0 - 0.34 * snell_bend);
    col = lerp(col, float3(0.0, 0.0, 0.0), effective_tint);

    // Smooth continuous Apple Liquid Glass specular rim (inset slightly from AA boundary so corners never dot/alias)
    float2 light_dir = normalize(float2(-0.68, -0.73));
    float ndl = dot(nrm, light_dir);
    float rim_inner = smoothstep(2.1 * scale, 0.45 * scale, dist_in);
    float rim_outer = smoothstep(0.0, 0.55 * scale, dist_in);
    float rim_edge = rim_inner * rim_outer * top_mask;
    float diag_tl = pow(saturate(ndl), 1.8);
    float diag_br = pow(saturate(-ndl), 2.2);
    float base_rim = (is_light > 0.5) ? 0.14 : 0.10;
    float hi_rim   = (is_light > 0.5) ? 0.44 : 0.34;
    float lo_rim   = (is_light > 0.5) ? 0.22 : 0.16;
    float spec = rim_edge * (base_rim + diag_tl * hi_rim + diag_br * lo_rim);
    float3 spec_col = lerp(float3(1.0, 1.0, 1.0), saturate(col * 1.35 + 0.35), 0.30);
    col = saturate(col + spec_col * spec * (1.0 - col * 0.40));

    // Blend smoothly with outer dual-layer grounding shadow on the anti-aliased boundary pixel
    float4 glass_pm = float4(col * mask, mask);
    if (mask < 0.999 && open_amt > 0.001 && sh_top > 0.001) {
        float sh_tight = sdNotch(lp - float2(0.0, 1.5 * scale));
        float sh_wide  = sdNotch(lp - float2(0.0, 2.5 * scale));
        float t1 = saturate(1.0 - max(sh_tight, 0.0) / (4.5 * scale));
        float t2 = saturate(1.0 - max(sh_wide, 0.0) / (12.0 * scale));
        float sh_a = (t1 * t1 * 0.10 + t2 * t2 * 0.09) * open_amt * sh_top;
        float4 sh_pm = float4(0.0, 0.0, 0.0, sh_a);
        return glass_pm + sh_pm * (1.0 - mask);
    }
    return glass_pm;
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
}

#[derive(Clone, Copy)]
pub(super) struct LiquidParams {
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
    Unavailable,
}

struct OutputDup {
    dup: IDXGIOutputDuplication,
    rect: (i32, i32, i32, i32),
}

struct BlurTarget {
    _tex: ID3D11Texture2D,
    rtv: ID3D11RenderTargetView,
    srv: ID3D11ShaderResourceView,
}

pub(super) struct LiquidPass {
    vs: ID3D11VertexShader,
    ps_blur: ID3D11PixelShader,
    ps: ID3D11PixelShader,
    cbuf: ID3D11Buffer,
    sampler: ID3D11SamplerState,
    blend: ID3D11BlendState,
    raster: ID3D11RasterizerState,
    bg_tex: Option<ID3D11Texture2D>,
    bg_srv: Option<ID3D11ShaderResourceView>,
    bg_size: (u32, u32),
    blur_a: Option<BlurTarget>,
    blur_b: Option<BlurTarget>,
    blur_size: (u32, u32),
    dup: Option<OutputDup>,
    dirty_buf: Vec<RECT>,
    has_frame: bool,
    own_present_pending: bool,
    retry_after: Option<Instant>,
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
        Ok(BlurTarget { _tex: tex, rtv, srv })
    }
}

fn rects_intersect(a: &RECT, l: i32, t: i32, r: i32, b: i32) -> bool {
    a.left < r && a.right > l && a.top < b && a.bottom > t
}

impl LiquidPass {
    pub(super) fn new(d3d: &ID3D11Device) -> Result<Self> {
        let vs_blob = compile_shader("vs_main", "vs_4_0")?;
        let blur_blob = compile_shader("ps_blur", "ps_4_0")?;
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
                ps,
                cbuf,
                sampler,
                blend,
                raster,
                bg_tex: None,
                bg_srv: None,
                bg_size: (0, 0),
                blur_a: None,
                blur_b: None,
                blur_size: (0, 0),
                dup: None,
                dirty_buf: Vec::new(),
                has_frame: false,
                own_present_pending: false,
                retry_after: None,
            })
        }
    }

    /// Call after `swap.Present()` so the next VSync poll drains DWM's self-triggered frame echo
    /// instead of looping infinitely at full refresh rate when the desktop is idle.
    pub(super) fn note_presented(&mut self) {
        self.own_present_pending = true;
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

    pub(super) fn capture_region(
        &mut self,
        d3d: &ID3D11Device,
        screen_x: i32,
        screen_y: i32,
        w: i32,
        h: i32,
        for_poll: bool,
    ) -> CaptureStatus {
        if w <= 0 || h <= 0 {
            return CaptureStatus::Unavailable;
        }
        if self.ensure_textures(d3d, w as u32, h as u32).is_err() {
            return CaptureStatus::Unavailable;
        }
        if !self.ensure_duplication(d3d, screen_x + w / 2, screen_y + h / 2) {
            return if self.has_frame { CaptureStatus::Reused } else { CaptureStatus::Unavailable };
        }
        let Some(out) = &self.dup else {
            return CaptureStatus::Unavailable;
        };
        let mut info = DXGI_OUTDUPL_FRAME_INFO::default();
        let mut res: Option<IDXGIResource> = None;
        let acquire = unsafe { out.dup.AcquireNextFrame(0, &mut info, &mut res) };
        match acquire {
            Ok(()) => {
                // Ignore pointer-only updates (mouse move without desktop pixel change)
                if self.has_frame && info.LastPresentTime == 0 {
                    unsafe { let _ = out.dup.ReleaseFrame(); }
                    return CaptureStatus::Reused;
                }

                // Drain our own Present() echo once during idle polling so we drop back to 0% GPU
                if for_poll && self.has_frame && self.own_present_pending {
                    self.own_present_pending = false;
                    unsafe { let _ = out.dup.ReleaseFrame(); }
                    return CaptureStatus::Reused;
                }

                let ox = screen_x - out.rect.0;
                let oy = screen_y - out.rect.1;

                // Filter by dirty rects so taskbar/bottom-screen activity never wakes the notch
                if self.has_frame && info.TotalMetadataBufferSize > 0 {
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
                    if ok.is_ok() {
                        let count = (req_bytes as usize) / std::mem::size_of::<RECT>();
                        if count > 0 {
                            let touches_notch = self.dirty_buf[..count]
                                .iter()
                                .any(|rc| rects_intersect(rc, ox, oy, ox + w, oy + h));
                            if !touches_notch {
                                unsafe { let _ = out.dup.ReleaseFrame(); }
                                return CaptureStatus::Reused;
                            }
                        }
                    }
                }

                if let (Some(r), Some(bg_tex)) = (res, &self.bg_tex) {
                    if let (Ok(desktop_tex), Ok(ctx)) = (r.cast::<ID3D11Texture2D>(), unsafe { d3d.GetImmediateContext() }) {
                        let mut desc = D3D11_TEXTURE2D_DESC::default();
                        unsafe { desktop_tex.GetDesc(&mut desc) };
                        let src_l = ox.max(0);
                        let src_t = oy.max(0);
                        let src_r = (ox + w).min(desc.Width as i32);
                        let src_b = (oy + h).min(desc.Height as i32);
                        if src_r > src_l && src_b > src_t {
                            let dst_x = (src_l - ox).max(0) as u32;
                            let dst_y = (src_t - oy).max(0) as u32;
                            let src_box = D3D11_BOX {
                                left: src_l as u32,
                                top: src_t as u32,
                                front: 0,
                                right: src_r as u32,
                                bottom: src_b as u32,
                                back: 1,
                            };
                            unsafe {
                                ctx.CopySubresourceRegion(bg_tex, 0, dst_x, dst_y, 0, &desktop_tex, 0, Some(&src_box));
                            }
                            self.has_frame = true;
                        }
                    }
                }
                unsafe { let _ = out.dup.ReleaseFrame(); }
                if self.has_frame { CaptureStatus::Updated } else { CaptureStatus::Unavailable }
            }
            Err(e) if e.code() == DXGI_ERROR_WAIT_TIMEOUT => {
                if self.has_frame { CaptureStatus::Reused } else { CaptureStatus::Unavailable }
            }
            Err(e) if e.code() == DXGI_ERROR_ACCESS_LOST => {
                self.dup = None;
                self.retry_after = Some(Instant::now() + Duration::from_millis(500));
                if self.has_frame { CaptureStatus::Reused } else { CaptureStatus::Unavailable }
            }
            Err(_) => {
                self.dup = None;
                self.retry_after = Some(Instant::now() + Duration::from_millis(1500));
                if self.has_frame { CaptureStatus::Reused } else { CaptureStatus::Unavailable }
            }
        }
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
    ) -> Result<bool> {
        let status = self.capture_region(d3d, p.screen_x, p.screen_y, p.canvas_w, p.canvas_h, false);
        if status == CaptureStatus::Unavailable {
            return Ok(false);
        }
        let Some(bg_srv) = &self.bg_srv else {
            return Ok(false);
        };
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
            };

            ctx.RSSetState(&self.raster);
            ctx.OMSetBlendState(&self.blend, None, 0xFFFFFFFF);
            ctx.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            ctx.IASetInputLayout(None);
            ctx.VSSetShader(&self.vs, None);
            ctx.PSSetConstantBuffers(0, Some(&[Some(self.cbuf.clone())]));
            ctx.PSSetSamplers(0, Some(&[Some(self.sampler.clone())]));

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
                        let src = if pass_i == 0 { bg_srv } else { &bb.srv };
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
                    bg_srv
                }
            } else {
                bg_srv
            };

            // Final refraction composite pass: t0 = pre-blurred core, t1 = sharp full-res rim lensing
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
            ctx.PSSetShaderResources(0, Some(&[None, None]));
            ctx.OMSetRenderTargets(Some(&[Some(rtv.clone())]), None);
            ctx.PSSetShader(&self.ps, None);
            ctx.PSSetShaderResources(0, Some(&[Some(final_srv.clone()), Some(bg_srv.clone())]));
            ctx.Draw(3, 0);

            // Unbind RTV and SRVs so Direct2D can draw UI content cleanly on top
            ctx.PSSetShaderResources(0, Some(&[None, None]));
            ctx.OMSetRenderTargets(None, None);
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn liquid_hlsl_shaders_compile_cleanly() {
        let vs = compile_shader("vs_main", "vs_4_0").expect("vs_main should compile");
        let blur = compile_shader("ps_blur", "ps_4_0").expect("ps_blur should compile");
        let ps = compile_shader("ps_main", "ps_4_0").expect("ps_main should compile");
        unsafe {
            assert!(vs.GetBufferSize() > 0);
            assert!(blur.GetBufferSize() > 0);
            assert!(ps.GetBufferSize() > 0);
        }
    }
}
