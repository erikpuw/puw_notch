use std::time::{Duration, Instant};

use windows::core::{Interface, Result, HRESULT, PCSTR};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::UI::WindowsAndMessaging::{SetWindowDisplayAffinity, WDA_EXCLUDEFROMCAPTURE, WDA_NONE};
use windows::Win32::Graphics::Direct3D::Fxc::D3DCompile;
use windows::Win32::Graphics::Direct3D::{ID3DBlob, D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST};
use windows::Win32::Graphics::Direct3D11::{
    ID3D11BlendState, ID3D11Buffer, ID3D11Device, ID3D11DeviceContext, ID3D11PixelShader,
    ID3D11RasterizerState, ID3D11RenderTargetView, ID3D11SamplerState, ID3D11ShaderResourceView,
    ID3D11Texture2D, ID3D11VertexShader, D3D11_BIND_CONSTANT_BUFFER, D3D11_BIND_RENDER_TARGET,
    D3D11_BIND_SHADER_RESOURCE, D3D11_BLEND_DESC, D3D11_BOX, D3D11_BUFFER_DESC,
    D3D11_COLOR_WRITE_ENABLE_ALL, D3D11_COMPARISON_NEVER, D3D11_CPU_ACCESS_READ, D3D11_CPU_ACCESS_WRITE,
    D3D11_CULL_NONE, D3D11_FILL_SOLID, D3D11_FILTER_MIN_MAG_MIP_LINEAR, D3D11_MAPPED_SUBRESOURCE,
    D3D11_MAP_FLAG_DO_NOT_WAIT, D3D11_MAP_READ, D3D11_MAP_WRITE_DISCARD, D3D11_RASTERIZER_DESC, D3D11_RENDER_TARGET_BLEND_DESC,
    D3D11_SAMPLER_DESC, D3D11_TEXTURE2D_DESC, D3D11_TEXTURE_ADDRESS_CLAMP, D3D11_USAGE_DEFAULT,
    D3D11_USAGE_DYNAMIC, D3D11_USAGE_STAGING, D3D11_VIEWPORT,
};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC};
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, IDXGIAdapter, IDXGIDevice, IDXGIFactory1, IDXGIFactory4, IDXGIOutput1, IDXGIOutputDuplication, IDXGIResource, IDXGISwapChain1,
    DXGI_ERROR_ACCESS_LOST, DXGI_ERROR_NOT_FOUND, DXGI_ERROR_WAIT_TIMEOUT, DXGI_OUTDUPL_FRAME_INFO,
};

const HLSL_SRC: &str = r#"
Texture2D bgTex : register(t0);
Texture2D rawTex : register(t1);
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
    float open_amt;
    float2 blur_dir;
    float reveal;
    float4 bubble;
    float goo;
    float thick;
    float2 unused;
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

float sdBody(float2 lp) {
    float2 half_sz = notch_size * 0.5;
    float2 pos = lp - half_sz;
    if (is_pill > 0.5) {
        float r = min(radius, min(half_sz.x, half_sz.y));
        float2 q = abs(pos) - half_sz + r;
        return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
    } else {
        if (ear > 0.5 && lp.y < ear) {
            float ax = abs(pos.x);
            float tip = half_sz.x + ear;
            float d_side = ear - length(float2(ax - tip, lp.y - ear));
            return max(d_side, max(-lp.y, ax - tip));
        }
        float r_y = (lp.y > half_sz.y) ? min(radius, min(half_sz.x, half_sz.y)) : 0.0;
        float2 q = abs(pos) - half_sz + r_y;
        return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r_y;
    }
}

float sdBubble(float2 lp) {
    float r = min(bubble.z, bubble.w);
    return (length((lp - bubble.xy) / bubble.zw) - 1.0) * r;
}

float sdNotch(float2 lp) {
    float d = sdBody(lp);
    if (bubble.z <= 0.05) {
        return d;
    }
    float bub = sdBubble(lp);
    float k = 8.0 * scale * goo;
    if (k <= 0.01) {
        return min(d, bub);
    }
    float h = max(k - abs(d - bub), 0.0) / k;
    return min(d, bub) - h * h * k * 0.25;
}

float bubbleSide(float2 lp) {
    if (bubble.z <= 0.05) {
        return 0.0;
    }
    return saturate((sdBody(lp) - sdBubble(lp)) / (lerp(4.0, 8.0, goo) * scale));
}

float3 saturateColor(float3 c, float sat) {
    float luma = dot(c, float3(0.2126, 0.7152, 0.0722));
    return saturate(lerp(float3(luma, luma, luma), c, sat));
}

float3 frostAt(float2 px) {
    return bgTex.SampleLevel(bgSamp, clamp(px / canvas_size, 0.001, 0.999), 0).rgb;
}

float3 clearAt(float2 px) {
    return rawTex.SampleLevel(bgSamp, clamp(px / canvas_size, 0.001, 0.999), 0).rgb;
}

float shadowAlpha(float2 lp, float sh_top) {
    if (sh_top <= 0.001) {
        return 0.0;
    }
    float d = max(sdNotch(lp), 0.0);
    float t = saturate(1.0 - d / (8.0 * scale));
    float soft = t * t * t * 0.10 * open_amt;
    float u = saturate(1.0 - d / (2.0 * scale));
    float thin = u * u * 0.26;
    return (1.0 - (1.0 - soft) * (1.0 - thin)) * sh_top;
}

float4 glass_px(VSOut inp) {
    float2 p = inp.uv * canvas_size;
    float2 lp = p - notch_origin;
    float sdf = sdNotch(lp);
    float mask = saturate(0.5 - sdf);
    float sh_top = (is_pill > 0.5) ? 1.0 : smoothstep(0.0, (ear + 8.0) * scale, lp.y);

    if (mask <= 0.0001) {
        return float4(0.0, 0.0, 0.0, shadowAlpha(lp, sh_top));
    }

    float eps = max(0.75 * scale, 0.75);
    float2 grad = float2(
        sdNotch(lp + float2(eps, 0.0)) - sdNotch(lp - float2(eps, 0.0)),
        sdNotch(lp + float2(0.0, eps)) - sdNotch(lp - float2(0.0, eps))
    );
    float glen = length(grad);
    float2 nrm = (glen > 1e-4) ? (grad / glen) : float2(0.0, 1.0);

    float top_mask = (is_pill > 0.5) ? 1.0 : max(smoothstep(0.0, 16.0 * scale, lp.y), bubbleSide(lp));
    float drop = bubbleSide(lp);
    float meniscus = saturate(max(-sdf, 0.0) / (lerp(lerp(22.0, 28.0, thick), 9.0, drop) * scale));
    float height = sqrt(max(0.0, 1.0 - (1.0 - meniscus) * (1.0 - meniscus)));
    float rim_f = 1.0 - height;
    float flow = lerp(1.0, saturate(glen / (2.0 * eps)), goo);
    float ear_ease = (ear > 0.5) ? lerp(1.0, max(smoothstep(0.35 * ear, 1.35 * ear, lp.y), drop), abs(nrm.x)) : 1.0;
    flow *= ear_ease;
    float bend = pow(rim_f, 1.85) * top_mask * flow;
    float2 q = p - nrm * bend * lerp(lerp(24.0, 32.0, thick), 7.0, drop) * scale;

    float2 prism = nrm * flow * lerp(3.0, 1.5, drop) * scale * smoothstep(-lerp(6.0, 2.0, drop) * scale, 0.0, sdf);
    float sharp_mix = pow(rim_f, 0.8);
    float3 col = float3(
        lerp(frostAt(q + prism).r, clearAt(q + prism).r, sharp_mix),
        lerp(frostAt(q).g, clearAt(q).g, sharp_mix),
        lerp(frostAt(q - prism).b, clearAt(q - prism).b, sharp_mix)
    );

    col = saturateColor(col, 1.35);
    // Soft luminous glass body lift so the shape floats cleanly instead of looking flat and muddy.
    float glass_lift = 0.035 * (1.0 - saturate(tint_alpha));
    col = lerp(col, float3(1.0, 1.0, 1.0), glass_lift);
    col = lerp(col, float3(0.0, 0.0, 0.0), saturate(tint_alpha));

    // Continuous soft glass rim + inner specular glow driven by backdrop luminance.
    // Pill gets the full rim; notch fades the top edge out cleanly where it meets the screen top.
    float fresnel = smoothstep(-2.0 * scale, -0.5 * scale, sdf) * (1.0 - smoothstep(-0.15 * scale, 0.5 * scale, sdf));
    float3 rim_src = frostAt(p + nrm * 3.0 * scale);
    float rim_lum = dot(rim_src, float3(0.2126, 0.7152, 0.0722));
    float3 rim_col = lerp(float3(1.0, 1.0, 1.0), saturateColor(rim_src, 1.65), 0.35);
    float top_bias = smoothstep(0.2, -0.85, nrm.y);
    float rim_base = lerp(0.22, lerp(0.78, 1.0, top_bias), smoothstep(0.15, 0.85, abs(nrm.y)));
    float rim_top_fade = (is_pill > 0.5) ? 1.0 : max(smoothstep(0.0, 4.0 * scale, lp.y), bubbleSide(lp));
    float rim_on = rim_base * ((nrm.y < 0.0) ? top_mask : rim_top_fade);
    float halo = smoothstep(-lerp(5.5, 3.0, drop) * scale, -0.5 * scale, sdf);
    col = lerp(col, rim_col, halo * halo * (1.0 - fresnel) * (0.03 + 0.02 * top_bias + 0.16 * rim_lum) * rim_on);
    col = lerp(col, rim_col, fresnel * (0.14 + 0.04 * top_bias + 0.52 * rim_lum) * rim_on);

    float4 glass_pm = float4(col * mask, mask);
    if (mask < 0.999) {
        return glass_pm + float4(0.0, 0.0, 0.0, shadowAlpha(lp, sh_top)) * (1.0 - mask);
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
    open_amt: f32,
    blur_dir: [f32; 2],
    reveal: f32,
    bubble: [f32; 4],
    goo: f32,
    thick: f32,
    unused: [f32; 2],
}

const GLASS_REVEAL: Duration = Duration::from_millis(220);
const STEADY_GAP: Duration = Duration::from_millis(50);
const ECHO_WINDOW: Duration = Duration::from_millis(80);
const SETTLE_GAP: Duration = Duration::from_millis(150);
const WCA_EXCLUDED_FROM_DDA: u32 = 24;
const LUMA_PATCH: u32 = 16;
const LUMA_GRID: u32 = 4;
const LUMA_NOTICED: f32 = 0.01;
const RETRY_MS: [u64; 3] = [1200, 3000, 5000];
const ACCESS_LOST_WAIT: Duration = Duration::from_millis(500);

type LumaKey = (u64, (i32, i32, i32, i32));

/// The patch layout copied into the staging texture: patch width and height, columns and rows.
type LumaLayout = (usize, usize, usize, usize);

/// Measures the backdrop's mean luma under one area. The patches are copied into a staging texture and read back a
/// frame or more later, so the render thread never stalls waiting for the GPU (a live wallpaper keeps it busy).
#[derive(Default)]
struct LumaProbe {
    staging: Option<ID3D11Texture2D>,
    asked: Option<(LumaKey, LumaLayout)>,
    known: Option<(LumaKey, f32)>,
}

impl LumaProbe {
    fn value(&self) -> Option<f32> {
        self.known.map(|(_, l)| l)
    }

    fn forget(&mut self) {
        self.asked = None;
        self.known = None;
    }

    /// Queues the copy for `key`; false when that reading is already known or queued, or the area is empty.
    fn ask(&mut self, d3d: &ID3D11Device, ctx: &ID3D11DeviceContext, bg: &ID3D11Texture2D, (bw, bh): (u32, u32), key: LumaKey, (x0, y0, x1, y1): (f32, f32, f32, f32)) -> Result<bool> {
        if self.asked.is_some() || self.known.is_some_and(|(k, _)| k == key) {
            return Ok(false);
        }
        let left = x0.max(0.0) as u32;
        let top = y0.max(0.0) as u32;
        let right = (x1.max(0.0) as u32).min(bw);
        let bottom = (y1.max(0.0) as u32).min(bh);
        if right <= left || bottom <= top {
            return Ok(false);
        }
        if self.staging.is_none() {
            let desc = D3D11_TEXTURE2D_DESC {
                Width: LUMA_PATCH * LUMA_GRID,
                Height: LUMA_PATCH * LUMA_GRID,
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                Usage: D3D11_USAGE_STAGING,
                CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
                ..Default::default()
            };
            let mut tex = None;
            unsafe { d3d.CreateTexture2D(&desc, None, Some(&mut tex))? };
            self.staging = tex;
        }
        let Some(staging) = self.staging.as_ref() else {
            return Ok(false);
        };
        let (cw, ch) = ((right - left) / LUMA_GRID, (bottom - top) / LUMA_GRID);
        let (pw, ph) = (cw.clamp(1, LUMA_PATCH), ch.clamp(1, LUMA_PATCH));
        let (cols, rows) = (if cw == 0 { 1 } else { LUMA_GRID }, if ch == 0 { 1 } else { LUMA_GRID });
        for gy in 0..rows {
            for gx in 0..cols {
                let sx = (left + gx * cw + cw.saturating_sub(pw) / 2).min(right - pw.min(right - left));
                let sy = (top + gy * ch + ch.saturating_sub(ph) / 2).min(bottom - ph.min(bottom - top));
                let patch = D3D11_BOX { left: sx, top: sy, front: 0, right: sx + pw.min(right - left), bottom: sy + ph.min(bottom - top), back: 1 };
                unsafe { ctx.CopySubresourceRegion(staging, 0, gx * LUMA_PATCH, gy * LUMA_PATCH, 0, bg, 0, Some(&patch)) };
            }
        }
        let layout = (pw.min(right - left) as usize, ph.min(bottom - top) as usize, cols as usize, rows as usize);
        self.asked = Some((key, layout));
        Ok(true)
    }

    /// Reads a queued copy back; without `wait` it gives up while the GPU is still busy. True when the reading moved.
    fn collect(&mut self, ctx: &ID3D11DeviceContext, wait: bool) -> bool {
        let (Some((key, (pw, ph, cols, rows))), Some(staging)) = (self.asked, self.staging.as_ref()) else {
            return false;
        };
        let flags = if wait { 0 } else { D3D11_MAP_FLAG_DO_NOT_WAIT.0 as u32 };
        let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
        if unsafe { ctx.Map(staging, 0, D3D11_MAP_READ, flags, Some(&mut mapped)) }.is_err() {
            return false;
        }
        let pitch = mapped.RowPitch as usize;
        let data = unsafe { std::slice::from_raw_parts(mapped.pData as *const u8, pitch * (LUMA_PATCH * LUMA_GRID) as usize) };
        let mut sum = 0.0;
        for gy in 0..rows {
            for gx in 0..cols {
                let start = gy * LUMA_PATCH as usize * pitch + gx * LUMA_PATCH as usize * 4;
                sum += mean_luma(&data[start..], pw, ph, pitch);
            }
        }
        unsafe { ctx.Unmap(staging, 0) };
        let luma = sum / (rows * cols) as f32;
        let moved = self.value().is_none_or(|old| (old - luma).abs() > LUMA_NOTICED);
        self.asked = None;
        self.known = Some((key, luma));
        moved
    }
}

fn area_key((x0, y0, x1, y1): (f32, f32, f32, f32)) -> (i32, i32, i32, i32) {
    ((x0 / 8.0) as i32, (y0 / 8.0) as i32, (x1 / 8.0) as i32, (y1 / 8.0) as i32)
}

fn mean_luma(data: &[u8], w: usize, h: usize, pitch: usize) -> f32 {
    let mut sum = 0.0f32;
    for row in 0..h {
        for px in data[row * pitch..row * pitch + w * 4].chunks_exact(4) {
            sum += 0.0722 * px[0] as f32 + 0.7152 * px[1] as f32 + 0.2126 * px[2] as f32;
        }
    }
    sum / (255.0 * (w * h).max(1) as f32)
}

fn frame_dirty_rects<'a>(dup: &IDXGIOutputDuplication, info: &DXGI_OUTDUPL_FRAME_INFO, buf: &'a mut Vec<RECT>) -> Option<&'a [RECT]> {
    if info.TotalMetadataBufferSize == 0 {
        return None;
    }
    let max_rects = (info.TotalMetadataBufferSize as usize / std::mem::size_of::<RECT>()).max(1);
    if buf.len() < max_rects {
        buf.resize(max_rects, RECT::default());
    }
    let mut req_bytes = 0u32;
    unsafe { dup.GetFrameDirtyRects((buf.len() * std::mem::size_of::<RECT>()) as u32, buf.as_mut_ptr(), &mut req_bytes) }.ok()?;
    let count = req_bytes as usize / std::mem::size_of::<RECT>();
    Some(&buf[..count])
}

fn eased_progress(start: Option<Instant>, span: Duration) -> f32 {
    let t = start.map_or(1.0, |at| (at.elapsed().as_secs_f32() / span.as_secs_f32()).min(1.0));
    t * t * (3.0 - 2.0 * t)
}

#[derive(Clone, Copy)]
pub(super) struct LiquidParams {
    pub hwnd: HWND,
    pub own_window: (i32, i32, i32, i32),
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
    pub open: f32,
    pub bubble: [f32; 4],
    pub goo: f32,
    pub thick: f32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum CaptureStatus {
    Updated,
    Reused,
    Pending,
    Unavailable,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum UnderNotch {
    Skip,
    Show,
    Refresh,
    Hold,
    Keep,
}

/// What to do with a desktop frame that changed pixels only under our own window. Our redraws come back from Desktop
/// Duplication as such a change 16-35 ms later although the window is excluded from it. While the notch redraws
/// steadily the frame is dropped uncopied, as before; a frame that comes long after our last redraw is a real change.
/// A frame soon after a lone redraw may be its echo: it is kept and shown once later, unless that redraw was itself
/// such a settle, and it is shown at once when it brings back a change dropped while the notch was busy.
fn under_notch_frame(steady: bool, echo: bool, missed: bool, settling: bool) -> UnderNotch {
    match (steady, echo, missed, settling) {
        (true, ..) => UnderNotch::Skip,
        (false, false, ..) => UnderNotch::Show,
        (false, true, true, _) => UnderNotch::Refresh,
        (false, true, false, false) => UnderNotch::Hold,
        (false, true, false, true) => UnderNotch::Keep,
    }
}

fn redrawing_steadily(prev_gap: Option<Duration>, since_last: Option<Duration>) -> bool {
    matches!((prev_gap, since_last), (Some(gap), Some(since)) if gap < STEADY_GAP && since < STEADY_GAP)
}

fn settle_redraw_due(pending: bool, steady: bool, since_last: Option<Duration>) -> bool {
    pending && !steady && since_last.is_some_and(|since| since >= SETTLE_GAP)
}

struct OutputDup {
    dup: IDXGIOutputDuplication,
    rect: (i32, i32, i32, i32),
}

fn point_in_rect(cx: i32, cy: i32, r: (i32, i32, i32, i32)) -> bool {
    cx >= r.0 && cx < r.2 && cy >= r.1 && cy < r.3
}

fn output_index_at(rects: &[(i32, i32, i32, i32)], cx: i32, cy: i32) -> Option<usize> {
    rects.iter().position(|r| point_in_rect(cx, cy, *r))
}

fn retry_delay(failures: u8) -> Duration {
    Duration::from_millis(RETRY_MS[(failures as usize).min(RETRY_MS.len() - 1)])
}

fn open_duplication(d3d: &ID3D11Device, cx: i32, cy: i32) -> Result<OutputDup> {
    let adapter = unsafe {
        let own = d3d.cast::<IDXGIDevice>()?.GetAdapter()?;
        let stale = own.GetParent::<IDXGIFactory1>().is_ok_and(|parent| !parent.IsCurrent().as_bool());
        let fresh = || -> Result<IDXGIAdapter> { CreateDXGIFactory1::<IDXGIFactory4>()?.EnumAdapterByLuid(own.GetDesc()?.AdapterLuid) };
        stale.then(fresh).and_then(Result::ok).unwrap_or(own)
    };
    let (mut outputs, mut rects) = (Vec::new(), Vec::new());
    let mut i = 0;
    while let Ok(output) = unsafe { adapter.EnumOutputs(i) } {
        i += 1;
        if let Some(desc) = unsafe { output.GetDesc() }.ok().filter(|d| d.AttachedToDesktop.as_bool()) {
            let rc = desc.DesktopCoordinates;
            outputs.push(output);
            rects.push((rc.left, rc.top, rc.right, rc.bottom));
        }
    }
    let at = output_index_at(&rects, cx, cy).ok_or(DXGI_ERROR_NOT_FOUND)?;
    let dup = unsafe { outputs[at].cast::<IDXGIOutput1>()?.DuplicateOutput(d3d)? };
    Ok(OutputDup { dup, rect: rects[at] })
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
    reveal_start: Option<Instant>,
    blur_a: Option<BlurTarget>,
    blur_b: Option<BlurTarget>,
    blur_size: (u32, u32),
    dup: Option<OutputDup>,
    dup_rect: Option<(i32, i32, i32, i32)>,
    dirty_buf: Vec<RECT>,
    has_frame: bool,
    last_rect: (i32, i32, i32, i32),
    excluded_since: Option<Instant>,
    shown_at: Option<Instant>,
    shown_gap: Option<Duration>,
    missed: bool,
    unshown: bool,
    settling: bool,
    retry_after: Option<Instant>,
    retry_count: u8,
    #[cfg(test)]
    held: bool,
    bubble_luma: LumaProbe,
    body_luma: LumaProbe,
    frame_no: u64,
}

fn compile_shader(entry: &str, target: &str) -> Result<ID3DBlob> {
    compile_hlsl(HLSL_SRC, entry, target)
}

pub(super) fn compile_hlsl(src: &str, entry: &str, target: &str) -> Result<ID3DBlob> {
    let entry_c = std::ffi::CString::new(entry).unwrap();
    let target_c = std::ffi::CString::new(target).unwrap();
    let mut code: Option<ID3DBlob> = None;
    let mut errs: Option<ID3DBlob> = None;
    let res = unsafe {
        D3DCompile(
            src.as_ptr() as _,
            src.len(),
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
            crate::system::log(&format!("HLSL {entry} error: {msg}"));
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
                reveal_start: None,
                blur_a: None,
                blur_b: None,
                blur_size: (0, 0),
                dup: None,
                dup_rect: None,
                dirty_buf: Vec::new(),
                has_frame: false,
                last_rect: (0, 0, 0, 0),
                excluded_since: None,
                shown_at: None,
                shown_gap: None,
                missed: false,
                unshown: false,
                settling: false,
                retry_after: None,
                retry_count: 0,
                #[cfg(test)]
                held: false,
                bubble_luma: LumaProbe::default(),
                body_luma: LumaProbe::default(),
                frame_no: 0,
            })
        }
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

    fn forget_frame(&mut self) {
        self.has_frame = false;
        self.dup_rect = None;
        self.bubble_luma.forget();
        self.body_luma.forget();
    }

    pub(super) fn reset_capture(&mut self) {
        self.forget_frame();
        self.dup = None;
        self.retry_after = None;
        self.retry_count = 0;
        self.last_rect = (0, 0, 0, 0);
        self.reveal_start = None;
        self.missed = false;
        self.unshown = false;
        self.settling = false;
        #[cfg(test)]
        {
            self.held = false;
        }
    }

    pub(super) fn wait_ms(&self, now: Instant, default_ms: u32) -> u32 {
        match self.retry_after {
            Some(at) if self.dup.is_none() && !self.has_frame => (at.saturating_duration_since(now).as_millis() as u32).max(default_ms),
            _ => default_ms,
        }
    }

    fn has_frame_at(&self, cx: i32, cy: i32) -> bool {
        #[cfg(test)]
        if self.held {
            return self.has_frame;
        }
        self.has_frame && self.dup_rect.is_some_and(|r| point_in_rect(cx, cy, r))
    }

    fn ensure_duplication(&mut self, d3d: &ID3D11Device, cx: i32, cy: i32) -> bool {
        if self.dup.as_ref().is_some_and(|d| point_in_rect(cx, cy, d.rect)) {
            return true;
        }
        if self.dup.is_some() || self.dup_rect.is_some_and(|r| !point_in_rect(cx, cy, r)) {
            self.reset_capture();
        }
        if self.retry_after.is_some_and(|t| Instant::now() < t) {
            return false;
        }
        match open_duplication(d3d, cx, cy) {
            Ok(d) => {
                crate::system::log("liquid: desktop duplication ready");
                self.dup_rect = Some(d.rect);
                self.dup = Some(d);
                self.retry_after = None;
                true
            }
            Err(e) => {
                let wait = retry_delay(self.retry_count);
                if (self.retry_count as usize) < RETRY_MS.len() {
                    crate::system::log(&format!("liquid: desktop duplication refused ({:?}), retry in {} ms", e.code(), wait.as_millis()));
                }
                self.forget_frame();
                self.retry_count = self.retry_count.saturating_add(1);
                self.retry_after = Some(Instant::now() + wait);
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

    /// True while the glass is still appearing, so frames must keep coming.
    pub(super) fn transitioning(&self) -> bool {
        eased_progress(self.reveal_start, GLASS_REVEAL) < 1.0
    }

    /// Keeps the notch out of Desktop Duplication only, so screenshots, recordings over Windows.Graphics.Capture
    /// and Remote Desktop still see it; when Windows refuses that, it hides the window from every capture instead.
    fn set_affinity(&mut self, hwnd: HWND, excluded: bool) {
        let mut flag: i32 = excluded.into();
        let dda_only = crate::system::set_composition_attribute(hwnd, WCA_EXCLUDED_FROM_DDA, &mut flag);
        let hidden_everywhere = excluded && !dda_only;
        unsafe {
            let _ = SetWindowDisplayAffinity(hwnd, if hidden_everywhere { WDA_EXCLUDEFROMCAPTURE } else { WDA_NONE });
        }
        crate::system::log(match (excluded, dda_only) {
            (true, true) => "liquid: notch hidden from desktop duplication only",
            (true, false) => "liquid: notch hidden from every capture (duplication-only exclusion refused)",
            (false, _) => "liquid: notch shown to capture again",
        });
        self.excluded_since = excluded.then(Instant::now);
    }

    /// Makes sure the notch is visible to screenshot and recording tools (e.g. after leaving Liquid Glass).
    pub(super) fn restore_affinity(&mut self, hwnd: HWND) {
        if self.excluded_since.is_some() {
            self.set_affinity(hwnd, false);
        }
    }

    fn lose_duplication(&mut self, hwnd: HWND, code: HRESULT) -> CaptureStatus {
        let wait = if code == DXGI_ERROR_ACCESS_LOST {
            ACCESS_LOST_WAIT
        } else {
            let wait = retry_delay(self.retry_count);
            self.retry_count = self.retry_count.saturating_add(1);
            wait
        };
        crate::system::log(&format!("liquid: desktop duplication lost ({code:?}), retry in {} ms", wait.as_millis()));
        self.dup = None;
        self.retry_after = Some(Instant::now() + wait);
        if self.has_frame {
            return CaptureStatus::Reused;
        }
        self.restore_affinity(hwnd);
        CaptureStatus::Unavailable
    }

    /// The window stays hidden from capture while Liquid Glass is on, so every desktop frame is a clean backdrop.
    /// A frame counts when it changed pixels under the canvas outside our own window (our redraws never loop back);
    /// a frame that changed pixels only under the notch is handled by `under_notch_frame`.
    pub(super) fn capture_region(
        &mut self,
        d3d: &ID3D11Device,
        hwnd: HWND,
        own: (i32, i32, i32, i32),
        screen_x: i32,
        screen_y: i32,
        w: i32,
        h: i32,
    ) -> CaptureStatus {
        if w <= 0 || h <= 0 || self.ensure_textures(d3d, w as u32, h as u32).is_err() {
            return CaptureStatus::Unavailable;
        }
        let (cx, cy) = (screen_x + w / 2, screen_y + h / 2);
        if !self.ensure_duplication(d3d, cx, cy) {
            self.restore_affinity(hwnd);
            return if self.has_frame_at(cx, cy) { CaptureStatus::Reused } else { CaptureStatus::Unavailable };
        }
        let cached = if self.has_frame { CaptureStatus::Reused } else { CaptureStatus::Pending };
        if self.excluded_since.is_none() {
            self.set_affinity(hwnd, true);
        }
        let Some(rect) = self.dup.as_ref().map(|d| d.rect) else {
            return cached;
        };
        let (ox, oy) = (screen_x - rect.0, screen_y - rect.1);
        let own = (own.0 - rect.0, own.1 - rect.1, own.0 - rect.0 + own.2, own.1 - rect.1 + own.3);
        let moved = (screen_x, screen_y, w, h) != self.last_rect;
        let mut wanted = !self.has_frame || moved;
        let mut show = false;
        let mut copied = false;
        let now = Instant::now();
        let since_last = self.shown_at.map(|t| now.saturating_duration_since(t));
        let steady = redrawing_steadily(self.shown_gap, since_last);
        let echo = since_last.is_some_and(|since| since < ECHO_WINDOW);
        let mut lost = None;
        let mut dirty = std::mem::take(&mut self.dirty_buf);
        if let (Some(out), Some(bg_tex)) = (&self.dup, &self.bg_tex) {
            loop {
                let mut info = DXGI_OUTDUPL_FRAME_INFO::default();
                let mut res: Option<IDXGIResource> = None;
                if let Err(e) = unsafe { out.dup.AcquireNextFrame(0, &mut info, &mut res) } {
                    if e.code() != DXGI_ERROR_WAIT_TIMEOUT {
                        lost = Some(e.code());
                    }
                    break;
                }
                let mut under_notch = false;
                if info.LastPresentTime != 0 {
                    match frame_dirty_rects(&out.dup, &info, &mut dirty) {
                        Some(rects) => {
                            let near = rects.iter().filter(|rc| rects_intersect(rc, ox, oy, ox + w, oy + h));
                            for rc in near {
                                if rc.left >= own.0 && rc.top >= own.1 && rc.right <= own.2 && rc.bottom <= own.3 {
                                    under_notch = true;
                                } else {
                                    wanted = true;
                                }
                            }
                        }
                        None => wanted = true,
                    }
                }
                let action = if wanted || !under_notch { None } else { Some(under_notch_frame(steady, echo, self.missed, self.settling)) };
                let copy = wanted || action.is_some_and(|a| a != UnderNotch::Skip);
                if action == Some(UnderNotch::Skip) {
                    self.missed = true;
                }
                if copy {
                    if let Some(r) = &res {
                        if Self::copy_region(d3d, r, bg_tex, ox, oy, w, h) {
                            copied = true;
                            match action {
                                Some(UnderNotch::Show) => show = true,
                                Some(UnderNotch::Refresh) => {
                                    show = true;
                                    self.missed = false;
                                    self.unshown = true;
                                }
                                Some(UnderNotch::Hold) => self.unshown = true,
                                _ => {}
                            }
                        }
                    }
                }
                unsafe { let _ = out.dup.ReleaseFrame(); }
            }
        }
        self.dirty_buf = dirty;
        if copied {
            self.frame_no += 1;
            if !self.has_frame {
                self.reveal_start = Some(now);
            }
            self.has_frame = true;
            self.retry_count = 0;
        }
        let kept = lost.map_or(cached, |code| self.lose_duplication(hwnd, code));
        if !copied {
            return kept;
        }
        self.last_rect = (screen_x, screen_y, w, h);
        if wanted || show { CaptureStatus::Updated } else { CaptureStatus::Reused }
    }

    /// True when a change under the notch may not be on screen yet and the notch has been still long enough that a
    /// redraw is not one of a running animation: the redraw shows a held copy, or brings back a dropped one.
    pub(super) fn note_shown(&mut self) {
        let now = Instant::now();
        self.shown_gap = self.shown_at.map(|t| now.saturating_duration_since(t));
        self.shown_at = Some(now);
    }

    pub(super) fn settle_due(&self, now: Instant) -> bool {
        let since_last = self.shown_at.map(|t| now.saturating_duration_since(t));
        settle_redraw_due(self.missed || self.unshown, redrawing_steadily(self.shown_gap, since_last), since_last)
    }

    #[cfg(test)]
    pub(super) fn hold_backdrop(&mut self, d3d: &ID3D11Device, w: u32, h: u32, bgra: &[u8]) -> Result<()> {
        self.ensure_textures(d3d, w, h)?;
        let tex = self.bg_tex.as_ref().ok_or_else(|| windows::core::Error::from(windows::Win32::Foundation::E_FAIL))?;
        unsafe { d3d.GetImmediateContext()?.UpdateSubresource(tex, 0, None, bgra.as_ptr() as _, w * 4, 0) };
        self.has_frame = true;
        self.frame_no += 1;
        self.reveal_start = None;
        self.retry_after = Some(Instant::now() + Duration::from_secs(3600));
        self.held = true;
        Ok(())
    }

    pub(super) fn bubble_luma(&self) -> Option<f32> {
        self.bubble_luma.value()
    }

    pub(super) fn body_luma(&self) -> Option<f32> {
        self.body_luma.value()
    }

    /// Reads the luma of the frames asked for earlier without waiting on the GPU; true when a reading moved enough to redraw.
    pub(super) fn collect_luma(&mut self, d3d: &ID3D11Device) -> bool {
        let Ok(ctx) = (unsafe { d3d.GetImmediateContext() }) else {
            return false;
        };
        let body = self.body_luma.collect(&ctx, false);
        let bubble = self.bubble_luma.collect(&ctx, false);
        body || bubble
    }

    fn probe_luma(&mut self, d3d: &ID3D11Device, bubble: bool, area: (f32, f32, f32, f32)) {
        let key = (self.frame_no, area_key(area));
        let (Some(bg), Ok(ctx)) = (self.bg_tex.clone(), unsafe { d3d.GetImmediateContext() }) else {
            return;
        };
        let probe = if bubble { &mut self.bubble_luma } else { &mut self.body_luma };
        probe.collect(&ctx, false);
        if probe.ask(d3d, &ctx, &bg, self.bg_size, key, area).unwrap_or(false) && probe.value().is_none() {
            probe.collect(&ctx, true);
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
    ) -> Result<Option<f32>> {
        let status = self.capture_region(d3d, p.hwnd, p.own_window, p.screen_x, p.screen_y, p.canvas_w, p.canvas_h);
        if status == CaptureStatus::Unavailable {
            return Ok(None);
        }
        let Some(bg_srv) = self.bg_srv.clone() else {
            return Ok(None);
        };
        if self.has_frame && p.bubble[2] > 0.05 {
            let (bx, by, r) = (p.bubble[0] + p.notch_l, p.bubble[1] + p.notch_gy, p.bubble[2]);
            self.probe_luma(d3d, true, (bx - r, by - r, bx + r, by + r));
        } else {
            self.bubble_luma.forget();
        }
        if self.has_frame {
            self.probe_luma(d3d, false, (p.notch_l, p.notch_gy, p.notch_l + p.notch_w, p.notch_gy + p.notch_h));
        } else {
            self.body_luma.forget();
        }
        let reveal = if self.has_frame { eased_progress(self.reveal_start, GLASS_REVEAL) } else { 0.0 };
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
                open_amt: p.open,
                blur_dir: [0.0, 0.0],
                reveal,
                bubble: p.bubble,
                goo: p.goo,
                thick: p.thick,
                unused: [0.0; 2],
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
                        let src = if pass_i == 0 { &bg_srv } else { &bb.srv };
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
                    &bg_srv
                }
            } else {
                &bg_srv
            };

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
            ctx.PSSetShaderResources(0, Some(&[Some(final_srv.clone()), Some(bg_srv.clone())]));
            ctx.Draw(3, 0);

            ctx.PSSetShaderResources(0, Some(&[None, None]));
            ctx.OMSetRenderTargets(None, None);
        }
        let now = Instant::now();
        self.shown_gap = self.shown_at.map(|t| now.saturating_duration_since(t));
        self.shown_at = Some(now);
        self.settling = std::mem::take(&mut self.unshown);
        Ok(Some(reveal))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_change_under_the_notch_is_never_lost_and_our_own_echo_never_loops() {
        assert_eq!(under_notch_frame(true, true, false, false), UnderNotch::Skip, "while animating: dropped uncopied, as in v1.0.57");
        assert_eq!(under_notch_frame(false, false, true, false), UnderNotch::Show, "long after our last redraw: a real change, shown at once");
        assert_eq!(under_notch_frame(false, true, true, false), UnderNotch::Refresh, "echo of the settle redraw brings back what was dropped");
        assert_eq!(under_notch_frame(false, true, false, false), UnderNotch::Hold, "maybe our echo: kept, shown once later");
        assert_eq!(under_notch_frame(false, true, false, true), UnderNotch::Keep, "echo of that settle redraw: no further redraw");
    }

    #[test]
    fn steady_redraws_mean_an_animation_and_a_settle_waits_for_it_to_end() {
        let ms = Duration::from_millis;
        assert!(redrawing_steadily(Some(ms(7)), Some(ms(20))), "144 Hz animation");
        assert!(!redrawing_steadily(Some(ms(300)), Some(ms(20))), "a lone redraw");
        assert!(!redrawing_steadily(Some(ms(7)), Some(ms(60))), "the animation has ended");
        assert!(!redrawing_steadily(None, None));
        assert!(settle_redraw_due(true, false, Some(SETTLE_GAP)));
        assert!(!settle_redraw_due(true, false, Some(SETTLE_GAP / 2)), "too soon");
        assert!(!settle_redraw_due(true, true, Some(SETTLE_GAP)), "still animating");
        assert!(!settle_redraw_due(false, false, Some(SETTLE_GAP)), "nothing pending");
    }

    use super::*;
    use windows::Win32::Foundation::{E_FAIL, HMODULE};
    use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_WARP;
    use windows::Win32::Graphics::Direct3D11::{D3D11CreateDevice, D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_SDK_VERSION};

    #[test]
    fn backdrop_luma_averages_only_the_measured_pixels_of_each_row() {
        let mut data = vec![0u8; 3 * 8];
        data[..8].copy_from_slice(&[255, 255, 255, 255, 255, 255, 255, 255]);
        data[8..16].copy_from_slice(&[0, 0, 0, 255, 0, 0, 0, 255]);
        data[20] = 255;
        assert!((mean_luma(&data, 2, 2, 12) - 0.5).abs() < 1e-3, "padding past the width is ignored");
        assert!((mean_luma(&[0, 0, 255, 255], 1, 1, 4) - 0.2126).abs() < 1e-3, "bytes are blue, green, red");
    }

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

    #[test]
    fn shader_params_fill_whole_constant_registers() {
        assert_eq!(std::mem::size_of::<ShaderParams>() % 16, 0);
    }

    const MAIN: (i32, i32, i32, i32) = (0, 0, 3840, 2160);
    const SIDE: (i32, i32, i32, i32) = (-2560, 313, 0, 1753);

    #[test]
    fn the_backdrop_comes_from_the_output_under_the_notch_and_never_from_another() {
        let outputs = [MAIN, SIDE];
        assert_eq!(output_index_at(&outputs, 1920, 100), Some(0));
        assert_eq!(output_index_at(&outputs, -1280, 400), Some(1));
        assert_eq!(output_index_at(&outputs, -2560, 313), Some(1), "the top left pixel belongs to it");
        assert_eq!(output_index_at(&outputs, -1, 1752), Some(1), "so does the bottom right one");
        assert_eq!(output_index_at(&outputs, 0, 400), Some(0), "the shared edge belongs to the right one");
        for (x, y) in [(-1280, 312), (-1280, 1753), (-2561, 400), (3840, 10), (10, 2160)] {
            assert_eq!(output_index_at(&outputs, x, y), None, "{x},{y} is on no output");
        }
        assert_eq!(output_index_at(&[MAIN], -1280, 400), None, "another GPU's output is not replaced by the first one");
        assert_eq!(output_index_at(&[], 0, 0), None);
    }

    fn test_pass() -> LiquidPass {
        let mut d3d = None;
        unsafe { D3D11CreateDevice(None, D3D_DRIVER_TYPE_WARP, HMODULE::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT, None, D3D11_SDK_VERSION, Some(&mut d3d), None, None) }.unwrap();
        LiquidPass::new(&d3d.unwrap()).unwrap()
    }

    #[test]
    fn a_refused_capture_is_asked_again_less_and_less_often_and_sleeps_until_then() {
        assert_eq!([0, 1, 2, 3, u8::MAX].map(|n| retry_delay(n).as_millis()), [1200, 3000, 5000, 5000, 5000]);
        let mut pass = test_pass();
        let now = Instant::now();
        assert_eq!(pass.wait_ms(now, 160), 160);
        pass.retry_after = Some(now + Duration::from_millis(3000));
        assert_eq!(pass.wait_ms(now, 160), 3000, "nothing to poll while the plain glass is shown");
        assert_eq!(pass.wait_ms(now + Duration::from_millis(2990), 160), 160);
        pass.has_frame = true;
        assert_eq!(pass.wait_ms(now, 16), 16, "a frame is still shown");
    }

    #[test]
    fn a_frame_is_reused_only_on_its_own_monitor_and_forgotten_on_a_switch() {
        let mut pass = test_pass();
        (pass.has_frame, pass.dup_rect) = (true, Some(MAIN));
        assert!(pass.has_frame_at(1920, 165));
        assert!(!pass.has_frame_at(-1280, 478), "never the other monitor's picture");
        pass.retry_after = Some(Instant::now() + Duration::from_secs(60));
        (pass.retry_count, pass.missed, pass.unshown, pass.settling) = (2, true, true, true);
        pass.reset_capture();
        assert!(!pass.has_frame && pass.dup_rect.is_none() && pass.retry_after.is_none() && pass.retry_count == 0);
        assert!(!pass.missed && !pass.unshown && !pass.settling && pass.reveal_start.is_none());
    }

    #[test]
    fn a_capture_lost_before_the_first_frame_falls_back_to_the_plain_glass() {
        let mut pass = test_pass();
        let left = |pass: &LiquidPass| pass.retry_after.unwrap().saturating_duration_since(Instant::now());
        for (count, wait) in [(1, 1200), (2, 3000), (3, 5000), (4, 5000)] {
            pass.excluded_since = Some(Instant::now());
            assert!(pass.lose_duplication(HWND::default(), E_FAIL) == CaptureStatus::Unavailable);
            assert!(pass.excluded_since.is_none(), "the notch is shown to capture again");
            assert_eq!(pass.retry_count, count);
            assert!(left(&pass) <= Duration::from_millis(wait) && left(&pass) > Duration::from_millis(wait - 200));
        }
        assert!(pass.lose_duplication(HWND::default(), DXGI_ERROR_ACCESS_LOST) == CaptureStatus::Unavailable);
        assert!(left(&pass) <= ACCESS_LOST_WAIT);
        assert_eq!(pass.retry_count, 4, "a display change is not a failure");
        pass.has_frame = true;
        pass.excluded_since = Some(Instant::now());
        assert!(pass.lose_duplication(HWND::default(), DXGI_ERROR_ACCESS_LOST) == CaptureStatus::Reused, "the last frame stays on screen");
        assert!(pass.excluded_since.is_some());
    }

    #[test]
    fn transitions_ease_from_zero_to_one() {
        assert_eq!(eased_progress(None, GLASS_REVEAL), 1.0);
        let fresh = eased_progress(Some(Instant::now()), GLASS_REVEAL);
        assert!(fresh < 0.05, "a transition that just started shows almost nothing: {fresh}");
        let done = eased_progress(Some(Instant::now() - GLASS_REVEAL * 2), GLASS_REVEAL);
        assert_eq!(done, 1.0);
    }
}
