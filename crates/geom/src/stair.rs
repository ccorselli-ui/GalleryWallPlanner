//! Staircase tool: level frames whose centres climb a measured baseline.

use crate::fmt::{dec1, dec2, input_val, len_dec_html, to_in, unit_word, CM};
use crate::svg::Plot;
use crate::{esc, Out, Params};
use std::fmt::Write;

pub const DEFAULT_SIZES: [(f64, f64); 5] = [(8.0, 10.0), (8.0, 10.0), (11.0, 14.0), (8.0, 10.0), (8.0, 10.0)];
const LENGTH_KEYS: [&str; 8] = ["ww", "wh", "rise", "run", "land", "off", "cf", "spacing"];

pub struct Stair {
    pub cm: bool,
    pub ww: f64,
    pub wh: f64,
    pub rise: f64,
    pub run: f64,
    pub steps: usize,
    pub rtl: bool,
    pub land: f64,
    pub off: f64,
    pub cf: f64,
    pub follow: bool,
    pub angle: f64,
    pub spacing: f64,
    /// drawing width in pixels (plot area, without the 35 px ruler)
    pub pw: f64,
    pub ph: f64,
    pub sizes: Vec<(f64, f64)>,
}

impl Stair {
    pub fn defaults() -> Stair {
        Stair {
            cm: false,
            ww: 144.0,
            wh: 108.0,
            rise: 7.0,
            run: 11.0,
            steps: 12,
            rtl: false,
            land: 72.0,
            off: 0.0,
            cf: 46.0,
            follow: true,
            angle: 32.47,
            spacing: 19.0,
            pw: 626.0,
            ph: 720.0,
            sizes: DEFAULT_SIZES.to_vec(),
        }
    }

    /// Read the form. Lengths are typed in the unit stored in `u0`.
    fn from_params(p: &Params) -> Stair {
        let d = Stair::defaults();
        let typed_cm = if p.has("u0") { p.s("u0") == "cm" } else { p.s("unit") == "cm" };
        let g = |k: &str, def: f64| -> f64 {
            if p.has(k) { to_in(p.f(k, def), typed_cm) } else { def }
        };
        let count = (p.f("count", 5.0).round().max(1.0) as usize).min(12);
        let mut sizes = Vec::with_capacity(count);
        for i in 0..count {
            let (dw, dh) = DEFAULT_SIZES.get(i).copied().unwrap_or((8.0, 10.0));
            let w = g(&format!("fw{}", i + 1), dw).max(0.5);
            let h = g(&format!("fh{}", i + 1), dh).max(0.5);
            sizes.push((w, h));
        }
        let rise = g("rise", d.rise).max(0.1);
        let run = g("run", d.run).max(0.1);
        let pitch = rise.atan2(run).to_degrees();
        Stair {
            cm: p.s("unit") == "cm",
            ww: g("ww", d.ww).max(1.0),
            wh: g("wh", d.wh).max(1.0),
            rise,
            run,
            steps: p.f("steps", 12.0).round().clamp(1.0, 60.0) as usize,
            rtl: p.s("dir") == "rtl",
            land: g("land", d.land),
            off: g("off", d.off),
            cf: g("cf", d.cf),
            follow: !p.has("follow") || p.s("follow") == "1",
            angle: if p.has("angle") && !p.s("angle").trim().is_empty() { p.f("angle", pitch).clamp(-80.0, 80.0) } else { pitch },
            spacing: g("spacing", d.spacing).max(0.1),
            pw: (p.f("pxw", 661.0) - 35.0).clamp(150.0, 3000.0),
            ph: (p.f("pxh", 750.0) - 30.0).clamp(120.0, 3000.0),
            sizes,
        }
    }

    pub fn pitch(&self) -> f64 {
        self.rise.atan2(self.run).to_degrees()
    }
    pub fn baseline(&self) -> f64 {
        if self.follow { self.pitch() } else { self.angle }
    }
    pub fn diag(&self) -> f64 {
        self.rise.hypot(self.run)
    }
    fn sign(&self) -> f64 {
        if self.rtl { -1.0 } else { 1.0 }
    }
    pub fn first_x(&self) -> f64 {
        self.land + self.sign() * self.off
    }
    /// Frame centres (x from left edge, y above floor).
    pub fn centres(&self) -> Vec<(f64, f64)> {
        let a = self.baseline().to_radians();
        let x0 = self.first_x();
        (0..self.sizes.len())
            .map(|i| {
                let d = i as f64 * self.spacing;
                (x0 + self.sign() * d * a.cos(), self.cf + d * a.sin())
            })
            .collect()
    }

    pub fn checks(&self) -> (bool, String) {
        let cs = self.centres();
        let mut problems = Vec::new();
        for (i, ((x, y), (w, h))) in cs.iter().zip(self.sizes.iter()).enumerate() {
            if x - w / 2.0 < -0.01 || x + w / 2.0 > self.ww + 0.01 || y - h / 2.0 < -0.01 || y + h / 2.0 > self.wh + 0.01 {
                problems.push(format!("Frame {} runs past the wall", i + 1));
                break;
            }
        }
        let run_end = self.steps as f64 * self.run;
        let rise_end = self.steps as f64 * self.rise;
        if let Some(&(lx, ly)) = cs.last() {
            let along = (lx - self.land) * self.sign();
            if along > run_end + 0.01 || ly - self.cf > rise_end + 0.01 {
                problems.push("Sequence runs past the measured flight".to_string());
            }
        }
        for i in 1..cs.len() {
            let (ax, ay) = cs[i - 1];
            let (bx, by) = cs[i];
            let (aw, ah) = self.sizes[i - 1];
            let (bw, bh) = self.sizes[i];
            let gx = (bx - ax).abs() - (aw + bw) / 2.0;
            let gy = (by - ay).abs() - (ah + bh) / 2.0;
            if gx < 0.0 && gy < 0.0 {
                problems.push(format!("Frames {} and {} overlap", i, i + 1));
                break;
            }
        }
        if !self.follow && (self.angle - self.pitch()).abs() > 3.0 {
            problems.push("Custom baseline differs from the measured pitch by more than 3°".to_string());
        }
        if problems.is_empty() {
            (true, String::new())
        } else {
            (false, problems.join(" · "))
        }
    }

    pub fn svg(&self) -> String {
        let pl = Plot::new(self.ww, self.wh, self.pw, self.ph, self.cm, false);
        let mut o = pl.open("plot", "role=\"img\" aria-label=\"Staircase wall drawn to scale\"");
        o.push_str(&pl.paper(true));
        // stair profile
        let s = self.sign();
        let base = (self.cf - 22.0).max(0.0);
        let mut pts = vec![(self.land - s * self.run, base), (self.land, base)];
        let (mut x, mut y) = (self.land, base);
        for _ in 0..self.steps {
            y += self.rise;
            pts.push((x, y));
            x += s * self.run;
            pts.push((x, y));
        }
        o.push_str("<clipPath id=\"stclip\"><rect x=\"35\" y=\"0\" width=\"");
        let _ = write!(o, "{:.1}\" height=\"{:.1}\"/></clipPath>", pl.pw, pl.ph);
        o.push_str("<polyline clip-path=\"url(#stclip)\" fill=\"none\" stroke=\"#22252a\" stroke-width=\"1.6\" points=\"");
        for (px, py) in &pts {
            let _ = write!(o, "{:.1},{:.1} ", pl.x(*px), pl.y(*py));
        }
        o.push_str("\"/>");
        let cs = self.centres();
        if cs.len() > 1 {
            o.push_str("<polyline clip-path=\"url(#stclip)\" fill=\"none\" stroke=\"#2a63b0\" stroke-width=\"1.6\" stroke-dasharray=\"5 4\" points=\"");
            for (cx, cy) in &cs {
                let _ = write!(o, "{:.1},{:.1} ", pl.x(*cx), pl.y(*cy));
            }
            o.push_str("\"/>");
        }
        for (i, ((cx, cy), (w, h))) in cs.iter().zip(self.sizes.iter()).enumerate() {
            let x0 = pl.x(cx - w / 2.0);
            let y0 = pl.y(cy + h / 2.0);
            let _ = write!(
                o,
                "<rect x=\"{x0:.1}\" y=\"{y0:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"#fff\" stroke=\"#22252a\" stroke-width=\"1.6\"/><text class=\"fn\" x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\">{}</text>",
                w * pl.s(),
                h * pl.s(),
                pl.x(*cx),
                pl.y(*cy) + 4.0,
                i + 1
            );
        }
        o.push_str(&pl.frame_outline());
        o.push_str(&pl.rulers());
        o.push_str("<rect x=\"43\" y=\"8\" width=\"131\" height=\"26\" rx=\"2\" fill=\"#22252a\"/><text class=\"badge\" x=\"51\" y=\"25.5\">Frames remain level</text>");
        o.push_str("</svg>");
        o
    }

    pub fn status_html(&self) -> String {
        let (ok, msg) = self.checks();
        let dir = if self.rtl { "right to left" } else { "left to right" };
        if ok {
            format!("<div class=\"status ok\"><p class=\"st-t\">Stair run fits</p><p class=\"st-d\">Frame-edge plan · {dir}</p></div>")
        } else {
            format!("<div class=\"status bad\"><p class=\"st-t\">Check the plan</p><p class=\"st-d\">{}</p></div>", esc(&msg))
        }
    }

    pub fn stats_html(&self) -> String {
        let run = self.steps as f64 * self.run;
        let rise = self.steps as f64 * self.rise;
        format!(
            "<div class=\"tile\"><p>Pitch</p><span class=\"q\"><b>{}°</b></span></div>\
             <div class=\"tile\"><p>Baseline</p><span class=\"q\"><b>{}°</b></span></div>\
             <div class=\"tile\"><p>Total run</p>{}</div>\
             <div class=\"tile\"><p>Total rise</p>{}</div>",
            dec2(self.pitch()),
            dec2(self.baseline()),
            len_dec_html(run, self.cm),
            len_dec_html(rise, self.cm)
        )
    }

    pub fn table_html(&self) -> String {
        let mut o = String::from("<table class=\"coords\"><thead><tr><th>#</th><th>Left</th><th>Centre floor</th></tr></thead><tbody>");
        for (i, ((cx, cy), (w, _))) in self.centres().iter().zip(self.sizes.iter()).enumerate() {
            let _ = write!(
                o,
                "<tr><td>{}</td><td>{}</td><td>{}</td></tr>",
                i + 1,
                len_dec_html(cx - w / 2.0, self.cm),
                len_dec_html(*cy, self.cm)
            );
        }
        o.push_str("</tbody></table>");
        o
    }

    pub fn pitch_html(&self) -> String {
        let (v, u) = if self.cm { (self.diag() * CM, "cm") } else { (self.diag(), "in") };
        format!("<b>Measured pitch:</b> {}° · step diagonal {} {u}", dec2(self.pitch()), dec1(v))
    }

    pub fn derived_html(&self) -> String {
        let (v, u) = if self.cm { (self.first_x() * CM, "cm") } else { (self.first_x(), "in") };
        format!(
            "Derived Frame 1 centre: {} {u} from the left edge. The landing offset follows the selected ascending direction.",
            dec1(v)
        )
    }

    pub fn sizes_html(&self) -> String {
        let mut o = String::new();
        for (i, (w, h)) in self.sizes.iter().enumerate() {
            let n = i + 1;
            let _ = write!(
                o,
                "<div class=\"szrow\"><span class=\"szn\">{n}</span>\
                 <label class=\"fld\"><span>Width</span><input class=\"num\" inputmode=\"decimal\" id=\"st-fw{n}\" name=\"fw{n}\" value=\"{}\"></label>\
                 <label class=\"fld\"><span>Height</span><input class=\"num\" inputmode=\"decimal\" id=\"st-fh{n}\" name=\"fh{n}\" value=\"{}\"></label></div>",
                input_val(*w, self.cm),
                input_val(*h, self.cm)
            );
        }
        o
    }

    pub fn angle_html(&self) -> String {
        if self.follow {
            String::new()
        } else {
            format!(
                "<label class=\"fld\"><span>Custom baseline angle (°)</span><input class=\"num\" inputmode=\"decimal\" id=\"st-angle\" name=\"angle\" value=\"{}\"></label>",
                dec2(self.angle)
            )
        }
    }

    pub fn csv(&self) -> String {
        let u = unit_word(self.cm);
        let k = if self.cm { CM } else { 1.0 };
        let mut o = format!(
            "Staircase plan\nPitch,{}°\nBaseline,{}°\nDirection,{}\n\nFrame,Width ({u}),Height ({u}),Left edge ({u}),Centre x ({u}),Centre from floor ({u})\n",
            dec2(self.pitch()),
            dec2(self.baseline()),
            if self.rtl { "right to left" } else { "left to right" }
        );
        for (i, ((cx, cy), (w, h))) in self.centres().iter().zip(self.sizes.iter()).enumerate() {
            let _ = writeln!(
                o,
                "{},{},{},{},{},{}",
                i + 1,
                dec1(w * k),
                dec1(h * k),
                dec1((cx - w / 2.0) * k),
                dec1(cx * k),
                dec1(cy * k)
            );
        }
        o
    }
}

pub fn render_all(st: &Stair, out: &mut Out) {
    out.html("st-pitch", &st.pitch_html());
    out.html("st-derived", &st.derived_html());
    out.html("st-svg", &st.svg());
    out.html("st-status", &st.status_html());
    out.html("st-stats", &st.stats_html());
    out.html("st-table", &st.table_html());
}

pub fn run(p: &Params, out: &mut Out) {
    let st = Stair::from_params(p);
    let changed = p.s("_changed");
    let unit_switch = p.has("u0") && p.s("u0") != p.s("unit");
    if unit_switch {
        for k in LENGTH_KEYS {
            let v = match k {
                "ww" => st.ww,
                "wh" => st.wh,
                "rise" => st.rise,
                "run" => st.run,
                "land" => st.land,
                "off" => st.off,
                "cf" => st.cf,
                _ => st.spacing,
            };
            out.value(&format!("st-{k}"), &input_val(v, st.cm));
        }
        out.value("st-u0", p.s("unit"));
        out.action("units", unit_word(st.cm));
    }
    if unit_switch || changed == "count" || changed == "init" {
        out.html("st-sizes", &st.sizes_html());
    }
    if changed == "follow" || changed == "init" {
        out.html("st-angle-wrap", &st.angle_html());
    }
    render_all(&st, out);
    if p.s("_cmd") == "download" {
        out.action("download", &format!("stair-plan.csv\x1d{}", st.csv()));
    }
}
