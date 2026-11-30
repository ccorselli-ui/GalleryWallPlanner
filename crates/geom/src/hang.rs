//! Picture hanging calculator: one centred row of equal frames.

use crate::fmt::{input_val, len_html, len_text, to_in, unit_word};
use crate::svg::Plot;
use crate::{Out, Params};
use std::fmt::Write;

pub struct Hang {
    pub cm: bool,
    pub ww: f64,
    pub n: usize,
    pub ch: f64,
    pub fw: f64,
    pub fh: f64,
    pub hold_total: bool,
    pub gap_in: f64,
    pub total: f64,
    pub drop: Option<f64>,
    pub pw: f64,
    pub ph: f64,
}

pub struct HangResult {
    pub width: f64,
    pub gap: f64,
    pub margin: f64,
    pub bottom: f64,
    pub top: f64,
    pub hook: Option<f64>,
    pub lefts: Vec<f64>,
    pub warn: Option<String>,
}

impl Hang {
    pub fn defaults() -> Hang {
        let c = |v: f64| v / 2.54;
        Hang { cm: true, ww: c(240.0), n: 4, ch: c(145.0), fw: c(30.0), fh: c(40.0), hold_total: false, gap_in: c(6.0), total: c(138.0), drop: None, pw: 359.0, ph: 359.0 }
    }
    fn from_params(p: &Params) -> Hang {
        let d = Hang::defaults();
        let typed_cm = if p.has("u0") { p.s("u0") != "in" } else { p.s("unit") != "in" };
        let g = |k: &str, def: f64| if p.has(k) { to_in(p.f(k, def), typed_cm) } else { def };
        let drop = if p.s("drop").trim().is_empty() { None } else { Some(to_in(p.f("drop", 0.0), typed_cm).max(0.0)) };
        Hang {
            cm: p.s("unit") != "in",
            ww: g("ww", d.ww).max(1.0),
            n: p.f("n", 4.0).round().clamp(1.0, 30.0) as usize,
            ch: g("ch", d.ch),
            fw: g("fw", d.fw).max(0.5),
            fh: g("fh", d.fh).max(0.5),
            hold_total: p.s("method") == "total",
            gap_in: g("gap", d.gap_in).max(0.0),
            total: g("total", d.total).max(0.0),
            drop,
            pw: (p.f("pxw", 394.0) - 35.0).clamp(150.0, 3000.0),
            ph: (p.f("pxh", 389.0) - 30.0).clamp(120.0, 3000.0),
        }
    }
    pub fn solve(&self) -> HangResult {
        let n = self.n as f64;
        let mut warn = None;
        let (width, gap) = if self.hold_total {
            let frames = n * self.fw;
            if self.n < 2 {
                (frames, 0.0)
            } else if frames > self.total {
                warn = Some("The frames alone are wider than that total, so the gap is set to zero.".to_string());
                (frames, 0.0)
            } else {
                (self.total, (self.total - frames) / (n - 1.0))
            }
        } else {
            (n * self.fw + (n - 1.0) * self.gap_in, self.gap_in)
        };
        let margin = (self.ww - width) / 2.0;
        if margin < 0.0 && warn.is_none() {
            warn = Some("The row is wider than the wall.".to_string());
        }
        let bottom = self.ch - self.fh / 2.0;
        let top = self.ch + self.fh / 2.0;
        let lefts = (0..self.n).map(|i| margin + i as f64 * (self.fw + gap)).collect();
        HangResult { width, gap, margin, bottom, top, hook: self.drop.map(|d| top - d), lefts, warn }
    }
    pub fn wall_h(&self) -> f64 {
        let r = self.solve();
        96.0_f64.max(((r.top + 12.0) / 12.0).ceil() * 12.0)
    }
    pub fn svg(&self) -> String {
        let r = self.solve();
        let wh = self.wall_h();
        let pl = Plot::new(self.ww, wh, self.pw, self.ph, self.cm, true);
        let mut o = pl.open("plot", "role=\"img\" aria-label=\"Calculated row drawn to scale\"");
        o.push_str(&pl.paper(true));
        let s = pl.s();
        for l in &r.lefts {
            let x = pl.x(*l);
            let y = pl.y(r.top);
            let (w, h) = (self.fw * s, self.fh * s);
            let _ = write!(
                o,
                "<rect x=\"{x:.1}\" y=\"{y:.1}\" width=\"{w:.1}\" height=\"{h:.1}\" fill=\"#fff\" stroke=\"#22252a\" stroke-width=\"1.6\"/><rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"#ece8e0\" stroke=\"#b9b4aa\" stroke-width=\"0.6\"/>",
                x + w * 0.2,
                y + h * 0.15,
                w * 0.6,
                h * 0.7
            );
            if let Some(hk) = r.hook {
                let _ = write!(o, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"2.2\" fill=\"#c2261a\"/>", x + w / 2.0, pl.y(hk));
            }
        }
        o.push_str(&pl.frame_outline());
        o.push_str(&pl.rulers());
        o.push_str("</svg>");
        o
    }
    fn tile(label: &str, val: &str, class: &str) -> String {
        format!("<div class=\"tile {class}\"><p>{label}</p>{val}</div>")
    }
}

pub fn run(p: &Params, out: &mut Out) {
    let h = Hang::from_params(p);
    let changed = p.s("_changed");
    let unit_switch = p.has("u0") && p.s("u0") != p.s("unit");
    if unit_switch {
        out.value("hg-ww", &input_val(h.ww, h.cm));
        out.value("hg-ch", &input_val(h.ch, h.cm));
        out.value("hg-fw", &input_val(h.fw, h.cm));
        out.value("hg-fh", &input_val(h.fh, h.cm));
        out.value("hg-gap", &input_val(h.gap_in, h.cm));
        out.value("hg-total", &input_val(h.total, h.cm));
        if let Some(d) = h.drop {
            out.value("hg-drop", &input_val(d, h.cm));
        }
        out.value("hg-u0", p.s("unit"));
        out.action("units", unit_word(h.cm));
    }
    if changed == "method" || changed == "init" || unit_switch {
        out.html("hg-mwrap", &method_html(&h));
    }
    let r = h.solve();
    out.html("hg-svg", &h.svg());
    out.html(
        "hg-caption",
        &format!("Calculated row drawn to scale on a {} × {} wall.", len_text(h.ww, h.cm), len_text(h.wall_h(), h.cm)),
    );
    let hook = match r.hook {
        Some(v) => len_html(v, h.cm),
        None => "<span class=\"q\"><b>—</b></span>".to_string(),
    };
    out.html(
        "hg-tiles",
        &[
            Hang::tile("Arrangement width", &len_html(r.width, h.cm), ""),
            Hang::tile("Gap between frames", &len_html(r.gap, h.cm), ""),
            Hang::tile("Margin each side", &len_html(r.margin, h.cm), "hl"),
            Hang::tile("Bottom edge", &len_html(r.bottom, h.cm), ""),
            Hang::tile("Top edge", &len_html(r.top, h.cm), ""),
            Hang::tile("Hook height", &hook, "hl"),
        ]
        .concat(),
    );
    out.html(
        "hg-warn",
        &match &r.warn {
            Some(w) => format!("<p class=\"warn\">{w}</p>"),
            None => String::new(),
        },
    );
    let mut t = String::from("<table class=\"coords wide\"><caption>Left edge and centre of each frame, from the wall's left corner</caption><thead><tr><th>Frame</th><th>Left edge</th><th>Centre</th></tr></thead><tbody>");
    for (i, l) in r.lefts.iter().enumerate() {
        let _ = write!(t, "<tr><td>{}</td><td>{}</td><td>{}</td></tr>", i + 1, len_html(*l, h.cm), len_html(l + h.fw / 2.0, h.cm));
    }
    t.push_str("</tbody></table>");
    out.html("hg-table", &t);
    if p.s("_cmd") == "copy" {
        let mut txt = format!(
            "Row of {} frames, {} × {}\nArrangement width: {}\nGap: {}\nMargin each side: {}\nBottom edge: {}\nTop edge: {}\n",
            h.n,
            len_text(h.fw, h.cm),
            len_text(h.fh, h.cm),
            len_text(r.width, h.cm),
            len_text(r.gap, h.cm),
            len_text(r.margin, h.cm),
            len_text(r.bottom, h.cm),
            len_text(r.top, h.cm)
        );
        if let Some(hk) = r.hook {
            let _ = writeln!(txt, "Hook height: {}", len_text(hk, h.cm));
        }
        for (i, l) in r.lefts.iter().enumerate() {
            let _ = writeln!(txt, "Frame {}: left edge {}, centre {}", i + 1, len_text(*l, h.cm), len_text(l + h.fw / 2.0, h.cm));
        }
        out.action("copy", &txt);
    }
}

pub fn method_html(h: &Hang) -> String {
    let u = unit_word(h.cm);
    if h.hold_total {
        format!(
            "<label class=\"fld\"><span>Total width to fill (<span class=\"uw\">{u}</span>)</span><input class=\"num\" inputmode=\"decimal\" id=\"hg-total\" name=\"total\" value=\"{}\"></label>",
            input_val(h.total, h.cm)
        )
    } else {
        format!(
            "<label class=\"fld\"><span>Gap between frames (<span class=\"uw\">{u}</span>)</span><input class=\"num\" inputmode=\"decimal\" id=\"hg-gap\" name=\"gap\" value=\"{}\"></label>",
            input_val(h.gap_in, h.cm)
        )
    }
}
