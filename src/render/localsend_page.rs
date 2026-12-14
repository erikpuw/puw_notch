use super::*;
use crate::localsend::{format_bytes, Snapshot};

const LEFT_W: f32 = 152.0;
const RIGHT_X: f32 = 166.0;
const TOP_Y: f32 = 36.0;
const BOT_Y: f32 = 156.0;
const MAX_DEVICES: usize = 3;
const DEV_ROW_Y: f32 = 60.0;
const DEV_ROW_H: f32 = 32.0;

const ICON_SHARE: &str = "\u{E72D}";
const ICON_REFRESH: &str = "\u{E72C}";
const ICON_UPLOAD: &str = "\u{E898}";

pub(super) fn buttons(
    r: &dyn Fn(f32, f32, f32, f32) -> D2D_RECT_F,
    cl: f32,
    cw: f32,
    devices: usize,
    mask: usize,
) -> Vec<(Button, D2D_RECT_F)> {
    let has_queued = (mask & 1) != 0;
    let has_transfer = (mask & 2) != 0;
    let has_incoming = (mask & 4) != 0;
    let mut out = Vec::new();

    if has_transfer {
        out.push((Button::LsCancel, r(cl + 36.0, BOT_Y - 26.0, 80.0, 20.0)));
    } else if has_queued {
        out.push((Button::LsClear, r(cl + LEFT_W - 44.0, TOP_Y + 6.0, 38.0, 18.0)));
    } else {
        out.push((Button::LsPick, r(cl + 10.0, TOP_Y + 86.0, 64.0, 22.0)));
        out.push((Button::LsPaste, r(cl + 78.0, TOP_Y + 86.0, 64.0, 22.0)));
    }

    let rx = cl + RIGHT_X;
    let rw = (cw - RIGHT_X).max(60.0);
    if has_incoming {
        let bw = (rw - 8.0) / 2.0;
        out.push((Button::LsAccept, r(rx, BOT_Y - 26.0, bw, 24.0)));
        out.push((Button::LsDecline, r(rx + bw + 8.0, BOT_Y - 26.0, bw, 24.0)));
    } else {
        out.push((Button::LsRefresh, r(rx + rw - 22.0, TOP_Y, 22.0, 20.0)));
        if devices == 0 {
            let bw = 88.0;
            let gap = 8.0;
            let sx = rx + (rw - (bw * 2.0 + gap)) * 0.5;
            out.push((Button::LsAppStore, r(sx, BOT_Y - 24.0, bw, 22.0)));
            out.push((Button::LsPlayStore, r(sx + bw + gap, BOT_Y - 24.0, bw, 22.0)));
        } else {
            for i in 0..devices.min(MAX_DEVICES) {
                out.push((
                    Button::LsSend(i),
                    r(rx, DEV_ROW_Y + i as f32 * DEV_ROW_H, rw, DEV_ROW_H - 4.0),
                ));
            }
        }
    }
    out
}

impl Renderer {
    pub(super) fn draw_localsend(
        &self,
        text: &dyn Fn(&str, usize, D2D_RECT_F, DWRITE_TEXT_ALIGNMENT, D2D1_COLOR_F) -> Result<()>,
        btns: &[(Button, D2D_RECT_F)],
        snap: &Snapshot,
        (cl, cr): (f32, f32),
        s: f32,
        a: f32,
        hovered: Option<Button>,
    ) -> Result<()> {
        let rt = &self.rt;
        let (center, lead, trail) = (
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_TEXT_ALIGNMENT_TRAILING,
        );
        let rect_of = |b: Button| btns.iter().find(|(x, _)| *x == b).map(|(_, r)| *r);
        let solid = |c: (f32, f32, f32), alpha: f32| color(c.0, c.1, c.2, alpha);

        unsafe {
            // Left column: unified translucent Liquid Glass card (adaptive light/dark via grey(1.0, a * k))
            let box_r = rect(cl, TOP_Y * s, cl + LEFT_W * s, BOT_Y * s);
            rt.FillRoundedRectangle(&rounded(box_r, 14.0 * s), &self.brush(grey(1.0, a * 0.065))?);
            rt.DrawRoundedRectangle(
                &rounded(box_r, 14.0 * s),
                &self.brush(grey(1.0, a * 0.12))?,
                1.0 * s,
                None,
            );
            rt.FillRectangle(
                &rect(box_r.left + 12.0 * s, box_r.top, box_r.right - 12.0 * s, box_r.top + 1.0 * s),
                &self.brush(grey(1.0, a * 0.14))?,
            );

            if let Some(ref tr_state) = snap.transfer {
                let cx = cl + (LEFT_W * 0.5) * s;
                let cy = (TOP_Y + 38.0) * s;
                let ring_c = if tr_state.error.is_some() { CORAL } else { GREEN };
                let prog = if tr_state.done { 1.0 } else { tr_state.progress.clamp(0.0, 1.0) };
                self.draw_ring_on(
                    (cx, cy),
                    52.0 * s,
                    4.5 * s,
                    prog,
                    ring_c,
                    color(ring_c.0, ring_c.1, ring_c.2, a * 0.2),
                    a,
                )?;
                let pct_txt = if tr_state.done {
                    "\u{E73E}".to_string()
                } else if tr_state.error.is_some() {
                    "!".to_string()
                } else {
                    format!("{}%", (prog * 100.0).round() as u32)
                };
                text(
                    &pct_txt,
                    if tr_state.done { F_ICON } else { F_BODY },
                    rect(cx - 26.0 * s, cy - 12.0 * s, cx + 26.0 * s, cy + 12.0 * s),
                    center,
                    grey(1.0, a),
                )?;
                let sub = if let Some(ref err) = tr_state.error {
                    err.as_str()
                } else if tr_state.done {
                    tr("Đã xong", "Done")
                } else if tr_state.sending {
                    tr("Đang gửi…", "Sending…")
                } else {
                    tr("Đang nhận…", "Receiving…")
                };
                text(
                    sub,
                    F_LABEL,
                    rect(cl + 8.0 * s, (TOP_Y + 69.0) * s, cl + (LEFT_W - 8.0) * s, (TOP_Y + 87.0) * s),
                    center,
                    if tr_state.error.is_some() { solid(CORAL, a) } else { grey(1.0, a * 0.8) },
                )?;
                if let Some(cb) = rect_of(Button::LsCancel) {
                    let hot = hovered == Some(Button::LsCancel);
                    rt.FillRoundedRectangle(
                        &rounded(cb, 10.0 * s),
                        &self.brush(grey(1.0, a * if hot { 0.24 } else { 0.14 }))?,
                    );
                    let lbl = if tr_state.done || tr_state.error.is_some() {
                        tr("Xong", "Reset")
                    } else {
                        tr("Hủy", "Cancel")
                    };
                    text(lbl, F_LABEL, cb, center, grey(1.0, a * if hot { 1.0 } else { 0.85 }))?;
                }
            } else if snap.queued.is_empty() {
                let cx = cl + (LEFT_W * 0.5) * s;
                let cy = (TOP_Y + 30.0) * s;
                rt.FillEllipse(
                    &D2D1_ELLIPSE { point: Vector2 { X: cx, Y: cy }, radiusX: 17.0 * s, radiusY: 17.0 * s },
                    &self.brush(grey(1.0, a * 0.10))?,
                );
                text(
                    ICON_UPLOAD,
                    F_SMALL_ICON,
                    rect(cx - 17.0 * s, cy - 17.0 * s, cx + 17.0 * s, cy + 17.0 * s),
                    center,
                    grey(1.0, a * 0.88),
                )?;
                text(
                    tr("Thả tệp vào đây", "Drop files here"),
                    F_BODY,
                    rect(cl + 8.0 * s, (TOP_Y + 54.0) * s, cl + (LEFT_W - 8.0) * s, (TOP_Y + 74.0) * s),
                    center,
                    grey(1.0, a * 0.92),
                )?;
                for (btn, lbl, primary) in [
                    (Button::LsPick, tr("Chọn tệp", "Pick file"), true),
                    (Button::LsPaste, tr("Dán chữ", "Paste"), false),
                ] {
                    if let Some(br) = rect_of(btn) {
                        let hot = hovered == Some(btn);
                        let bg = match (primary, hot) {
                            (true, true) => 0.28,
                            (true, false) => 0.18,
                            (false, true) => 0.16,
                            (false, false) => 0.08,
                        };
                        rt.FillRoundedRectangle(&rounded(br, 11.0 * s), &self.brush(grey(1.0, a * bg))?);
                        let fg = if primary || hot { 1.0 } else { 0.8 };
                        text(lbl, F_LABEL, br, center, grey(1.0, a * fg))?;
                    }
                }
            } else {
                let title = format!("{} {}", snap.queued.len(), tr("tệp", "items"));
                text(
                    &title,
                    F_LABEL,
                    rect(cl + 10.0 * s, (TOP_Y + 6.0) * s, cl + (LEFT_W - 48.0) * s, (TOP_Y + 24.0) * s),
                    lead,
                    grey(1.0, a * 0.6),
                )?;
                if let Some(cb) = rect_of(Button::LsClear) {
                    let hot = hovered == Some(Button::LsClear);
                    text(tr("Xóa", "Clear"), F_LABEL, cb, trail, grey(1.0, a * if hot { 1.0 } else { 0.55 }))?;
                }
                for (i, item) in snap.queued.iter().take(2).enumerate() {
                    let y = (TOP_Y + 28.0 + i as f32 * 28.0) * s;
                    let row_r = rect(cl + 8.0 * s, y, cl + (LEFT_W - 8.0) * s, y + 24.0 * s);
                    rt.FillRoundedRectangle(&rounded(row_r, 8.0 * s), &self.brush(grey(1.0, a * 0.09))?);
                    text(
                        &item.name,
                        F_SMALL,
                        rect(row_r.left + 7.0 * s, y, row_r.right - 44.0 * s, y + 24.0 * s),
                        lead,
                        grey(1.0, a * 0.92),
                    )?;
                    let sz = if item.text.is_some() { "Text".into() } else { format_bytes(item.size) };
                    text(
                        &sz,
                        F_LABEL,
                        rect(row_r.right - 42.0 * s, y, row_r.right - 6.0 * s, y + 24.0 * s),
                        trail,
                        grey(1.0, a * 0.55),
                    )?;
                }
                let hint = if snap.queued.len() > 2 {
                    format!("+{} {} · {}", snap.queued.len() - 2, tr("khác", "more"), tr("Chọn máy", "Pick device"))
                } else {
                    tr("Chọn máy bên phải", "Pick device on right").into()
                };
                text(
                    &hint,
                    F_LABEL,
                    rect(cl + 8.0 * s, (BOT_Y - 22.0) * s, cl + (LEFT_W - 8.0) * s, (BOT_Y - 4.0) * s),
                    center,
                    solid(GREEN, a * 0.92),
                )?;
            }

            // Right column: clean breathing gap, inset header & AirDrop-style device list
            let rx = cl + RIGHT_X * s;
            text(
                tr("Thiết bị gần đây", "Nearby devices"),
                F_LABEL,
                rect(rx + 2.0 * s, TOP_Y * s, cr - 26.0 * s, (TOP_Y + 20.0) * s),
                lead,
                grey(1.0, a * 0.55),
            )?;

            if let Some(ref inc) = snap.incoming {
                let card = rect(rx, (TOP_Y + 24.0) * s, cr, (BOT_Y - 32.0) * s);
                rt.FillRoundedRectangle(&rounded(card, 12.0 * s), &self.brush(grey(1.0, a * 0.09))?);
                rt.DrawRoundedRectangle(&rounded(card, 12.0 * s), &self.brush(grey(1.0, a * 0.14))?, 1.0 * s, None);
                let av = (card.left + 20.0 * s, card.top + 20.0 * s);
                rt.FillEllipse(
                    &D2D1_ELLIPSE { point: Vector2 { X: av.0, Y: av.1 }, radiusX: 12.0 * s, radiusY: 12.0 * s },
                    &self.brush(grey(1.0, a * 0.12))?,
                );
                text(
                    inc.from_type.glyph(),
                    F_SMALL_ICON,
                    rect(av.0 - 12.0 * s, av.1 - 12.0 * s, av.0 + 12.0 * s, av.1 + 12.0 * s),
                    center,
                    grey(1.0, a * 0.92),
                )?;
                text(
                    &inc.from_alias,
                    F_BODY,
                    rect(card.left + 38.0 * s, card.top + 9.0 * s, card.right - 10.0 * s, card.top + 29.0 * s),
                    lead,
                    grey(1.0, a),
                )?;
                let desc = if let Some(ref txt) = inc.text_preview {
                    format!("{}: {}", tr("Chữ", "Text"), txt.chars().take(28).collect::<String>())
                } else {
                    format!("{} {} ({})", inc.file_count, tr("tệp", "files"), format_bytes(inc.total_bytes))
                };
                text(
                    &desc,
                    F_LABEL,
                    rect(card.left + 12.0 * s, card.top + 34.0 * s, card.right - 10.0 * s, card.bottom - 6.0 * s),
                    lead,
                    grey(1.0, a * 0.68),
                )?;
                if let Some(ab) = rect_of(Button::LsAccept) {
                    let hot = hovered == Some(Button::LsAccept);
                    rt.FillRoundedRectangle(
                        &rounded(ab, 10.0 * s),
                        &self.brush(solid(GREEN, if hot { a } else { a * 0.88 }))?,
                    );
                    text(tr("Nhận", "Accept"), F_BODY, ab, center, color(0.0, 0.0, 0.0, a))?;
                }
                if let Some(db) = rect_of(Button::LsDecline) {
                    let hot = hovered == Some(Button::LsDecline);
                    rt.FillRoundedRectangle(
                        &rounded(db, 10.0 * s),
                        &self.brush(grey(1.0, a * if hot { 0.22 } else { 0.12 }))?,
                    );
                    text(tr("Từ chối", "Decline"), F_BODY, db, center, grey(1.0, a * 0.9))?;
                }
            } else {
                if let Some(rb) = rect_of(Button::LsRefresh) {
                    let hot = hovered == Some(Button::LsRefresh);
                    if hot {
                        rt.FillEllipse(
                            &D2D1_ELLIPSE {
                                point: Vector2 { X: (rb.left + rb.right) / 2.0, Y: (rb.top + rb.bottom) / 2.0 },
                                radiusX: 10.0 * s,
                                radiusY: 10.0 * s,
                            },
                            &self.brush(grey(1.0, a * 0.12))?,
                        );
                    }
                    text(ICON_REFRESH, F_SMALL_ICON, rb, center, grey(1.0, a * if hot { 1.0 } else { 0.6 }))?;
                }
                if snap.devices.is_empty() {
                    let mid_x = (rx + cr) * 0.5;
                    let mid_y = (DEV_ROW_Y + 14.0) * s;
                    rt.FillEllipse(
                        &D2D1_ELLIPSE { point: Vector2 { X: mid_x, Y: mid_y }, radiusX: 13.5 * s, radiusY: 13.5 * s },
                        &self.brush(grey(1.0, a * 0.08))?,
                    );
                    text(
                        ICON_SHARE,
                        F_SMALL_ICON,
                        rect(mid_x - 13.5 * s, mid_y - 13.5 * s, mid_x + 13.5 * s, mid_y + 13.5 * s),
                        center,
                        grey(1.0, a * 0.55),
                    )?;
                    text(
                        tr("Chưa thấy thiết bị", "No devices nearby"),
                        F_BODY,
                        rect(rx, (DEV_ROW_Y + 32.0) * s, cr, (DEV_ROW_Y + 49.0) * s),
                        center,
                        grey(1.0, a * 0.78),
                    )?;
                    text(
                        tr("Mở LocalSend cùng Wi-Fi", "Open LocalSend on the same Wi-Fi"),
                        F_LABEL,
                        rect(rx, (DEV_ROW_Y + 49.0) * s, cr, (DEV_ROW_Y + 65.0) * s),
                        center,
                        grey(1.0, a * 0.45),
                    )?;
                    for (btn, lbl) in [
                        (Button::LsAppStore, "App Store"),
                        (Button::LsPlayStore, tr("CH Play", "Google Play")),
                    ] {
                        if let Some(br) = rect_of(btn) {
                            let hot = hovered == Some(btn);
                            rt.FillRoundedRectangle(
                                &rounded(br, 11.0 * s),
                                &self.brush(grey(1.0, a * if hot { 0.20 } else { 0.10 }))?,
                            );
                            let ink_c = grey(1.0, a * if hot { 1.0 } else { 0.85 });
                            let ink = self.brush(ink_c)?;
                            let (ix, iy) = (br.left + 13.0 * s, (br.top + br.bottom) * 0.5);
                            if btn == Button::LsAppStore {
                                let sw = 1.35 * s;
                                rt.DrawLine(Vector2 { X: ix, Y: iy - 4.2 * s }, Vector2 { X: ix - 3.6 * s, Y: iy + 3.8 * s }, &ink, sw, &self.round);
                                rt.DrawLine(Vector2 { X: ix, Y: iy - 4.2 * s }, Vector2 { X: ix + 3.6 * s, Y: iy + 3.8 * s }, &ink, sw, &self.round);
                                rt.DrawLine(Vector2 { X: ix - 4.2 * s, Y: iy + 1.5 * s }, Vector2 { X: ix + 4.2 * s, Y: iy + 1.5 * s }, &ink, sw, &self.round);
                            } else {
                                let tri = self.factory.CreatePathGeometry()?;
                                let sink = tri.Open()?;
                                sink.BeginFigure(Vector2 { X: ix - 3.2 * s, Y: iy - 4.2 * s }, D2D1_FIGURE_BEGIN_FILLED);
                                sink.AddLine(Vector2 { X: ix + 4.2 * s, Y: iy });
                                sink.AddLine(Vector2 { X: ix - 3.2 * s, Y: iy + 4.2 * s });
                                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                                sink.Close()?;
                                rt.FillGeometry(&tri, &ink, None);
                            }
                            text(
                                lbl,
                                F_LABEL,
                                rect(br.left + 21.0 * s, br.top, br.right - 6.0 * s, br.bottom),
                                center,
                                ink_c,
                            )?;
                        }
                    }
                } else {
                    for (i, dev) in snap.devices.iter().take(MAX_DEVICES).enumerate() {
                        if let Some(dr) = rect_of(Button::LsSend(i)) {
                            let hot = hovered == Some(Button::LsSend(i));
                            rt.FillRoundedRectangle(
                                &rounded(dr, 10.0 * s),
                                &self.brush(grey(1.0, a * if hot { 0.16 } else { 0.07 }))?,
                            );
                            let av = (dr.left + 16.0 * s, (dr.top + dr.bottom) * 0.5);
                            rt.FillEllipse(
                                &D2D1_ELLIPSE { point: Vector2 { X: av.0, Y: av.1 }, radiusX: 11.0 * s, radiusY: 11.0 * s },
                                &self.brush(grey(1.0, a * 0.12))?,
                            );
                            text(
                                dev.device_type.glyph(),
                                F_SMALL_ICON,
                                rect(av.0 - 11.0 * s, av.1 - 11.0 * s, av.0 + 11.0 * s, av.1 + 11.0 * s),
                                center,
                                grey(1.0, a * 0.9),
                            )?;
                            text(
                                &dev.alias,
                                F_BODY,
                                rect(dr.left + 33.0 * s, dr.top + 1.0 * s, dr.right - 56.0 * s, dr.top + 16.0 * s),
                                lead,
                                grey(1.0, a),
                            )?;
                            let sub = if dev.model.is_empty() { dev.device_type.label() } else { dev.model.as_str() };
                            text(
                                sub,
                                F_LABEL,
                                rect(dr.left + 33.0 * s, dr.top + 14.0 * s, dr.right - 56.0 * s, dr.bottom),
                                lead,
                                grey(1.0, a * 0.5),
                            )?;
                            if !snap.queued.is_empty() {
                                let chip = rect(dr.right - 46.0 * s, dr.top + 5.0 * s, dr.right - 6.0 * s, dr.bottom - 5.0 * s);
                                rt.FillRoundedRectangle(
                                    &rounded(chip, 9.0 * s),
                                    &self.brush(solid(GREEN, a * if hot { 0.30 } else { 0.20 }))?,
                                );
                                text(tr("Gửi", "Send"), F_LABEL, chip, center, solid(GREEN, a))?;
                            } else {
                                text(
                                    tr("Sẵn sàng", "Ready"),
                                    F_LABEL,
                                    rect(dr.right - 54.0 * s, dr.top, dr.right - 8.0 * s, dr.bottom),
                                    trail,
                                    grey(1.0, a * 0.42),
                                )?;
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }
}
