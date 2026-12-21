use super::*;

pub(super) enum HaloCap {
    Disc { r: f32, c: D2D1_COLOR_F },
    Icon { ic: &'static icons::Icon, geoms: Vec<ID2D1PathGeometry>, x: f32, y: f32, size: f32, tint: Option<((f32, f32, f32), (f32, f32, f32))>, a: f32 },
}

pub(super) struct Halo {
    pub(super) at: (f32, f32),
    pub(super) c: (f32, f32, f32),
    pub(super) inner: f32,
    pub(super) outer: f32,
    pub(super) strength: f32,
    pub(super) period: f32,
    pub(super) age: f32,
    pub(super) cap: HaloCap,
}

pub(super) struct HaloShot {
    pub(super) halo: Halo,
    transform: Matrix3x2,
    ink: f32,
    taken: Instant,
}

impl HaloShot {
    fn age_at(&self, now: Instant) -> f32 {
        self.halo.age + now.saturating_duration_since(self.taken).as_secs_f32()
    }
}

pub(super) fn rest_left(shots: &[HaloShot], now: Instant) -> Option<f32> {
    shots.iter().map(|h| anim::ping_rest_left(h.age_at(now), h.halo.period)).min_by(f32::total_cmp)
}

impl Renderer {
    pub(super) fn halo(&self, halo: Halo) -> Result<()> {
        let shot = HaloShot {
            halo,
            transform: unsafe { let mut m = Matrix3x2::default(); self.rt.GetTransform(&mut m); m },
            ink: self.ink_now.get(),
            taken: Instant::now(),
        };
        if self.halo_later.get() {
            self.halos.borrow_mut().push(shot);
            Ok(())
        } else {
            self.paint_halo(&shot, shot.taken)
        }
    }

    fn paint_halo(&self, shot: &HaloShot, now: Instant) -> Result<()> {
        let rt = &self.rt;
        let h = &shot.halo;
        let ink = self.ink_now.replace(shot.ink);
        let base = unsafe { let mut m = Matrix3x2::default(); rt.GetTransform(&mut m); m };
        let painted = (|| -> Result<()> {
            unsafe {
                rt.SetTransform(&shot.transform);
                if let Some((reach, alpha)) = anim::ping_every(shot.age_at(now), h.period) {
                    let r = h.inner + (h.outer - h.inner) * reach;
                    let c = color(h.c.0, h.c.1, h.c.2, alpha * h.strength);
                    rt.FillEllipse(&D2D1_ELLIPSE { point: Vector2 { X: h.at.0, Y: h.at.1 }, radiusX: r, radiusY: r }, &self.brush(c)?);
                }
            }
            self.paint_cap(h)
        })();
        unsafe { rt.SetTransform(&base) };
        self.ink_now.set(ink);
        painted
    }

    fn paint_cap(&self, h: &Halo) -> Result<()> {
        unsafe {
            match &h.cap {
                HaloCap::Disc { r, c } => self.rt.FillEllipse(&D2D1_ELLIPSE { point: Vector2 { X: h.at.0, Y: h.at.1 }, radiusX: *r, radiusY: *r }, &self.brush(*c)?),
                HaloCap::Icon { ic, geoms, x, y, size, tint, a } => self.stroke_icon(ic, geoms, *x, *y, *size, *tint, *a, 9.0)?,
            }
        }
        Ok(())
    }

    fn rings(&self, now: Instant) -> Vec<((f32, f32), f32, D2D1_COLOR_F)> {
        self.halos.borrow().iter().filter_map(|shot| {
            let h = &shot.halo;
            let (reach, alpha) = anim::ping_every(shot.age_at(now), h.period)?;
            let c = glass::inked(color(h.c.0, h.c.1, h.c.2, alpha * h.strength), shot.ink);
            (c.a > 0.0).then(|| (on_device(&shot.transform, h.at), (h.inner + (h.outer - h.inner) * reach) * shot.transform.M11, c))
        }).collect()
    }

    pub(super) fn stroke_icon(&self, ic: &icons::Icon, geoms: &[ID2D1PathGeometry], x: f32, y: f32, size: f32, tint: Option<((f32, f32, f32), (f32, f32, f32))>, a: f32, age: f32) -> Result<()> {
        let rt = &self.rt;
        unsafe {
            let base = { let mut m = Matrix3x2::default(); rt.GetTransform(&mut m); m };
            let view = scaling(size / ic.vb) * translate(x, y);
            let groups = icons::motion(ic.anim, age);
            for (i, (part, geo)) in ic.parts.iter().zip(geoms).enumerate() {
                let g = groups.get(part.g as usize).copied().unwrap_or(icons::Motion::STILL);
                let (ox, oy) = ic.origins.get(part.g as usize).copied().unwrap_or((0.0, 0.0));
                let local = translate(-ox, -oy) * rotation(g.rot) * scaling(g.scale) * translate(ox + g.dx, oy + g.dy);
                let alpha = a * g.alpha * groups.get(part.a as usize).map_or(1.0, |m| m.alpha);
                let c = match tint { Some((first, rest)) => if i == 0 { first } else { rest }, None => (1.0, 1.0, 1.0) };
                rt.SetTransform(&(local * view * base));
                rt.DrawGeometry(geo, &self.brush(color(c.0, c.1, c.2, alpha))?, ic.sw, &self.round);
            }
            rt.SetTransform(&base);
        }
        Ok(())
    }

    #[cfg(test)]
    pub(super) fn halo_taken(&self) -> Option<Instant> {
        self.halos.borrow().iter().map(|h| h.taken).max()
    }

    pub fn halos_live(&self) -> bool {
        self.still.is_some() && !self.halos.borrow().is_empty()
    }

    pub fn halo_wait_ms(&self) -> Option<u32> {
        rest_left(&self.halos.borrow(), Instant::now()).map(|secs| (secs * 1000.0).ceil() as u32)
    }

    fn keep_still(&mut self, back: &ID3D11Texture2D) -> Result<()> {
        unsafe {
            let mut desc = D3D11_TEXTURE2D_DESC::default();
            back.GetDesc(&mut desc);
            let fits = self.still.as_ref().is_some_and(|t| {
                let mut d = D3D11_TEXTURE2D_DESC::default();
                t.GetDesc(&mut d);
                (d.Width, d.Height) == (desc.Width, desc.Height)
            });
            if !fits {
                desc.BindFlags = 0;
                desc.MiscFlags = 0;
                desc.CPUAccessFlags = 0;
                desc.Usage = D3D11_USAGE_DEFAULT;
                let mut tex = None;
                self.d3d.CreateTexture2D(&desc, None, Some(&mut tex))?;
                self.still = tex;
            }
            if let Some(still) = &self.still {
                self.d3d.GetImmediateContext()?.CopyResource(still, back);
            }
        }
        Ok(())
    }

    fn back_buffer(&self) -> Result<(ID3D11Texture2D, (u32, u32))> {
        let surface = self.surface.as_ref().ok_or_else(|| windows::core::Error::from(windows::Win32::Foundation::E_FAIL))?;
        unsafe {
            let back: ID3D11Texture2D = surface.swap.GetBuffer(0)?;
            let mut desc = D3D11_TEXTURE2D_DESC::default();
            back.GetDesc(&mut desc);
            Ok((back, (desc.Width, desc.Height)))
        }
    }

    fn paint_caps(&mut self, bx: (i32, i32, i32, i32)) -> Result<()> {
        if self.halo_pass.is_none() {
            self.halo_pass = Some(halo_pass::HaloPass::new(&self.d3d)?);
        }
        let (w, h) = ((bx.2 - bx.0) as u32, (bx.3 - bx.1) as u32);
        let target = self.halo_pass.as_mut().map(|p| p.cap_target(&self.d3d, &self.ctx, w, h)).transpose()?;
        let Some(target) = target else { return Ok(()) };
        unsafe {
            let back = self.ctx.GetTarget()?;
            self.ctx.SetTarget(&target);
            self.rt.BeginDraw();
            self.rt.Clear(Some(&color(0.0, 0.0, 0.0, 0.0)));
            let shift = Matrix3x2::translation(-bx.0 as f32, -bx.1 as f32);
            let mut painted = Ok(());
            for shot in self.halos.borrow().iter() {
                let ink = self.ink_now.replace(shot.ink);
                self.rt.SetTransform(&(shot.transform * shift));
                painted = painted.and(self.paint_cap(&shot.halo));
                self.ink_now.set(ink);
            }
            self.rt.SetTransform(&Matrix3x2::identity());
            let ended = self.rt.EndDraw(None, None);
            self.ctx.SetTarget(&back);
            painted?;
            ended?;
        }
        Ok(())
    }

    fn paint_rings(&self, back: &ID3D11Texture2D, size: (u32, u32), now: Instant) -> Result<()> {
        let Some(pass) = &self.halo_pass else { return Ok(()) };
        pass.draw(&self.d3d, back, size, &halo_pass::RingParams::new(&self.rings(now), self.halo_box))
    }

    pub(super) fn finish_halos(&mut self) -> Result<bool> {
        if self.halos.borrow().is_empty() {
            self.still = None;
            return Ok(false);
        }
        let (back, size) = self.back_buffer()?;
        let bx = halo_box(&self.halos.borrow(), size);
        let Some(bx) = bx else {
            self.halos.borrow_mut().clear();
            self.still = None;
            return Ok(false);
        };
        self.keep_still(&back)?;
        self.halo_box = bx;
        self.paint_caps(bx)?;
        let now = self.halos.borrow().iter().map(|h| h.taken).max().unwrap_or_else(Instant::now);
        self.halo_lit = rest_left(&self.halos.borrow(), now) == Some(0.0);
        self.paint_rings(&back, size, now)?;
        Ok(true)
    }

    pub fn halo_frame(&mut self) -> Result<bool> {
        self.halo_frame_at(Instant::now())
    }

    pub(super) fn halo_frame_at(&mut self, now: Instant) -> Result<bool> {
        let Some(still) = self.still.clone() else { return Ok(false) };
        if self.halos.borrow().is_empty() || self.halo_pass.is_none() {
            return Ok(false);
        }
        let lit = rest_left(&self.halos.borrow(), now) == Some(0.0);
        if !lit && !self.halo_lit {
            return Ok(true);
        }
        self.halo_lit = lit;
        let (back, size) = self.back_buffer()?;
        unsafe { self.d3d.GetImmediateContext()?.CopyResource(&back, &still) };
        self.paint_rings(&back, size, now)?;
        #[cfg(test)]
        if self.grab {
            self.grab_frame()?;
        }
        let sync = if cfg!(test) { 0 } else { 1 };
        let shown = unsafe { self.surface.as_ref().map(|s| s.swap.Present(sync, DXGI_PRESENT(0))) };
        if let Some(shown) = shown {
            if shown == DXGI_ERROR_DEVICE_REMOVED || shown == DXGI_ERROR_DEVICE_RESET {
                self.lose_device(&format!("Present returned {shown:?}"))?;
                return Ok(false);
            }
            shown.ok()?;
        }
        if let Some(pass) = self.liquid.as_mut() {
            pass.note_shown();
        }
        Ok(true)
    }
}

fn on_device(m: &Matrix3x2, (x, y): (f32, f32)) -> (f32, f32) {
    (x * m.M11 + y * m.M21 + m.M31, x * m.M12 + y * m.M22 + m.M32)
}

fn halo_box(shots: &[HaloShot], (bw, bh): (u32, u32)) -> Option<(i32, i32, i32, i32)> {
    let mut bx: Option<(f32, f32, f32, f32)> = None;
    for shot in shots {
        let h = &shot.halo;
        let (cx, cy) = on_device(&shot.transform, h.at);
        let mut reach = h.outer.max(h.inner);
        if let HaloCap::Icon { x, y, size, .. } = &h.cap {
            let (ix, iy) = on_device(&shot.transform, (*x, *y));
            reach = reach.max((ix - cx).abs().max((iy - cy).abs()) + size);
        }
        let r = reach * shot.transform.M11.abs() + 2.0;
        let one = (cx - r, cy - r, cx + r, cy + r);
        bx = Some(bx.map_or(one, |b| (b.0.min(one.0), b.1.min(one.1), b.2.max(one.2), b.3.max(one.3))));
    }
    let (l, t, r, b) = bx?;
    let clamped = ((l.floor() as i32).max(0), (t.floor() as i32).max(0), (r.ceil() as i32).min(bw as i32), (b.ceil() as i32).min(bh as i32));
    (clamped.2 > clamped.0 && clamped.3 > clamped.1).then_some(clamped)
}
