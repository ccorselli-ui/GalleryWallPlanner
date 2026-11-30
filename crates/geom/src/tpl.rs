//! The five dimensioned templates, defined on a 96 × 60 inch canonical wall.

use crate::fmt::{dec1, input_val, len_html, to_in, unit_word};
use crate::svg::Plot;
use crate::{Out, Params};
use std::fmt::Write;

pub const CANON_W: f64 = 96.0;
pub const CANON_H: f64 = 60.0;

pub struct Template {
    pub id: &'static str,
    pub name: &'static str,
    pub blurb: &'static str,
    pub best: &'static str,
    /// (width, height, left, bottom) relative to the group's bottom-left corner.
    pub frames: &'static [(f64, f64, f64, f64)],
}

pub const TEMPLATES: [Template; 5] = [
    Template {
        id: "grid",
        name: "Quiet grid",
        blurb: "Six equal portraits in two measured rows.",
        best: "Matching photos, orderly rooms, repeatable four-sided gaps",
        frames: &[
            (8.0, 10.0, 0.0, 14.0),
            (8.0, 10.0, 12.0, 14.0),
            (8.0, 10.0, 24.0, 14.0),
            (8.0, 10.0, 0.0, 0.0),
            (8.0, 10.0, 12.0, 0.0),
            (8.0, 10.0, 24.0, 0.0),
        ],
    },
    Template {
        id: "salon",
        name: "Collected salon",
        blurb: "Seven mixed pieces with a deliberate outer boundary.",
        best: "Collected art and mixed frame proportions",
        frames: &[
            (12.0, 16.0, 0.0, 12.0),
            (8.0, 10.0, 14.0, 26.0),
            (16.0, 20.0, 31.0, 16.0),
            (8.0, 10.0, 4.0, 0.0),
            (11.0, 14.0, 14.0, 10.0),
            (5.0, 7.0, 27.0, 3.0),
            (8.0, 10.0, 35.0, 4.0),
        ],
    },
    Template {
        id: "balanced",
        name: "Anchor balance",
        blurb: "A large centre anchor with paired side pieces.",
        best: "Sofas, consoles, beds, and strong focal pieces",
        frames: &[
            (16.0, 20.0, 12.0, 13.0),
            (8.0, 10.0, 0.0, 18.0),
            (8.0, 10.0, 32.0, 18.0),
            (11.0, 14.0, 0.0, 0.0),
            (11.0, 14.0, 29.0, 0.0),
        ],
    },
    Template {
        id: "linear",
        name: "Gallery line",
        blurb: "Four matching frames on one shared centre line.",
        best: "Hallways, dining rooms, and visual sequences",
        frames: &[(11.0, 14.0, 0.0, 0.0), (11.0, 14.0, 14.0, 0.0), (11.0, 14.0, 28.0, 0.0), (11.0, 14.0, 42.0, 0.0)],
    },
    Template {
        id: "stair",
        name: "Rising rhythm",
        blurb: "Five level frames following a rising centre rhythm.",
        best: "Early staircase exploration before measured rise/run planning",
        frames: &[
            (8.0, 10.0, 0.0, 0.0),
            (8.0, 10.0, 12.5, 6.25),
            (11.0, 14.0, 23.5, 10.5),
            (8.0, 10.0, 37.5, 18.75),
            (8.0, 10.0, 50.0, 25.0),
        ],
    },
];

pub fn find(id: &str) -> Option<&'static Template> {
    TEMPLATES.iter().find(|t| t.id == id || t.name == id)
}

impl Template {
    pub fn bbox(&self) -> (f64, f64) {
        let w = self.frames.iter().map(|f| f.2 + f.0).fold(0.0, f64::max);
        let h = self.frames.iter().map(|f| f.3 + f.1).fold(0.0, f64::max);
        (w, h)
    }
    /// Frames scaled uniformly to a wall and centred as a group:
    /// (width, height, left, bottom) from the wall's bottom-left corner.
    pub fn placed(&self, ww: f64, wh: f64) -> Vec<(f64, f64, f64, f64)> {
        let k = (ww / CANON_W).min(wh / CANON_H);
        let (bw, bh) = self.bbox();
        let ox = (ww - bw * k) / 2.0;
        let oy = (wh - bh * k) / 2.0;
        self.frames.iter().map(|f| (f.0 * k, f.1 * k, ox + f.2 * k, oy + f.3 * k)).collect()
    }
    pub fn preview(&self, ww: f64, wh: f64, cm: bool, pw: f64) -> String {
        let pl = Plot::new(ww, wh, pw, pw * 0.6223, cm, false);
        let mut o = pl.open("plot", &format!("role=\"img\" aria-label=\"{} preview\"", self.name));
        o.push_str(&pl.paper(true));
        let s = pl.s();
        for (w, h, l, b) in self.placed(ww, wh) {
            let x = pl.x(l);
            let y = pl.y(b + h);
            let (pw, ph) = (w * s, h * s);
            let _ = write!(
                o,
                "<rect x=\"{x:.1}\" y=\"{y:.1}\" width=\"{pw:.1}\" height=\"{ph:.1}\" fill=\"#fff\" stroke=\"#22252a\" stroke-width=\"1.6\"/><rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"#ece8e0\" stroke=\"#b9b4aa\" stroke-width=\"0.6\"/>",
                x + pw * 0.2,
                y + ph * 0.15,
                pw * 0.6,
                ph * 0.7
            );
        }
        o.push_str(&pl.frame_outline());
        o.push_str(&pl.rulers());
        o.push_str("</svg>");
        o
    }
    pub fn sizes_text(&self, ww: f64, wh: f64, cm: bool) -> String {
        let u = unit_word(cm);
        let v = |x: f64| if cm { dec1(x * crate::fmt::CM) } else { dec1(x) };
        self.placed(ww, wh).iter().map(|f| format!("{} {u} × {} {u}", v(f.0), v(f.1))).collect::<Vec<_>>().join(" · ")
    }
}

pub fn run(p: &Params, out: &mut Out) {
    let typed_cm = if p.has("u0") { p.s("u0") != "in" } else { p.s("unit") != "in" };
    let cm = p.s("unit") != "in";
    let ww = to_in(p.f("ww", if typed_cm { 240.0 } else { CANON_W }), typed_cm).max(6.0);
    let wh = to_in(p.f("wh", if typed_cm { 150.0 } else { CANON_H }), typed_cm).max(6.0);
    if p.has("u0") && p.s("u0") != p.s("unit") {
        out.value("tp-ww", &input_val(ww, cm));
        out.value("tp-wh", &input_val(wh, cm));
        out.value("tp-u0", p.s("unit"));
    }
    render_cards(ww, wh, cm, (p.f("pxw", 305.0) - 35.0).clamp(150.0, 900.0), out);
}

pub fn render_cards(ww: f64, wh: f64, cm: bool, pw: f64, out: &mut Out) {
    let k = (ww / CANON_W).min(wh / CANON_H);
    for t in TEMPLATES.iter() {
        let (bw, bh) = t.bbox();
        out.html(&format!("tp-{}-w", t.id), &len_html((bw * k * 2.0).round() / 2.0, cm));
        out.html(&format!("tp-{}-h", t.id), &len_html((bh * k * 2.0).round() / 2.0, cm));
        out.html(&format!("tp-{}-svg", t.id), &t.preview(ww, wh, cm, pw));
        let wtxt = if cm { format!("{} cm", dec1(ww * 2.54)) } else { format!("{} in", dec1(ww)) };
        let htxt = if cm { format!("{} cm", dec1(wh * 2.54)) } else { format!("{} in", dec1(wh)) };
        out.html(
            &format!("tp-{}-cap", t.id),
            &format!("Centred on {wtxt} × {htxt}; {:.1}% width coverage.", bw * k / ww * 100.0),
        );
        out.html(&format!("tp-{}-sizes", t.id), &format!("Frame sizes: {}", t.sizes_text(ww, wh, cm)));
    }
}
