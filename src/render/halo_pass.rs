use super::*;

const HALO_HLSL: &str = r#"
Texture2D capTex : register(t0);

cbuffer Halo : register(b0) {
    float4 disc[4];
    float4 tint[4];
    float4 box;
    float count;
    float3 pad;
};

float4 vs_main(uint id : SV_VertexID) : SV_POSITION {
    float2 uv = float2((id << 1) & 2, id & 2);
    return float4(uv * float2(2.0, -2.0) + float2(-1.0, 1.0), 0.0, 1.0);
}

float4 ps_main(float4 pos : SV_POSITION) : SV_TARGET {
    float4 c = float4(0.0, 0.0, 0.0, 0.0);
    for (int i = 0; i < 4; i++) {
        if (i < (int)count) {
            float cover = saturate(disc[i].z - distance(pos.xy, disc[i].xy) + 0.5);
            float4 s = tint[i] * cover;
            c = s + c * (1.0 - s.a);
        }
    }
    float4 cap = capTex.Load(int3(int2(pos.xy - box.xy), 0));
    return cap + c * (1.0 - cap.a);
}
"#;

pub(super) const MAX_RINGS: usize = 4;

#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub(super) struct RingParams {
    pub(super) disc: [[f32; 4]; MAX_RINGS],
    pub(super) tint: [[f32; 4]; MAX_RINGS],
    pub(super) bx: [f32; 4],
    pub(super) count: f32,
    pad: [f32; 3],
}

impl RingParams {
    pub(super) fn new(rings: &[((f32, f32), f32, D2D1_COLOR_F)], bx: (i32, i32, i32, i32)) -> Self {
        let mut p = RingParams { bx: [bx.0 as f32, bx.1 as f32, (bx.2 - bx.0) as f32, (bx.3 - bx.1) as f32], ..Default::default() };
        for (i, ((x, y), r, c)) in rings.iter().take(MAX_RINGS).enumerate() {
            p.disc[i] = [*x, *y, *r, 0.0];
            p.tint[i] = [c.r * c.a, c.g * c.a, c.b * c.a, c.a];
            p.count += 1.0;
        }
        p
    }
}

struct Cap {
    _tex: ID3D11Texture2D,
    srv: ID3D11ShaderResourceView,
    bitmap: ID2D1Bitmap1,
    size: (u32, u32),
}

pub(super) struct HaloPass {
    vs: ID3D11VertexShader,
    ps: ID3D11PixelShader,
    cbuf: ID3D11Buffer,
    blend: ID3D11BlendState,
    raster: ID3D11RasterizerState,
    cap: Option<Cap>,
    target: std::cell::RefCell<Option<(ID3D11Texture2D, ID3D11RenderTargetView)>>,
}

impl HaloPass {
    pub(super) fn new(d3d: &ID3D11Device) -> Result<Self> {
        let fail = || windows::core::Error::from(windows::Win32::Foundation::E_FAIL);
        let vs_blob = liquid::compile_hlsl(HALO_HLSL, "vs_main", "vs_4_0")?;
        let ps_blob = liquid::compile_hlsl(HALO_HLSL, "ps_main", "ps_4_0")?;
        unsafe {
            let bytes = |b: &windows::Win32::Graphics::Direct3D::ID3DBlob| std::slice::from_raw_parts(b.GetBufferPointer() as *const u8, b.GetBufferSize());
            let mut vs = None;
            d3d.CreateVertexShader(bytes(&vs_blob), None, Some(&mut vs))?;
            let mut ps = None;
            d3d.CreatePixelShader(bytes(&ps_blob), None, Some(&mut ps))?;
            let cbuf_desc = D3D11_BUFFER_DESC {
                ByteWidth: std::mem::size_of::<RingParams>() as u32,
                Usage: D3D11_USAGE_DEFAULT,
                BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32,
                ..Default::default()
            };
            let mut cbuf = None;
            d3d.CreateBuffer(&cbuf_desc, None, Some(&mut cbuf))?;
            let mut blend_desc = D3D11_BLEND_DESC::default();
            blend_desc.RenderTarget[0] = D3D11_RENDER_TARGET_BLEND_DESC {
                BlendEnable: true.into(),
                SrcBlend: D3D11_BLEND_ONE,
                DestBlend: D3D11_BLEND_INV_SRC_ALPHA,
                BlendOp: D3D11_BLEND_OP_ADD,
                SrcBlendAlpha: D3D11_BLEND_ONE,
                DestBlendAlpha: D3D11_BLEND_INV_SRC_ALPHA,
                BlendOpAlpha: D3D11_BLEND_OP_ADD,
                RenderTargetWriteMask: D3D11_COLOR_WRITE_ENABLE_ALL.0 as u8,
            };
            let mut blend = None;
            d3d.CreateBlendState(&blend_desc, Some(&mut blend))?;
            let rast_desc = D3D11_RASTERIZER_DESC {
                FillMode: D3D11_FILL_SOLID,
                CullMode: D3D11_CULL_NONE,
                DepthClipEnable: false.into(),
                ScissorEnable: true.into(),
                ..Default::default()
            };
            let mut raster = None;
            d3d.CreateRasterizerState(&rast_desc, Some(&mut raster))?;
            Ok(HaloPass {
                vs: vs.ok_or_else(fail)?,
                ps: ps.ok_or_else(fail)?,
                cbuf: cbuf.ok_or_else(fail)?,
                blend: blend.ok_or_else(fail)?,
                raster: raster.ok_or_else(fail)?,
                cap: None,
                target: std::cell::RefCell::new(None),
            })
        }
    }

    pub(super) fn cap_target(&mut self, d3d: &ID3D11Device, ctx: &ID2D1DeviceContext, w: u32, h: u32) -> Result<ID2D1Bitmap1> {
        if let Some(cap) = self.cap.as_ref().filter(|c| c.size == (w, h)) {
            return Ok(cap.bitmap.clone());
        }
        self.cap = None;
        let fail = || windows::core::Error::from(windows::Win32::Foundation::E_FAIL);
        unsafe {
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
            let mut tex = None;
            d3d.CreateTexture2D(&desc, None, Some(&mut tex))?;
            let tex = tex.ok_or_else(fail)?;
            let mut srv = None;
            d3d.CreateShaderResourceView(&tex, None, Some(&mut srv))?;
            let props = D2D1_BITMAP_PROPERTIES1 {
                pixelFormat: PIXELS,
                dpiX: 96.0,
                dpiY: 96.0,
                bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
                ..Default::default()
            };
            let bitmap = ctx.CreateBitmapFromDxgiSurface(&tex.cast::<IDXGISurface>()?, Some(&props))?;
            self.cap = Some(Cap { _tex: tex, srv: srv.ok_or_else(fail)?, bitmap: bitmap.clone(), size: (w, h) });
            Ok(bitmap)
        }
    }

    pub(super) fn draw(&self, d3d: &ID3D11Device, back: &ID3D11Texture2D, (bw, bh): (u32, u32), p: &RingParams) -> Result<()> {
        let Some(cap) = &self.cap else { return Ok(()) };
        unsafe {
            let ctx = d3d.GetImmediateContext()?;
            ctx.UpdateSubresource(&self.cbuf, 0, None, p as *const RingParams as *const _, 0, 0);
            let rtv = {
                let mut kept = self.target.borrow_mut();
                match kept.as_ref() {
                    Some((tex, view)) if tex == back => view.clone(),
                    _ => {
                        let mut view = None;
                        d3d.CreateRenderTargetView(back, None, Some(&mut view))?;
                        let view = view.ok_or_else(|| windows::core::Error::from(windows::Win32::Foundation::E_FAIL))?;
                        *kept = Some((back.clone(), view.clone()));
                        view
                    }
                }
            };
            let viewport = D3D11_VIEWPORT { TopLeftX: 0.0, TopLeftY: 0.0, Width: bw as f32, Height: bh as f32, MinDepth: 0.0, MaxDepth: 1.0 };
            let scissor = RECT { left: p.bx[0] as i32, top: p.bx[1] as i32, right: (p.bx[0] + p.bx[2]) as i32, bottom: (p.bx[1] + p.bx[3]) as i32 };
            ctx.RSSetState(&self.raster);
            ctx.RSSetViewports(Some(&[viewport]));
            ctx.RSSetScissorRects(Some(&[scissor]));
            ctx.OMSetBlendState(&self.blend, None, 0xFFFFFFFF);
            ctx.OMSetRenderTargets(Some(&[Some(rtv)]), None);
            ctx.IASetPrimitiveTopology(windows::Win32::Graphics::Direct3D::D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            ctx.IASetInputLayout(None);
            ctx.VSSetShader(&self.vs, None);
            ctx.PSSetShader(&self.ps, None);
            ctx.PSSetConstantBuffers(0, Some(&[Some(self.cbuf.clone())]));
            ctx.PSSetShaderResources(0, Some(&[Some(cap.srv.clone())]));
            ctx.Draw(3, 0);
            ctx.PSSetShaderResources(0, Some(&[None]));
            ctx.OMSetRenderTargets(None, None);
            ctx.RSSetScissorRects(None);
        }
        Ok(())
    }
}
