//! Drawing and HTML for the layout planner.

use crate::fmt::{input_val, len_html, len_text, unit_word};
use crate::plan::{size_label_u, Frame, Plan};
use crate::svg::Plot;
use crate::{esc, tpl};
use std::fmt::Write;

/// One colour per fill area (by list position), so frames show the segment they belong to.
const AREA_COLOURS: [&str; 6] = ["#2f7ae5", "#e8590c", "#2f9e44", "#9c36b5", "#0c8599", "#d6336c"];

impl Plan {
    /// The colour of a fill area, and the short tag its frames carry ("S1" for Segment 1).
    pub fn area_mark(&self, id: u32) -> Option<(&'static str, String)> {
        let i = self.areas.iter().position(|a| a.id == id)?;
        let a = &self.areas[i];
        let first = a.name.trim().chars().next().map(|c| c.to_ascii_uppercase()).filter(|c| c.is_alphabetic()).unwrap_or('A');
        Some((AREA_COLOURS[i % AREA_COLOURS.len()], format!("{first}{}", i + 1)))
    }

    pub fn canvas(&self) -> String {
        let pl = Plot::new(self.ww, self.wh, self.view_w, self.view_h, self.cm, true);
        let (tw, th) = (pl.tw(), pl.th());
        let px = |v: f64| v / tw * 100.0;
        let py = |v: f64| v / th * 100.0;
        // the stage never grows past its drawn size, so rulers and labels keep their size on small walls
        let mut o = format!("<div class=\"lp-stage\" style=\"width:{:.0}px\">", pl.tw());
        o.push_str(&pl.open("plot lp-svg", "id=\"lp-svgel\" aria-hidden=\"true\""));
        o.push_str(&pl.paper(self.grid));
        if !self.photo.is_empty() {
            // the photo at its own position and scale, clipped to the wall
            let (x, y, w, h) = self.photo_rect.unwrap_or((0.0, 0.0, self.ww, self.wh));
            let _ = write!(
                o,
                "<clipPath id=\"photoclip\"><rect x=\"{:.1}\" y=\"0\" width=\"{:.1}\" height=\"{:.1}\"/></clipPath><image clip-path=\"url(#photoclip)\" href=\"{}\" x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" preserveAspectRatio=\"none\" opacity=\"0.55\"/>",
                pl.lx,
                pl.pw,
                pl.ph,
                esc(&self.photo),
                pl.x(x),
                pl.y(y + h),
                w * pl.s(),
                h * pl.s()
            );
        }
        let s = pl.s();
        let (tw0, th0) = (pl.tw(), pl.th());
        let pxp = |v: f64| v / tw0 * 100.0;
        let pyp = |v: f64| v / th0 * 100.0;
        let mut overlays = String::new();
        // keep-out zones: their keep distance on the wall, and draggable overlays
        for z in &self.zones {
            let k = z.keep();
            let _ = write!(
                o,
                "<rect class=\"zkeep\" x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"3\"/>",
                pl.x(k.0),
                pl.y(k.1 + k.3),
                k.2 * s,
                k.3 * s
            );
        }
        // upper hanging limit, with the wall above it shaded
        if self.limit.is_some() {
            let mut xs = vec![0.0, self.ww];
            xs.extend(self.profile_breaks_x().into_iter().filter(|v| *v > 0.0 && *v < self.ww));
            xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let mut line = String::new();
            for x in &xs {
                // not clamped to the wall top: the clip keeps the true angle on every segment
                let y = self.limit_y(*x).unwrap_or(self.wh);
                let _ = write!(line, "{:.1},{:.1} ", pl.x(*x), pl.y(y));
            }
            let _ = write!(
                o,
                "<clipPath id=\"limclip\"><rect x=\"{:.1}\" y=\"0\" width=\"{:.1}\" height=\"{:.1}\"/></clipPath><g clip-path=\"url(#limclip)\"><polygon class=\"limfill\" points=\"{line}{:.1},{:.1} {:.1},{:.1}\"/><polyline class=\"limline\" fill=\"none\" points=\"{line}\"/></g>",
                pl.lx,
                pl.pw,
                pl.ph,
                pl.x(self.ww),
                -10000.0,
                pl.x(0.0),
                -10000.0
            );
            let lx = self.ww * 0.04;
            let ly = self.limit_y(lx).unwrap_or(self.wh).min(self.wh);
            let _ = write!(o, "<text class=\"limlbl\" x=\"{:.1}\" y=\"{:.1}\">Upper limit</text>", pl.x(lx), (pl.y(ly) - 5.0).max(12.0));
        }
        for (i, z) in self.zones.iter().enumerate() {
            let _ = write!(
                overlays,
                "<button type=\"button\" class=\"zb\" data-zone=\"{i}\" aria-label=\"{} zone, drag to move\" style=\"left:{:.3}%;top:{:.3}%;width:{:.3}%;height:{:.3}%\"><span>{}</span></button>",
                esc(&z.kind),
                pxp(pl.x(z.x)),
                pyp(pl.y(z.y + z.h)),
                pxp(z.w * s),
                pyp(z.h * s),
                esc(&z.kind)
            );
        }
        // fill areas: a dashed outline and a tab to drag it by
        for a in &self.areas {
            let col = self.area_mark(a.id).map(|m| m.0).unwrap_or(AREA_COLOURS[0]);
            if a.edge > 0.0 {
                // where Auto fit may put the area's frames: beyond it by the overlap, or inside by the distance
                let (x, y, w, h) = a.fit_box();
                let _ = write!(
                    o,
                    "<rect class=\"area-edge\" x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" style=\"--ac:{col}\"/>",
                    pl.x(x),
                    pl.y(y + h),
                    w * s,
                    h * s
                );
            }
            let _ = write!(
                o,
                "<rect class=\"area{}\" x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"2\" style=\"--ac:{col}\"/>",
                if a.locked { " locked" } else { "" },
                pl.x(a.x),
                pl.y(a.y + a.h),
                a.w * s,
                a.h * s
            );
            let n = self.frames.iter().filter(|f| f.area == a.id).count();
            let _ = write!(
                overlays,
                "<button type=\"button\" class=\"ab{}\" data-area=\"{}\" aria-label=\"{}, {n} frames{}\" style=\"--ac:{col};left:{:.3}%;top:{:.3}%\">{}{}</button>",
                if a.locked { " locked" } else { "" },
                a.id,
                esc(&a.name),
                if a.locked { ", locked" } else { ", drag to move" },
                pxp(pl.x(a.x)),
                pyp(pl.y(a.y + a.h)),
                if a.locked { "<svg viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.6\" aria-hidden=\"true\"><rect x=\"3.5\" y=\"7\" width=\"9\" height=\"6.5\" rx=\"1\"/><path d=\"M5.5 7V5a2.5 2.5 0 0 1 5 0v2\"/></svg>" } else { "" },
                esc(&a.name)
            );
            if !a.locked {
                // resize: every edge can be grabbed along its whole length...
                let (l, r, b, t) = (a.x, a.x + a.w, a.y, a.y + a.h);
                let (xl, xr, yt, yb) = (pxp(pl.x(l)), pxp(pl.x(r)), pyp(pl.y(t)), pyp(pl.y(b)));
                for (h, style) in [
                    ("w", format!("left:{xl:.3}%;top:{yt:.3}%;height:{:.3}%", yb - yt)),
                    ("e", format!("left:{xr:.3}%;top:{yt:.3}%;height:{:.3}%", yb - yt)),
                    ("n", format!("left:{xl:.3}%;top:{yt:.3}%;width:{:.3}%", xr - xl)),
                    ("s", format!("left:{xl:.3}%;top:{yb:.3}%;width:{:.3}%", xr - xl)),
                ] {
                    let _ = write!(overlays, "<span class=\"ae ae-{h}\" data-area=\"{}\" data-h=\"{h}\" aria-hidden=\"true\" style=\"{style}\"></span>", a.id);
                }
                // ...and has visible handles at the corners and the middle of each side
                let (cx, cy) = ((l + r) / 2.0, (b + t) / 2.0);
                for (h, x, y, what) in [
                    ("nw", l, t, "top left corner"),
                    ("n", cx, t, "top edge"),
                    ("ne", r, t, "top right corner"),
                    ("e", r, cy, "right edge"),
                    ("se", r, b, "bottom right corner"),
                    ("s", cx, b, "bottom edge"),
                    ("sw", l, b, "bottom left corner"),
                    ("w", l, cy, "left edge"),
                ] {
                    let _ = write!(
                        overlays,
                        "<button type=\"button\" class=\"ah ah-{h}\" data-area=\"{}\" data-h=\"{h}\" tabindex=\"-1\" aria-label=\"Resize {} from its {what}\" style=\"--ac:{col};left:{:.3}%;top:{:.3}%\"></button>",
                        a.id,
                        esc(&a.name),
                        pxp(pl.x(x)),
                        pyp(pl.y(y))
                    );
                }
            }
        }
        // staircase, handrail, corners
        if let Some(st) = &self.stair {
            let prof = self.profile_u();
            // stepped outline in climb coordinates, flat beyond both ends
            let mut steps_u: Vec<(f64, f64)> = vec![];
            if let Some(&(u0, y0)) = prof.first() {
                steps_u.push((u0 - 2000.0, y0));
                steps_u.push((u0, y0));
                for w in prof.windows(2) {
                    let ((ua, ya), (ub, yb)) = (w[0], w[1]);
                    if yb - ya > 1e-6 {
                        let n = ((yb - ya) / st.rise).round().max(1.0) as usize;
                        let (dr, du) = ((yb - ya) / n as f64, (ub - ua) / n as f64);
                        let (mut u, mut y) = (ua, ya);
                        for _ in 0..n {
                            y += dr;
                            steps_u.push((u, y));
                            u += du;
                            steps_u.push((u, y));
                        }
                    } else {
                        steps_u.push((ub, yb));
                    }
                }
                let (ul, yl) = *steps_u.last().unwrap();
                steps_u.push((ul + 2000.0, yl));
            }
            let mut poly = String::new();
            for (u, y) in &steps_u {
                let x = self.from_u(*u).clamp(-10.0, self.ww + 10.0);
                let _ = write!(poly, "{:.1},{:.1} ", pl.x(x), pl.y(*y));
            }
            let floor = pl.y(0.0);
            let first = steps_u.first().map(|p| pl.x(self.from_u(p.0).clamp(-10.0, self.ww + 10.0))).unwrap_or(0.0);
            let last = steps_u.last().map(|p| pl.x(self.from_u(p.0).clamp(-10.0, self.ww + 10.0))).unwrap_or(0.0);
            let _ = write!(
                o,
                "<defs><clipPath id=\"wallclip\"><rect x=\"{:.1}\" y=\"0\" width=\"{:.1}\" height=\"{:.1}\"/></clipPath></defs><g clip-path=\"url(#wallclip)\"><polygon class=\"stairfill\" points=\"{poly}{last:.1},{floor:.1} {first:.1},{floor:.1}\"/><polyline class=\"stairline\" fill=\"none\" points=\"{poly}\"/>",
                pl.lx,
                pl.pw,
                pl.ph
            );
            if let (Some(r), Some((a, b))) = (&self.rail, self.flight_range()) {
                let mut xs = vec![a, b];
                xs.extend(self.profile_breaks_x());
                xs.sort_by(|p, q| p.partial_cmp(q).unwrap());
                xs.dedup_by(|p, q| (*p - *q).abs() < 0.01);
                let mut rail = String::new();
                let mut top = String::new();
                for x in &xs {
                    let y = self.rail_y(*x).unwrap_or(0.0);
                    let _ = write!(rail, "{:.1},{:.1} ", pl.x(*x), pl.y(y));
                    let _ = write!(top, "{:.1},{:.1} ", pl.x(*x), pl.y(y + r.clear));
                }
                let mut band = top.clone();
                for x in xs.iter().rev() {
                    let _ = write!(band, "{:.1},{:.1} ", pl.x(*x), pl.y(self.rail_y(*x).unwrap_or(0.0)));
                }
                let _ = write!(o, "<polygon class=\"railband\" points=\"{band}\"/><polyline class=\"rail\" fill=\"none\" points=\"{rail}\"/>");
                // posts every metre or so along the stair
                let n = (((b - a) / 39.4).ceil() as usize).max(1);
                for k in 0..=n {
                    let xx = a + (b - a) * k as f64 / n as f64;
                    if let (Some(ry), Some(sy)) = (self.rail_y(xx), self.stair_y(xx)) {
                        let _ = write!(o, "<line class=\"post\" x1=\"{0:.1}\" y1=\"{1:.1}\" x2=\"{0:.1}\" y2=\"{2:.1}\"/>", pl.x(xx), pl.y(ry), pl.y(sy));
                    }
                }
                let mid = ((a.max(0.0) + b.min(self.ww)) / 2.0).clamp(10.0, (self.ww - 30.0).max(10.0));
                let _ = write!(o, "<text class=\"raillbl\" x=\"{:.1}\" y=\"{:.1}\">Handrail</text>", pl.x(mid), pl.y(self.rail_y(mid).unwrap_or(0.0)) + 14.0);
            }
            o.push_str("</g>");
            for (cx, right) in self.corners_x().into_iter().zip(self.corner_turns()) {
                let _ = write!(
                    o,
                    "<line class=\"corner\" x1=\"{0:.1}\" y1=\"0\" x2=\"{0:.1}\" y2=\"{1:.1}\"/><text class=\"cornerlbl\" x=\"{2:.1}\" y=\"14\">corner · turns {3}</text>",
                    pl.x(cx),
                    pl.ph,
                    pl.x(cx) + 4.0,
                    if right { "right" } else { "left" }
                );
            }
        }
        // guide lines, each with a drag handle
        for (i, l) in self.lines.iter().enumerate() {
            let (hx, hy);
            if l.kind == "s" {
                // follow the nosing line exactly, landings and corners included
                let mut xs = vec![0.0, self.ww];
                xs.extend(self.profile_breaks_x().into_iter().filter(|v| *v > 0.0 && *v < self.ww));
                xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
                let mut d = String::new();
                for (k, xx) in xs.iter().enumerate() {
                    let _ = write!(d, "{}{:.1} {:.1}", if k == 0 { "M" } else { "L" }, pl.x(*xx), pl.y(self.stair_y(*xx).unwrap_or(0.0) + l.v));
                }
                let _ = write!(o, "<path class=\"guide\" d=\"{d}\"/><path class=\"ghit\" data-line=\"{i}\" d=\"{d}\"/>");
                let mx = self.flight_range().map(|(a, b)| (a.max(0.0) + b.min(self.ww)) / 2.0).unwrap_or(self.ww / 2.0);
                hx = pl.x(mx);
                hy = pl.y(self.stair_y(mx).unwrap_or(0.0) + l.v);
            } else if l.kind == "v" {
                let _ = write!(o, "<line class=\"guide\" x1=\"{0:.1}\" y1=\"0\" x2=\"{0:.1}\" y2=\"{1:.1}\"/><line class=\"ghit gv\" data-line=\"{i}\" x1=\"{0:.1}\" y1=\"0\" x2=\"{0:.1}\" y2=\"{1:.1}\"/>", pl.x(l.v), pl.ph);
                hx = pl.x(l.v);
                hy = pl.ph * 0.5;
            } else {
                let _ = write!(o, "<line class=\"guide\" x1=\"{:.1}\" y1=\"{1:.1}\" x2=\"{2:.1}\" y2=\"{1:.1}\"/><line class=\"ghit\" data-line=\"{i}\" x1=\"{0:.1}\" y1=\"{1:.1}\" x2=\"{2:.1}\" y2=\"{1:.1}\"/>", pl.lx, pl.y(l.v), pl.tw());
                hx = pl.lx + pl.pw * 0.12;
                hy = pl.y(l.v);
            }
            let name = if l.label.is_empty() { len_text(l.v, self.cm) } else { l.label.clone() };
            let _ = write!(
                overlays,
                "<button type=\"button\" class=\"lgrip lg-{}\" data-line=\"{i}\" aria-label=\"Guide line {}, drag to move\" style=\"left:{:.3}%;top:{:.3}%\">{}</button>",
                l.kind,
                esc(&name),
                pxp(hx),
                pyp(hy),
                esc(&name)
            );
        }
        let bad = self.bad_ids();
        let mut buttons = String::new();
        let mut tags = String::new();
        let mut crosses = String::new();
        let mut sel_btn = String::new();
        for f in &self.frames {
            let selected = self.sel == Some(f.id);
            let multi = self.multi.contains(&f.id);
            let n = self.number(f.id);
            let (x, y, w, h) = (pl.x(f.x), pl.y(f.y + f.h), f.w * s, f.h * s);
            let mut class = String::from("frb");
            if selected {
                class.push_str(" sel");
            } else if multi {
                class.push_str(" multi");
            }
            if bad.contains(&f.id) {
                class.push_str(" bad");
            }
            if self.held(f) {
                class.push_str(" locked");
            }
            // the frame itself
            class.push_str(match f.fstyle {
                1 => " fs-white",
                2 => " fs-wood",
                3 => " fs-wide",
                4 => " fs-none",
                _ => "",
            });
            // the picture opening inside the frame, set by the chosen mat (none when borderless)
            let mat = if f.fstyle == 4 { 1 } else { f.mat };
            let open = match mat {
                0 => String::new(),
                m => {
                    let mw = crate::plan::MATS[m as usize].1;
                    let ix = (mw / f.w.max(0.1)).min(0.35) * 100.0;
                    let iy = (mw / f.h.max(0.1)).min(0.35) * 100.0;
                    format!(" style=\"left:{ix:.2}%;top:{iy:.2}%;width:{:.2}%;height:{:.2}%\"", 100.0 - 2.0 * ix, 100.0 - 2.0 * iy)
                }
            };
            let mcls = match mat {
                1 => " m-none",
                5 => " m-float",
                0 => "",
                _ => " m-mat",
            };
            let art = if f.img.is_empty() {
                format!("<span class=\"frm{mcls}\"{open}></span>")
            } else {
                format!("<img class=\"frm{mcls}\"{open} alt=\"\" src=\"{}\">", esc(&f.img))
            };
            // the fill area (segment) the frame belongs to: its colour and a small tag
            let mark = if f.area != 0 { self.area_mark(f.area) } else { None };
            let (ac, tag, in_area) = match &mark {
                Some((c, t)) => {
                    class.push_str(" in-area");
                    let name = self.areas.iter().find(|a| a.id == f.area).map(|a| a.name.as_str()).unwrap_or("");
                    (format!("--ac:{c};"), format!("<span class=\"fra\">{t}</span>"), format!(", in {}", esc(name)))
                }
                None => (String::new(), String::new(), String::new()),
            };
            let b = format!(
                "<button type=\"button\" class=\"{class}\" data-id=\"{}\" aria-pressed=\"{}\" aria-label=\"Frame {n}, {}{in_area}{}\" style=\"{ac}left:{:.3}%;top:{:.3}%;width:{:.3}%;height:{:.3}%\">{art}<span class=\"frn\">{n}</span>{tag}<span class=\"frl\">{}</span></button>",
                f.id,
                selected,
                esc(&self.lab(f)),
                if self.held(f) { ", locked" } else { "" },
                px(x),
                py(y),
                px(w),
                py(h),
                esc(&self.lab(f))
            );
            if selected {
                sel_btn = b;
            } else {
                buttons.push_str(&b);
            }
            for (hx, hy, _) in self.marks(f) {
                let (cx, cy) = (pl.x(hx), pl.y(hy));
                let _ = write!(
                    crosses,
                    "<path d=\"M{:.1} {cy:.1}H{:.1}M{cx:.1} {:.1}V{:.1}\" stroke=\"#22252a\" stroke-width=\"1.2\"/>",
                    cx - 7.0,
                    cx + 7.0,
                    cy - 7.0,
                    cy + 7.0
                );
            }
            let (mxp, myp, _) = self.mark(f);
            let (cx, cy) = (pl.x(mxp), pl.y(myp));
            if selected {
                let ylab = len_text(self.up(myp), self.cm);
                let xlab = len_text(self.across(mxp), self.cm);
                let xw = 8.0 + xlab.len() as f64 * 6.4;
                let yw = 8.0 + ylab.len() as f64 * 6.4;
                let ly = (cy - 11.0).clamp(1.0, pl.ph - 23.0);
                let lxp = if self.from_right { (cx - xw - 6.0).max(2.0) } else { (cx + 6.0).min(tw - xw - 2.0) };
                // the leader runs from the end of the wall the marks are measured from
                let (wl, wr) = self.wall_span(mxp);
                let edge = pl.x(if self.from_right { wr } else { wl });
                let ylx = if self.from_right { edge - yw - 4.0 } else { edge + 4.0 };
                let _ = write!(
                    o,
                    "<path d=\"M{edge:.1} {cy:.1}H{cx:.1}M{cx:.1} {cy:.1}V{:.1}\" stroke=\"#22252a\" stroke-width=\"1.2\" stroke-dasharray=\"2 3\" fill=\"none\"/>",
                    pl.ph
                );
                let _ = write!(
                    tags,
                    "<span class=\"dt\" style=\"left:{:.3}%;top:{:.3}%\">{}</span><span class=\"dt\" style=\"left:{:.3}%;top:{:.3}%\">{}</span>",
                    px(ylx),
                    py(ly),
                    esc(&ylab),
                    px(lxp),
                    py(pl.ph - 27.0),
                    esc(&xlab)
                );
            }
        }
        // dashed outline around each group, and around a multi-selection
        let mut groups: Vec<u32> = self.frames.iter().map(|f| f.group).filter(|g| *g > 0).collect();
        groups.sort();
        groups.dedup();
        let bbox_of = |ids: &[u32]| {
            let fs: Vec<&crate::plan::Frame> = self.frames.iter().filter(|f| ids.contains(&f.id)).collect();
            if fs.is_empty() {
                return None;
            }
            Some((
                fs.iter().map(|f| f.x).fold(f64::MAX, f64::min),
                fs.iter().map(|f| f.y).fold(f64::MAX, f64::min),
                fs.iter().map(|f| f.x + f.w).fold(f64::MIN, f64::max),
                fs.iter().map(|f| f.y + f.h).fold(f64::MIN, f64::max),
            ))
        };
        for g in groups {
            let ids: Vec<u32> = self.frames.iter().filter(|f| f.group == g).map(|f| f.id).collect();
            if let Some((l, b, r, t)) = bbox_of(&ids) {
                let _ = write!(
                    o,
                    "<rect class=\"grpbox\" x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"3\"/><text class=\"grplbl\" x=\"{:.1}\" y=\"{:.1}\">G{g}</text>",
                    pl.x(l) - 4.0,
                    pl.y(t) - 4.0,
                    (r - l) * s + 8.0,
                    (t - b) * s + 8.0,
                    pl.x(l) - 3.0,
                    (pl.y(t) - 7.0).max(9.0)
                );
            }
        }
        if self.multi.len() > 1 {
            if let Some((l, b, r, t)) = bbox_of(&self.multi) {
                let _ = write!(
                    o,
                    "<rect class=\"selbox\" x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\"/>",
                    pl.x(l) - 7.0,
                    pl.y(t) - 7.0,
                    (r - l) * s + 14.0,
                    (t - b) * s + 14.0
                );
            }
        }
        // snapping hints while dragging
        for hnt in &self.hints {
            match *hnt {
                crate::plan::Hint::V(x, y0, y1) => {
                    let _ = write!(o, "<line class=\"snapline\" x1=\"{0:.1}\" y1=\"{1:.1}\" x2=\"{0:.1}\" y2=\"{2:.1}\"/>", pl.x(x), pl.y(y1), pl.y(y0));
                }
                crate::plan::Hint::H(y, x0, x1) => {
                    let _ = write!(o, "<line class=\"snapline\" x1=\"{:.1}\" y1=\"{1:.1}\" x2=\"{2:.1}\" y2=\"{1:.1}\"/>", pl.x(x0), pl.y(y), pl.x(x1));
                }
                crate::plan::Hint::Gap(x0, y0, x1, y1) => {
                    let g = (x1 - x0).abs().max((y1 - y0).abs());
                    if g < 0.05 {
                        continue;
                    }
                    let _ = write!(o, "<line class=\"gapline\" x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\"/>", pl.x(x0), pl.y(y0), pl.x(x1), pl.y(y1));
                    let _ = write!(
                        tags,
                        "<span class=\"gaptag\" style=\"left:{:.3}%;top:{:.3}%\">{}</span>",
                        px(pl.x((x0 + x1) / 2.0)),
                        py(pl.y((y0 + y1) / 2.0)),
                        esc(&len_text(g, self.cm))
                    );
                }
            }
        }
        // the measuring tool's line, with its across and up legs when it slants
        if let Some((x0, y0, x1, y1)) = self.measure {
            let (dx, dy) = ((x1 - x0).abs(), (y1 - y0).abs());
            let tag = |tags: &mut String, x: f64, y: f64, t: String, class: &str| {
                let _ = write!(tags, "<span class=\"{class}\" style=\"left:{:.3}%;top:{:.3}%\">{}</span>", px(pl.x(x)), py(pl.y(y)), esc(&t));
            };
            if dx > 0.02 && dy > 0.02 {
                let _ = write!(
                    o,
                    "<path class=\"measleg\" d=\"M{:.1} {:.1}H{:.1}V{:.1}\"/>",
                    pl.x(x0),
                    pl.y(y0),
                    pl.x(x1),
                    pl.y(y1)
                );
                tag(&mut tags, (x0 + x1) / 2.0, y0, len_text(dx, self.cm), "meastag leg");
                tag(&mut tags, x1, (y0 + y1) / 2.0, len_text(dy, self.cm), "meastag leg");
            }
            let _ = write!(
                o,
                "<line class=\"measline\" x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\"/><circle class=\"measend\" cx=\"{0:.1}\" cy=\"{1:.1}\" r=\"3\"/><circle class=\"measend\" cx=\"{2:.1}\" cy=\"{3:.1}\" r=\"3\"/>",
                pl.x(x0),
                pl.y(y0),
                pl.x(x1),
                pl.y(y1)
            );
            if dx.hypot(dy) > 0.02 {
                tag(&mut tags, (x0 + x1) / 2.0, (y0 + y1) / 2.0, len_text(dx.hypot(dy), self.cm), "meastag");
            }
        }
        o.push_str(&pl.frame_outline());
        // the rulers count the way the marks are measured: from the chosen
        // corner, and on a turning staircase from the end of each wall
        let mut spans: Vec<(f64, f64)> = vec![];
        let mut cuts = self.corners_x();
        cuts.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let mut start = 0.0;
        for c in cuts.into_iter().chain(std::iter::once(self.ww)) {
            spans.push((start, c));
            start = c;
        }
        o.push_str(&pl.rulers_from(&spans, self.from_right, self.from_ceiling));
        o.push_str("</svg>");
        o.push_str(&overlays);
        o.push_str(&buttons);
        o.push_str(&sel_btn);
        let _ = write!(
            o,
            "<svg class=\"lp-marks\" viewBox=\"0 0 {tw:.1} {th:.1}\" aria-hidden=\"true\">{crosses}</svg>{tags}</div>"
        );
        o
    }

    pub fn head_html(&self) -> String {
        let Some(f) = self.selected() else {
            return "<p class=\"lp-ht\">No frame selected</p><p class=\"note\">Add a frame or pick a template to start.</p>".to_string();
        };
        let n = self.number(f.id);
        let (mx, my, _) = self.mark(f);
        let (title, hook_text) = match f.hooks {
            0 => (
                format!("Frame {n} of {}: {}, {}", self.frames.len(), esc(&self.lab(f)), self.corner_name()),
                "This is the frame's corner, not a nail: set its hooks under Hanging below to get the nail position.".to_string(),
            ),
            1 => (
                format!("Frame {n} of {}: {}, one hook", self.frames.len(), esc(&self.lab(f))),
                format!("One nail, centred, {} below the frame's top edge. Check it against the frame in your hands before drilling.", len_text(f.drop, self.cm)),
            ),
            _ => (
                format!("Frame {n} of {}: {}, left hook", self.frames.len(), esc(&self.lab(f))),
                format!(
                    "Two nails {} apart, {} below the frame's top edge and {} in from each side. This shows the left one; the marks list has both.",
                    len_text(f.w - 2.0 * f.inset.min(f.w / 2.0), self.cm),
                    len_text(f.drop, self.cm),
                    len_text(f.inset.min(f.w / 2.0), self.cm)
                ),
            ),
        };
        let (gl, gr) = self.neighbour_gaps(f);
        let g = |v: Option<f64>| v.map(|x| len_text(x, self.cm)).unwrap_or_else(|| "—".into());
        format!(
            "<p class=\"lp-ht\"><span class=\"circ\">{n}</span>{title}</p>\
             <div class=\"tiles2\"><div class=\"tile big\"><p>{}</p>{}</div><div class=\"tile big\"><p>{}</p>{}</div></div>\
             <p class=\"note\">{hook_text}</p>\
             <dl class=\"kv\"><div><dt>Frame left edge / bottom edge</dt><dd>{} / {}</dd></div><div><dt>Gap to neighbours, left / right</dt><dd>{} / {}</dd></div></dl>",
            self.across_word(),
            len_html(self.across(mx), self.cm),
            self.up_word(),
            len_html(self.up(my), self.cm),
            len_text(f.x, self.cm),
            len_text(f.y, self.cm),
            g(gl),
            g(gr)
        )
    }

    pub fn fit_html(&self) -> String {
        let probs = self.problems();
        if probs.is_empty() {
            let ready = !self.frames.is_empty() && self.frames.iter().all(|f| f.hooks != 0);
            let d = if ready {
                "Hardware mark map ready. Every frame has a measured hook point."
            } else {
                "Frame-edge plan only. Add each frame's hook position to get nail marks."
            };
            format!("<div class=\"status ok\"><p class=\"st-t\">Layout checks passed</p><p class=\"st-d\">{d}</p></div>")
        } else {
            let mut o = String::from("<div class=\"status bad\"><p class=\"st-t\">Fix before hanging</p>");
            for p in probs.iter().take(6) {
                let _ = write!(o, "<p class=\"st-d\">{}</p>", esc(p));
            }
            o.push_str("</div>");
            o
        }
    }

    pub fn marks_html(&self) -> String {
        let mut o = String::new();
        for id in self.order() {
            let f = &self.frames[self.idx(id).unwrap()];
            let n = self.number(id);
            for (k, (mx, my, what)) in self.marks(f).into_iter().enumerate() {
            let num = if k == 0 {
                format!("<button type=\"button\" class=\"circ\" data-cmd=\"sel\" data-arg=\"{id}\" aria-label=\"Select frame {n}\">{n}</button>")
            } else {
                String::new()
            };
            let _ = write!(
                o,
                "<tr class=\"{}\" data-cmd=\"sel\" data-arg=\"{id}\"><td>{num}</td><td><b>{}</b><small>{what}{}</small></td><td>{}</td><td>{}</td>{}</tr>",
                if self.sel == Some(id) { "on" } else { "" },
                esc(&self.lab(f)),
                if self.wall_count() > 1 { format!(", wall {}", self.wall_no(mx)) } else { String::new() },
                len_html(self.across(mx), self.cm),
                len_html(self.up(my), self.cm),
                // on a staircase: the nail height measured straight up from the step below it
                match self.stair_y(mx) {
                    Some(sy) if self.stair.is_some() => format!("<td>{}</td>", len_html(my - sy, self.cm)),
                    _ => String::new(),
                }
            );
            }
        }
        o
    }

    pub fn notes_html(&self) -> String {
        let mut o = String::new();
        for f in &self.frames {
            let t = match f.hooks {
                0 => format!("{} has frame-edge coordinates only; add its hook position for a nail mark.", esc(&self.lab(f))),
                1 => format!("{} hangs on one centred hook, {} below its top.", esc(&self.lab(f)), len_text(f.drop, self.cm)),
                _ => format!(
                    "{} hangs on two hooks, {} below its top and {} in from each side.",
                    esc(&self.lab(f)),
                    len_text(f.drop, self.cm),
                    len_text(f.inset.min(f.w / 2.0), self.cm)
                ),
            };
            let _ = write!(o, "<p>{t}</p>");
        }
        o
    }

    pub fn status_html(&self, msg: &str) -> String {
        let (hg, vg) = self.avg_gaps();
        let dash = "<span class=\"q\"><b>—</b></span>".to_string();
        let g = |v: Option<f64>| v.map(|x| len_html(x, self.cm)).unwrap_or_else(|| dash.clone());
        let (aw, cy) = match self.bbox() {
            Some((l, b, r, t)) => (len_html(r - l, self.cm), len_html((b + t) / 2.0, self.cm)),
            None => (dash.clone(), dash.clone()),
        };
        format!(
            "<p class=\"lp-msg\">{}</p><div class=\"lp-stats\"><span>Arrangement width {aw}</span><span>Centre from floor {cy}</span><span>Average gap across {}</span><span>Average gap up {}</span></div>",
            esc(if msg.is_empty() { "Ready. Drag a frame, or type its position." } else { msg }),
            g(hg),
            g(vg)
        )
    }

    pub fn numbers_html(&self) -> String {
        let (hg, vg) = self.avg_gaps();
        let g = |v: Option<f64>| v.map(|x| len_html(x, self.cm)).unwrap_or_else(|| "—".into());
        let (wc, hc, cy) = match self.bbox() {
            Some((l, b, r, t)) => (
                format!("{:.1}%", (r - l) / self.ww * 100.0),
                format!("{:.1}%", (t - b) / self.wh * 100.0),
                len_html((b + t) / 2.0, self.cm),
            ),
            None => ("—".into(), "—".into(), "—".into()),
        };
        format!(
            "<dl class=\"nums\"><div><dt>Width coverage</dt><dd>{wc}</dd></div><div><dt>Height coverage</dt><dd>{hc}</dd></div><div><dt>Horizontal gaps</dt><dd>{}</dd></div><div><dt>Vertical gaps</dt><dd>{}</dd></div><div><dt>Centre from floor</dt><dd>{cy}</dd></div><div><dt>Pieces</dt><dd>{}</dd></div></dl>",
            g(hg),
            g(vg),
            self.frames.len()
        )
    }

    pub fn tpls_html(&self) -> String {
        let mut o = String::new();
        for t in tpl::TEMPLATES.iter() {
            let _ = write!(
                o,
                "<button type=\"button\" class=\"tplb{}\" data-cmd=\"tpl\" data-arg=\"{}\">{}</button>",
                if self.tpl == t.id { " on" } else { "" },
                t.id,
                t.name
            );
        }
        o
    }

    /// The hook part of the inspector: none, one centred hook or a mirrored pair,
    /// their position from the frame's top and sides, and a small drawing.
    pub fn hooks_editor(&self, f: &Frame) -> String {
        let u = unit_word(self.cm);
        let v = |x: f64| input_val(x, self.cm);
        let mut o = String::from("<div class=\"hooks\"><span class=\"lbl\">Hooks on the back</span><div class=\"seg\" role=\"group\" aria-label=\"Number of hooks\">");
        for (k, t) in [(0u8, "None yet"), (1, "1 hook"), (2, "2 hooks")] {
            let on = f.hooks == k;
            let _ = write!(o, "<button type=\"button\" class=\"{}\" aria-pressed=\"{on}\" data-cmd=\"hooks\" data-arg=\"{k}\">{t}</button>", if on { "on" } else { "" });
        }
        o.push_str("</div>");
        if f.hooks == 0 {
            o.push_str("<p class=\"note\">Only the hook position matters, not the hook type. Pick 1 for a centred hook or wire, 2 for a pair.</p></div>");
            return o;
        }
        let inset = f.inset.clamp(0.0, f.w / 2.0);
        let drop = f.drop.clamp(0.0, f.h);
        // drawing of the frame's back, with the hooks and their distances
        // a fixed drawing width, so the labels keep their size for any frame shape
        let vw = 224.0;
        let sc = (150.0 / f.w).min(100.0 / f.h);
        let (fw, fh) = (f.w * sc, f.h * sc);
        let (x0, y0) = ((vw - fw) / 2.0, 8.0);
        let hy = y0 + drop * sc;
        let hooks: Vec<f64> = if f.hooks == 1 { vec![x0 + fw / 2.0] } else { vec![x0 + inset * sc, x0 + fw - inset * sc] };
        let _ = write!(
            o,
            "<svg class=\"hookfig\" viewBox=\"0 0 {vw:.0} {:.0}\" role=\"img\" aria-label=\"Back of the frame with its hook positions\"><rect class=\"hf-frame\" x=\"{x0:.1}\" y=\"{y0}\" width=\"{fw:.1}\" height=\"{fh:.1}\" rx=\"1.5\"/>",
            fh + y0 + 22.0
        );
        // drop: from the top edge down to the hook line
        let dx = hooks[0] + if f.hooks == 1 { 12.0 } else { 10.0 };
        let _ = write!(
            o,
            "<path class=\"hf-dim\" d=\"M{dx:.1} {y0}V{hy:.1}M{:.1} {y0}h6M{:.1} {hy:.1}h6\"/><text class=\"hf-t\" x=\"{:.1}\" y=\"{:.1}\">{}</text>",
            dx - 3.0,
            dx - 3.0,
            dx + 5.0,
            (y0 + hy) / 2.0 + 3.5,
            esc(&len_text(drop, self.cm))
        );
        if f.hooks == 2 {
            let iy = (hy + 14.0).min(y0 + fh - 4.0);
            let _ = write!(
                o,
                "<path class=\"hf-dim\" d=\"M{x0:.1} {iy:.1}H{:.1}M{:.1} {iy:.1}H{:.1}\"/><text class=\"hf-t\" x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\">{}</text>",
                hooks[0],
                hooks[1],
                x0 + fw,
                x0 + fw / 2.0,
                iy + 4.0,
                esc(&len_text(f.w - 2.0 * inset, self.cm))
            );
        }
        for hx in &hooks {
            let _ = write!(o, "<circle class=\"hf-hook\" cx=\"{hx:.1}\" cy=\"{hy:.1}\" r=\"3.5\"/>");
        }
        let _ = write!(o, "<text class=\"hf-cap\" x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\">back of the frame, top edge up</text></svg>", x0 + fw / 2.0, y0 + fh + 15.0);
        let _ = write!(
            o,
            "<div class=\"row2\"><label class=\"fld\"><span>Down from frame top ({u})</span><input class=\"num\" inputmode=\"decimal\" id=\"lp-drop\" data-f=\"drop\" value=\"{}\"></label>{}</div>",
            v(drop),
            if f.hooks == 2 {
                format!("<label class=\"fld\"><span>In from each side ({u})</span><input class=\"num\" inputmode=\"decimal\" id=\"lp-inset\" data-f=\"inset\" value=\"{}\"></label>", v(inset))
            } else {
                "<p class=\"note\">Centred across the frame.</p>".to_string()
            }
        );
        o.push_str("<p class=\"note\">Measure with the hook or wire pulled up, the way it will hang.</p></div>");
        o
    }

    /// The fill areas, each with its size, its own Auto fit style and gap, and its frames.
    /// The fill areas (segments on a staircase) as part of the wall: name,
    /// place, size and what frames do at the edges. Arranging is in Layout.
    pub fn areas_html(&self) -> String {
        let mut o = String::new();
        let iv = |x: f64| input_val(x, self.cm);
        for a in &self.areas {
            let mark = self.area_mark(a.id).unwrap_or((AREA_COLOURS[0], String::new()));
            let dis = if a.locked { " disabled" } else { "" };
            let _ = write!(
                o,
                "<li class=\"zrow arow{}\" style=\"--ac:{}\"><div class=\"zrow-h\"><span class=\"atag\">{}</span><input class=\"txt aname\" data-area=\"{}\" data-af=\"label\" value=\"{}\" aria-label=\"Area name\"{dis}><button type=\"button\" class=\"lnk\" data-cmd=\"delarea\" data-arg=\"{}\">Remove</button></div>",
                if a.locked { " locked" } else { "" },
                mark.0,
                mark.1,
                a.id,
                esc(&a.name),
                a.id
            );
            let _ = write!(
                o,
                "<div class=\"row4\"><label class=\"fld\"><span>Left</span><input class=\"num\" inputmode=\"decimal\" data-area=\"{0}\" data-af=\"x\" value=\"{1}\"{dis}></label><label class=\"fld\"><span>Bottom</span><input class=\"num\" inputmode=\"decimal\" data-area=\"{0}\" data-af=\"y\" value=\"{2}\"{dis}></label>\
                 <label class=\"fld\"><span>W</span><input class=\"num\" inputmode=\"decimal\" data-area=\"{0}\" data-af=\"w\" value=\"{3}\"{dis}></label><label class=\"fld\"><span>H</span><input class=\"num\" inputmode=\"decimal\" data-area=\"{0}\" data-af=\"h\" value=\"{4}\"{dis}></label></div>",
                a.id,
                iv(a.x),
                iv(a.y),
                iv(a.w),
                iv(a.h)
            );
            let _ = write!(
                o,
                "<div class=\"row2\"><label class=\"fld\"><span>At the edges</span><select class=\"sel\" data-area=\"{0}\" data-af=\"edges\"{dis}><option value=\"keep\"{1}>keep a distance of</option><option value=\"overlap\"{2}>may overlap by</option></select></label>\
                 <label class=\"fld\"><span>{3}</span><input class=\"num\" inputmode=\"decimal\" data-area=\"{0}\" data-af=\"edge\" placeholder=\"0\" value=\"{4}\"{dis}></label></div></li>",
                a.id,
                if a.overlap { "" } else { " selected" },
                if a.overlap { " selected" } else { "" },
                if a.overlap { "Overlap" } else { "Distance" },
                if a.edge > 0.0 { iv(a.edge) } else { String::new() }
            );
        }
        if o.is_empty() {
            o.push_str("<li class=\"note\">No areas yet.</li>");
        }
        o
    }

    /// Arranging the fill areas (Layout step): each area's frames, its style
    /// and gap, and Assign, Fit and Lock.
    pub fn areas_fit_html(&self) -> String {
        let mut o = String::new();
        let iv = |x: f64| input_val(x, self.cm);
        for a in &self.areas {
            let mark = self.area_mark(a.id).unwrap_or((AREA_COLOURS[0], String::new()));
            let members: Vec<&Frame> = self.frames.iter().filter(|f| f.area == a.id).collect();
            let outside = members.iter().filter(|f| !a.holds(f)).count();
            let dis = if a.locked { " disabled" } else { "" };
            let _ = write!(
                o,
                "<li class=\"zrow arow{}\" style=\"--ac:{}\"><div class=\"zrow-h\"><span class=\"atag\">{}</span><span class=\"aname-t\">{}</span></div>\
                 <p class=\"note\">{} frame{}{}</p>",
                if a.locked { " locked" } else { "" },
                mark.0,
                mark.1,
                esc(&a.name),
                members.len(),
                if members.len() == 1 { "" } else { "s" },
                if outside > 0 { format!(", {outside} not inside yet: press Fit") } else { String::new() }
            );
            let _ = write!(o, "<div class=\"row2\"><label class=\"fld\"><span>Style</span><select class=\"sel\" data-area=\"{}\" data-af=\"style\"{dis}>", a.id);
            let mut styles = vec![("best", "Best fit"), ("salon", "Balanced salon"), ("grid", "Grid / justified rows"), ("rows", "Rows on a centre line"), ("cols", "Columns"), ("anchor", "Centre anchor"), ("flow", "Cluster")];
            if self.stair.is_some() {
                styles.push(("stairs", "Line along the stairs"));
                styles.push(("stairs2", "Two staggered rows"));
            }
            for (k, t) in styles {
                let _ = write!(o, "<option value=\"{k}\"{}>{t}</option>", if a.style == k { " selected" } else { "" });
            }
            let _ = write!(
                o,
                "</select></label><label class=\"fld\"><span>Gap</span><input class=\"num\" inputmode=\"decimal\" data-area=\"{}\" data-af=\"gap\" placeholder=\"auto\" value=\"{}\"{dis}></label></div>",
                a.id,
                a.gap.map(iv).unwrap_or_default()
            );
            let _ = write!(
                o,
                "<div class=\"btn-grid3\"><button type=\"button\" class=\"btn\" data-cmd=\"assign\" data-arg=\"{0}\" title=\"Put the selected frames in this area\"{dis}>Assign</button><button type=\"button\" class=\"btn primary\" data-cmd=\"areafit\" data-arg=\"{0}\" title=\"Arrange this area's frames to fill it; press again for another arrangement\"{dis}>Fit</button><button type=\"button\" class=\"btn\" data-cmd=\"arealock\" data-arg=\"{0}\" aria-pressed=\"{1}\">{2}</button></div></li>",
                a.id,
                a.locked,
                if a.locked { "Unlock" } else { "Lock" }
            );
        }
        if o.is_empty() {
            o.push_str("<li class=\"note\">No areas on this wall. Define them in step 1, Wall.</li>");
        }
        o
    }

    pub fn zones_html(&self) -> String {
        let mut o = String::new();
        for (i, z) in self.zones.iter().enumerate() {
            let _ = write!(
                o,
                "<li class=\"zrow\"><div class=\"zrow-h\"><span>{} · {} × {}</span><button type=\"button\" class=\"lnk\" data-cmd=\"delzone\" data-arg=\"{i}\">Remove</button></div>\
                 <div class=\"row4\"><label class=\"fld\"><span>Left</span><input class=\"num\" inputmode=\"decimal\" data-zone=\"{i}\" data-zf=\"x\" value=\"{}\"></label><label class=\"fld\"><span>Bottom</span><input class=\"num\" inputmode=\"decimal\" data-zone=\"{i}\" data-zf=\"y\" value=\"{}\"></label>\
                 <label class=\"fld\"><span>W</span><input class=\"num\" inputmode=\"decimal\" data-zone=\"{i}\" data-zf=\"w\" value=\"{}\"></label><label class=\"fld\"><span>H</span><input class=\"num\" inputmode=\"decimal\" data-zone=\"{i}\" data-zf=\"h\" value=\"{}\"></label></div>\
                 <label class=\"fld fld-inline\"><span>Keep frames away by</span><input class=\"num\" inputmode=\"decimal\" data-zone=\"{i}\" data-zf=\"c\" value=\"{}\"></label></li>",
                esc(&z.kind),
                len_text(z.w, self.cm),
                len_text(z.h, self.cm),
                crate::fmt::input_val(z.x, self.cm),
                crate::fmt::input_val(z.y, self.cm),
                crate::fmt::input_val(z.w, self.cm),
                crate::fmt::input_val(z.h, self.cm),
                crate::fmt::input_val(z.clear, self.cm)
            );
        }
        o
    }

    /// The inspector: everything about the selected picture, in three groups:
    /// the picture itself, its hooks, and where it is on the wall.
    pub fn sel_html(&self) -> String {
        let u = unit_word(self.cm);
        let count = if self.multi.len() > 1 {
            self.multi.len()
        } else if self.sel.is_some() {
            1
        } else {
            0
        };
        let Some(f) = self.selected() else {
            return "<p class=\"note\">Select a picture on the wall or in the Pictures list. Its size, look, hooks and position show here.</p>".into();
        };
        let mut o = String::new();
        if count > 1 {
            let _ = write!(o, "<p class=\"note insp-multi\">{count} frames selected; the fields below are for frame {}. Align, group or fit the selection with the toolbar and the Layout step.</p>", self.number(f.id));
        }
        let v = |x: f64| input_val(x, self.cm);
        let _ = write!(
            o,
            "<h3 class=\"insp-g\">Picture</h3><label class=\"fld\"><span>Name</span><input class=\"txt\" id=\"lp-label\" data-f=\"label\" value=\"{}\"></label>\
             <div class=\"row2\"><label class=\"fld\"><span>Width ({u})</span><input class=\"num\" inputmode=\"decimal\" id=\"lp-w\" data-f=\"w\" value=\"{}\"></label>\
             <label class=\"fld\"><span>Height ({u})</span><input class=\"num\" inputmode=\"decimal\" id=\"lp-h\" data-f=\"h\" value=\"{}\"></label></div>",
            esc(&self.lab(f)),
            v(f.w),
            v(f.h)
        );
        let _ = write!(o, "<div class=\"row2\"><label class=\"fld\"><span>Frame</span><select class=\"sel\" id=\"lp-fstyle\" data-f=\"fstyle\">");
        for (i, n) in crate::plan::FRAME_STYLES.iter().enumerate() {
            let _ = write!(o, "<option value=\"{i}\"{}>{n}</option>", if f.fstyle as usize == i { " selected" } else { "" });
        }
        o.push_str("</select></label>");
        let _ = write!(o, "<label class=\"fld\"><span>Mat</span><select class=\"sel\" id=\"lp-mat\" data-f=\"mat\"{}>", if f.fstyle == 4 { " disabled" } else { "" });
        for (i, (n, _)) in crate::plan::MATS.iter().enumerate() {
            let _ = write!(o, "<option value=\"{i}\"{}>{n}</option>", if f.mat as usize == i { " selected" } else { "" });
        }
        o.push_str("</select></label></div>");
        let _ = write!(
            o,
            "<button type=\"button\" class=\"btn out wide\" data-cmd=\"imgpick\">{}</button>",
            if f.img.is_empty() { "Show the artwork image" } else { "Change the artwork image" }
        );
        o.push_str("<h3 class=\"insp-g\">Hanging</h3>");
        o.push_str(&self.hooks_editor(f));
        let _ = write!(
            o,
            "<h3 class=\"insp-g\">On the wall</h3><div class=\"row2\"><label class=\"fld\"><span>Left ({u})</span><input class=\"num\" inputmode=\"decimal\" id=\"lp-x\" data-f=\"x\" value=\"{}\"></label>\
             <label class=\"fld\"><span>Bottom ({u})</span><input class=\"num\" inputmode=\"decimal\" id=\"lp-y\" data-f=\"y\" value=\"{}\"></label></div>",
            v(f.x),
            v(f.y)
        );
        if !self.areas.is_empty() {
            let _ = write!(o, "<label class=\"fld\"><span>{}</span><select class=\"sel\" id=\"lp-area\" data-f=\"area\"><option value=\"0\">None</option>", if self.stair.is_some() { "Segment" } else { "Fill area" });
            for a in &self.areas {
                let _ = write!(o, "<option value=\"{}\"{}>{}</option>", a.id, if f.area == a.id { " selected" } else { "" }, esc(&a.name));
            }
            o.push_str("</select></label>");
        }
        o
    }

    pub fn plan_text(&self) -> String {
        let mut o = format!(
            "Wall: {} × {}\nMeasured {} and {}\n\nNo.\tFrame\tPoint\t{}Across\tUp\n",
            len_text(self.ww, self.cm),
            len_text(self.wh, self.cm),
            self.across_from(),
            if self.from_ceiling { "down from the ceiling" } else { "up from the floor" },
            if self.wall_count() > 1 { "Wall\t" } else { "" }
        );
        for (n, id) in self.order().iter().enumerate() {
            let f = &self.frames[self.idx(*id).unwrap()];
            for (k, (mx, my, what)) in self.marks(f).into_iter().enumerate() {
                let (num, lab) = if k == 0 { ((n + 1).to_string(), self.lab(f)) } else { (String::new(), String::new()) };
                let wall = if self.wall_count() > 1 { format!("{}\t", self.wall_no(mx)) } else { String::new() };
                let _ = writeln!(o, "{num}\t{lab}\t{what}\t{wall}{}\t{}", len_text(self.across(mx), self.cm), len_text(self.up(my), self.cm));
            }
        }
        o
    }

    /// A printable document: install sheet, full-size template or the hanging guide.
    pub fn sheet(&self, kind: &str) -> String {
        match kind {
            "hang" => return self.hang_guide(),
            "template" => {}
            _ => return self.install_sheet(),
        }
        let mut o = String::from(
            "<!doctype html><html><head><meta charset=\"utf-8\"><title>Picture wall plan</title><style>\
             body{font:14px system-ui,sans-serif;color:#22252a;margin:24px}h1{font-size:22px}\
             table{border-collapse:collapse;width:100%;margin:16px 0}td,th{border-bottom:1px solid #ccc;padding:6px;text-align:left}\
             .bar{height:10px;background:#22252a;margin:6px 0 2px}.pg{page-break-after:always;margin-bottom:24px}\
             .fr{border:1.5px solid #000;position:relative;margin:12px 0}.fr span{position:absolute;left:6px;top:4px;font-size:12px}\
             .x{position:absolute;width:14px;height:14px;margin:-7px 0 0 -7px}.x:before,.x:after{content:'';position:absolute;background:#000}\
             .x:before{left:6px;top:0;width:2px;height:14px}.x:after{top:6px;left:0;height:2px;width:14px}li{margin:8px 0}svg{max-width:100%;height:auto}\
             </style></head><body>",
        );
        let bars = "<div class=\"bar\" style=\"width:4in\"></div>4 in<div class=\"bar\" style=\"width:10cm\"></div>10 cm";
        let _ = write!(o, "<h1>Full-size paper template</h1><p>Print at 100% or Actual size, then check both bars with a tape before cutting.</p>{bars}");
        for id in self.order() {
            let f = &self.frames[self.idx(id).unwrap()];
            let _ = write!(
                o,
                "<div class=\"pg\"><div class=\"fr\" style=\"width:{:.3}in;height:{:.3}in\"><span>{} · {} · top {} {}, {} side {} from the {}</span>",
                f.w,
                f.h,
                self.number(id),
                esc(&self.lab(f)),
                len_text(self.up(f.y + f.h), self.cm),
                if self.from_ceiling { "down" } else { "up" },
                if self.from_right { "right" } else { "left" },
                len_text(self.across(if self.from_right { f.x + f.w } else { f.x }), self.cm),
                if self.from_right { "right" } else { "left" }
            );
            if f.hooks != 0 {
                for (mx, my, what) in self.marks(f) {
                    let _ = write!(o, "<i class=\"x\" style=\"left:{:.3}in;top:{:.3}in\" title=\"{what}\"></i>", mx - f.x, f.y + f.h - my);
                }
            }
            o.push_str("</div></div>");
        }
        o.push_str("<script>window.onload=function(){setTimeout(function(){window.print()},300)}</script></body></html>");
        o
    }

    /// Options for the standard-size list, in the display unit.
    pub fn std_options_html(&self) -> String {
        let mut o = String::from("<option value=\"\">Choose frame size…</option>");
        if self.cm {
            o.push_str("<optgroup label=\"Portrait / landscape\">");
            for (w, h, n) in [(10.0, 15.0, " (photo)"), (15.0, 10.0, " (photo, landscape)"), (13.0, 18.0, ""), (18.0, 24.0, ""), (20.0, 25.0, ""), (21.0, 29.7, " (A4)"), (24.0, 30.0, ""), (29.7, 42.0, " (A3)"), (30.0, 40.0, ""), (40.0, 50.0, ""), (50.0, 70.0, ""), (60.0, 80.0, ""), (70.0, 100.0, "")] {
                let _ = write!(o, "<option value=\"c:{w}x{h}\">{} x {} cm{n}</option>", crate::fmt::dec1(w), crate::fmt::dec1(h));
            }
            o.push_str("</optgroup><optgroup label=\"Square\">");
            for a in [10.0, 15.0, 20.0, 25.0, 30.0, 40.0, 50.0, 60.0, 70.0] {
                let _ = write!(o, "<option value=\"c:{a}x{a}\">{0} x {0} cm</option>", crate::fmt::dec1(a));
            }
            o.push_str("</optgroup>");
        } else {
            o.push_str("<optgroup label=\"Portrait / landscape\">");
            for (w, h) in [(4, 6), (6, 4), (5, 7), (8, 10), (11, 14), (12, 16), (16, 20), (20, 16), (20, 24), (24, 18)] {
                let _ = write!(o, "<option value=\"{w}x{h}\">{w} x {h} in</option>");
            }
            o.push_str("</optgroup><optgroup label=\"Square\">");
            for a in [4, 6, 8, 10, 12, 16, 18, 20, 24] {
                let _ = write!(o, "<option value=\"{a}x{a}\">{a} x {a} in</option>");
            }
            o.push_str("</optgroup>");
        }
        o
    }

    /// The list of guide lines with remove buttons.
    pub fn lines_html(&self) -> String {
        let mut o = String::new();
        for (i, l) in self.lines.iter().enumerate() {
            let what = match l.kind.as_str() {
                "v" => format!("Vertical at {}", len_text(l.v, self.cm)),
                "s" => format!("Along the stairs, {} above the nosings", len_text(l.v, self.cm)),
                _ => format!("Horizontal at {}", len_text(l.v, self.cm)),
            };
            let name = if l.label.is_empty() { String::new() } else { format!("<b>{}</b> · ", esc(&l.label)) };
            let _ = write!(o, "<li><span>{name}{what}</span><button type=\"button\" class=\"lnk\" data-cmd=\"delline\" data-arg=\"{i}\">Remove</button></li>");
        }
        o
    }

    /// The pictures on this wall, in hanging order, with their groups.
    pub fn frames_html(&self) -> String {
        if self.frames.is_empty() {
            return "<li class=\"note\">No pictures yet. Add a standard or custom size above.</li>".into();
        }
        let mut o = String::new();
        for id in self.order() {
            let Some(i) = self.idx(id) else { continue };
            let f = &self.frames[i];
            let on = self.sel == Some(id) || self.multi.contains(&id);
            let name = if f.label.trim().is_empty() || f.label == crate::plan::size_label(f.w, f.h) { String::new() } else { esc(&f.label) };
            let size = format!("{} {}", size_label_u(f.w, f.h, self.cm), unit_word(self.cm));
            let _ = write!(
                o,
                "<li class=\"frow{}\"><button type=\"button\" class=\"frow-b\" data-cmd=\"sel\" data-arg=\"{id}\" aria-label=\"Select frame {n}\"><b>{n}</b><span>{}</span><small>{}{}{}{}</small></button>\
                 <button type=\"button\" class=\"ib sm\" data-cmd=\"delone\" data-arg=\"{id}\" aria-label=\"Remove frame {n}\" title=\"Remove\">×</button></li>",
                if on { " on" } else { "" },
                if name.is_empty() { esc(&size) } else { name.clone() },
                if name.is_empty() { String::new() } else { esc(&size) },
                if f.hooks == 0 { " · no hook" } else { "" },
                if f.group > 0 { format!(" · G{}", f.group) } else { String::new() },
                if self.held(f) { " · locked" } else { "" },
                n = self.number(id)
            );
            if f.tbd {
                // a picture added from a file: choose its real size here
                let mut opts = String::new();
                let landscape = f.w > f.h + 0.01;
                let sizes = self.std_options_html();
                for chunk in sizes.split("<option value=\"").skip(2) {
                    let Some((val, rest)) = chunk.split_once('"') else { continue };
                    let label = rest.trim_start_matches('>').split("</option>").next().unwrap_or("");
                    // show sizes turned the same way as the picture
                    let metric = val.starts_with("c:");
                    let vals: Vec<&str> = val.trim_start_matches("c:").split('x').collect();
                    let (a, b) = (vals.first().and_then(|t| t.parse::<f64>().ok()).unwrap_or(0.0), vals.get(1).and_then(|t| t.parse::<f64>().ok()).unwrap_or(0.0));
                    if (a - b).abs() > 0.01 && (a > b) != landscape {
                        // the same size turned to match the picture
                        let (pa, pb) = (crate::fmt::dec1(b), crate::fmt::dec1(a));
                        let v2 = format!("{}{pa}x{pb}", if metric { "c:" } else { "" });
                        if opts.contains(&format!("value=\"{v2}\"")) || sizes.contains(&format!("value=\"{v2}\"")) {
                            continue;
                        }
                        let _ = write!(opts, "<option value=\"{v2}\">{pa} x {pb} {}</option>", if metric { "cm" } else { "in" });
                        continue;
                    }
                    let _ = write!(opts, "<option value=\"{val}\">{label}</option>");
                }
                let _ = write!(
                    o,
                    "<li class=\"frow-tbd\"><span class=\"pill warn\">size?</span><select class=\"sel\" data-fid=\"{id}\" data-ff=\"size\" aria-label=\"Real size of frame {}\"><option value=\"\">Pick its real size…</option>{opts}</select></li>",
                    self.number(id)
                );
            }
        }
        o
    }

    /// Short status for each planning step: wall (with keep-out), pictures,
    /// layout and hanging.
    pub fn flow_badges(&self) -> [String; 4] {
        let u = if self.cm { "cm" } else { "in" };
        let r = |v: f64| if self.cm { format!("{:.0}", v * 2.54) } else { format!("{:.0}", v) };
        let n = self.zones.len();
        let keep = match (n, self.limit.is_some()) {
            (0, false) => String::new(),
            (0, true) => " · limit".to_string(),
            (k, l) => format!(" · {k} zone{}{}", if k == 1 { "" } else { "s" }, if l { " + limit" } else { "" }),
        };
        let wall = format!("{} × {} {u}{keep}", r(self.ww), r(self.wh));
        let pics = match self.frames.len() {
            0 => "none".to_string(),
            1 => "1 picture".to_string(),
            k => format!("{k} pictures"),
        };
        let probs = self.problems().len();
        let lay = if self.frames.is_empty() { String::new() } else if probs == 0 { "fits ✓".to_string() } else { format!("{probs} to fix") };
        let no_hook = self.frames.iter().filter(|f| f.hooks == 0).count();
        let nails: usize = self.frames.iter().map(|f| f.hooks as usize).sum();
        let hang = match (self.frames.is_empty(), no_hook) {
            (true, _) => String::new(),
            (false, 0) => format!("{nails} nail{}", if nails == 1 { "" } else { "s" }),
            (false, k) => format!("{k} without hook{}", if k == 1 { "" } else { "s" }),
        };
        [wall, pics, lay, hang]
    }

    /// Wall segments of the staircase: how many walls the stair climbs along
    /// (up to three), and for each corner the turn direction, landing and steps.
    pub fn walls_html(&self) -> String {
        let Some(st) = &self.stair else { return String::new() };
        let u = if self.cm { "cm" } else { "in" };
        let v = |x: f64| crate::fmt::input_val(x, self.cm);
        let n = st.segment_count();
        let mut o = String::from("<label class=\"fld\"><span>Wall segments</span><select class=\"sel\" id=\"sc-nw\">");
        for k in 1..=3 {
            let lbl = match k { 1 => "1 · straight flight", 2 => "2 · one turn", _ => "3 · two turns" };
            let _ = write!(o, "<option value=\"{k}\"{}>{lbl}</option>", if k == n { " selected" } else { "" });
        }
        o.push_str("</select></label>");
        if n > 1 {
            let _ = write!(
                o,
                "<div class=\"wallseg\"><p class=\"wallseg-h\">Wall 1 · {} steps</p><label class=\"fld\"><span>Width ({u})</span><input class=\"num\" inputmode=\"decimal\" id=\"sc-w1\" value=\"{}\"></label></div>",
                st.steps,
                v(st.wall1)
            );
            for (i, t) in st.turns.iter().enumerate() {
                let k = i + 2;
                let _ = write!(
                    o,
                    "<div class=\"wallseg\"><p class=\"wallseg-h\">Wall {k}</p>\
                     <div class=\"row2\"><label class=\"fld\"><span>Stair turns</span><select class=\"sel\" id=\"sc-t{k}\"><option value=\"right\"{}>Right</option><option value=\"left\"{}>Left</option></select></label>\
                     <label class=\"fld\"><span>Width ({u})</span><input class=\"num\" inputmode=\"decimal\" id=\"sc-w{k}\" value=\"{}\"></label></div>\
                     <div class=\"row2\"><label class=\"fld\"><span>At the corner</span><select class=\"sel\" id=\"sc-k{k}\"><option value=\"landing\"{}>Flat landing</option><option value=\"winder\"{}>Winder steps (no flat)</option></select></label>\
                     <label class=\"fld\"><span>Steps on this wall</span><input class=\"num\" inputmode=\"decimal\" id=\"sc-n{k}\" value=\"{}\"></label></div>{}</div>",
                    if t.right { " selected" } else { "" },
                    if t.right { "" } else { " selected" },
                    v(t.width),
                    if t.landing > 0.0 { " selected" } else { "" },
                    if t.landing > 0.0 { "" } else { " selected" },
                    t.steps,
                    if t.landing > 0.0 {
                        format!("<label class=\"fld\"><span>Landing depth either side of the corner ({u})</span><input class=\"num\" inputmode=\"decimal\" id=\"sc-l{k}\" value=\"{}\"></label>", v(t.landing))
                    } else {
                        "<p class=\"note\">The steps keep climbing around the corner.</p>".to_string()
                    }
                );
            }
            o.push_str("<p class=\"note\">Walls are shown unfolded side by side. With a flat landing each flight ends a landing depth before the corner; with winder steps the stairs climb straight on round it. Frames never hang across a corner.</p>");
        }
        o
    }

    /// Pitch and flight numbers for the staircase scene.
    pub fn stair_info_html(&self) -> String {
        let Some(st) = &self.stair else { return String::new() };
        let pitch = st.rise.atan2(st.run).to_degrees();
        let diag = st.rise.hypot(st.run);
        let n = st.total_steps() as f64;
        let mut o = format!(
            "<div class=\"tiles\"><div class=\"tile\"><p>Pitch (degrees)</p><span class=\"q\"><b>{}°</b></span></div><div class=\"tile\"><p>Step diagonal</p>{}</div><div class=\"tile\"><p>Total run</p>{}</div><div class=\"tile\"><p>Total rise</p>{}</div></div>",
            crate::fmt::dec2(pitch),
            len_html(diag, self.cm),
            len_html(n * st.run, self.cm),
            len_html(n * st.rise, self.cm)
        );
        if let Some(r) = &self.rail {
            let _ = write!(o, "<p class=\"note\">Handrail {} above the nosings; frames stay {} clear above it.</p>", len_text(r.height, self.cm), len_text(r.clear, self.cm));
        }
        o.push_str(if self.linear_on {
            "<p class=\"note\">Linear mode: frames follow the stair pitch. Drag a frame to switch to Planner mode.</p>"
        } else {
            "<p class=\"note\">Planner mode: frames are placed freely; Auto fit keeps them above the stairs and handrail.</p>"
        });
        let _ = size_label_u;
        o
    }
}
