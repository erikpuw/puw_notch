use super::*;
use crate::calendar::{self as cal, CalView};

impl Renderer {
    pub(super) fn draw_calendar(
        &self,
        text: &dyn Fn(&str, usize, D2D_RECT_F, DWRITE_TEXT_ALIGNMENT, D2D1_COLOR_F) -> Result<()>,
        width: &dyn Fn(&str, usize) -> f32,
        hover_disc: &dyn Fn(Button) -> Result<()>,
        btns: &[(Button, D2D_RECT_F)],
        fonts: &[IDWriteTextFormat],
        c: &CalView,
        (cl, _cr): (f32, f32),
        s: f32,
        a: f32,
        hovered: Option<Button>,
    ) -> Result<()> {
        let rt = &self.rt;
        let center = DWRITE_TEXT_ALIGNMENT_CENTER;
        let lang = crate::i18n::lang();
        let rect_of = |b: Button| btns.iter().find(|(x, _)| *x == b).map(|(_, r)| *r);
        let zone = c.zone.filter(|_| c.lunar_on);
        unsafe {
            let sel = c.sel.max(1);
            let big = zone.map_or(sel, |z| cal::lunar(c.year, c.month, sel, z).day);
            let total = CAL_LEFT_H + if c.zone.is_some() { CAL_SWITCH_H } else { 0.0 };
            let top = CAL_TOP + (CAL_BLOCK_H - total) / 2.0;
            let col_box = |y0: f32, y1: f32| rect(cl, (top + y0) * s, cl + CAL_LEFT_W * s, (top + y1) * s);
            text(&big.to_string(), F_DAY, col_box(0.0, 52.0), center, grey(1.0, a))?;
            text(cal::weekday_long(cal::weekday(c.year, c.month, sel), lang), F_TITLE, col_box(58.0, 76.0), center, grey(1.0, a))?;
            if let Some(z) = c.zone {
                let other = if c.lunar_on {
                    match lang { crate::i18n::Lang::Vi => format!("{sel}/{} dương lịch", c.month), crate::i18n::Lang::En => format!("Solar {sel}/{}", c.month), crate::i18n::Lang::Zh => format!("{}/{} 阳历", c.month, sel) }
                } else {
                    let l = cal::lunar(c.year, c.month, sel, z);
                    let m = if l.leap {
                        match lang { crate::i18n::Lang::Vi => format!("{} nhuận", l.month), crate::i18n::Lang::En => format!("{} leap", l.month), crate::i18n::Lang::Zh => format!("闰{}月", l.month) }
                    } else {
                        l.month.to_string()
                    };
                    match lang { crate::i18n::Lang::Vi => format!("{}/{m} âm lịch", l.day), crate::i18n::Lang::En => format!("Lunar {}/{m}", l.day), crate::i18n::Lang::Zh => format!("农历{m}月{}日", l.day) }
                };
                text(&other, F_LABEL, col_box(79.0, 95.0), center, grey(0.55, a))?;
            }
            if c.zone.is_some() {
                let pill = col_box(102.0, 124.0);
                let px = cl + (CAL_LEFT_W - 2.0 * CAL_SEG_W - 4.0) / 2.0 * s;
                let bar = rect(px, pill.top, px + (2.0 * CAL_SEG_W + 4.0) * s, pill.bottom);
                rt.FillRoundedRectangle(&rounded(bar, (bar.bottom - bar.top) / 2.0), &self.brush(grey(0.12, a))?);
                for (k, label) in [(false, tr("Dương", "Solar", "公历")), (true, tr("Âm", "Lunar", "农历"))] {
                    let x = bar.left + 2.0 * s + if k { CAL_SEG_W * s } else { 0.0 };
                    let seg = rect(x, bar.top + 2.0 * s, x + CAL_SEG_W * s, bar.bottom - 2.0 * s);
                    let on = c.lunar_on == k;
                    if on {
                        rt.FillRoundedRectangle(&rounded(seg, (seg.bottom - seg.top) / 2.0), &self.brush(grey(1.0, a))?);
                    }
                    let ink = if on { grey(0.05, a) } else if hovered == Some(Button::CalMode(k)) { grey(1.0, a) } else { grey(0.75, a) };
                    text(label, F_LABEL, seg, center, ink)?;
                }
            }

            let gx = cl + CAL_GRID_X * s;
            let head = rect(gx + CAL_COL_W * s, CAL_TITLE_Y * s, gx + 6.0 * CAL_COL_W * s, (CAL_TITLE_Y + 20.0) * s);
            let title = match zone {
                Some(z) => cal::lunar_title(c.year, c.month, z, lang),
                None => cal::month_title(c.year, c.month, lang),
            };
            text(&title, F_TITLE, head, center, grey(1.0, a))?;
            for (b, glyph) in [(Button::CalPrev, ICON_LEFT), (Button::CalNext, ICON_RIGHT)] {
                if let Some(r) = rect_of(b) {
                    hover_disc(b)?;
                    text(glyph, F_SMALL_ICON, r, center, if hovered == Some(b) { grey(1.0, a) } else { grey(0.55, a) })?;
                }
            }
            for k in 0..7u32 {
                let x = gx + k as f32 * CAL_COL_W * s;
                text(cal::weekday_short(k, lang), F_LABEL, rect(x, CAL_HEAD_Y * s, x + CAL_COL_W * s, (CAL_HEAD_Y + 15.0) * s), center, grey(0.46, a))?;
            }
            for i in 0..42usize {
                let (cy, cm, day, in_month) = cal::cell_date(c.year, c.month, i);
                let (col, row) = ((i % 7) as f32, (i / 7) as f32);
                let cell = rect(gx + col * CAL_COL_W * s, (CAL_ROW0 + row * CAL_ROW_H) * s, gx + (col + 1.0) * CAL_COL_W * s, (CAL_ROW0 + (row + 1.0) * CAL_ROW_H) * s);
                let l = zone.map(|z| cal::lunar(cy, cm, day, z));
                let is_lunar_first = l.is_some_and(|l| l.day == 1);
                let label = match l {
                    Some(l) if l.day == 1 => format!("1/{}", l.month),
                    Some(l) => l.day.to_string(),
                    None => day.to_string(),
                };
                let today = in_month && c.today == (cy, cm, day);
                let selected = in_month && day == sel;
                let font = if today || (in_month && is_lunar_first) { F_CAL_BOLD } else { F_CAL };
                let mx = ((cell.left + cell.right) / 2.0).round();
                let my = ((cell.top + cell.bottom) / 2.0).round();
                let half_h = (CAL_CHIP_H * s / 2.0).round();
                let half_w = if is_lunar_first {
                    (((width(&label, font) / s + 9.0).max(CAL_CHIP_H) * s) / 2.0).round()
                } else {
                    half_h
                };
                let chip = rect(mx - half_w, my - half_h, mx + half_w, my + half_h);
                if today {
                    rt.FillRoundedRectangle(&rounded(chip, half_h), &self.brush(color(GREEN.0, GREEN.1, GREEN.2, a))?);
                } else if selected {
                    let inner = rect(chip.left + 0.5, chip.top + 0.5, chip.right - 0.5, chip.bottom - 0.5);
                    rt.DrawRoundedRectangle(&rounded(inner, half_h - 0.5), &self.brush(grey(0.7, a))?, 1.0 * s, None);
                } else if hovered == Some(Button::CalCell(i)) {
                    rt.FillRoundedRectangle(&rounded(chip, half_h), &self.brush(grey(0.14, a))?);
                }
                let ink = if today {
                    color(0.02, 0.13, 0.04, a)
                } else if !in_month {
                    grey(if hovered == Some(Button::CalCell(i)) { 0.45 } else { 0.24 }, a)
                } else if is_lunar_first {
                    color(YELLOW.0, YELLOW.1, YELLOW.2, a)
                } else {
                    grey(0.92, a)
                };
                self.day_number(&label, &fonts[font], mx, my, ink)?;
            }
        }
        Ok(())
    }

    pub(super) fn day_number(&self, label: &str, format: &IDWriteTextFormat, mx: f32, my: f32, ink: D2D1_COLOR_F) -> Result<()> {
        unsafe {
            let u: Vec<u16> = label.encode_utf16().collect();
            let layout = self.dw.CreateTextLayout(&u, format, 200.0, 200.0)?;
            let om = layout.GetOverhangMetrics()?;
            let ink_cx = (-om.left + (200.0 + om.right)) / 2.0;
            let ink_cy = (-om.top + (200.0 + om.bottom)) / 2.0;
            self.rt.DrawTextLayout(Vector2 { X: mx - ink_cx, Y: my - ink_cy }, &layout, &self.brush(glass::vibrant_text(ink, self.glass))?, D2D1_DRAW_TEXT_OPTIONS_NONE);
        }
        Ok(())
    }
}
