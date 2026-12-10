use super::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum BubbleKind {
    Focus,
    Drink,
    Stand,
    Task(Option<f32>, &'static str),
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
    pub rising: bool,
    pub vel: f32,
    pub age: f32,
}

const PILL_RADIUS: f32 = 15.0;
const PILL_GAP: f32 = 6.0;
const PILL_INSET: f32 = 6.0;
const EARS_RADIUS: f32 = 14.0;
const EARS_GAP: f32 = 8.0;
const EARS_INSET: f32 = 4.0;
const EARS_CORNER: f32 = 14.0;
const SWELL: f32 = 0.4;
const EARS_TOP: f32 = 2.0;
const LET_GO: f32 = 0.85;

pub(super) fn joined(b: &Bubble) -> bool {
    !(b.rising && b.t > LET_GO)
}
pub(super) const NECK_REACH: f32 = 14.0;
const NECK_WIDTH: f32 = 0.55;
const NECK_TAPER: f32 = 1.3;
const NECK_PINCH: f32 = 0.15;
const EDGE_OVERLAP: f32 = 1.0;
const SIT_UNTIL: f32 = 0.3;
const BOUNCE_REACH: f32 = 0.9;
const STRETCH: f32 = 0.16;
const STRETCH_MAX: f32 = 0.35;
const RING_INSET: f32 = 5.0;
const RING_W: f32 = 2.2;
const SPIN_TURN_S: f32 = 1.0;

pub(super) fn bubble_circle(pill: bool, right: f32, nh: f32, s: f32, b: &Bubble) -> Option<(f32, f32, f32, f32)> {
    let (radius, gap, inset) = if pill { (PILL_RADIUS, PILL_GAP, PILL_INSET) } else { (EARS_RADIUS, EARS_GAP, EARS_INSET) };
    let e = b.t.clamp(0.0, 1.4);
    let end = right + (gap + radius) * s;
    let grow = if b.rising { ((e - 0.02) / 0.45).clamp(0.0, 1.0).powf(0.6) } else { ((e - 0.05) / 0.75).clamp(0.0, 1.0).powf(0.8) };
    let swell = 1.0 + SWELL * (e - 1.0).max(0.0);
    let rad = radius * s * grow * swell;
    if rad < 0.3 {
        return None;
    }
    let stretch = 1.0 + (b.vel.abs() * STRETCH).min(STRETCH_MAX);
    let (rx, ry) = (rad * stretch, rad / stretch.sqrt());
    let y = if pill { nh / 2.0 } else { (nh - ry).max(EARS_TOP * s + ry) };
    let x = if b.rising {
        let sit = edge_at(pill, right, nh, s, y) - EDGE_OVERLAP * s;
        let pull = smoothstep(SIT_UNTIL, 1.0, e);
        sit + rx + (end - sit - radius * s) * pull + (end - right) * BOUNCE_REACH * (e - 1.0).max(0.0)
    } else {
        let start = right - inset * s;
        start + (end - start) * e
    };
    Some((x, y, rx, ry))
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub(super) fn edge_at(pill: bool, right: f32, nh: f32, s: f32, y: f32) -> f32 {
    let corner = if pill { nh / 2.0 } else { EARS_CORNER * s };
    let below = (y - (nh - corner)).max(if pill { (nh - corner) - y } else { 0.0 });
    right - corner + (corner * corner - below.min(corner).powi(2)).sqrt()
}

pub(super) fn neck(pill: bool, right: f32, nh: f32, s: f32, (x, y, rx, ry): (f32, f32, f32, f32), reach: f32) -> Option<(f32, f32, f32, f32)> {
    let edge = edge_at(pill, right, nh, s, y);
    let gap = x - rx - edge;
    if gap >= reach {
        return None;
    }
    let width = ry * NECK_WIDTH * (1.0 - gap.max(0.0) / reach).powf(NECK_TAPER);
    (width >= 0.5 * s).then_some((edge - EDGE_OVERLAP * s, x - rx * 0.8, y, width))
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

    pub(super) fn with_bubble(&self, shape: &ID2D1PathGeometry, pill: bool, right: f32, nh: f32, s: f32, bub: (f32, f32, f32, f32), reach: f32) -> Result<ID2D1PathGeometry> {
        unsafe {
            let ellipse = self.factory.CreateEllipseGeometry(&D2D1_ELLIPSE { point: Vector2 { X: bub.0, Y: bub.1 }, radiusX: bub.2, radiusY: bub.3 })?;
            let mut out = self.union_with(shape, &ellipse.cast()?)?;
            if let Some((ax, bx, y, w)) = neck(pill, right, nh, s, bub, reach) {
                let (half, pinch, mx) = (w / 2.0, w * NECK_PINCH, (ax + bx) / 2.0);
                let path = self.factory.CreatePathGeometry()?;
                let sink = path.Open()?;
                sink.BeginFigure(Vector2 { X: ax, Y: y - half }, D2D1_FIGURE_BEGIN_FILLED);
                sink.AddQuadraticBezier(&D2D1_QUADRATIC_BEZIER_SEGMENT { point1: Vector2 { X: mx, Y: y - pinch }, point2: Vector2 { X: bx, Y: y - half } });
                sink.AddLine(Vector2 { X: bx, Y: y + half });
                sink.AddQuadraticBezier(&D2D1_QUADRATIC_BEZIER_SEGMENT { point1: Vector2 { X: mx, Y: y + pinch }, point2: Vector2 { X: ax, Y: y + half } });
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                sink.Close()?;
                out = self.union_with(&out, &path.cast()?)?;
            }
            Ok(out)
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
                let ink = if c.v.focus.kind() == focus::Kind::Focus { CORAL } else { GREEN };
                self.draw_ring_on((x, y), ring_d, RING_W * s, c.v.focus.fill(c.v.focus.seg, now), ink, color(ink.0, ink.1, ink.2, 0.25 * a), a)?;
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
                self.draw_ring_on((x, y), ring_d, RING_W * s, p, BLUE, color(BLUE.0, BLUE.1, BLUE.2, 0.25 * a), a)?;
                (c.text)(glyph, F_SMALL_ICON, rect(x - rad, y - rad, x + rad, y + rad), DWRITE_TEXT_ALIGNMENT_CENTER, color(BLUE.0, BLUE.1, BLUE.2, a))?;
            }
            BubbleKind::Task(None, glyph) => {
                (c.text)(glyph, F_SMALL_ICON, rect(x - rad, y - rad, x + rad, y + rad), DWRITE_TEXT_ALIGNMENT_CENTER, color(BLUE.0, BLUE.1, BLUE.2, a))?;
                busy = true;
                let turn = (b.age / SPIN_TURN_S).fract() * 360.0;
                let base = unsafe { let mut m = Matrix3x2::default(); rt.GetTransform(&mut m); m };
                unsafe { rt.SetTransform(&(translate(-x, -y) * rotation(turn) * translate(x, y) * base)) };
                self.draw_ring_on((x, y), ring_d, RING_W * s, 0.28, BLUE, color(BLUE.0, BLUE.1, BLUE.2, 0.25 * a), a)?;
                unsafe { rt.SetTransform(&base) };
            }
        }
        Ok(busy)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(t: f32, rising: bool, vel: f32) -> Bubble {
        Bubble { kind: BubbleKind::Focus, t, rising, vel, age: 0.0 }
    }

    #[test]
    fn at_rest_the_bubble_sits_beside_the_notch() {
        assert!(bubble_circle(true, 300.0, 30.0, 1.0, &at(0.0, true, 0.0)).is_none(), "nothing shows while it is in");
        assert_eq!(bubble_circle(true, 300.0, 30.0, 1.0, &at(1.0, true, 0.0)), Some((321.0, 15.0, 15.0, 15.0)), "pill: 6 px from the pill, 30 px wide");
        let (x, y, rx, ry) = bubble_circle(false, 300.0, 30.0, 1.0, &at(1.0, false, 0.0)).unwrap();
        assert_eq!((x, y, rx), (322.0, 16.0, 14.0), "ears: 8 px from the notch body");
        assert_eq!((y + ry, y - ry), (30.0, 2.0), "ears: bottom level with the notch, 2 px under the screen edge");
    }

    #[test]
    fn splitting_it_swells_on_the_edge_and_never_comes_out_of_the_notch() {
        for t in [0.05, 0.1, 0.2, 0.3] {
            let (x, _, rx, _) = bubble_circle(true, 300.0, 30.0, 1.0, &at(t, true, 0.0)).unwrap();
            assert!((x - rx - 299.0).abs() < 1e-3, "t {t}: it touches the edge from outside, left side at {}", x - rx);
        }
        let (_, _, small, _) = bubble_circle(true, 300.0, 30.0, 1.0, &at(0.3, false, 0.0)).unwrap();
        assert!(small < 15.0 * 0.6, "merging: it is still small near the notch, so it does not bulge");
    }

    #[test]
    fn while_it_flies_it_stretches_along_the_way_and_keeps_its_area() {
        let (_, _, rx, ry) = bubble_circle(true, 300.0, 30.0, 1.0, &at(1.0, true, 1.0)).unwrap();
        assert!(rx > 15.0 && ry < 15.0, "longer than tall: {rx} x {ry}");
        let (_, _, rx, ry) = bubble_circle(true, 300.0, 30.0, 1.0, &at(1.0, true, 50.0)).unwrap();
        assert!((rx / 15.0 - 1.35).abs() < 1e-3 && ry < 15.0, "the stretch has a limit: {rx}");
    }

    #[test]
    fn the_neck_is_a_thin_thread_that_thins_out_and_snaps() {
        let near = neck(true, 300.0, 30.0, 1.0, (316.0, 15.0, 15.0, 15.0), NECK_REACH * 1.0).unwrap();
        let far = neck(true, 300.0, 30.0, 1.0, (325.0, 15.0, 15.0, 15.0), NECK_REACH * 1.0).unwrap();
        assert!(near.3 <= 15.0 * 0.55 + 1e-3, "never thicker than half the bubble: {}", near.3);
        assert!(far.3 < near.3, "it thins as the gap grows");
        assert!(neck(true, 300.0, 30.0, 1.0, (330.0, 15.0, 15.0, 15.0), NECK_REACH * 1.0).is_none(), "15 px apart it has snapped");
    }

    #[test]
    fn on_ears_the_drop_sits_on_the_rounded_corner_low_and_clear_of_the_ear() {
        for (t, vel) in [(0.1, 3.0), (0.2, 4.0), (0.3, 3.0), (0.5, 2.0)] {
            let (x, y, rx, ry) = bubble_circle(false, 300.0, 30.0, 1.0, &at(t, true, vel)).unwrap();
            assert!((y + ry - 30.0).abs() < 1e-3, "t {t}: its bottom is level with the notch bottom");
            let ear = 10.5f32;
            let touches = (0..=16).map(|i| i as f32 / 16.0 * std::f32::consts::FRAC_PI_2).any(|a| {
                let (px, py) = (300.0 + ear - ear * a.cos(), ear - ear * a.sin());
                ((px - x) / rx).powi(2) + ((py - y) / ry).powi(2) < 0.95
            });
            assert!(!touches, "t {t}: it stays clear of the ear");
            if t <= 0.3 {
                assert!((x - rx - (edge_at(false, 300.0, 30.0, 1.0, y) - 1.0)).abs() < 1e-3, "t {t}: it touches the rounded corner");
            }
        }
    }

    #[test]
    fn the_edge_follows_the_ends_of_the_pill_and_the_ears_corner() {
        assert_eq!(edge_at(true, 300.0, 30.0, 1.0, 15.0), 300.0);
        assert!(edge_at(true, 300.0, 30.0, 1.0, 27.0) < 295.0, "the pill end is round");
        assert_eq!(edge_at(false, 300.0, 30.0, 1.0, 12.0), 300.0, "ears: straight above the corner");
        assert!(edge_at(false, 300.0, 30.0, 1.0, 26.0) < 296.0, "ears: the corner curves in");
    }

    #[test]
    fn on_ears_the_swelling_bubble_keeps_clear_of_the_screen_edge() {
        let (_, y, _, ry) = bubble_circle(false, 300.0, 30.0, 1.0, &at(1.3, true, 0.0)).unwrap();
        assert!(y - ry >= 2.0 - 1e-4, "top {}", y - ry);
    }

    #[test]
    fn once_out_the_bouncing_bubble_does_not_join_the_notch_again() {
        assert!(!joined(&at(0.92, true, 0.0)));
        assert!(joined(&at(0.92, false, 0.0)), "merging still joins");
    }

    #[test]
    fn past_its_place_the_bubble_swells_a_little() {
        let (_, _, r, _) = bubble_circle(true, 300.0, 30.0, 1.0, &at(1.25, true, 0.0)).unwrap();
        assert!((r - 15.0 * 1.1).abs() < 0.01, "a quarter past its place it is 10% bigger: {r}");
    }

    #[test]
    fn bubble_slots_compare_by_kind_not_by_value() {
        assert!(BubbleKind::Task(Some(0.2), ICON_COPY).same_slot(BubbleKind::Task(None, ICON_BUILD)));
        assert!(!BubbleKind::Drink.same_slot(BubbleKind::Stand));
    }
}
