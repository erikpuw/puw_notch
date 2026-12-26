use super::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum BubbleKind {
    Focus,
    Drink,
    Stand,
    Task(Option<f32>, &'static str),
    LocalSend(f32),
}

impl BubbleKind {
    pub fn same_slot(self, other: BubbleKind) -> bool {
        std::mem::discriminant(&self) == std::mem::discriminant(&other)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Bubble {
    pub kind: BubbleKind,
    pub t: f32,
    pub size: f32,
    pub age: f32,
}

const PILL_RADIUS: f32 = 15.0;
const PILL_GAP: f32 = 6.0;
const EARS_RADIUS: f32 = 14.0;
const EARS_GAP: f32 = 8.0;
const EARS_CENTRE_Y: f32 = 16.0;
const EARS_TOP: f32 = 2.0;
const INSIDE: f32 = 0.8;
const EARS_CORNER: f32 = 14.0;
pub(super) const GOO_REACH: f32 = 4.5;
const GOO_SPREAD: f32 = 0.5;
const GOO_HANDLE: f32 = 2.4;
const RING_INSET: f32 = 5.0;
const RING_W: f32 = 2.2;
pub(super) const SPIN_TURN_S: f32 = 1.0;

pub(super) fn bubble_shape(pill: bool, right: f32, nh: f32, s: f32, b: &Bubble) -> Option<(f32, f32, f32, f32)> {
    let (radius, gap) = if pill { (PILL_RADIUS, PILL_GAP) } else { (EARS_RADIUS, EARS_GAP) };
    let rad = radius * s * b.size.max(0.0);
    let rad = if pill { rad } else { rad.min((EARS_CENTRE_Y - EARS_TOP) * s) };
    if rad < 0.4 * s {
        return None;
    }
    let start = right - radius * INSIDE * s;
    let end = right + (gap + radius) * s;
    let y = if pill { nh / 2.0 } else { EARS_CENTRE_Y * s };
    Some((start + (end - start) * b.t.clamp(0.0, 1.0), y, rad, rad))
}

fn body_end(pill: bool, right: f32, nh: f32, s: f32) -> (f32, f32, f32) {
    if pill {
        (right - nh / 2.0, nh / 2.0, nh / 2.0)
    } else {
        (right - EARS_CORNER * s, nh - EARS_CORNER * s, EARS_CORNER * s)
    }
}

fn toward(x: f32, y: f32, r: f32, a: f32) -> (f32, f32) {
    (x + r * a.cos(), y + r * a.sin())
}

fn goo_gap(pill: bool, right: f32, nh: f32, s: f32, (x2, y2): (f32, f32)) -> f32 {
    let (x1, y1, r1) = body_end(pill, right, nh, s);
    let radius = if pill { PILL_RADIUS } else { EARS_RADIUS } * s;
    ((x2 - x1).powi(2) + (y2 - y1).powi(2)).sqrt() - r1 - radius
}

pub(super) fn goo_hold(pill: bool, right: f32, nh: f32, s: f32, (x, y, ..): (f32, f32, f32, f32)) -> f32 {
    (1.0 - goo_gap(pill, right, nh, s, (x, y)).max(0.0) / (GOO_REACH * s)).max(0.0)
}

pub(super) fn goo_bridge(pill: bool, right: f32, nh: f32, s: f32, (x2, y2, r2, _): (f32, f32, f32, f32)) -> Option<[(f32, f32); 8]> {
    let (x1, y1, r1) = body_end(pill, right, nh, s);
    let d = ((x2 - x1).powi(2) + (y2 - y1).powi(2)).sqrt();
    let hold = goo_hold(pill, right, nh, s, (x2, y2, r2, r2));
    if hold <= 0.0 || d <= (r1 - r2).abs() || r2 <= 0.0 {
        return None;
    }
    let v = GOO_SPREAD * hold;
    let touching = d < r1 + r2;
    let u1 = if touching { ((r1 * r1 + d * d - r2 * r2) / (2.0 * r1 * d)).clamp(-1.0, 1.0).acos() } else { 0.0 };
    let u2 = if touching { ((r2 * r2 + d * d - r1 * r1) / (2.0 * r2 * d)).clamp(-1.0, 1.0).acos() } else { 0.0 };
    let between = (y2 - y1).atan2(x2 - x1);
    let spread = ((r1 - r2) / d).clamp(-1.0, 1.0).acos();
    let pi = std::f32::consts::PI;
    let a1 = between + u1 + (spread - u1) * v;
    let a2 = between - u1 - (spread - u1) * v;
    let a3 = between + pi - u2 - (pi - u2 - spread) * v;
    let a4 = between - pi + u2 + (pi - u2 - spread) * v;
    let (p1, p2) = (toward(x1, y1, r1, a1), toward(x1, y1, r1, a2));
    let (p3, p4) = (toward(x2, y2, r2, a3), toward(x2, y2, r2, a4));
    let reach13 = ((p3.0 - p1.0).powi(2) + (p3.1 - p1.1).powi(2)).sqrt() / (r1 + r2);
    let handle = (v * GOO_HANDLE).min(reach13) * (d * 2.0 / (r1 + r2)).min(1.0);
    let half = pi / 2.0;
    let h1 = toward(p1.0, p1.1, r1 * handle, a1 - half);
    let h2 = toward(p2.0, p2.1, r1 * handle, a2 + half);
    let h3 = toward(p3.0, p3.1, r2 * handle, a3 + half);
    let h4 = toward(p4.0, p4.1, r2 * handle, a4 - half);
    Some([p1, h1, h3, p3, p4, h4, h2, p2])
}

impl Renderer {
    fn union_with(&self, a: &ID2D1PathGeometry, b: &ID2D1Geometry) -> Result<ID2D1PathGeometry> {
        unsafe {
            let out = self.factory.CreatePathGeometry()?;
            let sink = out.Open()?;
            a.CombineWithGeometry(b, D2D1_COMBINE_MODE_UNION, None, 0.25, &sink)?;
            sink.Close()?;
            Ok(out)
        }
    }

    pub(super) fn with_bubble(&self, shape: &ID2D1PathGeometry, (x, y, rx, ry): (f32, f32, f32, f32), bridge: Option<[(f32, f32); 8]>) -> Result<ID2D1PathGeometry> {
        unsafe {
            let ellipse = self.factory.CreateEllipseGeometry(&D2D1_ELLIPSE { point: Vector2 { X: x, Y: y }, radiusX: rx, radiusY: ry })?;
            let shape = self.union_with(shape, &ellipse.cast()?)?;
            let Some([p1, h1, h3, p3, p4, h4, h2, p2]) = bridge else {
                return Ok(shape);
            };
            let p = |(x, y): (f32, f32)| Vector2 { X: x, Y: y };
            let neck = self.factory.CreatePathGeometry()?;
            let sink = neck.Open()?;
            sink.BeginFigure(p(p1), D2D1_FIGURE_BEGIN_FILLED);
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(h1), point2: p(h3), point3: p(p3) });
            sink.AddLine(p(p4));
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(h4), point2: p(h2), point3: p(p2) });
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
            sink.Close()?;
            self.union_with(&shape, &neck.cast()?)
        }
    }

    pub(super) fn draw_bubble(&self, c: &Ctx, b: Bubble, (x, y, rx, ry): (f32, f32, f32, f32)) -> Result<bool> {
        let rad = rx.min(ry);
        let a = ((b.t - 0.75) / 0.25).clamp(0.0, 1.0);
        if a <= 0.0 {
            return Ok(false);
        }
        let s = c.s;
        let rt = &self.rt;
        let ring_d = 2.0 * (rad - RING_INSET * s) + RING_W * s;
        let figure = |label: &str| -> Result<()> {
            let base = unsafe { let mut m = Matrix3x2::default(); rt.GetTransform(&mut m); m };
            unsafe { rt.SetTransform(&(translate(-x, -y) * scaling(0.85) * translate(x, y) * base)) };
            (c.text)(label, F_LABEL, rect(x - rad, y - 9.0 * s, x + rad, y + 9.0 * s), DWRITE_TEXT_ALIGNMENT_CENTER, grey(1.0, a))?;
            unsafe { rt.SetTransform(&base) };
            Ok(())
        };
        let mut busy = false;
        match b.kind {
            BubbleKind::Focus => {
                let now = std::time::Instant::now();
                let hue = if c.v.focus.kind() == focus::Kind::Focus { CORAL } else { GREEN };
                self.bubble_ring((x, y), ring_d, RING_W * s, c.v.focus.fill(c.v.focus.seg, now), hue, color(hue.0, hue.1, hue.2, 0.25 * a), a, None)?;
                figure(&c.v.focus.remaining(now).as_secs().div_ceil(60).to_string())?;
            }
            BubbleKind::Drink => {
                busy = b.age < anim::ICON_MOTION_S;
                let size = 15.0 * s;
                let hop = icons::drop_motion(b.age).dy * (size / 24.0);
                let g = self.water_drop(x, y + hop, size)?;
                unsafe { rt.FillGeometry(&g, &self.brush(color(BLUE.0, BLUE.1, BLUE.2, a))?, None) };
            }
            BubbleKind::Stand => {
                (c.text)(ICON_WALK, F_ICON, rect(x - rad, y - rad, x + rad, y + rad), DWRITE_TEXT_ALIGNMENT_CENTER, color(ORANGE.0, ORANGE.1, ORANGE.2, a))?;
            }
            BubbleKind::Task(Some(p), glyph) => {
                self.bubble_ring((x, y), ring_d, RING_W * s, p, BLUE, color(BLUE.0, BLUE.1, BLUE.2, 0.25 * a), a, None)?;
                (c.text)(glyph, F_SMALL_ICON, rect(x - rad, y - rad, x + rad, y + rad), DWRITE_TEXT_ALIGNMENT_CENTER, grey(1.0, a))?;
            }
            BubbleKind::Task(None, glyph) => {
                (c.text)(glyph, F_SMALL_ICON, rect(x - rad, y - rad, x + rad, y + rad), DWRITE_TEXT_ALIGNMENT_CENTER, grey(1.0, a))?;
                busy = self.bubble_ring((x, y), ring_d, RING_W * s, 0.28, BLUE, color(BLUE.0, BLUE.1, BLUE.2, 0.25 * a), a, Some(b.age))?;
            }
            BubbleKind::LocalSend(p) => {
                self.bubble_ring((x, y), ring_d, RING_W * s, p, GREEN, color(GREEN.0, GREEN.1, GREEN.2, 0.25 * a), a, None)?;
                (c.text)("\u{E72D}", F_SMALL_ICON, rect(x - rad, y - rad, x + rad, y + rad), DWRITE_TEXT_ALIGNMENT_CENTER, grey(1.0, a))?;
            }
        }
        Ok(busy)
    }

    fn bubble_ring(&self, at: (f32, f32), d: f32, width: f32, fraction: f32, accent: (f32, f32, f32), track: D2D1_COLOR_F, a: f32, spin_age: Option<f32>) -> Result<bool> {
        let rt = &self.rt;
        let transform = unsafe { let mut m = Matrix3x2::default(); rt.GetTransform(&mut m); m };
        if self.ring_later.get() && a >= 1.0 {
            *self.ring.borrow_mut() = Some(RingShot { at, d, width, fraction, accent, track, a, spin: spin_age.is_some(), transform, ink: self.ink_now.get() });
            return Ok(false);
        }
        if let Some(age) = spin_age {
            let turn = (age / SPIN_TURN_S).fract() * 360.0;
            unsafe { rt.SetTransform(&(translate(-at.0, -at.1) * rotation(turn) * translate(at.0, at.1) * transform)) };
        }
        let drawn = self.draw_ring_on(at, d, width, fraction, accent, track, a);
        unsafe { rt.SetTransform(&transform) };
        drawn.map(|_| spin_age.is_some())
    }

    fn paint_ring_layer(&mut self) -> Result<Option<IDXGISwapChain1>> {
        let Some(shot) = *self.ring.borrow() else { return Ok(None) };
        let m = shot.transform;
        let (cx, cy) = (shot.at.0 * m.M11 + shot.at.1 * m.M21 + m.M31, shot.at.0 * m.M12 + shot.at.1 * m.M22 + m.M32);
        let reach = (shot.d / 2.0 + 2.0) * m.M11.abs();
        let bx = (((cx - reach).floor() as i32).max(0), ((cy - reach).floor() as i32).max(0), (cx + reach).ceil() as i32, (cy + reach).ceil() as i32);
        let surface = self.surface.as_mut().ok_or_else(|| windows::core::Error::from(windows::Win32::Foundation::E_FAIL))?;
        let swap = surface.top_swap(Top::Ring, &self.d3d, bx)?;
        unsafe {
            let buffer: IDXGISurface = swap.GetBuffer(0)?;
            let props = D2D1_BITMAP_PROPERTIES1 {
                pixelFormat: PIXELS,
                dpiX: 96.0,
                dpiY: 96.0,
                bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
                ..Default::default()
            };
            let target = self.ctx.CreateBitmapFromDxgiSurface(&buffer, Some(&props))?;
            let page = self.ctx.GetTarget()?;
            self.ctx.SetTarget(&target);
            self.rt.BeginDraw();
            self.rt.Clear(Some(&color(0.0, 0.0, 0.0, 0.0)));
            let ink = self.ink_now.replace(shot.ink);
            self.rt.SetTransform(&(m * Matrix3x2::translation(-bx.0 as f32, -bx.1 as f32)));
            let drawn = self.draw_ring_on(shot.at, shot.d, shot.width, shot.fraction, shot.accent, shot.track, shot.a);
            self.rt.SetTransform(&Matrix3x2::identity());
            self.ink_now.set(ink);
            let ended = self.rt.EndDraw(None, None);
            self.ctx.SetTarget(&page);
            drawn?;
            ended?;
        }
        let centre = shot.spin.then(|| (cx - bx.0 as f32, cy - bx.1 as f32));
        if let Some(surface) = self.surface.as_mut() {
            surface.spin_top(Top::Ring, centre)?;
        }
        Ok(Some(swap))
    }

    pub(super) fn finish_ring(&mut self) -> Result<Option<IDXGISwapChain1>> {
        let shown = self.paint_ring_layer()?;
        if shown.is_none() {
            if let Some(surface) = self.surface.as_mut() {
                surface.drop_top(Top::Ring);
            }
        }
        Ok(shown)
    }

    pub fn ring_live(&self) -> bool {
        self.ring.borrow().is_some() && self.surface.as_ref().is_some_and(|s| s.ring_layer.is_some())
    }

    pub fn ring_frame(&mut self, fraction: f32) -> Result<bool> {
        if !self.ring_live() {
            return Ok(false);
        }
        if let Some(shot) = self.ring.borrow_mut().as_mut() {
            shot.fraction = fraction;
        }
        let Some(swap) = self.paint_ring_layer()? else { return Ok(false) };
        #[cfg(test)]
        if self.grab {
            self.grab_frame()?;
        }
        let shown = unsafe { swap.Present(0, DXGI_PRESENT(0)) };
        if shown == DXGI_ERROR_DEVICE_REMOVED || shown == DXGI_ERROR_DEVICE_RESET {
            self.lose_device(&format!("ring Present returned {shown:?}"))?;
            return Ok(false);
        }
        shown.ok()?;
        Ok(true)
    }
}

#[derive(Clone, Copy)]
pub(super) struct RingShot {
    at: (f32, f32),
    d: f32,
    width: f32,
    fraction: f32,
    accent: (f32, f32, f32),
    track: D2D1_COLOR_F,
    a: f32,
    spin: bool,
    transform: Matrix3x2,
    ink: f32,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(t: f32, size: f32) -> Bubble {
        Bubble { kind: BubbleKind::Focus, t, size, age: 0.0 }
    }

    #[test]
    fn at_rest_the_bubble_is_round_beside_the_notch_at_its_middle() {
        assert!(bubble_shape(true, 300.0, 30.0, 1.0, &at(0.0, 0.0)).is_none(), "nothing shows while it is in");
        assert_eq!(bubble_shape(true, 300.0, 30.0, 1.0, &at(1.0, 1.0)), Some((321.0, 15.0, 15.0, 15.0)), "pill: 6 px away, 30 px wide");
        assert_eq!(bubble_shape(false, 300.0, 30.0, 1.0, &at(1.0, 1.0)), Some((322.0, 16.0, 14.0, 14.0)), "ears: 8 px away, bottom level with the notch");
    }

    #[test]
    fn it_starts_inside_the_body_at_its_middle_and_stays_round() {
        for pill in [true, false] {
            let (x, y, rx, ry) = bubble_shape(pill, 300.0, 30.0, 1.0, &at(0.0, 0.75)).unwrap();
            assert!(x + rx < 302.0, "pill {pill}: it is hidden in the body at first, right side at {}", x + rx);
            assert_eq!(rx, ry, "always round");
            let (_, y_out, ..) = bubble_shape(pill, 300.0, 30.0, 1.0, &at(0.9, 0.75)).unwrap();
            assert_eq!(y, y_out, "it keeps the height of the middle");
        }
    }

    #[test]
    fn popping_past_its_size_on_ears_it_stays_under_the_screen_edge() {
        let (_, y, _, ry) = bubble_shape(false, 300.0, 30.0, 1.0, &at(1.0, 1.2)).unwrap();
        assert!(y - ry >= 2.0 - 1e-4, "top {}", y - ry);
        let (_, _, r, _) = bubble_shape(true, 300.0, 30.0, 1.0, &at(1.0, 1.2)).unwrap();
        assert!((r - 18.0).abs() < 1e-3, "the pill bubble pops freely: {r}");
    }

    #[test]
    fn goo_bridge_holds_the_drop_while_it_leaves_and_lets_go_before_it_rests() {
        for pill in [true, false] {
            let near = bubble_shape(pill, 300.0, 30.0, 1.0, &at(0.6, 0.75)).unwrap();
            assert!(goo_bridge(pill, 300.0, 30.0, 1.0, near).is_some(), "pill {pill}: joined while close");
            let rest = bubble_shape(pill, 300.0, 30.0, 1.0, &at(1.0, 1.2)).unwrap();
            assert!(goo_bridge(pill, 300.0, 30.0, 1.0, rest).is_none(), "pill {pill}: apart at rest, even while it pops");
        }
    }

    #[test]
    fn the_goo_bridge_narrows_to_nothing_as_it_lets_go() {
        let (x1, y1, r1) = body_end(true, 300.0, 30.0, 1.0);
        let width = |gap: f32| {
            let b = (x1 + r1 + 15.0 + gap, y1, 15.0, 15.0);
            goo_bridge(true, 300.0, 30.0, 1.0, b).map(|[p1, .., p2]| (p1.1 - p2.1).abs())
        };
        let (wide, thin) = (width(0.5).unwrap(), width(GOO_REACH - 0.1).unwrap());
        assert!(thin < wide * 0.1, "{wide} -> {thin}");
        assert!(width(GOO_REACH + 0.1).is_none());
    }

    #[test]
    fn the_glass_lets_go_of_the_drop_once_and_does_not_grab_it_again_while_it_pops() {
        for pill in [true, false] {
            let hold = |t: f32, size: f32| goo_hold(pill, 300.0, 30.0, 1.0, bubble_shape(pill, 300.0, 30.0, 1.0, &at(t, size)).unwrap());
            assert_eq!(hold(0.3, 0.75), 1.0, "pill {pill}: fully joined inside the body");
            assert_eq!(hold(1.0, 1.0), 0.0, "pill {pill}: apart at rest, so nothing pulls it out of round");
            assert_eq!(hold(0.9, 0.75), hold(0.9, 1.1), "pill {pill}: popping does not bring the hold back");
            let steps: Vec<f32> = (0..=20).map(|i| hold(i as f32 / 20.0, 0.75)).collect();
            assert!(steps.windows(2).all(|w| w[1] <= w[0]), "pill {pill}: it only weakens on the way out: {steps:?}");
        }
    }

    #[test]
    fn bubble_slots_compare_by_kind_not_by_value() {
        assert!(BubbleKind::Task(Some(0.2), ICON_COPY).same_slot(BubbleKind::Task(None, ICON_BUILD)));
        assert!(!BubbleKind::Drink.same_slot(BubbleKind::Stand));
    }
}
