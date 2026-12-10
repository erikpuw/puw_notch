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
const INK_TO_DARK: f32 = 0.6;
const INK_TO_WHITE: f32 = 0.5;
pub(super) const INK_FADE_S: f32 = 0.3;
const DARK_INK: (f32, f32, f32) = (0.08, 0.08, 0.09);
const RING_INSET: f32 = 5.0;
const RING_W: f32 = 2.2;
const SPIN_TURN_S: f32 = 1.0;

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

pub(super) fn goo_bridge(pill: bool, right: f32, nh: f32, s: f32, (x2, y2, r2, _): (f32, f32, f32, f32)) -> Option<[(f32, f32); 8]> {
    let (x1, y1, r1) = body_end(pill, right, nh, s);
    let radius = if pill { PILL_RADIUS } else { EARS_RADIUS } * s;
    let d = ((x2 - x1).powi(2) + (y2 - y1).powi(2)).sqrt();
    let gap = d - r1 - radius;
    let reach = GOO_REACH * s;
    if gap >= reach || d <= (r1 - r2).abs() || r2 <= 0.0 {
        return None;
    }
    let v = GOO_SPREAD * (1.0 - gap.max(0.0) / reach);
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

pub(super) fn ink_white(was_white: bool, backdrop: Option<f32>, light: bool) -> bool {
    match backdrop {
        Some(l) if l > INK_TO_DARK => false,
        Some(l) if l < INK_TO_WHITE => true,
        Some(_) => was_white,
        None => !light,
    }
}

fn deepen((r, g, b): (f32, f32, f32)) -> (f32, f32, f32) {
    (r.powf(1.8) * 0.9, g.powf(1.8) * 0.9, b.powf(1.8) * 0.9)
}

fn toward_ink(c: (f32, f32, f32), dark: (f32, f32, f32), ink: f32) -> (f32, f32, f32) {
    (dark.0 + (c.0 - dark.0) * ink, dark.1 + (c.1 - dark.1) * ink, dark.2 + (c.2 - dark.2) * ink)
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

    pub(super) fn draw_bubble(&self, c: &Ctx, b: Bubble, (x, y, rx, ry): (f32, f32, f32, f32), ink: f32) -> Result<bool> {
        let rad = rx.min(ry);
        let a = ((b.t - 0.75) / 0.25).clamp(0.0, 1.0);
        if a <= 0.0 {
            return Ok(false);
        }
        let s = c.s;
        let rt = &self.rt;
        let ring_d = 2.0 * (rad - RING_INSET * s) + RING_W * s;
        let mono = toward_ink((1.0, 1.0, 1.0), DARK_INK, ink);
        let tinted = |c: (f32, f32, f32)| toward_ink(c, deepen(c), ink);
        let paint = |c: (f32, f32, f32), alpha: f32| color(c.0, c.1, c.2, alpha);
        let figure = |label: &str| -> Result<()> {
            let base = unsafe { let mut m = Matrix3x2::default(); rt.GetTransform(&mut m); m };
            unsafe { rt.SetTransform(&(translate(-x, -y) * scaling(0.85) * translate(x, y) * base)) };
            (c.text)(label, F_LABEL, rect(x - rad, y - 9.0 * s, x + rad, y + 9.0 * s), DWRITE_TEXT_ALIGNMENT_CENTER, paint(mono, a))?;
            unsafe { rt.SetTransform(&base) };
            Ok(())
        };
        let mut busy = false;
        match b.kind {
            BubbleKind::Focus => {
                let now = std::time::Instant::now();
                let hue = tinted(if c.v.focus.kind() == focus::Kind::Focus { CORAL } else { GREEN });
                self.draw_ring_on((x, y), ring_d, RING_W * s, c.v.focus.fill(c.v.focus.seg, now), hue, paint(hue, 0.25 * a), a)?;
                figure(&c.v.focus.remaining(now).as_secs().div_ceil(60).to_string())?;
            }
            BubbleKind::Drink => {
                busy = b.age < anim::ICON_MOTION_S;
                let size = 15.0 * s;
                let hop = icons::drop_motion(b.age).dy * (size / 24.0);
                let g = self.water_drop(x, y + hop, size)?;
                unsafe { rt.FillGeometry(&g, &self.brush(paint(tinted(BLUE), a))?, None) };
            }
            BubbleKind::Stand => {
                (c.text)(ICON_WALK, F_ICON, rect(x - rad, y - rad, x + rad, y + rad), DWRITE_TEXT_ALIGNMENT_CENTER, paint(tinted(ORANGE), a))?;
            }
            BubbleKind::Task(Some(p), glyph) => {
                let hue = tinted(BLUE);
                self.draw_ring_on((x, y), ring_d, RING_W * s, p, hue, paint(hue, 0.25 * a), a)?;
                (c.text)(glyph, F_SMALL_ICON, rect(x - rad, y - rad, x + rad, y + rad), DWRITE_TEXT_ALIGNMENT_CENTER, paint(mono, a))?;
            }
            BubbleKind::Task(None, glyph) => {
                (c.text)(glyph, F_SMALL_ICON, rect(x - rad, y - rad, x + rad, y + rad), DWRITE_TEXT_ALIGNMENT_CENTER, paint(mono, a))?;
                busy = true;
                let turn = (b.age / SPIN_TURN_S).fract() * 360.0;
                let base = unsafe { let mut m = Matrix3x2::default(); rt.GetTransform(&mut m); m };
                unsafe { rt.SetTransform(&(translate(-x, -y) * rotation(turn) * translate(x, y) * base)) };
                let hue = tinted(BLUE);
                self.draw_ring_on((x, y), ring_d, RING_W * s, 0.28, hue, paint(hue, 0.25 * a), a)?;
                unsafe { rt.SetTransform(&base) };
            }
        }
        Ok(busy)
    }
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
    fn the_ink_turns_dark_over_a_light_backdrop_and_back_with_a_dead_band() {
        assert!(!ink_white(true, Some(0.7), false));
        assert!(ink_white(false, Some(0.4), true));
        assert!(ink_white(true, Some(0.55), true) && !ink_white(false, Some(0.55), false), "it keeps its ink between the two marks");
        assert!(!ink_white(true, None, true) && ink_white(false, None, false), "without a backdrop it follows the theme");
    }

    #[test]
    fn deep_inks_keep_their_hue_but_are_darker() {
        let d = deepen(BLUE);
        assert!(d.0 < BLUE.0 && d.1 < BLUE.1 && d.2 < BLUE.2 && d.2 > d.1 && d.1 > d.0);
        assert_eq!(toward_ink(BLUE, d, 1.0), BLUE);
        assert_eq!(toward_ink(BLUE, d, 0.0), d);
    }

    #[test]
    fn bubble_slots_compare_by_kind_not_by_value() {
        assert!(BubbleKind::Task(Some(0.2), ICON_COPY).same_slot(BubbleKind::Task(None, ICON_BUILD)));
        assert!(!BubbleKind::Drink.same_slot(BubbleKind::Stand));
    }
}
