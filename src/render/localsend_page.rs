use super::*;
use crate::localsend::{format_bytes, Snapshot};

const LEFT_W: f32 = 148.0;
const DIV_X: f32 = 158.0;
const RIGHT_X: f32 = 168.0;
const TOP_Y: f32 = 36.0;
const BOT_Y: f32 = 156.0;
const MAX_DEVICES: usize = 3;
const DEV_ROW_Y: f32 = 58.0;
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
        out.push((Button::LsCancel, r(cl + 34.0, BOT_Y - 24.0, 80.0, 22.0)));
    } else if has_queued {
        out.push((Button::LsClear, r(cl + LEFT_W - 44.0, TOP_Y + 4.0, 40.0, 18.0)));
    } else {
        out.push((Button::LsPick, r(cl + 8.0, TOP_Y + 80.0, 64.0, 22.0)));
        out.push((Button::LsPaste, r(cl + 76.0, TOP_Y + 80.0, 64.0, 22.0)));
    }

    let rx = cl + RIGHT_X;
    let rw = (cw - RIGHT_X).max(60.0);
    if has_incoming {
        let bw = (rw - 8.0) / 2.0;
        out.push((Button::LsAccept, r(rx, BOT_Y - 26.0, bw, 24.0)));
        out.push((Button::LsDecline, r(rx + bw + 8.0, BOT_Y - 26.0, bw, 24.0)));
    } else {
        out.push((Button::LsRefresh, r(rx + rw - 22.0, TOP_Y, 22.0, 20.0)));
        for i in 0..devices.min(MAX_DEVICES) {
            out.push((Button::LsSend(i), r(rx, DEV_ROW_Y + i as f32 * DEV_ROW_H, rw, DEV_ROW_H - 3.0)));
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
            // Left column: transfer ring, queued files, or drop zone
            let box_r = rect(cl, TOP_Y * s, cl + LEFT_W * s, BOT_Y * s);
            if let Some(ref tr_state) = snap.transfer {
                let cx = cl + (LEFT_W * 0.5) * s;
                let cy = (TOP_Y + 42.0) * s;
                let ring_c = if tr_state.error.is_some() { CORAL } else { GREEN };
                let prog = if tr_state.done { 1.0 } else { tr_state.progress.clamp(0.0, 1.0) };
                self.draw_ring_on(
                    (cx, cy),
                    56.0 * s,
                    5.0 * s,
                    prog,
                    ring_c,
                    color(ring_c.0 * 0.22, ring_c.1 * 0.22, ring_c.2 * 0.22, a),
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
                    rect(cx - 28.0 * s, cy - 12.0 * s, cx + 28.0 * s, cy + 12.0 * s),
                    center,
                    grey(1.0, a),
                )?;
                let sub = if let Some(ref err) = tr_state.error {
                    err.as_str()
                } else if tr_state.done {
                    tr("Hoàn tất", "Done")
                } else if tr_state.sending {
                    tr("Đang gửi…", "Sending…")
                } else {
                    tr("Đang nhận…", "Receiving…")
                };
                text(
                    sub,
                    F_LABEL,
                    rect(cl + 4.0 * s, (TOP_Y + 74.0) * s, cl + (LEFT_W - 4.0) * s, (TOP_Y + 92.0) * s),
                    center,
                    if tr_state.error.is_some() { solid(CORAL, a) } else { grey(0.82, a) },
                )?;
                if let Some(cb) = rect_of(Button::LsCancel) {
                    let hot = hovered == Some(Button::LsCancel);
                    rt.FillRoundedRectangle(&rounded(cb, 8.0 * s), &self.brush(grey(if hot { 0.2 } else { 0.12 }, a))?);
                    let lbl = if tr_state.done || tr_state.error.is_some() {
                        tr("Xong", "Reset")
                    } else {
                        tr("Hủy", "Cancel")
                    };
                    text(lbl, F_LABEL, cb, center, grey(if hot { 1.0 } else { 0.78 }, a))?;
                }
            } else {
                rt.FillRoundedRectangle(&rounded(box_r, 12.0 * s), &self.brush(grey(0.08, a))?);
                let stroke = self.factory.CreateStrokeStyle(
                    &D2D1_STROKE_STYLE_PROPERTIES {
                        dashStyle: D2D1_DASH_STYLE_DASH,
                        ..Default::default()
                    },
                    None,
                )?;
                rt.DrawRoundedRectangle(&rounded(box_r, 12.0 * s), &self.brush(grey(0.24, a))?, 1.0 * s, Some(&stroke));

                if snap.queued.is_empty() {
                    text(
                        ICON_UPLOAD,
                        F_ICON,
                        rect(cl, (TOP_Y + 14.0) * s, cl + LEFT_W * s, (TOP_Y + 42.0) * s),
                        center,
                        grey(0.72, a),
                    )?;
                    text(
                        tr("Thả file vào đây", "Drop files here"),
                        F_BODY,
                        rect(cl + 6.0 * s, (TOP_Y + 44.0) * s, cl + (LEFT_W - 6.0) * s, (TOP_Y + 64.0) * s),
                        center,
                        grey(0.88, a),
                    )?;
                    for (btn, lbl) in [
                        (Button::LsPick, tr("Chọn file", "Pick")),
                        (Button::LsPaste, tr("Dán chữ", "Paste")),
                    ] {
                        if let Some(br) = rect_of(btn) {
                            let hot = hovered == Some(btn);
                            rt.FillRoundedRectangle(&rounded(br, 7.0 * s), &self.brush(grey(if hot { 0.24 } else { 0.14 }, a))?);
                            text(lbl, F_LABEL, br, center, grey(if hot { 1.0 } else { 0.85 }, a))?;
                        }
                    }
                } else {
                    let title = format!("{} {}", snap.queued.len(), tr("mục chờ", "ready"));
                    text(&title, F_LABEL, rect(cl + 8.0 * s, (TOP_Y + 5.0) * s, cl + (LEFT_W - 46.0) * s, (TOP_Y + 23.0) * s), lead, grey(0.65, a))?;
                    if let Some(cb) = rect_of(Button::LsClear) {
                        let hot = hovered == Some(Button::LsClear);
                        text(tr("Xóa", "Clear"), F_LABEL, cb, trail, grey(if hot { 1.0 } else { 0.55 }, a))?;
                    }
                    for (i, item) in snap.queued.iter().take(2).enumerate() {
                        let y = (TOP_Y + 28.0 + i as f32 * 26.0) * s;
                        let row_r = rect(cl + 7.0 * s, y, cl + (LEFT_W - 7.0) * s, y + 22.0 * s);
                        rt.FillRoundedRectangle(&rounded(row_r, 6.0 * s), &self.brush(grey(0.10, a))?);
                        text(&item.name, F_SMALL, rect(row_r.left + 6.0 * s, y, row_r.right - 44.0 * s, y + 22.0 * s), lead, grey(0.92, a))?;
                        let sz = if item.text.is_some() { "Text".into() } else { format_bytes(item.size) };
                        text(&sz, F_LABEL, rect(row_r.right - 42.0 * s, y, row_r.right - 5.0 * s, y + 22.0 * s), trail, grey(0.55, a))?;
                    }
                    let hint = if snap.queued.len() > 2 {
                        format!("+{} {} →", snap.queued.len() - 2, tr("khác", "more"))
                    } else {
                        tr("Bấm máy bên phải →", "Pick device →").into()
                    };
                    text(&hint, F_LABEL, rect(cl + 6.0 * s, (BOT_Y - 22.0) * s, cl + (LEFT_W - 6.0) * s, (BOT_Y - 4.0) * s), center, solid(GREEN, a * 0.9))?;
                }
            }

            // Vertical subtle divider
            let dx = cl + DIV_X * s;
            rt.FillRectangle(&rect(dx, (TOP_Y + 4.0) * s, dx + 1.0 * s, (BOT_Y - 4.0) * s), &self.brush(grey(0.12, a))?);

            // Right column: status bar + device list or incoming card
            let rx = cl + RIGHT_X * s;
            let status_dot = D2D1_ELLIPSE {
                point: Vector2 { X: rx + 4.0 * s, Y: (TOP_Y + 10.0) * s },
                radiusX: 3.0 * s,
                radiusY: 3.0 * s,
            };
            rt.FillEllipse(&status_dot, &self.brush(solid(if snap.active { GREEN } else { YELLOW }, a))?);
            let hdr = format!("{} · {}", snap.alias, snap.port);
            text(&hdr, F_LABEL, rect(rx + 12.0 * s, TOP_Y * s, cr - 26.0 * s, (TOP_Y + 20.0) * s), lead, grey(0.65, a))?;

            if let Some(ref inc) = snap.incoming {
                let card = rect(rx, (TOP_Y + 24.0) * s, cr, (BOT_Y - 32.0) * s);
                rt.FillRoundedRectangle(&rounded(card, 10.0 * s), &self.brush(grey(0.12, a))?);
                text(
                    inc.from_type.glyph(),
                    F_ICON,
                    rect(card.left + 8.0 * s, card.top + 8.0 * s, card.left + 32.0 * s, card.top + 32.0 * s),
                    center,
                    grey(0.9, a),
                )?;
                text(
                    &inc.from_alias,
                    F_BODY,
                    rect(card.left + 34.0 * s, card.top + 8.0 * s, card.right - 8.0 * s, card.top + 28.0 * s),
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
                    rect(card.left + 10.0 * s, card.top + 32.0 * s, card.right - 10.0 * s, card.bottom - 6.0 * s),
                    lead,
                    grey(0.7, a),
                )?;
                if let Some(ab) = rect_of(Button::LsAccept) {
                    let hot = hovered == Some(Button::LsAccept);
                    rt.FillRoundedRectangle(&rounded(ab, 8.0 * s), &self.brush(solid(GREEN, if hot { a } else { a * 0.85 }))?);
                    text(tr("Nhận", "Accept"), F_BODY, ab, center, color(0.0, 0.0, 0.0, a))?;
                }
                if let Some(db) = rect_of(Button::LsDecline) {
                    let hot = hovered == Some(Button::LsDecline);
                    rt.FillRoundedRectangle(&rounded(db, 8.0 * s), &self.brush(grey(if hot { 0.24 } else { 0.14 }, a))?);
                    text(tr("Từ chối", "Decline"), F_BODY, db, center, grey(0.9, a))?;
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
                            &self.brush(grey(0.18, a))?,
                        );
                    }
                    text(ICON_REFRESH, F_SMALL_ICON, rb, center, grey(if hot { 1.0 } else { 0.65 }, a))?;
                }
                if snap.devices.is_empty() {
                    text(
                        ICON_SHARE,
                        F_ICON,
                        rect(rx, (DEV_ROW_Y + 14.0) * s, cr, (DEV_ROW_Y + 38.0) * s),
                        center,
                        grey(0.4, a),
                    )?;
                    text(
                        tr("Đang tìm máy cùng Wi-Fi…", "Looking for nearby devices…"),
                        F_LABEL,
                        rect(rx, (DEV_ROW_Y + 42.0) * s, cr, (DEV_ROW_Y + 62.0) * s),
                        center,
                        grey(0.55, a),
                    )?;
                } else {
                    for (i, dev) in snap.devices.iter().take(MAX_DEVICES).enumerate() {
                        if let Some(dr) = rect_of(Button::LsSend(i)) {
                            let hot = hovered == Some(Button::LsSend(i));
                            rt.FillRoundedRectangle(
                                &rounded(dr, 8.0 * s),
                                &self.brush(grey(if hot { 0.18 } else { 0.10 }, a))?,
                            );
                            text(
                                dev.device_type.glyph(),
                                F_SMALL_ICON,
                                rect(dr.left + 6.0 * s, dr.top, dr.left + 26.0 * s, dr.bottom),
                                center,
                                grey(0.85, a),
                            )?;
                            text(
                                &dev.alias,
                                F_BODY,
                                rect(dr.left + 28.0 * s, dr.top + 1.0 * s, dr.right - 52.0 * s, dr.top + 17.0 * s),
                                lead,
                                grey(1.0, a),
                            )?;
                            let sub = if dev.model.is_empty() {
                                format!("{} · {}", dev.device_type.label(), dev.ip)
                            } else {
                                format!("{} · {}", dev.model, dev.ip)
                            };
                            text(
                                &sub,
                                F_LABEL,
                                rect(dr.left + 28.0 * s, dr.top + 15.0 * s, dr.right - 52.0 * s, dr.bottom),
                                lead,
                                grey(0.5, a),
                            )?;
                            let tag = if !snap.queued.is_empty() { tr("Gửi", "Send") } else { tr("Sẵn", "Ready") };
                            let tc = if !snap.queued.is_empty() { solid(GREEN, a) } else { grey(0.45, a) };
                            text(tag, F_LABEL, rect(dr.right - 48.0 * s, dr.top, dr.right - 8.0 * s, dr.bottom), trail, tc)?;
                        }
                    }
                }
            }
        }
        Ok(())
    }
}
