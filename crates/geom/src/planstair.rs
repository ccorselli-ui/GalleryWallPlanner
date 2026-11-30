//! The staircase scene of the planner: a measured flight on the wall (or up to
//! three wall segments after left or right turns, shown unfolded side by side),
//! an optional handrail, guide lines that follow the stairs, and frames that
//! either follow the stairs ("Linear") or are placed freely ("Planner").
//!
//! Geometry is worked out in "climb" coordinates `u`: the distance from the
//! wall edge where the stair starts, measured in the climbing direction. For a
//! stair climbing left to right `u = x`; right to left `u = wall width − x`.

use crate::plan::{Frame, LinearSpec, Plan, RailSpec, StairSpec};

/// Frames never sit closer than this above the stair nosing line.
pub const STAIR_CLEAR: f64 = 4.0;

impl StairSpec {
    pub fn total_steps(&self) -> usize {
        self.steps + self.turns.iter().map(|t| t.steps).sum::<usize>()
    }
    pub fn segment_count(&self) -> usize {
        1 + self.turns.len()
    }
}

impl Plan {
    /// The staircase page's starting wall: a 400 × 480 cm stairwell, a 12-step
    /// flight, a handrail and five frames following the stairs.
    pub fn default_stair() -> Plan {
        let c = |v: f64| v / 2.54;
        let mut p = Plan::empty(c(400.0), c(480.0));
        p.stair = Some(StairSpec { rise: c(18.0), run: c(28.0), steps: 12, rtl: false, land: c(30.0), base: 0.0, wall1: 0.0, turns: vec![] });
        p.rail = Some(RailSpec { height: c(90.0), clear: c(10.0) });
        p.linear = LinearSpec { datum: c(140.0), spacing: c(48.0), offset: c(100.0) };
        p.linear_on = true;
        for (w, h) in [(20.0, 25.0), (20.0, 25.0), (30.0, 40.0), (20.0, 25.0), (20.0, 25.0)] {
            let id = p.add_frame(c(w), c(h), 0.0, 0.0);
            // centred sawtooth hangers 2 cm below the top: the marks list shows nail positions
            if let Some(f) = p.frames.iter_mut().find(|f| f.id == id) {
                f.hooks = 1;
                f.drop = c(2.0);
            }
        }
        p.place_linear();
        p.sel = p.frames.first().map(|f| f.id);
        p
    }

    /// The measuring corner that suits this stair: the bottom-right one when it
    /// turns left (or, without a turn, climbs right to left), else the
    /// bottom-left one. None without a stair.
    pub fn stair_from_right(&self) -> Option<bool> {
        let st = self.stair.as_ref()?;
        Some(match st.turns.first() {
            Some(t) => !t.right,
            None => st.rtl,
        })
    }

    fn rtl(&self) -> bool {
        self.stair.as_ref().map_or(false, |s| s.rtl)
    }
    /// Wall x to climb coordinate and back.
    pub fn to_u(&self, x: f64) -> f64 {
        if self.rtl() { self.ww - x } else { x }
    }
    pub fn from_u(&self, u: f64) -> f64 {
        if self.rtl() { self.ww - u } else { u }
    }

    /// Corners between wall segments, in climb coordinates.
    pub fn corners_u(&self) -> Vec<f64> {
        let Some(st) = &self.stair else { return vec![] };
        if st.turns.is_empty() {
            return vec![];
        }
        let mut v = vec![];
        let mut acc = st.wall1;
        for t in &st.turns {
            v.push(acc);
            acc += t.width;
        }
        v
    }
    /// Corners between wall segments, as wall x.
    pub fn corners_x(&self) -> Vec<f64> {
        self.corners_u().into_iter().map(|u| self.from_u(u)).collect()
    }
    /// Whether the stair turns right at each corner.
    pub fn corner_turns(&self) -> Vec<bool> {
        self.stair.as_ref().map(|s| s.turns.iter().map(|t| t.right).collect()).unwrap_or_default()
    }

    /// The nosing line as a polyline in climb coordinates (u, height):
    /// flights and landings, from the first riser to the top step.
    pub fn profile_u(&self) -> Vec<(f64, f64)> {
        let Some(st) = &self.stair else { return vec![] };
        let mut pts = vec![];
        if st.turns.is_empty() {
            // the first riser sits `land` from the edge the stair starts at
            let u0 = st.land;
            pts.push((u0, st.base));
            pts.push((u0 + st.steps as f64 * st.run, st.base + st.steps as f64 * st.rise));
            return pts;
        }
        // first flight ends one landing depth before the first corner
        let corners = self.corners_u();
        let l0 = st.turns[0].landing;
        let u_end = corners[0] - l0;
        let mut u = u_end - st.steps as f64 * st.run;
        let mut y = st.base;
        pts.push((u, y));
        u = u_end;
        y += st.steps as f64 * st.rise;
        pts.push((u, y));
        for (k, t) in st.turns.iter().enumerate() {
            // landing: flat up to one landing depth past the corner (none for winders)
            let flat_end = (corners[k] + t.landing).max(u);
            if flat_end > u {
                u = flat_end;
                pts.push((u, y));
            }
            if t.steps == 0 {
                continue;
            }
            // a middle wall's flight climbs all the way to the next landing (or
            // winder corner), so the middle segment is a stair, not a flat strip
            let end = match (st.turns.get(k + 1), corners.get(k + 1)) {
                (Some(next), Some(c)) if c - next.landing > u + 1.0 => c - next.landing,
                _ => u + t.steps as f64 * st.run,
            };
            u = end;
            y += t.steps as f64 * st.rise;
            pts.push((u, y));
        }
        pts
    }

    pub fn pitch_deg(&self) -> Option<f64> {
        self.stair.as_ref().map(|s| s.rise.atan2(s.run).to_degrees())
    }

    /// Horizontal extent of the whole stair (left, right), as wall x.
    pub fn flight_range(&self) -> Option<(f64, f64)> {
        let pts = self.profile_u();
        let (a, b) = (pts.first()?.0, pts.last()?.0);
        let (xa, xb) = (self.from_u(a), self.from_u(b));
        Some((xa.min(xb), xa.max(xb)))
    }

    /// Every x where the nosing line changes direction.
    pub fn profile_breaks_x(&self) -> Vec<f64> {
        self.profile_u().iter().map(|p| self.from_u(p.0)).collect()
    }

    /// Height of the nosing line at x (flat before the first riser and after the top step).
    pub fn stair_y(&self, x: f64) -> Option<f64> {
        let pts = self.profile_u();
        if pts.is_empty() {
            return None;
        }
        let u = self.to_u(x);
        if u <= pts[0].0 {
            return Some(pts[0].1);
        }
        for w in pts.windows(2) {
            let ((u0, y0), (u1, y1)) = (w[0], w[1]);
            if u <= u1 {
                let t = if u1 > u0 { (u - u0) / (u1 - u0) } else { 1.0 };
                return Some(y0 + t * (y1 - y0));
            }
        }
        Some(pts.last().unwrap().1)
    }

    /// Height of the handrail top at x, only along the stair (flights and landings).
    pub fn rail_y(&self, x: f64) -> Option<f64> {
        let rail = self.rail.as_ref()?;
        let (a, b) = self.flight_range()?;
        if x < a - 1e-6 || x > b + 1e-6 {
            return None;
        }
        Some(self.stair_y(x)? + rail.height)
    }

    /// The lowest bottom edge allowed for a frame spanning x0..x1: above the
    /// stairs, and above the handrail plus its clearance.
    pub fn min_bottom(&self, x0: f64, x1: f64) -> f64 {
        if self.stair.is_none() {
            return f64::MIN;
        }
        let mut xs = vec![x0, x1];
        xs.extend(self.profile_breaks_x().into_iter().filter(|v| *v > x0 && *v < x1));
        let mut need = f64::MIN;
        for x in xs {
            if let Some(y) = self.stair_y(x) {
                need = need.max(y + STAIR_CLEAR);
            }
            if let (Some(y), Some(r)) = (self.rail_y(x), self.rail.as_ref()) {
                need = need.max(y + r.clear);
            }
        }
        need
    }

    /// Frames that dip into the stairs or the handrail clearance, or that hang across a wall corner.
    pub fn floor_problem(&self, f: &Frame) -> Option<&'static str> {
        if self.stair.is_none() {
            return None;
        }
        if self.corners_x().iter().any(|c| *c > f.x + 0.05 && *c < f.x + f.w - 0.05) {
            return Some("hangs across a wall corner");
        }
        let need = self.min_bottom(f.x, f.x + f.w);
        if f.y < need - 0.05 {
            let mut xs = vec![f.x, f.x + f.w];
            xs.extend(self.profile_breaks_x().into_iter().filter(|v| *v > f.x && *v < f.x + f.w));
            let under_rail = self.rail.as_ref().map_or(false, |r| xs.iter().any(|&x| self.rail_y(x).map_or(false, |y| f.y < y + r.clear - 0.05)));
            Some(if under_rail { "sits below the handrail clearance" } else { "dips into the stairs" })
        } else {
            None
        }
    }

    /// A point `d` along the nosing line (climb coordinates), measured along
    /// the line itself, so landings count at their real length.
    fn along_profile(&self, d: f64) -> (f64, f64) {
        let pts = self.profile_u();
        if pts.len() < 2 {
            return (pts.first().map(|p| p.0).unwrap_or(0.0), pts.first().map(|p| p.1).unwrap_or(0.0));
        }
        let mut left = d.max(0.0);
        for w in pts.windows(2) {
            let ((u0, y0), (u1, y1)) = (w[0], w[1]);
            let len = (u1 - u0).hypot(y1 - y0);
            if left <= len || len == 0.0 {
                let t = if len > 0.0 { left / len } else { 0.0 };
                return (u0 + t * (u1 - u0), y0 + t * (y1 - y0));
            }
            left -= len;
        }
        // beyond the top: carry on along the last flight's direction
        let n = pts.len();
        let ((u0, y0), (u1, y1)) = (pts[n - 2], pts[n - 1]);
        let len = (u1 - u0).hypot(y1 - y0).max(1e-9);
        (u1 + left * (u1 - u0) / len, y1 + left * (y1 - y0) / len)
    }

    /// Place every frame along the stair baseline (Linear mode): one spacing
    /// measured along the nosing line, the datum above it, never across a corner.
    pub fn place_linear(&mut self) {
        if self.stair.is_none() {
            return;
        }
        let order: Vec<u32> = self.frames.iter().map(|f| f.id).collect();
        let corners = self.corners_u();
        let gap = 2.0;
        let mut d = self.linear.offset;
        for id in order.iter() {
            let Some(k) = self.idx(*id) else { continue };
            if self.held(&self.frames[k]) {
                d += self.linear.spacing;
                continue;
            }
            let w = self.frames[k].w;
            // move along until the frame clears every corner
            let mut tries = 0;
            let (mut u, mut y) = self.along_profile(d);
            while tries < 400 {
                if let Some(c) = corners.iter().find(|c| **c > u - w / 2.0 - gap && **c < u + w / 2.0 + gap) {
                    let push = (c + w / 2.0 + gap) - u;
                    d += push.max(0.5);
                    let p = self.along_profile(d);
                    u = p.0;
                    y = p.1;
                    tries += 1;
                } else {
                    break;
                }
            }
            let cx = self.from_u(u);
            let cy = y + self.linear.datum;
            let f = &mut self.frames[k];
            f.x = ((cx - f.w / 2.0) * 25.4).round() / 25.4;
            f.y = ((cy - f.h / 2.0) * 25.4).round() / 25.4;
            d += self.linear.spacing;
        }
    }
}
