//! The printable hanging guide ("Prepare to hang"): everything needed at the
//! wall, from a checklist of tools to one card per frame with its nail marks.

use crate::esc;
use crate::fmt::len_text;
use crate::plan::{size_label_u, Frame, Plan};
use std::fmt::Write;

const STYLE: &str = "\
@page{margin:14mm}\
*{box-sizing:border-box}\
body{font:13px/1.45 system-ui,-apple-system,'Segoe UI',sans-serif;color:#1d2024;margin:0 auto;padding:24px;max-width:900px;background:#fff}\
h1{font-size:24px;margin:0 0 2px}h2{font-size:16px;margin:26px 0 8px;padding-bottom:4px;border-bottom:2px solid #1d2024}\
.sub{color:#555;margin:0 0 14px}\
.box{border-radius:6px;padding:10px 14px;margin:12px 0}.box p{margin:3px 0}.box>b{display:block;font-size:14px;margin-bottom:2px}\
.ok{background:#e9f7ee;border:1px solid #9fd6b2}.warn{background:#fff6e0;border:1px solid #f0cf7a}.bad{background:#fdecec;border:1px solid #eea7a7}\
.facts{display:flex;flex-wrap:wrap;gap:8px 22px;margin:10px 0}.facts div{min-width:120px}.facts dt{font-size:11px;color:#666;text-transform:uppercase;letter-spacing:.04em}.facts dd{margin:0;font-size:16px;font-weight:600}\
.wall{border:1px solid #ddd;border-radius:6px;padding:8px;margin:8px 0}.wall svg{display:block;width:100%;height:auto;max-height:430px}\
ul.check,ol.steps{padding-left:0;list-style:none;margin:6px 0}ul.check li,ol.steps>li{margin:6px 0;padding-left:26px;position:relative}ol.steps ul{padding-left:18px;margin:4px 0}\
ul.check li:before{content:'';position:absolute;left:2px;top:2px;width:13px;height:13px;border:1.5px solid #1d2024;border-radius:2px}\
ol.steps{counter-reset:s}ol.steps>li{counter-increment:s}ol.steps>li:before{content:counter(s);position:absolute;left:0;top:0;width:18px;height:18px;border-radius:50%;background:#1d2024;color:#fff;font-size:11px;font-weight:700;text-align:center;line-height:18px}\
.order{font-size:15px;font-weight:600;letter-spacing:.02em}\
.cards{display:grid;grid-template-columns:1fr 1fr;gap:12px}\
.card{border:1.5px solid #1d2024;border-radius:8px;padding:10px 12px;break-inside:avoid;page-break-inside:avoid}\
.card h3{margin:0;font-size:15px;display:flex;align-items:center;gap:8px}.card h3 .n{display:inline-block;min-width:26px;height:26px;border-radius:13px;background:#1d2024;color:#fff;text-align:center;line-height:26px;font-size:14px;padding:0 6px}\
.card .size{color:#555;font-weight:400;font-size:12px}\
.card .top{display:flex;gap:10px;align-items:flex-start;margin:8px 0}.card .top svg{width:118px;flex:none;border:1px solid #ddd;border-radius:4px}\
.card p{margin:3px 0}.card .lbl{font-size:11px;color:#666;text-transform:uppercase;letter-spacing:.04em;margin-top:8px}\
table{border-collapse:collapse;width:100%;margin:4px 0}td,th{border-bottom:1px solid #ddd;padding:4px 6px 4px 0;text-align:left;font-size:12px}th{font-size:10.5px;color:#666;font-weight:600;text-transform:uppercase;letter-spacing:.03em}\
td.v{font-size:15px;font-weight:700;white-space:nowrap}\
.ticks{display:flex;gap:14px;margin-top:8px;font-size:12px}.ticks span:before{content:'';display:inline-block;width:11px;height:11px;border:1.5px solid #1d2024;border-radius:2px;margin-right:5px;vertical-align:-1px}\
.note{color:#555;font-size:12px}\
.pb{break-before:page;page-break-before:always}\
@media (max-width:640px){.cards{grid-template-columns:1fr}}\
@media print{body{padding:0}h2{margin-top:18px}}";

impl Plan {
    /// The hanging guide: a printable page with a readiness check, the wall
    /// drawing, the tools, the method, the hanging order and one card per frame.
    pub fn hang_guide(&self) -> String {
        let cm = self.cm;
        let mut o = format!("<!doctype html><html><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>Hanging guide</title><style>{STYLE}</style></head><body>");
        let title = if self.name.trim().is_empty() { "Hanging guide".to_string() } else { format!("Hanging guide · {}", esc(self.name.trim())) };
        let _ = write!(o, "<h1>{title}</h1><p class=\"sub\">Print this, take it to the wall and tick each step as you go.</p>");
        if self.frames.is_empty() {
            o.push_str("<div class=\"box warn\"><b>No pictures on this wall yet</b><p>Add frames in the planner first, then press Prepare to hang again.</p></div></body></html>");
            return o;
        }
        let order = self.hang_order();
        let nails: usize = self.frames.iter().map(|f| f.hooks.max(1) as usize).sum();

        // ready or not
        o.push_str(&self.readiness());

        // key facts
        let (l, b, r, t) = self.bbox().unwrap_or((0.0, 0.0, 0.0, 0.0));
        let _ = write!(
            o,
            "<dl class=\"facts\"><div><dt>Wall</dt><dd>{} × {}</dd></div><div><dt>Pictures</dt><dd>{}</dd></div><div><dt>Nails or hooks</dt><dd>{nails}</dd></div><div><dt>Arrangement</dt><dd>{} × {}</dd></div><div><dt>Its centre</dt><dd>{} {}</dd></div></dl>",
            len_text(self.ww, cm),
            len_text(self.wh, cm),
            self.frames.len(),
            len_text(r - l, cm),
            len_text(t - b, cm),
            len_text(self.up((b + t) / 2.0), cm),
            if self.from_ceiling { "below the ceiling" } else { "above the floor" }
        );

        // the wall
        let _ = write!(
            o,
            "<div class=\"wall\">{}</div><p class=\"note\">Numbers are the frame numbers used on the cards. Crosses are the nails. The drawing shows the part of the wall around the pictures; when the measuring corner is in view it is the dot marked 0.</p>",
            self.guide_svg(None)
        );

        // what to have at hand
        o.push_str("<h2>What you need</h2><ul class=\"check\">");
        let _ = write!(o, "<li>{nails} {} suited to your wall and to the weight of the pictures</li>", if nails == 1 { "nail or picture hook" } else { "nails or picture hooks" });
        o.push_str("<li>Tape measure and a pencil</li><li>Spirit level (a laser level makes long level lines quick)</li><li>Painter's tape, to mark points without marking the wall</li><li>Hammer, or a drill with wall plugs for brick, concrete or heavy pictures</li><li>A cable and pipe detector, if you have one</li>");
        if self.stair.is_some() {
            o.push_str("<li>A stable platform or a ladder made for stairs</li>");
        }
        if self.frames.iter().any(|f| f.w * f.h > 900.0) {
            o.push_str("<li>A second person to hold the big pieces</li>");
        }
        o.push_str("</ul>");

        // how to measure
        o.push_str("<h2>Before you start</h2><ol class=\"steps\">");
        o.push_str("<li><b>Check for cables and pipes.</b> They often run straight up and down from sockets and switches, and level with them. Do not drill there.</li>");
        let _ = write!(
            o,
            "<li><b>Find the starting point.</b> {}: <b>{}</b> and <b>{}</b>. {}</li>",
            match (self.wall_count() > 1, self.from_right) {
                (false, false) => "Every measurement starts from the bottom-left corner of the wall".to_string(),
                (false, true) => "Every measurement starts from the bottom-right corner of the wall".to_string(),
                (true, r) => format!(
                    "The stair runs along {} walls, and each one is measured on its own from its bottom-{} corner (a corner of the stairwell or the end of the wall), never around a corner",
                    self.wall_count(),
                    if r { "right" } else { "left" }
                ),
            },
            self.across_from(),
            if self.from_ceiling { "down from the ceiling" } else { "up from the floor" },
            if self.from_ceiling {
                "If the ceiling is not level, measure every height from the same point and carry it along with the spirit level."
            } else {
                "Measure from the floor itself, not from the top of a skirting board. If the floor is not level, measure one height and carry it along with the spirit level."
            }
        );
        let lines = self.level_lines();
        if !lines.is_empty() {
            o.push_str("<li><b>Draw the shared level lines.</b> These nails share a height, so one level line does for all of them:<ul>");
            for (h, ids) in &lines {
                let _ = write!(o, "<li>{} {}: frames {}</li>", len_text(*h, cm), if self.from_ceiling { "down" } else { "up" }, ids.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(", "));
            }
            o.push_str("</ul></li>");
        }
        if self.stair.is_some() {
            o.push_str("<li><b>On the stairs</b>, each nail also gives its height above the step straight below it. Measure that from the front edge of the step: it is the quickest check that the line follows the stairs.</li>");
        }
        if self.frames.iter().any(|f| f.hooks == 0) {
            o.push_str("<li><b>Measure the hooks</b> on the back of the frames that have none entered yet (their cards say how), and work out the nail height before marking.</li>");
        }
        o.push_str("<li><b>Mark every nail</b> for one frame with a cross on painter's tape, check it with the level, then put the nail in and hang the frame before moving on.</li></ol>");

        // order
        let _ = write!(
            o,
            "<h2>Hanging order</h2><p class=\"order\">{}</p><p class=\"note\">{}</p>",
            order.iter().map(|id| self.number(*id).to_string()).collect::<Vec<_>>().join(" → "),
            if self.stair.is_some() {
                "Along the stairs, one frame after the other, so each frame can be checked against the one before it."
            } else {
                "The piece nearest the middle first, then outwards. Small errors then spread to the edges instead of adding up across the wall."
            }
        );

        // one card per frame
        o.push_str("<h2 class=\"pb\">Frame by frame</h2><div class=\"cards\">");
        for (k, id) in order.iter().enumerate() {
            if let Some(i) = self.idx(*id) {
                o.push_str(&self.guide_card(&self.frames[i], k + 1));
            }
        }
        o.push_str("</div>");

        o.push_str("<h2>When everything is up</h2><ul class=\"check\"><li>Step back and look from where people will see the wall.</li><li>Check each frame with the level and nudge it straight.</li><li>Put small bumpers on the bottom corners so frames stay level and do not mark the wall.</li></ul>");
        o.push_str("<script>window.onload=function(){setTimeout(function(){window.print()},300)}</script></body></html>");
        o
    }

    /// The install sheet: one printable table of every nail mark, with the
    /// measuring corner spelled out and drawn, and what to fix first.
    pub fn install_sheet(&self) -> String {
        let cm = self.cm;
        let stair = self.stair.is_some();
        let walls = self.wall_count() > 1;
        let mut o = format!("<!doctype html><html><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>Install sheet</title><style>{STYLE}</style></head><body>");
        let title = if self.name.trim().is_empty() { "Install sheet".to_string() } else { format!("Install sheet · {}", esc(self.name.trim())) };
        let nails: usize = self.frames.iter().map(|f| f.hooks.max(1) as usize).sum();
        let _ = write!(
            o,
            "<h1>{title}</h1><p class=\"sub\">Wall {} × {} · {} picture{} · {nails} mark{}</p>",
            len_text(self.ww, cm),
            len_text(self.wh, cm),
            self.frames.len(),
            if self.frames.len() == 1 { "" } else { "s" },
            if nails == 1 { "" } else { "s" }
        );
        if self.frames.is_empty() {
            o.push_str("<div class=\"box warn\"><b>No pictures on this wall yet</b></div></body></html>");
            return o;
        }
        o.push_str(&self.readiness());
        let corner = if self.from_right { "bottom-right" } else { "bottom-left" };
        let _ = write!(
            o,
            "<div class=\"box\" style=\"border:1.5px solid #1d2024\"><b>Measuring corner: {corner}{}</b><p>Every mark is measured <b>{}</b> and <b>{}</b>.{}</p></div>",
            if walls { " of each wall" } else { "" },
            self.across_from(),
            if self.from_ceiling { "down from the ceiling" } else { "up from the floor" },
            if stair { " <b>Above step</b> is measured straight up from the front edge of the step below the mark: use it to check the height on the stairs." } else { "" }
        );
        let _ = write!(o, "<div class=\"wall\">{}</div>", self.wall_svg(None, false));
        let _ = write!(
            o,
            "<table><tr><th>No.</th><th>Frame</th><th>Mark</th>{}<th>{}</th><th>{}</th>{}</tr>",
            if walls { "<th>Wall</th>" } else { "" },
            if self.from_right { "From right" } else { "From left" },
            if self.from_ceiling { "Down from ceiling" } else { "Up from floor" },
            if stair { "<th>Above step</th>" } else { "" }
        );
        for id in self.order() {
            let Some(i) = self.idx(id) else { continue };
            let f = &self.frames[i];
            let size = format!("{} {}", size_label_u(f.w, f.h, cm), if cm { "cm" } else { "in" });
            let lab = self.lab(f);
            let name = if lab == size_label_u(f.w, f.h, cm) { size.clone() } else { format!("{} · {size}", esc(&lab)) };
            for (k, (mx, my, what)) in self.marks(f).into_iter().enumerate() {
                let _ = write!(
                    o,
                    "<tr><td>{}</td><td>{}</td><td>{what}</td>{}<td class=\"v\">{}</td><td class=\"v\">{}</td>{}</tr>",
                    if k == 0 { self.number(id).to_string() } else { String::new() },
                    if k == 0 { name.clone() } else { String::new() },
                    if walls { format!("<td>{}</td>", self.wall_no(mx)) } else { String::new() },
                    len_text(self.across(mx), cm),
                    len_text(self.up(my), cm),
                    match self.stair_y(mx) {
                        Some(sy) if stair => format!("<td class=\"v\">{}</td>", len_text(my - sy, cm)),
                        _ => String::new(),
                    }
                );
            }
        }
        o.push_str("</table><p class=\"note\">Frames are numbered left to right as on the drawing. For tools, the hanging order and checks, print Prepare to hang.</p>");
        o.push_str("<script>window.onload=function(){setTimeout(function(){window.print()},300)}</script></body></html>");
        o
    }

    /// Frames in the order to hang them: on stairs along the stairs, else the
    /// piece nearest the middle of the arrangement first, then outwards.
    pub fn hang_order(&self) -> Vec<u32> {
        let base = self.order();
        if self.stair.is_some() {
            return base;
        }
        let Some((l, b, r, t)) = self.bbox() else { return base };
        let (cx, cy) = ((l + r) / 2.0, (b + t) / 2.0);
        let centre = |f: &Frame| (f.x + f.w / 2.0, f.y + f.h / 2.0);
        let dist = |f: &Frame, (x, y): (f64, f64)| ((centre(f).0 - x).powi(2) + (centre(f).1 - y).powi(2)).sqrt();
        let mut v: Vec<&Frame> = base.iter().filter_map(|id| self.idx(*id).map(|i| &self.frames[i])).collect();
        // the anchor: close to the middle, and a big piece wins a near tie
        v.sort_by(|a, b| {
            let ka = dist(a, (cx, cy)) - 0.15 * (a.w * a.h).sqrt();
            let kb = dist(b, (cx, cy)) - 0.15 * (b.w * b.h).sqrt();
            ka.partial_cmp(&kb).unwrap_or(std::cmp::Ordering::Equal)
        });
        let anchor = centre(v[0]);
        let first = v[0].id;
        let mut rest: Vec<&Frame> = v.into_iter().skip(1).collect();
        rest.sort_by(|a, b| dist(a, anchor).partial_cmp(&dist(b, anchor)).unwrap_or(std::cmp::Ordering::Equal));
        std::iter::once(first).chain(rest.iter().map(|f| f.id)).collect()
    }

    /// Nail heights (measured as on the sheet) that two or more frames share,
    /// with the frame numbers on each, lowest first.
    pub fn level_lines(&self) -> Vec<(f64, Vec<usize>)> {
        let mut by: Vec<(f64, Vec<usize>)> = vec![];
        for f in self.frames.iter().filter(|f| f.hooks > 0) {
            let h = self.up(self.marks(f)[0].1);
            let n = self.number(f.id);
            match by.iter_mut().find(|(v, _)| (v - h).abs() < 0.02) {
                Some(e) => e.1.push(n),
                None => by.push((h, vec![n])),
            }
        }
        by.retain(|e| e.1.len() > 1);
        for e in by.iter_mut() {
            e.1.sort_unstable();
        }
        by.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        by
    }

    /// Green when the plan can be hung as it is; otherwise what to fix first,
    /// and the frames whose hook position is still missing.
    fn readiness(&self) -> String {
        let probs = self.problems();
        let no_hooks: Vec<String> = self.order().iter().filter_map(|id| self.idx(*id)).filter(|i| self.frames[*i].hooks == 0).map(|i| self.number(self.frames[i].id).to_string()).collect();
        let tbd: Vec<String> = self.order().iter().filter_map(|id| self.idx(*id)).filter(|i| self.frames[*i].tbd).map(|i| self.number(self.frames[i].id).to_string()).collect();
        let mut o = String::new();
        if !probs.is_empty() {
            o.push_str("<div class=\"box bad\"><b>Fix these in the planner before hanging</b>");
            for p in &probs {
                let _ = write!(o, "<p>{}</p>", esc(p));
            }
            o.push_str("</div>");
        }
        if !no_hooks.is_empty() || !tbd.is_empty() {
            o.push_str("<div class=\"box warn\"><b>Not final yet</b>");
            if !no_hooks.is_empty() {
                let _ = write!(
                    o,
                    "<p>No hook position for frame{} {}. The cards give the top edge; measure each hook on the back and subtract (or enter the hooks in the planner for exact marks).</p>",
                    if no_hooks.len() == 1 { "" } else { "s" },
                    no_hooks.join(", ")
                );
            }
            if !tbd.is_empty() {
                let _ = write!(o, "<p>The size of frame{} {} is still to be decided.</p>", if tbd.len() == 1 { "" } else { "s" }, tbd.join(", "));
            }
            o.push_str("</div>");
        }
        if o.is_empty() {
            o.push_str("<div class=\"box ok\"><b>Ready to hang</b><p>Every frame is on the wall, clear of the others and of the keep-out zones, and has its hook position.</p></div>");
        }
        o
    }

    /// One frame's card: where it goes, its hooks, its nail marks and the
    /// checks to make once it hangs.
    fn guide_card(&self, f: &Frame, step: usize) -> String {
        let cm = self.cm;
        let n = self.number(f.id);
        let size = format!("{} {}", size_label_u(f.w, f.h, cm), if cm { "cm" } else { "in" });
        let lab = self.lab(f);
        let name = if lab == size_label_u(f.w, f.h, cm) { String::new() } else { esc(&lab) };
        let mut o = format!(
            "<div class=\"card\"><h3><span class=\"n\">{n}</span>{}<span class=\"size\">{size}{} · step {step}</span></h3><div class=\"top\">{}<div>",
            if name.is_empty() { String::new() } else { format!("{name} ") },
            if self.wall_count() > 1 { format!(" · wall {}", self.wall_no(f.x + f.w / 2.0)) } else { String::new() },
            self.guide_svg(Some(f.id))
        );
        // the hooks on the back
        o.push_str("<p class=\"lbl\">On the back</p>");
        match f.hooks {
            0 => o.push_str(
                "<p>No hook entered yet. Measure on the back from the top edge down to the hook (pull a wire up taut first). The nail goes that far below the top edge given under Check once it hangs.</p>",
            ),
            1 => {
                let _ = write!(o, "<p>One hook in the middle, <b>{}</b> below the top edge.</p>", len_text(f.drop, cm));
            }
            _ => {
                let i = f.inset.clamp(0.0, f.w / 2.0);
                let _ = write!(
                    o,
                    "<p>Two hooks, <b>{}</b> below the top edge and <b>{}</b> in from each side: <b>{}</b> apart.</p>",
                    len_text(f.drop, cm),
                    len_text(i, cm),
                    len_text(f.w - 2.0 * i, cm)
                );
            }
        }
        o.push_str("</div></div>");
        // the marks
        let stair = self.stair.is_some();
        let _ = write!(
            o,
            "<table><tr><th>Mark</th><th>{}</th><th>{}</th>{}</tr>",
            if self.from_right { "From right" } else { "From left" },
            if self.from_ceiling { "Down" } else { "Up" },
            if stair { "<th>Above step</th>" } else { "" }
        );
        for (mx, my, what) in self.marks(f) {
            let what = if f.hooks == 0 { if self.from_right { "top-right corner" } else { "top-left corner" } } else { what };
            let _ = write!(
                o,
                "<tr><td>{what}</td><td class=\"v\">{}</td><td class=\"v\">{}</td>{}</tr>",
                len_text(self.across(mx), cm),
                len_text(self.up(my), cm),
                match self.stair_y(mx) {
                    Some(sy) if stair => format!("<td class=\"v\">{}</td>", len_text(my - sy, cm)),
                    _ => String::new(),
                }
            );
        }
        o.push_str("</table>");
        // checks once it hangs, measured on the frame's own wall
        let (wl, wr) = self.wall_span(f.x + f.w / 2.0);
        let near = if self.from_right { wr - f.x - f.w } else { f.x - wl };
        let _ = write!(
            o,
            "<p class=\"lbl\">Check once it hangs</p><p>Top edge {} {}, {} side {} from the {} {}.</p>",
            len_text(self.up(f.y + f.h), cm),
            if self.from_ceiling { "down" } else { "up" },
            if self.from_right { "right" } else { "left" },
            len_text(near, cm),
            if self.from_right { "right" } else { "left" },
            if self.wall_count() > 1 { "end of its wall" } else { "edge of the wall" }
        );
        let gaps = self.gap_notes(f);
        if !gaps.is_empty() {
            let _ = write!(o, "<p>{}.</p>", gaps.join(", "));
        }
        o.push_str("<div class=\"ticks\"><span>Marked</span><span>Nail in</span><span>Hung and level</span></div></div>");
        o
    }

    /// The gap to the nearest frame on each side that faces this one:
    /// "8 cm to frame 3 on the right".
    fn gap_notes(&self, f: &Frame) -> Vec<String> {
        let e = 0.01;
        // the gap from f to g on one side, when g faces f on that side
        let gap = |side: usize, g: &Frame| -> Option<f64> {
            let rows = g.y < f.y + f.h - e && f.y < g.y + g.h - e;
            let cols = g.x < f.x + f.w - e && f.x < g.x + g.w - e;
            match side {
                0 if rows && g.x + g.w <= f.x + e => Some(f.x - g.x - g.w),
                1 if rows && g.x >= f.x + f.w - e => Some(g.x - f.x - f.w),
                2 if cols && g.y >= f.y + f.h - e => Some(g.y - f.y - f.h),
                3 if cols && g.y + g.h <= f.y + e => Some(f.y - g.y - g.h),
                _ => None,
            }
        };
        let mut v = vec![];
        for (side, name) in ["on the left", "on the right", "above", "below"].iter().enumerate() {
            let best = self
                .frames
                .iter()
                .filter(|g| g.id != f.id)
                .filter_map(|g| gap(side, g).map(|d| (d.max(0.0), g.id)))
                .min_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
            if let Some((d, id)) = best {
                v.push(format!("{} to frame {} {name}", len_text(d, self.cm), self.number(id)));
            }
        }
        v
    }

    /// A plain drawing of the wall for print: the frames with their numbers
    /// and nails, zones, the stairs and the corner measurements start from.
    /// With `only`, a small locator with that frame filled in.
    pub fn guide_svg(&self, only: Option<u32>) -> String {
        self.wall_svg(only, only.is_none())
    }

    /// The print drawing; `zoom` crops it to the pictures with some wall around
    /// them, otherwise the whole wall shows with every measuring corner.
    pub fn wall_svg(&self, only: Option<u32>, zoom: bool) -> String {
        let (ww, wh) = (self.ww.max(1.0), self.wh.max(1.0));
        // the overview zooms in on the arrangement with some wall around it;
        // a locator shows the whole wall
        let (vx, vy, vw, vh) = match (zoom, self.bbox()) {
            (true, Some((l, b, r, t))) => {
                let m = ((r - l).max(t - b) * 0.12).max(8.0);
                let (x0, y0) = ((l - m).max(0.0), (b - m).max(0.0));
                let (x1, y1) = ((r + m).min(ww), (t + m).min(wh));
                (x0, y0, x1 - x0, y1 - y0)
            }
            _ => (0.0, 0.0, ww, wh),
        };
        let pad = vw.max(vh) * if only.is_some() { 0.02 } else { 0.03 };
        let fs = vw.max(vh) * 0.028;
        let y = |v: f64| wh - v;
        let mut o = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{:.2} {:.2} {:.2} {:.2}\" role=\"img\" aria-label=\"{}\"><defs><clipPath id=\"wc{}\"><rect x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\"/></clipPath></defs><g clip-path=\"url(#wc{})\">",
            vx - pad,
            y(vy + vh) - pad,
            vw + 2.0 * pad,
            vh + 2.0 * pad,
            match only {
                Some(id) => format!("Where frame {} goes on the wall", self.number(id)),
                None => "The wall with every frame, its number and its nails".into(),
            },
            only.unwrap_or(0),
            vx - pad,
            y(vy + vh) - pad,
            vw + 2.0 * pad,
            vh + 2.0 * pad,
            only.unwrap_or(0)
        );
        let _ = write!(o, "<rect x=\"0\" y=\"0\" width=\"{ww:.2}\" height=\"{wh:.2}\" fill=\"#fafafa\" stroke=\"#1d2024\" stroke-width=\"1.2\" vector-effect=\"non-scaling-stroke\"/>");
        // the stairs: everything under the stair line is filled
        if self.stair.is_some() {
            let n = 160;
            let mut pts = String::new();
            for k in 0..=n {
                let x = ww * k as f64 / n as f64;
                if let Some(sy) = self.stair_y(x) {
                    let _ = write!(pts, "{x:.2},{:.2} ", y(sy.max(0.0)));
                }
            }
            let _ = write!(o, "<polygon points=\"0,{wh:.2} {pts}{ww:.2},{wh:.2}\" fill=\"#d9dbde\" stroke=\"#8a8f96\" stroke-width=\"1\" vector-effect=\"non-scaling-stroke\"/>");
        }
        for z in &self.zones {
            let _ = write!(
                o,
                "<rect x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" fill=\"#eceef0\" stroke=\"#8a8f96\" stroke-dasharray=\"4 3\" stroke-width=\"1\" vector-effect=\"non-scaling-stroke\"/>",
                z.x,
                y(z.y + z.h),
                z.w,
                z.h
            );
            if only.is_none() {
                let _ = write!(o, "<text x=\"{:.2}\" y=\"{:.2}\" font-size=\"{:.2}\" fill=\"#666\" text-anchor=\"middle\" font-family=\"system-ui,sans-serif\">{}</text>", z.x + z.w / 2.0, y(z.y + z.h / 2.0) + fs * 0.35, fs * 0.8, esc(&z.kind));
            }
        }
        for f in &self.frames {
            let on = only.is_none_or(|id| id == f.id);
            let fill = match only {
                Some(id) if id == f.id => "#1d2024",
                Some(_) => "#fff",
                None => "#fff",
            };
            let _ = write!(
                o,
                "<rect x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" fill=\"{fill}\" stroke=\"{}\" stroke-width=\"{}\" vector-effect=\"non-scaling-stroke\"/>",
                f.x,
                y(f.y + f.h),
                f.w,
                f.h,
                if on { "#1d2024" } else { "#9aa0a6" },
                if on { "1.4" } else { "0.8" }
            );
            if only.is_none() {
                let r = fs.min(f.w.min(f.h) * 0.3);
                let (cx, cy) = (f.x + f.w / 2.0, y(f.y + f.h / 2.0));
                let _ = write!(
                    o,
                    "<circle cx=\"{cx:.2}\" cy=\"{cy:.2}\" r=\"{r:.2}\" fill=\"#1d2024\"/><text x=\"{cx:.2}\" y=\"{:.2}\" font-size=\"{:.2}\" fill=\"#fff\" font-weight=\"700\" text-anchor=\"middle\" font-family=\"system-ui,sans-serif\">{}</text>",
                    cy + r * 0.38,
                    r * 1.1,
                    self.number(f.id)
                );
                if f.hooks > 0 {
                    let s = fs * 0.45;
                    for (mx, my, _) in self.marks(f) {
                        let (px, py) = (mx, y(my));
                        let _ = write!(
                            o,
                            "<path d=\"M{:.2} {:.2}L{:.2} {:.2}M{:.2} {:.2}L{:.2} {:.2}\" stroke=\"#d6336c\" stroke-width=\"2\" vector-effect=\"non-scaling-stroke\"/>",
                            px - s,
                            py - s,
                            px + s,
                            py + s,
                            px - s,
                            py + s,
                            px + s,
                            py - s
                        );
                    }
                }
            }
        }
        // the corners between walls of a turning stair, and each wall's number
        let mut spans: Vec<(f64, f64)> = vec![];
        let mut cuts = self.corners_x();
        cuts.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let mut l = 0.0;
        for c in cuts.iter().copied().chain(std::iter::once(ww)) {
            spans.push((l, c));
            l = c;
        }
        for c in &cuts {
            let _ = write!(o, "<line x1=\"{c:.2}\" y1=\"0\" x2=\"{c:.2}\" y2=\"{wh:.2}\" stroke=\"#1d2024\" stroke-width=\"1\" stroke-dasharray=\"6 4\" vector-effect=\"non-scaling-stroke\"/>");
        }
        if spans.len() > 1 && only.is_none() {
            for (a, b) in &spans {
                let mid = (a + b) / 2.0;
                let _ = write!(
                    o,
                    "<text x=\"{mid:.2}\" y=\"{:.2}\" font-size=\"{:.2}\" fill=\"#555\" text-anchor=\"middle\" font-family=\"system-ui,sans-serif\">Wall {}</text>",
                    y(vy + vh) + fs * 1.3,
                    fs * 0.9,
                    self.wall_no(mid)
                );
            }
        }
        // the corner each wall is measured from
        let r = fs * if only.is_some() { 0.9 } else { 0.55 };
        let dy = if self.from_ceiling { 0.0 } else { wh };
        for (a, b) in &spans {
            let dx = if self.from_right { *b } else { *a };
            let _ = write!(o, "<circle cx=\"{dx:.2}\" cy=\"{dy:.2}\" r=\"{r:.2}\" fill=\"#d6336c\"/>");
            if only.is_none() {
                let _ = write!(
                    o,
                    "<text x=\"{:.2}\" y=\"{:.2}\" font-size=\"{:.2}\" fill=\"#fff\" font-weight=\"700\" text-anchor=\"middle\" font-family=\"system-ui,sans-serif\">0</text>",
                    dx,
                    dy + r * 0.38,
                    r * 1.1
                );
            }
        }
        o.push_str("</g></svg>");
        o
    }
}
