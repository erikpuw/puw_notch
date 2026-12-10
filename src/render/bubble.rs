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
    pub round: f32,
    pub age: f32,
}

const PILL_RADIUS: f32 = 15.0;
const PILL_GAP: f32 = 6.0;
const EARS_RADIUS: f32 = 14.0;
const EARS_GAP: f32 = 8.0;
const EARS_CENTRE_Y: f32 = 16.0;
const GROWN_AT: f32 = 0.6;
const FLAT: f32 = 0.45;
const TALL: f32 = 0.12;
const EARS_TOP: f32 = 2.0;
const TUCKED: f32 = 0.6;
const RING_INSET: f32 = 5.0;
const RING_W: f32 = 2.2;
const SPIN_TURN_S: f32 = 1.0;

pub(super) fn bubble_shape(pill: bool, right: f32, nh: f32, s: f32, b: &Bubble) -> Option<(f32, f32, f32, f32)> {
    let (radius, gap) = if pill { (PILL_RADIUS, PILL_GAP) } else { (EARS_RADIUS, EARS_GAP) };
    let e = b.t.clamp(0.0, 1.0);
    let grow = (e / GROWN_AT).min(1.0);
    let flat = (FLAT * (1.0 - b.round.max(0.0))).max(-TALL);
    let rx = radius * s * (1.0 + flat) * grow;
    let ry = radius * s * (1.0 - flat) * grow;
    let ry = if pill { ry } else { ry.min((EARS_CENTRE_Y - EARS_TOP) * s) };
    if rx < 0.4 * s {
        return None;
    }
    let start = right - rx * TUCKED;
    let end = right + (gap + radius) * s;
    let y = if pill { nh / 2.0 } else { EARS_CENTRE_Y * s };
    Some((start + (end - start) * e, y, rx, ry))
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

    pub(super) fn with_bubble(&self, shape: &ID2D1PathGeometry, (x, y, rx, ry): (f32, f32, f32, f32)) -> Result<ID2D1PathGeometry> {
        unsafe {
            let ellipse = self.factory.CreateEllipseGeometry(&D2D1_ELLIPSE { point: Vector2 { X: x, Y: y }, radiusX: rx, radiusY: ry })?;
            self.union_with(shape, &ellipse.cast()?)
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

    fn at(t: f32, round: f32) -> Bubble {
        Bubble { kind: BubbleKind::Focus, t, round, age: 0.0 }
    }

    #[test]
    fn at_rest_the_bubble_is_round_beside_the_notch_at_its_middle() {
        assert!(bubble_shape(true, 300.0, 30.0, 1.0, &at(0.0, 0.0)).is_none(), "nothing shows while it is in");
        assert_eq!(bubble_shape(true, 300.0, 30.0, 1.0, &at(1.0, 1.0)), Some((321.0, 15.0, 15.0, 15.0)), "pill: 6 px away, 30 px wide");
        assert_eq!(bubble_shape(false, 300.0, 30.0, 1.0, &at(1.0, 1.0)), Some((322.0, 16.0, 14.0, 14.0)), "ears: 8 px away, bottom level with the notch");
    }

    #[test]
    fn it_comes_out_flat_from_the_middle_of_the_notch() {
        for pill in [true, false] {
            let (_, y_small, ..) = bubble_shape(pill, 300.0, 30.0, 1.0, &at(0.2, 0.0)).unwrap();
            let (_, y_out, rx, ry) = bubble_shape(pill, 300.0, 30.0, 1.0, &at(0.9, 0.0)).unwrap();
            assert_eq!(y_small, y_out, "it keeps the height of the middle");
            assert!(rx > ry * 2.0, "it is flat until it pops: {rx} x {ry}");
        }
        let (x, _, rx, _) = bubble_shape(true, 300.0, 30.0, 1.0, &at(0.1, 0.0)).unwrap();
        assert!(x - rx < 300.0, "the drop starts tucked into the edge");
    }

    #[test]
    fn popping_round_it_wobbles_only_a_little_and_on_ears_stays_under_the_screen_edge() {
        let (_, _, rx, ry) = bubble_shape(true, 300.0, 30.0, 1.0, &at(1.0, 1.5)).unwrap();
        assert!((ry / rx - 1.12 / 0.88).abs() < 1e-3, "at most a little taller than wide");
        let (_, y, _, ry) = bubble_shape(false, 300.0, 30.0, 1.0, &at(1.0, 1.5)).unwrap();
        assert!(y - ry >= 2.0 - 1e-4, "top {}", y - ry);
    }

    #[test]
    fn bubble_slots_compare_by_kind_not_by_value() {
        assert!(BubbleKind::Task(Some(0.2), ICON_COPY).same_slot(BubbleKind::Task(None, ICON_BUILD)));
        assert!(!BubbleKind::Drink.same_slot(BubbleKind::Stand));
    }
}
