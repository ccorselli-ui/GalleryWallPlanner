//! Scaled wall drawings with yellow tape-measure rulers.

use crate::fmt::CM;
use std::fmt::Write;

pub struct Plot {
    pub wall_w: f64,
    pub wall_h: f64,
    pub pw: f64,
    pub ph: f64,
    pub lx: f64,
    pub bh: f64,
    pub cm: bool,
    pub fine: bool,
}

impl Plot {
    /// A plot `pw` pixels wide whose height follows the wall's aspect ratio,
    /// capped at `max_h`.
    pub fn new(wall_w: f64, wall_h: f64, pw: f64, max_h: f64, cm: bool, fine: bool) -> Plot {
        let wall_w = wall_w.max(1.0);
        let wall_h = wall_h.max(1.0);
        let mut pw = pw;
        let mut ph = pw * wall_h / wall_w;
        if ph > max_h {
            ph = max_h;
            pw = ph * wall_w / wall_h;
        }
        Plot { wall_w, wall_h, pw, ph, lx: 35.0, bh: 30.0, cm, fine }
    }
    pub fn tw(&self) -> f64 {
        self.lx + self.pw
    }
    pub fn th(&self) -> f64 {
        self.ph + self.bh
    }
    pub fn s(&self) -> f64 {
        self.pw / self.wall_w
    }
    /// x in inches from the wall's left edge to svg x.
    pub fn x(&self, v: f64) -> f64 {
        self.lx + v * self.pw / self.wall_w
    }
    /// height in inches above the floor to svg y.
    pub fn y(&self, v: f64) -> f64 {
        self.ph - v * self.ph / self.wall_h
    }
    pub fn open(&self, class: &str, attrs: &str) -> String {
        format!(
            "<svg class=\"{class}\" viewBox=\"0 0 {:.1} {:.1}\" width=\"{:.1}\" height=\"{:.1}\" {attrs} xmlns=\"http://www.w3.org/2000/svg\">",
            self.tw(),
            self.th(),
            self.tw(),
            self.th()
        )
    }
    /// Paper background, grid every foot (or 30 cm) and the outline.
    pub fn paper(&self, grid: bool) -> String {
        let mut o = String::new();
        let _ = write!(
            o,
            "<rect x=\"{:.1}\" y=\"0\" width=\"{:.1}\" height=\"{:.1}\" fill=\"#fcfbf7\"/>",
            self.lx, self.pw, self.ph
        );
        if grid {
            let step = if self.cm { 30.0 / CM } else { 12.0 };
            o.push_str("<g stroke=\"#e6e2d9\" stroke-width=\"1\">");
            let mut v = step;
            while v < self.wall_w - 0.01 {
                let _ = write!(o, "<line x1=\"{0:.1}\" y1=\"0\" x2=\"{0:.1}\" y2=\"{1:.1}\"/>", self.x(v), self.ph);
                v += step;
            }
            let mut v = step;
            while v < self.wall_h - 0.01 {
                let _ = write!(o, "<line x1=\"{0:.1}\" y1=\"{1:.1}\" x2=\"{2:.1}\" y2=\"{1:.1}\"/>", self.lx, self.y(v), self.tw());
                v += step;
            }
            o.push_str("</g>");
        }
        o
    }
    pub fn frame_outline(&self) -> String {
        format!(
            "<rect x=\"{:.1}\" y=\"0.5\" width=\"{:.1}\" height=\"{:.1}\" fill=\"none\" stroke=\"#22252a\" stroke-width=\"1\"/>",
            self.lx - 0.5,
            self.pw,
            self.ph - 0.5
        )
    }
    /// Left and bottom rulers. Tick and label spacing adapt to the scale, so
    /// numbers stay readable and evenly spaced on small and large walls.
    pub fn rulers(&self) -> String {
        let mut o = String::new();
        let unit_in = if self.cm { 1.0 / CM } else { 1.0 };
        let px_per_unit = self.s() * unit_in;
        // label step: the smallest that leaves at least 38 px between numbers
        let steps: &[f64] = if self.cm { &[5.0, 10.0, 20.0, 30.0, 50.0, 100.0, 200.0, 500.0, 1000.0] } else { &[1.0, 2.0, 3.0, 6.0, 12.0, 24.0, 48.0, 120.0, 240.0] };
        let major = steps.iter().copied().find(|st| st * px_per_unit >= 38.0).unwrap_or(*steps.last().unwrap());
        let mid = major / 2.0;
        let minor_opts: &[f64] = if self.cm { &[1.0, 2.0, 5.0, 10.0, 50.0] } else { &[0.25, 0.5, 1.0, 3.0, 6.0, 12.0] };
        let minor = minor_opts
            .iter()
            .copied()
            .find(|m| m * px_per_unit >= 4.0 && ((mid / m).round() - mid / m).abs() < 1e-6)
            .unwrap_or(mid);
        let show_minor = self.fine;
        let _ = write!(
            o,
            "<rect x=\"0.5\" y=\"0.5\" width=\"{:.1}\" height=\"{:.1}\" fill=\"#f6c915\" stroke=\"#1b1b1b\"/>",
            self.lx - 1.0,
            self.ph - 1.0
        );
        let _ = write!(
            o,
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"#f6c915\" stroke=\"#1b1b1b\"/>",
            self.lx - 0.5,
            self.ph + 0.5,
            self.pw,
            self.bh - 1.0
        );
        let is = |v: f64, step: f64| ((v / step).round() * step - v).abs() < 1e-6;
        o.push_str("<g stroke=\"#1b1b1b\" stroke-width=\"1.2\">");
        let wall_units_h = self.wall_h / unit_in;
        let mut k = 1.0;
        while k * minor < wall_units_h - 1e-6 {
            let u = k * minor;
            let (maj, md) = (is(u, major), is(u, mid));
            if maj || md || show_minor {
                let len = if maj { 16.0 } else if md { 10.0 } else { 5.0 };
                let y = self.y(u * unit_in);
                let _ = write!(o, "<line x1=\"{:.1}\" y1=\"{y:.1}\" x2=\"{:.1}\" y2=\"{y:.1}\"/>", self.lx - len, self.lx);
            }
            k += 1.0;
        }
        let wall_units_w = self.wall_w / unit_in;
        let mut k = 1.0;
        while k * minor < wall_units_w - 1e-6 {
            let u = k * minor;
            let (maj, md) = (is(u, major), is(u, mid));
            if maj || md || show_minor {
                let len = if maj { 16.0 } else if md { 10.0 } else { 5.0 };
                let x = self.x(u * unit_in);
                let _ = write!(o, "<line x1=\"{x:.1}\" y1=\"{:.1}\" x2=\"{x:.1}\" y2=\"{:.1}\"/>", self.ph, self.ph + len);
            }
            k += 1.0;
        }
        o.push_str("</g><g class=\"rl\" fill=\"#1b1b1b\">");
        let mut u = major;
        while u <= wall_units_h + 1e-6 {
            let y = self.y(u * unit_in);
            if y > 9.0 {
                let _ = write!(o, "<text x=\"2.5\" y=\"{:.1}\">{}</text>", y - 3.0, u as i64);
            }
            u += major;
        }
        let mut u = major;
        while u <= wall_units_w + 1e-6 {
            let x = self.x(u * unit_in);
            if x + 3.0 < self.tw() - 14.0 {
                let _ = write!(o, "<text x=\"{:.1}\" y=\"{:.1}\">{}</text>", x + 3.0, self.ph + self.bh - 6.0, u as i64);
            }
            u += major;
        }
        o.push_str("</g>");
        o
    }
}
