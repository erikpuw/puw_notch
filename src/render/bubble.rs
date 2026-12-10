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
    pub age: f32,
}

const PILL_RADIUS: f32 = 15.0;
const PILL_GAP: f32 = 6.0;
const PILL_INSET: f32 = 6.0;
const EARS_RADIUS: f32 = 14.0;
const EARS_GAP: f32 = 8.0;
const EARS_INSET: f32 = 4.0;
const EARS_CENTRE_Y: f32 = 16.0;
const SWELL: f32 = 0.4;
const EARS_TOP: f32 = 2.0;
const LET_GO: f32 = 0.85;

pub(super) fn joined(b: &Bubble) -> bool {
    !(b.rising && b.t > LET_GO)
}
const EARS_ANCHOR: f32 = 12.0;
pub(super) const NECK_REACH: f32 = 4.0;
pub(super) const BLEND_K: f32 = 6.0;
const RING_INSET: f32 = 5.0;
const RING_W: f32 = 2.2;
const SPIN_TURN_S: f32 = 1.0;

pub(super) fn bubble_circle(pill: bool, right: f32, nh: f32, s: f32, t: f32, rising: bool) -> Option<(f32, f32, f32)> {
    let (radius, gap, inset) = if pill { (PILL_RADIUS, PILL_GAP, PILL_INSET) } else { (EARS_RADIUS, EARS_GAP, EARS_INSET) };
    let e = t.clamp(0.0, 1.4);
    let start = right - inset * s;
    let end = right + (gap + radius) * s;
    let grow = if rising { ((e - 0.02) / 0.45).clamp(0.0, 1.0).powf(0.6) } else { ((e - 0.05) / 0.75).clamp(0.0, 1.0).powf(0.8) };
    let swell = 1.0 + SWELL * (e - 1.0).max(0.0);
    let rad = radius * s * grow * swell;
    if rad < 0.3 {
        return None;
    }
    let cy = if pill { nh / 2.0 } else { (EARS_CENTRE_Y * s).max(EARS_TOP * s + rad) };
    Some((start + (end - start) * e, cy, rad))
}

pub(super) fn body_end(pill: bool, right: f32, nh: f32, s: f32) -> (f32, f32, f32) {
    if pill {
        (right - nh / 2.0, nh / 2.0, nh / 2.0)
    } else {
        (right - EARS_ANCHOR * s, EARS_CENTRE_Y * s, EARS_ANCHOR * s)
    }
}

pub(super) fn neck(body: (f32, f32, f32), bub: (f32, f32, f32), reach: f32) -> Option<[Vector2; 8]> {
    use std::f32::consts::{FRAC_PI_2, PI};
    let (x1, y1, r1) = body;
    let (x2, y2, r2) = bub;
    let d = ((x2 - x1).powi(2) + (y2 - y1).powi(2)).sqrt();
    let gap = d - r1 - r2;
    if gap >= reach || d <= (r1 - r2).abs() + 1e-3 {
        return None;
    }
    let v = 0.5 * (1.0 - gap.max(0.0) / reach);
    let (u1, u2) = if gap < 0.0 {
        (((r1 * r1 + d * d - r2 * r2) / (2.0 * r1 * d)).clamp(-1.0, 1.0).acos(), ((r2 * r2 + d * d - r1 * r1) / (2.0 * r2 * d)).clamp(-1.0, 1.0).acos())
    } else {
        (0.0, 0.0)
    };
    let a1 = (y2 - y1).atan2(x2 - x1);
    let a2 = ((r1 - r2) / d).clamp(-1.0, 1.0).acos();
    let a1a = a1 + u1 + (a2 - u1) * v;
    let a1b = a1 - u1 - (a2 - u1) * v;
    let a2a = a1 + PI - u2 - (PI - u2 - a2) * v;
    let a2b = a1 - PI + u2 + (PI - u2 - a2) * v;
    let at = |x: f32, y: f32, r: f32, a: f32| Vector2 { X: x + r * a.cos(), Y: y + r * a.sin() };
    let (p1a, p1b, p2a, p2b) = (at(x1, y1, r1, a1a), at(x1, y1, r1, a1b), at(x2, y2, r2, a2a), at(x2, y2, r2, a2b));
    let span = ((p1a.X - p2a.X).powi(2) + (p1a.Y - p2a.Y).powi(2)).sqrt();
    let k = (v * 2.4).min(span / (r1 + r2)) * (d * 2.0 / (r1 + r2)).min(1.0);
    let (h1, h2) = (at(p1a.X, p1a.Y, r1 * k, a1a - FRAC_PI_2), at(p2a.X, p2a.Y, r2 * k, a2a + FRAC_PI_2));
    let (h3, h4) = (at(p2b.X, p2b.Y, r2 * k, a2b - FRAC_PI_2), at(p1b.X, p1b.Y, r1 * k, a1b + FRAC_PI_2));
    Some([p1a, h1, h2, p2a, p2b, h3, h4, p1b])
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

    pub(super) fn with_bubble(&self, shape: &ID2D1PathGeometry, body: (f32, f32, f32), bub: (f32, f32, f32), reach: f32) -> Result<ID2D1PathGeometry> {
        unsafe {
            let circle = self.factory.CreateEllipseGeometry(&D2D1_ELLIPSE { point: Vector2 { X: bub.0, Y: bub.1 }, radiusX: bub.2, radiusY: bub.2 })?;
            let mut out = self.union_with(shape, &circle.cast()?)?;
            if let Some(n) = neck(body, bub, reach) {
                let path = self.factory.CreatePathGeometry()?;
                let sink = path.Open()?;
                sink.SetFillMode(D2D1_FILL_MODE_WINDING);
                sink.BeginFigure(n[0], D2D1_FIGURE_BEGIN_FILLED);
                sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: n[1], point2: n[2], point3: n[3] });
                sink.AddLine(n[4]);
                sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: n[5], point2: n[6], point3: n[7] });
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                sink.Close()?;
                out = self.union_with(&out, &path.cast()?)?;
            }
            Ok(out)
        }
    }

    pub(super) fn draw_bubble(&self, c: &Ctx, b: Bubble, (x, y, rad): (f32, f32, f32)) -> Result<bool> {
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

    #[test]
    fn the_bubble_grows_from_a_dot_at_the_edge_to_its_full_size_beside_the_notch() {
        assert!(bubble_circle(true, 300.0, 30.0, 1.0, 0.0, true).is_none(), "nothing shows while it is in");
        let (x, y, r) = bubble_circle(true, 300.0, 30.0, 1.0, 1.0, true).unwrap();
        assert_eq!((x, y, r), (321.0, 15.0, 15.0), "pill: 6 px from the pill, 30 px wide, level with it");
        let (x, y, r) = bubble_circle(false, 300.0, 30.0, 1.0, 1.0, false).unwrap();
        assert_eq!((x, y, r), (322.0, 16.0, 14.0), "ears: 8 px from the notch body, not from the ear tip");
        assert_eq!(y + r, 30.0, "ears: its bottom is level with the bottom of the notch");
        assert_eq!(y - r, 2.0, "ears: as big as it gets while it stays clear of the screen edge");
        let (_, _, small) = bubble_circle(true, 300.0, 30.0, 1.0, 0.3, false).unwrap();
        assert!(small < 15.0 * 0.6, "merging: it is still small near the notch, so it does not bulge");
        let (_, _, plump) = bubble_circle(true, 300.0, 30.0, 1.0, 0.3, true).unwrap();
        assert!(plump > 15.0 * 0.75, "splitting: it swells early, so the neck is thick like a drop pulled out");
    }

    #[test]
    fn the_neck_thins_out_and_snaps_once_the_bubble_is_far_enough() {
        let body = body_end(true, 300.0, 30.0, 1.0);
        let near = neck(body, (313.0, 15.0, 12.0), NECK_REACH).unwrap();
        let far = neck(body, (314.5, 15.0, 12.0), NECK_REACH).unwrap();
        let width = |n: [Vector2; 8]| ((n[0].X - n[7].X).powi(2) + (n[0].Y - n[7].Y).powi(2)).sqrt();
        assert!(width(far) < width(near), "the neck narrows as the gap grows");
        assert!(neck(body, (324.0, 15.0, 15.0), NECK_REACH).is_none(), "9 px apart it has snapped");
        assert!(neck(body, (321.0, 15.0, 15.0), NECK_REACH).is_none(), "at rest, 6 px apart, they are two shapes");
        assert!(neck(body, (290.0, 15.0, 5.0), NECK_REACH).is_none(), "a dot inside the notch needs no neck");
    }

    #[test]
    fn on_ears_the_swelling_bubble_keeps_clear_of_the_screen_edge() {
        let (_, y, r) = bubble_circle(false, 300.0, 30.0, 1.0, 1.3, true).unwrap();
        assert!(y - r >= 2.0 - 1e-4, "top {}", y - r);
    }

    #[test]
    fn once_out_the_bouncing_bubble_does_not_join_the_notch_again() {
        assert!(!joined(&Bubble { kind: BubbleKind::Focus, t: 0.92, rising: true, age: 0.0 }));
        assert!(joined(&Bubble { kind: BubbleKind::Focus, t: 0.92, rising: false, age: 0.0 }), "merging still joins");
    }

    #[test]
    fn past_its_place_the_bubble_swells_a_little() {
        let (_, _, r) = bubble_circle(true, 300.0, 30.0, 1.0, 1.25, true).unwrap();
        assert!((r - 15.0 * 1.1).abs() < 0.01, "a quarter past its place it is 10% bigger: {r}");
    }

    #[test]
    fn on_ears_the_neck_holds_on_below_the_screen_edge() {
        let body = body_end(false, 300.0, 30.0, 1.0);
        let bub = bubble_circle(false, 300.0, 30.0, 1.0, 0.55, true).unwrap();
        let n = neck(body, bub, NECK_REACH).unwrap();
        assert!(n.iter().all(|p| p.Y >= 3.0), "no thin sliver along the top edge of the screen: {n:?}");
    }

    #[test]
    fn bubble_slots_compare_by_kind_not_by_value() {
        assert!(BubbleKind::Task(Some(0.2), ICON_COPY).same_slot(BubbleKind::Task(None, ICON_BUILD)));
        assert!(!BubbleKind::Drink.same_slot(BubbleKind::Stand));
    }
}
