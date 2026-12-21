pub const ICON_MOTION_S: f32 = 1.0;
pub const ICON_MORPH_S: f32 = 0.25;
pub const BANNER_SWAP_S: f32 = 0.40;
pub const GLOW_FADE_S: f32 = 0.3;
pub const LIST_GLIDE_RATE: f32 = 14.0;
pub const BARS_RATE: f32 = 9.0;
pub const PAGE_MORPH_S: f32 = 0.30;
pub const PAGE_SLIDE: f32 = 96.0;
const PAGE_LEAVE_FADE: f32 = 0.3;
const PAGE_ARRIVE_FADE: f32 = 0.3;
const PAGE_ARRIVE_QUICK: f32 = 0.2;
const PAGE_UNSEEN: f32 = 0.05;
const PAGE_LAYERS: usize = 8;
pub const COVER_FADE_S: f32 = 0.35;
pub const COVER_FADE_FROM: f32 = 0.96;

pub const CURVE_DRAW_S: f32 = 0.7;
pub const CURVE_ENTRY_S: f32 = 0.9;
pub const CURVE_PING_S: f32 = 1.8;
const PING_LIT_S: f32 = CURVE_PING_S * 0.7;
const CURVE_DOT_FROM_S: f32 = 0.06;
const CURVE_LABEL_FROM_S: f32 = 0.14;
const CURVE_STEP_S: f32 = 0.115;

pub fn curve_drawn(age: f32) -> f32 {
    ease_out(age / CURVE_DRAW_S)
}

pub fn curve_dot_age(age: f32, i: usize) -> f32 {
    age - CURVE_DOT_FROM_S - i as f32 * CURVE_STEP_S
}

pub fn curve_label(age: f32, i: usize) -> f32 {
    lerp_in(age, CURVE_LABEL_FROM_S + i as f32 * CURVE_STEP_S, 0.22)
}

pub fn ping_every(age: f32, period: f32) -> Option<(f32, f32)> {
    let t = age - CURVE_DRAW_S;
    if t < 0.0 {
        return None;
    }
    let k = lerp_in(t % period, 0.0, PING_LIT_S);
    Some((ease_out(k), 0.55 * (1.0 - k)))
}

pub fn ping_rest_left(age: f32, period: f32) -> f32 {
    let t = age - CURVE_DRAW_S;
    if t < 0.0 {
        return -t;
    }
    let phase = t % period;
    if phase < PING_LIT_S { 0.0 } else { period - phase }
}

pub fn now_column(first_hour: u8, hour_now: u32, columns: usize) -> Option<usize> {
    let elapsed = (hour_now % 24 + 24 - first_hour as u32 % 24) % 24;
    let column = (elapsed / 3) as usize;
    (column < columns).then_some(column)
}

pub fn cover_fade(t: f32) -> (f32, f32) {
    let e = ease_out(t);
    (e, COVER_FADE_FROM + (1.0 - COVER_FADE_FROM) * e)
}

pub fn lerp_in(t: f32, from: f32, len: f32) -> f32 {
    ((t - from) / len).clamp(0.0, 1.0)
}

pub fn bump(t: f32, from: f32, len: f32) -> f32 {
    (std::f32::consts::PI * lerp_in(t, from, len)).sin()
}

pub fn ease_out(x: f32) -> f32 {
    1.0 - (1.0 - x.clamp(0.0, 1.0)).powi(3)
}

pub fn ease_out_back(x: f32) -> f32 {
    let (c1, y) = (1.3, x.clamp(0.0, 1.0) - 1.0);
    1.0 + (c1 + 1.0) * y * y * y + c1 * y * y
}

pub fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

pub fn approach(dt: f32, secs: f32) -> f32 {
    1.0 - (-3.0 * dt / secs).exp()
}

pub fn follow(current: f32, goal: f32, dt: f32, rate: f32) -> f32 {
    current + (goal - current) * (1.0 - (-dt * rate).exp())
}

/// One page as drawn during a page change: offset in slides (times `PAGE_SLIDE`) and opacity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PageLayer<P> {
    pub page: P,
    pub x: f32,
    pub a: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Leaving<P> {
    page: P,
    x0: f32,
    x1: f32,
    a0: f32,
}

/// A page change. A click while one runs starts from what is on screen, so pages never jump back.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PageMorph<P> {
    pub from: P,
    pub to: P,
    pub t: f32,
    leaving: [Option<Leaving<P>>; PAGE_LAYERS],
    arrive_x0: f32,
    arrive_a0: f32,
    quick: bool,
}

impl<P: Copy + PartialEq> PageMorph<P> {
    pub fn start(running: Option<&Self>, from: P, to: P, dir: i32) -> Self {
        let d = dir as f32;
        let Some(m) = running.filter(|m| m.t < 1.0) else {
            let mut leaving = [None; PAGE_LAYERS];
            leaving[0] = Some(Leaving { page: from, x0: 0.0, x1: -d, a0: 1.0 });
            return Self { from, to, t: 0.0, leaving, arrive_x0: d, arrive_a0: 0.0, quick: false };
        };
        let (mut arrive_x0, mut arrive_a0) = (d, 0.0);
        let mut leaving: Vec<Leaving<P>> = Vec::with_capacity(PAGE_LAYERS + 1);
        for (layer, x1) in m.parts() {
            if layer.page == to {
                (arrive_x0, arrive_a0) = (layer.x, layer.a);
            } else if layer.a > PAGE_UNSEEN {
                leaving.push(Leaving { page: layer.page, x0: layer.x, x1: x1.unwrap_or(-d), a0: layer.a });
            }
        }
        leaving.sort_by(|a, b| b.a0.total_cmp(&a.a0));
        let mut kept = [None; PAGE_LAYERS];
        for (slot, l) in kept.iter_mut().zip(leaving) {
            *slot = Some(l);
        }
        Self { from, to, t: 0.0, leaving: kept, arrive_x0, arrive_a0, quick: true }
    }

    pub fn at(self, t: f32) -> Self {
        Self { t: t.min(1.0), ..self }
    }

    pub fn done(&self) -> bool {
        self.t >= 1.0
    }

    /// How far the change has gone, on the same curve the pages move on.
    pub fn arrived(&self) -> f32 {
        ease_out(self.t)
    }

    pub fn layers(&self) -> impl Iterator<Item = PageLayer<P>> {
        self.parts().map(|(layer, _)| layer)
    }

    pub fn alpha_of(&self, page: P) -> f32 {
        self.layers().filter(|l| l.page == page).map(|l| l.a).fold(0.0, f32::max)
    }

    pub fn shows(&self, page: P) -> bool {
        self.layers().any(|l| l.page == page)
    }

    fn parts(&self) -> impl Iterator<Item = (PageLayer<P>, Option<f32>)> {
        let t = self.t.clamp(0.0, 1.0);
        let e = ease_out(t);
        let gone = (1.0 - t / PAGE_LEAVE_FADE).max(0.0);
        let leave = move |l: &Leaving<P>| {
            (PageLayer { page: l.page, x: l.x0 + (l.x1 - l.x0) * e, a: l.a0 * gone }, Some(l.x1))
        };
        let shown = (t / if self.quick { PAGE_ARRIVE_QUICK } else { PAGE_ARRIVE_FADE }).min(1.0);
        let arrive = PageLayer {
            page: self.to,
            x: self.arrive_x0 * (1.0 - e),
            a: self.arrive_a0 + (1.0 - self.arrive_a0) * shown,
        };
        self.leaving.into_iter().flatten().map(move |l| leave(&l)).chain([(arrive, None)])
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tuning {
    pub k: f32,
    pub c: f32,
    pub rest_pos: f32,
    pub rest_vel: f32,
}

impl Tuning {
    pub const NOTCH: Tuning = Tuning { k: 320.0, c: 28.0, rest_pos: 0.05, rest_vel: 0.5 };
    pub const BUBBLE: Tuning = Tuning { k: 220.0, c: 29.7, rest_pos: 0.002, rest_vel: 0.02 };
    pub const BUBBLE_POP: Tuning = Tuning { k: 420.0, c: 14.0, ..Tuning::BUBBLE };
    pub const BUBBLE_GROW: Tuning = Tuning { k: 900.0, c: 60.0, ..Tuning::BUBBLE };
    pub const LYRIC_SCROLL: Tuning = Tuning { k: 150.0, c: 21.0, rest_pos: 0.002, rest_vel: 0.05 };
    pub const LYRIC_HIGHLIGHT: Tuning = Tuning { k: 220.0, c: 28.0, rest_pos: 0.002, rest_vel: 0.05 };
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spring {
    pub pos: f32,
    pub vel: f32,
}

impl Spring {
    const SLICE: f32 = 0.004;

    pub fn at(pos: f32) -> Spring {
        Spring { pos, vel: 0.0 }
    }

    pub fn step(&mut self, target: f32, dt: f32, t: Tuning) -> bool {
        let mut left = dt;
        while left > 0.0 {
            let h = left.min(Self::SLICE);
            let acc = t.k * (target - self.pos) - t.c * self.vel;
            self.vel += acc * h;
            self.pos += self.vel * h;
            left -= h;
        }
        if (target - self.pos).abs() < t.rest_pos && self.vel.abs() < t.rest_vel {
            self.pos = target;
            self.vel = 0.0;
            return false;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cover_crossfade_lands_whole_and_full_size() {
        assert_eq!(cover_fade(0.0), (0.0, COVER_FADE_FROM));
        assert_eq!(cover_fade(1.0), (1.0, 1.0));
        assert_eq!(cover_fade(5.0), (1.0, 1.0), "held once done");
        let (mut alpha, mut scale) = (0.0, COVER_FADE_FROM);
        for i in 1..=100 {
            let (a, k) = cover_fade(i as f32 / 100.0);
            assert!(a >= alpha && k >= scale && k <= 1.0, "rises, never past full size");
            (alpha, scale) = (a, k);
        }
    }

    #[test]
    fn curves_start_and_end_where_they_should() {
        for f in [ease_out, ease_out_back, smooth] {
            assert!((f(0.0)).abs() < 1e-6 && (f(1.0) - 1.0).abs() < 1e-6);
            assert_eq!((f(-1.0), f(2.0)), (f(0.0), f(1.0)), "held outside 0..1");
        }
        assert!(ease_out(0.5) > 0.5, "fast at first");
        assert!((0..100).any(|i| ease_out_back(i as f32 / 100.0) > 1.0), "the pop goes past 1");
        assert!((0..100).all(|i| ease_out(i as f32 / 100.0) <= 1.0), "the slide never does");
        assert_eq!((lerp_in(0.5, 1.0, 2.0), lerp_in(2.0, 1.0, 2.0), lerp_in(9.0, 1.0, 2.0)), (0.0, 0.5, 1.0));
        assert!(bump(0.0, 0.0, 1.0).abs() < 1e-6 && (bump(0.5, 0.0, 1.0) - 1.0).abs() < 1e-6 && bump(1.0, 0.0, 1.0).abs() < 1e-5);
    }

    #[test]
    fn between_two_pings_nothing_moves_and_the_wait_ends_as_the_next_one_starts() {
        for period in [CURVE_PING_S, 3.0] {
            for i in 0..400 {
                let age = i as f32 * 0.0137;
                let lit = ping_every(age, period).is_some_and(|(_, a)| a > 0.0);
                let left = ping_rest_left(age, period);
                assert_eq!(left == 0.0, lit, "age {age}, period {period}");
                if !lit {
                    assert!(ping_every(age + left + 1e-3, period).is_some_and(|(_, a)| a > 0.0), "lit again when the wait ends");
                }
            }
        }
    }

    #[test]
    fn the_temperature_curve_draws_in_then_pings_again_and_again() {
        assert_eq!((curve_drawn(0.0), curve_drawn(CURVE_DRAW_S), curve_drawn(9.0)), (0.0, 1.0, 1.0));
        assert!(curve_dot_age(0.0, 0) < 0.0 && curve_dot_age(0.2, 0) > 0.0, "a dot starts after the line is under way");
        assert!(curve_dot_age(0.5, 4) < curve_dot_age(0.5, 0), "later dots start later");
        assert_eq!((curve_label(0.0, 0), curve_label(9.0, 4)), (0.0, 1.0));
        assert_eq!(ping_every(0.0, CURVE_PING_S), None, "no ping while the line is drawing");
        let (_, early) = ping_every(CURVE_DRAW_S + 0.3, CURVE_PING_S).unwrap();
        let (_, late) = ping_every(CURVE_DRAW_S + 0.3 + CURVE_PING_S * 40.0, CURVE_PING_S).unwrap();
        assert!((early - late).abs() < 1e-3, "the same ping, however long the page stays open");
        let (k0, a0) = ping_every(CURVE_DRAW_S, CURVE_PING_S).unwrap();
        let (k1, a1) = ping_every(CURVE_DRAW_S + CURVE_PING_S * 0.5, CURVE_PING_S).unwrap();
        assert!(k0 == 0.0 && k1 > k0 && k1 <= 1.0 && a0 > a1, "spreads and fades");
        assert!(ping_every(CURVE_DRAW_S + CURVE_PING_S * 0.9, CURVE_PING_S).is_some_and(|(k, a)| k == 1.0 && a == 0.0), "gone before the next ping starts");
        assert!(CURVE_ENTRY_S >= CURVE_DRAW_S);
        let lit = |period: f32| (0..1000).filter(|i| ping_every(CURVE_DRAW_S + *i as f32 * period / 1000.0, period).is_some_and(|(_, a)| a > 0.0)).count();
        assert!(lit(3.0) < lit(CURVE_PING_S), "a longer period rests longer between pings");
        assert_eq!(ping_every(CURVE_DRAW_S + 2.0, 3.0), Some((1.0, 0.0)), "at rest between two slow pings");
    }

    #[test]
    fn the_blue_dot_is_the_column_of_the_hour_it_is_now() {
        assert_eq!(now_column(2, 2, 5), Some(0));
        assert_eq!(now_column(2, 4, 5), Some(0), "between two columns it stays on the one just passed");
        assert_eq!(now_column(2, 5, 5), Some(1));
        assert_eq!(now_column(2, 14, 5), Some(4));
        assert_eq!(now_column(2, 17, 5), None, "data older than the last column: none");
        assert_eq!(now_column(22, 1, 5), Some(1), "across midnight");
        assert_eq!(now_column(2, 2, 0), None);
    }

    #[test]
    fn approach_covers_most_of_the_way_by_its_time() {
        assert_eq!(approach(0.0, 0.3), 0.0);
        let k = approach(0.3, 0.3);
        assert!(k > 0.94 && k < 0.96, "{k}");
    }

    #[test]
    fn follow_closes_in_on_its_goal_whatever_the_frame_rate() {
        let (mut a, mut b) = (0.0, 0.0);
        for _ in 0..60 {
            a = follow(a, 1.0, 1.0 / 60.0, LIST_GLIDE_RATE);
        }
        for _ in 0..30 {
            b = follow(b, 1.0, 1.0 / 30.0, LIST_GLIDE_RATE);
        }
        assert!((a - b).abs() < 1e-4 && a > 0.99, "{a} {b}");
        assert_eq!(follow(0.5, 0.5, 0.1, BARS_RATE), 0.5);
    }

    #[test]
    fn a_page_change_is_seen_sliding_and_ends_in_place() {
        let m = PageMorph::start(None, 1, 2, 1);
        assert_eq!((m.at(0.0).alpha_of(1), m.at(0.0).alpha_of(2)), (1.0, 0.0));
        assert_eq!((m.at(1.0).alpha_of(1), m.at(1.0).alpha_of(2)), (0.0, 1.0));
        let at = |t: f32, page: i32| m.at(t).layers().find(|l| l.page == page).unwrap();
        let (old, new) = (at(0.15, 1), at(0.15, 2));
        assert!(old.a > 0.4 && old.x < -0.3, "the old page is still seen while it slides away: {old:?}");
        assert!(new.a > 0.4 && new.x < 0.65, "the new page is seen while it slides in: {new:?}");
        assert!(at(0.3, 1).a < 0.01 && at(0.3, 2).a > 0.99, "no ghost: the old page is gone and the new one fully shown by 30%");
        assert_eq!(at(1.0, 2).x, 0.0, "the new page ends exactly in place");
    }

    #[test]
    fn a_click_during_a_page_change_carries_on_from_what_is_on_screen() {
        let step = 0.07 / PAGE_MORPH_S;
        let mut m = PageMorph::start(None, 0, 1, 1);
        let mut page = 1;
        for _ in 0..4 {
            let running = m.at(step);
            let before: Vec<_> = running.layers().filter(|l| l.a > PAGE_UNSEEN).collect();
            m = PageMorph::start(Some(&running), page, page + 1, 1);
            page += 1;
            for l in &before {
                let after = m.layers().find(|n| n.page == l.page).expect("a page on screen never vanishes at a click");
                assert!((after.x - l.x).abs() < 1e-4 && (after.a - l.a).abs() < 1e-4, "page {} jumped: {l:?} to {after:?}", l.page);
            }
            assert!(m.at(0.25).alpha_of(page) > 0.4, "the clicked page shows at once while pages are changing");
        }
        let back = PageMorph::start(Some(&m.at(step)), page, page - 1, -1);
        let was = m.at(step).layers().find(|l| l.page == page - 1).unwrap();
        let now = back.layers().find(|l| l.page == page - 1).unwrap();
        assert!((now.x - was.x).abs() < 1e-4 && (now.a - was.a).abs() < 1e-4, "going back picks the page up where it is");
        let settled = PageMorph::start(Some(&m.at(1.0)), page, page + 1, 1);
        assert_eq!(settled, PageMorph::start(None, page, page + 1, 1), "after a change ends the next one starts fresh");
    }

    #[test]
    fn every_tuning_settles_exactly_on_its_goal_without_a_big_overshoot() {
        for (t, travel) in [(Tuning::NOTCH, 100.0), (Tuning::LYRIC_SCROLL, 3.0), (Tuning::LYRIC_HIGHLIGHT, 1.0)] {
            for dt in [0.004, 0.016, 0.033, 0.1] {
                let mut s = Spring::at(0.0);
                let mut peak = 0.0f32;
                let mut frames = 0;
                while s.step(travel, dt, t) {
                    peak = peak.max(s.pos);
                    frames += 1;
                    assert!(frames < 5000, "{t:?} did not settle at dt={dt}");
                }
                assert_eq!((s.pos, s.vel), (travel, 0.0));
                assert!(peak <= travel * 1.05, "{t:?} dt={dt}: overshoot {peak}");
            }
        }
    }
}
