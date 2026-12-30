use super::*;

const HALO_VS_BYTECODE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/halo_vs.cso"));
const HALO_PS_BYTECODE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/halo_ps_main.cso"));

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
        unsafe {
            let mut vs = None;
            d3d.CreateVertexShader(HALO_VS_BYTECODE, None, Some(&mut vs))?;
            let mut ps = None;
            d3d.CreatePixelShader(HALO_PS_BYTECODE, None, Some(&mut ps))?;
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
                BlendEnable: false.into(),
                RenderTargetWriteMask: D3D11_COLOR_WRITE_ENABLE_ALL.0 as u8,
                ..Default::default()
            };
            let mut blend = None;
            d3d.CreateBlendState(&blend_desc, Some(&mut blend))?;
            let rast_desc = D3D11_RASTERIZER_DESC {
                FillMode: D3D11_FILL_SOLID,
                CullMode: D3D11_CULL_NONE,
                DepthClipEnable: false.into(),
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
            ctx.RSSetState(&self.raster);
            ctx.RSSetViewports(Some(&[viewport]));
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
        }
        Ok(())
    }
}
