use super::*;

const CHARGE_RING: f32 = 28.0;

impl Renderer {
    pub(super) fn draw_banner(
        &self,
        c: &Ctx,
        t: &Toast,
        banner_line: &Option<(&'static icons::Icon, Vec<ID2D1PathGeometry>)>,
        banner_image: &Option<ID2D1Bitmap>,
        banner_app: &Option<ID2D1Bitmap>,
        banner_prev_app: &Option<ID2D1Bitmap>,
    ) -> Result<bool> {
        let rt = &self.rt;
        let Ctx { v, s, l, r, cx, nh, shape, text, width, micon, .. } = *c;
        let center = DWRITE_TEXT_ALIGNMENT_CENTER;
        let lead = DWRITE_TEXT_ALIGNMENT_LEADING;
        let trail = DWRITE_TEXT_ALIGNMENT_TRAILING;
        let mut icon_busy = false;
        let fade = |from: f32, span: f32| ((nh - from * s) / (span * s)).clamp(0.0, 1.0);
        unsafe {
            let a = fade(30.0, 18.0);
            let kind = t.kind();
            let swapping = kind == BannerKind::Notification && self.banner_prev.is_some() && self.banner_swap < 1.0;
            let p = self.banner_swap.clamp(0.0, 1.0);
            let e = anim::ease_out(p);
            let same_app = self.banner_prev.as_ref().is_some_and(|prev| prev.app == t.app && prev.app_id == t.app_id);
            let d = 36.0 * s;
            let icon_mid = match kind {
                BannerKind::Approval => (10.0 + v.size[1] - 42.0) / 2.0 * s,
                BannerKind::Status => nh / 2.0,
                BannerKind::Notification => nh / 2.0 + 2.0 * s,
            };
            let (ix, iy) = (l + 18.0 * s, icon_mid - d / 2.0);
            let icon = t.icon.unwrap_or(ICON_BELL);
            let (mx, my) = (ix + d / 2.0, iy + d / 2.0);
            let base = { let mut b = Matrix3x2::default(); rt.GetTransform(&mut b); b };
            if swapping {
                rt.PushAxisAlignedClip(&rect(l, 0.0, r, nh), D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
            }
            let age = v.banner_age;
            let (pop_scale, pop_alpha) = icons::pop(age);
            let pop = translate(-mx, -my) * scaling(pop_scale) * translate(mx, my);
            let charge = t.badge.as_deref().and_then(|b| b.trim_end_matches('%').parse::<u8>().ok()).filter(|_| matches!(icon, ICON_PLUG | ICON_BATTERY));
            let draw_notif_icon = |img: &Option<ID2D1Bitmap>, dy: f32, sc: f32, alpha: f32| -> Result<()> {
                let tr_icon = translate(-mx, -my) * scaling(sc) * translate(mx, my + dy);
                rt.SetTransform(&(tr_icon * base));
                match img {
                    Some(img) => {
                        let size = img.GetSize();
                        let k = d / size.width.max(size.height);
                        let brush = rt.CreateBitmapBrush(img, None, None)?;
                        brush.SetTransform(&(scaling(k) * translate(ix, iy)));
                        brush.SetOpacity(alpha);
                        rt.FillRoundedRectangle(&rounded(rect(ix, iy, ix + d, iy + d), 9.0 * s), &brush);
                    }
                    None => micon("banner", icon, F_BANNER_ICON, rect(ix, iy, ix + d, iy + d), grey(1.0, alpha))?,
                }
                rt.SetTransform(&base);
                Ok(())
            };
            if let Some(percent) = charge {
                icon_busy = age < anim::ICON_MOTION_S;
                let rise = anim::ease_out((age / anim::ICON_MOTION_S).clamp(0.0, 1.0));
                let shown = Battery { percent: (percent as f32 * rise).round() as u8, charging: true, saver: false };
                rt.SetTransform(&(pop * base));
                self.draw_battery_ring((mx, my), CHARGE_RING * s, &shown, a * pop_alpha)?;
                rt.SetTransform(&base);
            } else if kind == BannerKind::Notification && swapping && !same_app {
                let a_out = a * (1.0 - p * 1.8).clamp(0.0, 1.0);
                let a_in = a * ((p - 0.15) / 0.85).clamp(0.0, 1.0);
                if a_out > 0.01 {
                    draw_notif_icon(banner_prev_app, -12.0 * s * e, 1.0 - 0.18 * e, a_out)?;
                }
                if a_in > 0.01 {
                    draw_notif_icon(banner_app, 12.0 * s * (1.0 - e), 0.82 + 0.18 * e, a_in)?;
                }
            } else if kind == BannerKind::Notification && banner_app.is_some() {
                let pulse = if swapping && same_app { 1.0 + 0.08 * (p * std::f32::consts::PI).sin() } else { pop_scale };
                let alpha = if swapping && same_app { a } else { a * pop_alpha };
                draw_notif_icon(banner_app, 0.0, pulse, alpha)?;
            } else if let Some((ic, geoms)) = &banner_line {
                icon_busy = age < anim::ICON_MOTION_S;
                let size = LINE_ICON * s;
                let view = scaling(size / ic.vb) * translate(mx - size / 2.0, my - size / 2.0);
                let groups = icons::motion(ic.anim, age);
                for (part, geo) in ic.parts.iter().zip(geoms) {
                    let g = groups.get(part.g as usize).copied().unwrap_or(icons::Motion::STILL);
                    let (ox, oy) = ic.origins.get(part.g as usize).copied().unwrap_or((0.0, 0.0));
                    let local = translate(-ox, -oy) * rotation(g.rot) * scaling(g.scale) * translate(ox + g.dx, oy + g.dy);
                    let alpha = a * pop_alpha * g.alpha * groups.get(part.a as usize).map_or(1.0, |m| m.alpha);
                    rt.SetTransform(&(local * view * pop * base));
                    rt.DrawGeometry(geo, &self.brush(grey(1.0, alpha))?, ic.sw, &self.round);
                }
                rt.SetTransform(&base);
            } else if icon == ICON_DROP {
                icon_busy = age < anim::ICON_MOTION_S;
                let hop = icons::drop_motion(age).dy * (LINE_ICON * s / 24.0);
                rt.SetTransform(&(pop * translate(0.0, hop) * base));
                let g = self.water_drop(mx, my, 24.0 * s)?;
                rt.FillGeometry(&g, &self.brush(color(BLUE.0, BLUE.1, BLUE.2, a * pop_alpha))?, None);
                rt.SetTransform(&base);
            } else {
                let c = match icon {
                    ICON_DONE => color(GREEN.0, GREEN.1, GREEN.2, a),
                    ICON_FAILED => color(LOW_RED.0, LOW_RED.1, LOW_RED.2, a),
                    _ => grey(1.0, a),
                };
                micon("banner", icon, F_BANNER_ICON, rect(ix, iy, ix + d, iy + d), c)?;
            }
            let tl = ix + d + 12.0 * s;
            let mut tr = r - 22.0 * s;
            match kind {
                BannerKind::Status => {
                    if let Some(b) = &t.badge {
                        text(b, F_BADGE, rect(tr - 80.0 * s, 0.0, tr, nh + 4.0 * s), trail, grey(1.0, a))?;
                        tr -= 86.0 * s;
                    }
                    let mid = if t.rows.is_empty() { nh / 2.0 } else { 26.0 * s };
                    let (title_top, body_top, bar_y) = if t.level.is_some() {
                        (mid - 15.0 * s, 0.0, mid + 9.0 * s)
                    } else if t.body.is_empty() {
                        (mid - 9.0 * s, 0.0, 0.0)
                    } else {
                        (mid - 17.0 * s, mid + 1.0 * s, 0.0)
                    };
                    text(&t.title, F_TITLE, rect(tl, title_top, tr, title_top + 18.0 * s), lead, grey(1.0, a))?;
                    match t.level {
                        Some(level) => {
                            let th = 5.0 * s;
                            let bar = |right: f32| rounded(rect(tl, bar_y - th / 2.0, right, bar_y + th / 2.0), th / 2.0);
                            rt.FillRoundedRectangle(&bar(tr), &self.brush(grey(0.25, a))?);
                            rt.FillRoundedRectangle(&bar(tl + (tr - tl) * level.clamp(0.0, 1.0)), &self.brush(grey(1.0, a))?);
                        }
                        None => text(&t.body, F_BODY, rect(tl, body_top, tr, body_top + 16.0 * s), lead, grey(0.75, a))?,
                    }
                    for (i, row) in t.rows.iter().enumerate() {
                        let top = (40.0 + notch::ROW_H * i as f32) * s;
                        let age = row.at.elapsed().as_secs_f32();
                        icon_busy |= age < 0.4;
                        let (k, alpha) = icons::pop(age);
                        let (dx, dy) = (tl + 7.5 * s, top + 10.5 * s);
                        let ra = a * alpha;
                        if let Some(glyph) = row.icon {
                            let waiting = row.state == RowState::Wait;
                            let (icon_ink, name_ink) = if waiting { (grey(0.45, ra), color(0.58, 0.64, 0.72, ra * 0.8)) } else { (grey(1.0, ra), grey(0.9, ra)) };
                            text(glyph, F_ICON, rect(tl - 1.0 * s, top + 2.0 * s, tl + 17.0 * s, top + 20.0 * s), center, icon_ink)?;
                            let end = if row.value.is_some() || waiting { tr - 52.0 * s } else { tr };
                            text(&row.text, F_BODY, rect(tl + ROW_DOT_W * s, top + 3.0 * s, end, top + 19.0 * s), lead, name_ink)?;
                            if waiting {
                                icon_busy = true;
                                self.draw_spinner((tr - 9.0 * s, top + 11.0 * s), 5.5 * s, 1.5 * s, age, ra)?;
                            } else if let Some(v) = &row.value {
                                let ink = if row.low { color(LOW_RED.0, LOW_RED.1, LOW_RED.2, ra) } else { grey(1.0, ra) };
                                text(v, F_TITLE, rect(tr - 50.0 * s, top + 2.0 * s, tr, top + 20.0 * s), trail, ink)?;
                            }
                            continue;
                        }
                        if i + 1 < t.rows.len() {
                            let hue = if row.state == RowState::Done { color(GREEN.0, GREEN.1, GREEN.2, ra * 0.35) } else { color(0.58, 0.64, 0.72, ra * 0.2) };
                            rt.DrawLine(Vector2 { X: dx, Y: dy + 9.5 * s }, Vector2 { X: dx, Y: top + (notch::ROW_H + 1.0) * s }, &self.brush(hue)?, 1.5 * s, &self.round);
                        }
                        let r = 7.5 * s;
                        let ring = D2D1_ELLIPSE { point: Vector2 { X: dx, Y: dy }, radiusX: r - 0.75 * s, radiusY: r - 0.75 * s };
                        let track = self.brush(color(0.58, 0.64, 0.72, ra * if row.state == RowState::Wait { 0.3 } else { 0.35 }))?;
                        match row.state {
                            RowState::Done | RowState::Failed => {
                                let tint = if row.state == RowState::Done { GREEN } else { LOW_RED };
                                let hue = self.brush(color(tint.0, tint.1, tint.2, ra))?;
                                let ring_k = D2D1_ELLIPSE { radiusX: ring.radiusX * k, radiusY: ring.radiusY * k, ..ring };
                                rt.FillEllipse(&ring_k, &self.brush(color(0.0, 0.0, 0.0, ra))?);
                                rt.DrawEllipse(&ring_k, &hue, 1.5 * s, None);
                                let (ink, u) = (hue, 0.9 * k * s);
                                let mark: [((f32, f32), (f32, f32)); 2] = if row.state == RowState::Done {
                                    [((-3.5, 0.2), (-1.2, 2.5)), ((-1.2, 2.5), (3.5, -2.5))]
                                } else {
                                    [((-2.8, -2.8), (2.8, 2.8)), ((-2.8, 2.8), (2.8, -2.8))]
                                };
                                for ((x0, y0), (x1, y1)) in mark {
                                    rt.DrawLine(Vector2 { X: dx + x0 * u, Y: dy + y0 * u }, Vector2 { X: dx + x1 * u, Y: dy + y1 * u }, &ink, 1.7 * s, &self.round);
                                }
                            }
                            RowState::Todo => rt.DrawEllipse(&ring, &track, 1.5 * s, None),
                            RowState::Wait => {
                                icon_busy = true;
                                self.draw_spinner((dx, dy), r - 0.75 * s, 1.5 * s, age, ra)?;
                            }
                        }
                        let ink = match row.state {
                            RowState::Todo => grey(0.6, ra),
                            RowState::Failed => color(1.0, 0.65, 0.65, ra),
                            _ => grey(0.88, ra),
                        };
                        text(&row.text, F_BODY, rect(tl + ROW_DOT_W * s, top + 3.0 * s, tr, top + 19.0 * s), lead, ink)?;
                    }
                }
                BannerKind::Notification => {
                    if t.image.is_some() {
                        let (bw, bh) = (BANNER_IMAGE_W * s, BANNER_IMAGE_H * s);
                        let (bx, by) = (r - 18.0 * s - bw, nh / 2.0 - bh / 2.0 + 2.0 * s);
                        tr = bx - BANNER_IMAGE_GAP * s;
                        match &banner_image {
                            Some(img) => {
                                let size = img.GetSize();
                                let k = (bw / size.width).min(bh / size.height);
                                let (w, h) = (size.width * k, size.height * k);
                                let (x, y) = (bx + (bw - w) / 2.0, by + (bh - h) / 2.0);
                                let brush = rt.CreateBitmapBrush(img, None, None)?;
                                brush.SetTransform(&(scaling(k) * translate(x, y)));
                                brush.SetOpacity(a);
                                rt.FillRoundedRectangle(&rounded(rect(x, y, x + w, y + h), 5.0 * s), &brush);
                            }
                            None => rt.FillRoundedRectangle(&rounded(rect(bx, by, bx + bw, by + bh), 5.0 * s), &self.brush(grey(0.2, a))?),
                        }
                    }
                    if let Some(b) = &t.badge {
                        text(b, F_BADGE, rect(tr - 80.0 * s, 0.0, tr, nh + 4.0 * s), trail, grey(1.0, a))?;
                        tr -= 86.0 * s;
                    }
                    let has_close = t.image.is_some() || t.open.is_some();
                    let mut badge_left = tr;
                    if has_close {
                        let b = banner_close(cx, s, v.size[0], self.style == notch::Style::Pill);
                        let (x, y, k) = ((b.left + b.right) / 2.0, (b.top + b.bottom) / 2.0, 3.8 * s);
                        let bg_a = if self.close_hot { 0.24 } else { 0.12 };
                        rt.FillEllipse(&D2D1_ELLIPSE { point: Vector2 { X: x, Y: y }, radiusX: 9.5 * s, radiusY: 9.5 * s }, &self.brush(grey(1.0, a * bg_a))?);
                        let ink = self.brush(grey(if self.close_hot { 0.98 } else { 0.78 }, a))?;
                        rt.DrawLine(Vector2 { X: x - k, Y: y - k }, Vector2 { X: x + k, Y: y + k }, &ink, 1.5 * s, &self.round);
                        rt.DrawLine(Vector2 { X: x - k, Y: y + k }, Vector2 { X: x + k, Y: y - k }, &ink, 1.5 * s, &self.round);
                        badge_left = b.left - 5.0 * s;
                    }
                    if self.banner_queued > 0 {
                        let tag = format!("+{}", self.banner_queued);
                        let pw = (width(&tag, F_LABEL) + 10.0 * s).max(22.0 * s);
                        let pr = if has_close { badge_left } else { r - 12.0 * s };
                        let pl = pr - pw;
                        let pill = rect(pl, 4.5 * s, pr, 19.5 * s);
                        rt.FillRoundedRectangle(&rounded(pill, 7.5 * s), &self.brush(grey(1.0, a * 0.14))?);
                        text(&tag, F_LABEL, pill, center, grey(0.92, a))?;
                        badge_left = pl - 6.0 * s;
                    }
                    let mut head = tr;
                    if t.image.is_none() {
                        let w = width(v.time, F_CLOCK_BOLD) + 14.0 * s;
                        text(v.time, F_CLOCK_BOLD, rect(tr - w, 24.0 * s, tr, 42.0 * s), trail, grey(1.0, a))?;
                        head = tr - w;
                    }
                    let app_r = head.min(badge_left);
                    let top = notch::BANNER_TEXT_TOP * s;
                    let bottom = (nh - 7.0 * s).max(top + notch::BANNER_LINE_H * s);
                    if swapping {
                        let prev = self.banner_prev.as_ref().unwrap();
                        let a_in = a * ((p - 0.12) / 0.88).clamp(0.0, 1.0);
                        let dx_in = 28.0 * s * (1.0 - e);
                        if same_app {
                            let a_out = a * (1.0 - p * 1.6).clamp(0.0, 1.0);
                            let dy_out = 14.0 * s * e;
                            text(&t.app, F_LABEL, rect(tl, 8.0 * s, app_r, 24.0 * s), lead, grey(0.6, a))?;
                            if a_out > 0.01 {
                                text(&prev.title, F_TITLE, rect(tl, 24.0 * s + dy_out, head, 42.0 * s + dy_out), lead, grey(1.0, a_out))?;
                                text(&prev.body, F_BODY_WRAP, rect(tl, top + dy_out, tr, bottom + dy_out), lead, grey(0.75, a_out))?;
                            }
                            if a_in > 0.01 {
                                text(&t.title, F_TITLE, rect(tl + dx_in, 24.0 * s, head + dx_in, 42.0 * s), lead, grey(1.0, a_in))?;
                                text(&t.body, F_BODY_WRAP, rect(tl + dx_in, top, tr + dx_in, bottom), lead, grey(0.75, a_in))?;
                            }
                        } else {
                            let a_out = a * (1.0 - p * 1.7).clamp(0.0, 1.0);
                            let dx_out = -22.0 * s * e;
                            if a_out > 0.01 {
                                text(&prev.app, F_LABEL, rect(tl + dx_out, 8.0 * s, app_r + dx_out, 24.0 * s), lead, grey(0.6, a_out))?;
                                text(&prev.title, F_TITLE, rect(tl + dx_out, 24.0 * s, head + dx_out, 42.0 * s), lead, grey(1.0, a_out))?;
                                text(&prev.body, F_BODY_WRAP, rect(tl + dx_out, top, tr + dx_out, bottom), lead, grey(0.75, a_out))?;
                            }
                            if a_in > 0.01 {
                                text(&t.app, F_LABEL, rect(tl + dx_in, 8.0 * s, app_r + dx_in, 24.0 * s), lead, grey(0.6, a_in))?;
                                text(&t.title, F_TITLE, rect(tl + dx_in, 24.0 * s, head + dx_in, 42.0 * s), lead, grey(1.0, a_in))?;
                                text(&t.body, F_BODY_WRAP, rect(tl + dx_in, top, tr + dx_in, bottom), lead, grey(0.75, a_in))?;
                            }
                        }
                    } else {
                        text(&t.app, F_LABEL, rect(tl, 8.0 * s, app_r, 24.0 * s), lead, grey(0.6, a))?;
                        text(&t.title, F_TITLE, rect(tl, 24.0 * s, head, 42.0 * s), lead, grey(1.0, a))?;
                        text(&t.body, F_BODY_WRAP, rect(tl, top, tr, bottom), lead, grey(0.75, a))?;
                    }
                }
                BannerKind::Approval => {
                    let left = (1.0 - age / approve::BANNER.as_secs_f32()).clamp(0.0, 1.0);
                    icon_busy |= left > 0.0;
                    if left > 0.0 {
                        let mix = |p: (f32, f32, f32), q: (f32, f32, f32), k: f32| (p.0 + (q.0 - p.0) * k, p.1 + (q.1 - p.1) * k, p.2 + (q.2 - p.2) * k);
                        let c = if left > 0.45 { GREEN } else if left > 0.25 { mix(YELLOW, GREEN, (left - 0.25) / 0.2) } else { mix((1.0, 0.3, 0.25), YELLOW, (left / 0.25).min(1.0)) };
                        let top = nh - COUNTDOWN_H * s;
                        let params = D2D1_LAYER_PARAMETERS { contentBounds: rect(l, top, r, nh), geometricMask: std::mem::ManuallyDrop::new(Some(shape.clone().into())),
                            maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, maskTransform: Matrix3x2::identity(), opacity: 1.0,
                            opacityBrush: std::mem::ManuallyDrop::new(None), layerOptions: D2D1_LAYER_OPTIONS_NONE };
                        rt.PushLayer(&params, None);
                        rt.FillRectangle(&rect(l, top, l + (r - l) * left, nh), &self.brush(color(c.0, c.1, c.2, a))?);
                        rt.PopLayer();
                        drop(std::mem::ManuallyDrop::into_inner(params.geometricMask));
                    }
                    for (k, (b, label)) in approve_buttons(cx, s, v.size[0], v.size[1], &t.choices).into_iter().zip(&t.choices).enumerate() {
                        let ink = if k == 0 { color(0.02, 0.13, 0.04, a) } else { grey(1.0, a) };
                        let r = (b.bottom - b.top) / 2.0;
                        if k == 0 {
                            rt.FillRoundedRectangle(&rounded(b, r), &self.brush(color(GREEN.0, GREEN.1, GREEN.2, a))?);
                        } else {
                            let edge = 0.5 * s;
                            rt.DrawRoundedRectangle(&rounded(rect(b.left + edge, b.top + edge, b.right - edge, b.bottom - edge), r - edge), &self.brush(grey(0.28, a))?, 1.0 * s, None);
                        }
                        text(label, F_LABEL, rect(b.left, b.top - 1.0 * s, b.right, b.bottom - 1.0 * s), center, ink)?;
                    }
                    text(&t.app, F_LABEL, rect(tl, 8.0 * s, tr, 24.0 * s), lead, grey(0.6, a))?;
                    text(&t.title, F_TITLE, rect(tl, 24.0 * s, tr, 42.0 * s), lead, grey(1.0, a))?;
                    text(&t.body, F_BODY_WRAP, rect(tl, notch::BANNER_TEXT_TOP * s, tr, (nh - 40.0 * s).max(notch::BANNER_TEXT_TOP * s + notch::BANNER_LINE_H * s)), lead, grey(0.75, a))?;
                }
            }
            if swapping {
                rt.PopAxisAlignedClip();
            }
        }
        Ok(icon_busy)
    }
}

impl Renderer {
    fn draw_spinner(&self, (x, y): (f32, f32), radius: f32, width: f32, age: f32, a: f32) -> Result<()> {
        let rt = &self.rt;
        let ring = D2D1_ELLIPSE { point: Vector2 { X: x, Y: y }, radiusX: radius, radiusY: radius };
        let head = age / 0.85 * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
        let step = std::f32::consts::FRAC_PI_2 / 6.0;
        let on_ring = |a: f32| Vector2 { X: x + radius * a.cos(), Y: y + radius * a.sin() };
        unsafe {
            rt.DrawEllipse(&ring, &self.brush(color(0.58, 0.64, 0.72, a * 0.3))?, width, None);
            let arc = self.brush(color(BLUE.0, BLUE.1, BLUE.2, a))?;
            for j in 0..6 {
                let a0 = head + j as f32 * step;
                rt.DrawLine(on_ring(a0), on_ring(a0 + step), &arc, width * 1.07, &self.round);
            }
        }
        Ok(())
    }
}
