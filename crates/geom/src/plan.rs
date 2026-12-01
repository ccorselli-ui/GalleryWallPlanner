//! The layout planner model: frames on a measured wall, from a bottom-left datum.

use crate::fmt::{dec1, dec2, input_val, to_in, unit_word};
use crate::json::{self, quote};
use crate::svg::Plot;
use crate::tpl;
use crate::{Out, Params};
use std::cell::RefCell;
use std::fmt::Write;

#[derive(Clone)]
pub struct Frame {
    pub id: u32,
    pub label: String,
    pub w: f64,
    pub h: f64,
    pub x: f64,
    pub y: f64,
    /// hooks on the back: 0 none entered yet, 1 one centred hook, 2 a mirrored pair
    pub hooks: u8,
    /// distance from the frame's top edge down to the hook(s)
    pub drop: f64,
    /// with two hooks: distance from each side edge in to its hook
    pub inset: f64,
    pub locked: bool,
    pub img: String,
    /// frames sharing a group number (not 0) are selected and moved together
    pub group: u32,
    /// border inside the frame: 0 auto, 1 none, 2 thin, 3 standard, 4 wide, 5 float
    pub mat: u8,
    /// the frame itself: 0 black, 1 white, 2 wood, 3 wide black, 4 borderless (no frame, no mat)
    pub fstyle: u8,
    /// added from a picture file at a provisional size, still to be decided
    pub tbd: bool,
    /// the fill area this frame belongs to (0: none)
    pub area: u32,
}

/// Names and widths (inches) of the borders inside a frame.
/// Names of the frame styles.
pub const FRAME_STYLES: [&str; 5] = ["Thin black frame", "White frame", "Wood frame", "Wide black frame", "Borderless (no frame, no mat)"];

pub const MATS: [(&str, f64); 6] = [
    ("Auto", 0.0),
    ("No mat", 0.0),
    ("Thin mat (3 cm)", 3.0 / 2.54),
    ("Mat (5 cm)", 5.0 / 2.54),
    ("Wide mat (8 cm)", 8.0 / 2.54),
    ("Float mount (1.5 cm)", 1.5 / 2.54),
];

#[derive(Clone)]
pub struct Zone {
    pub kind: String,
    pub w: f64,
    pub h: f64,
    pub x: f64,
    pub y: f64,
    /// distance frames must keep from the zone on every side
    pub clear: f64,
}

/// A group fitted as one frame: (block id, width, height, members as
/// (id, offset x, offset y, w, h)).
pub type Block = (u32, f64, f64, Vec<(u32, f64, f64, f64, f64)>);

/// A fill area being moved (by its tab) or resized (by one of its handles).
#[derive(Clone)]
struct AreaDrag {
    id: u32,
    /// grab offset from the area's corner (moving)
    ox: f64,
    oy: f64,
    /// which edges the handle moves: "n", "s", "e", "w" or a corner such as "ne";
    /// empty when the whole area moves
    handle: String,
    /// the areas as they were when the drag started (neighbours follow from these)
    start: Vec<Area>,
    snapshot: String,
}

/// A part of the wall with its own frames and its own Auto fit. On a staircase
/// the areas are usually segments of the flight, numbered from where the plan
/// starts (bottom or top).
#[derive(Clone)]
pub struct Area {
    pub id: u32,
    pub name: String,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    /// a locked area keeps its frames where they are
    pub locked: bool,
    /// Auto fit style for this area ("best", "rows", ...)
    pub style: String,
    /// fixed gap in inches, or None for the suggested gap
    pub gap: Option<f64>,
    /// at the edges: true lets frames reach `edge` beyond the area (into a
    /// neighbouring segment), false keeps them `edge` inside it
    pub overlap: bool,
    /// overlap or keep distance at the edges, in inches (0: exactly the area)
    pub edge: f64,
}

impl Area {
    pub fn new(id: u32, name: String, r: (f64, f64, f64, f64)) -> Area {
        Area { id, name, x: r.0, y: r.1, w: r.2, h: r.3, locked: false, style: "best".into(), gap: None, overlap: false, edge: 0.0 }
    }
    pub fn r(&self) -> (f64, f64, f64, f64) {
        (self.x, self.y, self.w, self.h)
    }
    /// Where Auto fit may put this area's frames: the area widened by the
    /// overlap, or narrowed by the keep distance (never below 1 in across).
    pub fn fit_box(&self) -> (f64, f64, f64, f64) {
        let d = if self.overlap { self.edge } else { -self.edge.min((self.w - 1.0).max(0.0) / 2.0).min((self.h - 1.0).max(0.0) / 2.0) };
        (self.x - d, self.y - d, self.w + 2.0 * d, self.h + 2.0 * d)
    }
    /// Whether a frame lies wholly where Auto fit may put the area's frames.
    pub fn holds(&self, f: &Frame) -> bool {
        let (x, y, w, h) = self.fit_box();
        f.x >= x - 0.05 && f.y >= y - 0.05 && f.x + f.w <= x + w + 0.05 && f.y + f.h <= y + h + 0.05
    }
}

/// The default keep distance for a kind of zone: 20 cm above furniture, 5 cm elsewhere.
pub fn default_clear(kind: &str) -> f64 {
    if kind.eq_ignore_ascii_case("Furniture") { 20.0 / 2.54 } else { 5.0 / 2.54 }
}

/// The highest a frame may reach: `h` above the floor, the stair nosing line,
/// or the handrail.
#[derive(Clone)]
pub struct LimitSpec {
    pub h: f64,
    pub from_rail: bool,
}

#[derive(Clone)]
pub struct Plan {
    pub ww: f64,
    pub wh: f64,
    pub cm: bool,
    pub from_right: bool,
    pub from_ceiling: bool,
    pub frames: Vec<Frame>,
    pub zones: Vec<Zone>,
    /// fill areas, each with its own frames and Auto fit
    pub areas: Vec<Area>,
    pub sel: Option<u32>,
    pub multi: Vec<u32>,
    pub grid: bool,
    pub snap: f64,
    pub tpl: String,
    pub photo: String,
    /// drawing width in pixels (plot area, without the 35 px ruler)
    pub view_w: f64,
    /// drawing height limit in pixels (plot area, without the 30 px ruler)
    pub view_h: f64,
    /// a staircase on this wall (staircase page)
    pub stair: Option<StairSpec>,
    /// a handrail along the stairs
    pub rail: Option<RailSpec>,
    /// guide lines drawn on the wall
    pub lines: Vec<GuideLine>,
    /// settings for placing frames along the stairs
    pub linear: LinearSpec,
    /// true while frames follow the stairs ("Linear"), false for free placement ("Planner")
    pub linear_on: bool,
    /// upper hanging limit
    pub limit: Option<LimitSpec>,
    /// the wall's name within a project of several walls
    pub name: String,
    /// where the wall photo sits on the wall (x, y, w, h in inches)
    pub photo_rect: Option<(f64, f64, f64, f64)>,
    /// alignment hints shown while a frame is dragged (not saved)
    pub hints: Vec<Hint>,
    /// the measuring tool's line on the wall, (x0, y0, x1, y1) in inches (not saved)
    pub measure: Option<(f64, f64, f64, f64)>,
    next_id: u32,
}

/// A snapping hint drawn during a drag: an alignment line, or a gap with its size.
#[derive(Clone)]
pub enum Hint {
    /// vertical line at x from y0 to y1
    V(f64, f64, f64),
    /// horizontal line at y from x0 to x1
    H(f64, f64, f64),
    /// a gap from (x0, y0) to (x1, y1), labelled with its length
    Gap(f64, f64, f64, f64),
}

#[derive(Clone)]
pub struct StairSpec {
    pub rise: f64,
    pub run: f64,
    /// steps on the first wall segment
    pub steps: usize,
    pub rtl: bool,
    /// x of the first riser, from the wall's left edge (single wall only)
    pub land: f64,
    /// height of the lower floor above the wall's bottom edge
    pub base: f64,
    /// width of the first wall segment when the stair turns (0 = the whole wall)
    pub wall1: f64,
    /// further wall segments after a left or right turn (at most two)
    pub turns: Vec<TurnSeg>,
}

/// A wall segment after a turn, shown unfolded next to the previous one.
#[derive(Clone)]
pub struct TurnSeg {
    pub width: f64,
    pub steps: usize,
    /// landing depth on each side of the corner
    pub landing: f64,
    pub right: bool,
}

#[derive(Clone)]
pub struct RailSpec {
    /// height of the rail top above the stair nosing line
    pub height: f64,
    /// clear wall kept above the rail
    pub clear: f64,
}

#[derive(Clone)]
pub struct GuideLine {
    /// "h" horizontal at a height, "v" vertical at an x, "s" parallel to the stairs above the nosings
    pub kind: String,
    pub v: f64,
    pub label: String,
}

#[derive(Clone)]
pub struct LinearSpec {
    /// frame-1 centre height above the nosing line
    pub datum: f64,
    /// centre-to-centre distance along the stair baseline
    pub spacing: f64,
    /// frame-1 centre offset from the first riser, in the climbing direction
    pub offset: f64,
}

struct Session {
    plan: Plan,
    undo: Vec<String>,
    redo: Vec<String>,
    msg: String,
    drag: Option<(u32, f64, f64, String)>,
    /// a keep-out zone being dragged: (index, grab offset x, y, undo snapshot)
    zdrag: Option<(usize, f64, f64, String)>,
    /// a guide line being dragged: (index, undo snapshot)
    ldrag: Option<(usize, String)>,
    /// a fill area being dragged by its tab, or resized by a handle
    adrag: Option<AreaDrag>,
    moved: bool,
    /// which auto-fit arrangement comes next, and the plan it produced
    af_next: usize,
    af_sig: String,
    /// the other walls of the project (the active one is `plan`) and the active index
    walls: Vec<Plan>,
    active: usize,
    /// undo and redo history of every wall in the project
    stacks: Vec<(Vec<String>, Vec<String>)>,
    /// a step that throws work away and waits for a second press to go ahead
    /// ("wdel:2", "newplan"); any other command cancels it
    armed: String,
    /// the active wall's tab shows a text field to rename it (double-click)
    renaming: bool,
}

thread_local! {
    static S: RefCell<Option<Session>> = const { RefCell::new(None) };
}

/// Default hook position when a frame first gets hooks: 5 cm down, 15 % in from each side.
pub fn default_hook(f: &mut Frame) {
    if f.drop <= 0.0 {
        f.drop = (5.0 / 2.54_f64).min(f.h / 2.0);
    }
    if f.hooks == 2 && (f.inset <= 0.0 || f.inset >= f.w / 2.0 || (f.inset - 1.0).abs() < 1e-9) {
        f.inset = ((f.w * 0.15) * 2.54).round() / 2.54;
    }
}

pub fn size_label(w: f64, h: f64) -> String {
    format!("{} x {}", dec1(w), dec1(h))
}

/// A frame size written in the display unit (whole centimetres, or inches).
pub fn size_label_u(w: f64, h: f64, cm: bool) -> String {
    if cm {
        format!("{} x {}", dec1((w * 2.54 * 2.0).round() / 2.0), dec1((h * 2.54 * 2.0).round() / 2.0))
    } else {
        size_label(w, h)
    }
}

pub fn overlap(a: (f64, f64, f64, f64), b: (f64, f64, f64, f64)) -> bool {
    let e = 0.01;
    a.0 < b.0 + b.2 - e && b.0 < a.0 + a.2 - e && a.1 < b.1 + b.3 - e && b.1 < a.1 + a.3 - e
}

impl Frame {
    pub fn r(&self) -> (f64, f64, f64, f64) {
        (self.x, self.y, self.w, self.h)
    }
}
impl Zone {
    pub fn r(&self) -> (f64, f64, f64, f64) {
        (self.x, self.y, self.w, self.h)
    }
    /// The zone grown by its keep distance.
    pub fn keep(&self) -> (f64, f64, f64, f64) {
        let c = self.clear.max(0.0);
        (self.x - c, self.y - c, self.w + 2.0 * c, self.h + 2.0 * c)
    }
}

impl Plan {
    pub fn empty(ww: f64, wh: f64) -> Plan {
        Plan {
            ww,
            wh,
            cm: true,
            from_right: false,
            from_ceiling: false,
            frames: vec![],
            zones: vec![],
            areas: vec![],
            sel: None,
            multi: vec![],
            grid: true,
            snap: 1.0 / 2.54,
            tpl: String::new(),
            photo: String::new(),
            view_w: 638.0,
            view_h: 640.0,
            stair: None,
            rail: None,
            lines: vec![],
            linear: LinearSpec { datum: 140.0 / 2.54, spacing: 48.0 / 2.54, offset: 0.0 },
            linear_on: false,
            limit: None,
            name: String::new(),
            photo_rect: None,
            hints: vec![],
            measure: None,
            next_id: 1,
        }
    }
    /// The label shown for a frame: its own label, or its size in the display unit.
    pub fn lab(&self, f: &Frame) -> String {
        if f.label.trim().is_empty() || f.label == size_label(f.w, f.h) {
            size_label_u(f.w, f.h, self.cm)
        } else {
            f.label.clone()
        }
    }
    pub fn default_plan() -> Plan {
        // 240 × 150 cm: the canonical template wall scaled to round metric sizes
        let mut p = Plan::empty(240.0 / 2.54, 150.0 / 2.54);
        p.apply_template("balanced");
        p.sel = p.frames.first().map(|f| f.id);
        p
    }
    pub fn add_frame(&mut self, w: f64, h: f64, x: f64, y: f64) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        self.frames.push(Frame {
            id,
            label: String::new(),
            w,
            h,
            x,
            y,
            hooks: 0,
            drop: 0.0,
            inset: 1.0,
            locked: false,
            img: String::new(),
            group: 0,
            mat: 0,
            fstyle: 0,
            tbd: false,
            area: 0,
        });
        id
    }
    pub fn apply_template(&mut self, id: &str) {
        if let Some(t) = tpl::find(id) {
            self.frames.clear();
            let cm = self.cm;
            for (w, h, x, y) in t.placed(self.ww, self.wh) {
                let r = |v: f64| if cm { (v * 25.4).round() / 25.4 } else { (v * 16.0).round() / 16.0 };
                self.add_frame(r(w), r(h), r(x), r(y));
            }
            self.tpl = t.id.to_string();
            self.sel = self.frames.first().map(|f| f.id);
            self.multi.clear();
        }
    }
    pub fn idx(&self, id: u32) -> Option<usize> {
        self.frames.iter().position(|f| f.id == id)
    }
    pub fn selected(&self) -> Option<&Frame> {
        self.sel.and_then(|id| self.idx(id)).map(|i| &self.frames[i])
    }
    fn selected_mut(&mut self) -> Option<&mut Frame> {
        let i = self.sel.and_then(|id| self.idx(id))?;
        Some(&mut self.frames[i])
    }
    /// Frame ids in hanging order: left to right, then bottom to top.
    pub fn order(&self) -> Vec<u32> {
        let mut v: Vec<&Frame> = self.frames.iter().collect();
        v.sort_by(|a, b| {
            let ka = (a.x * 16.0).round();
            let kb = (b.x * 16.0).round();
            ka.partial_cmp(&kb).unwrap().then((a.y + a.h).partial_cmp(&(b.y + b.h)).unwrap())
        });
        v.iter().map(|f| f.id).collect()
    }
    pub fn number(&self, id: u32) -> usize {
        self.order().iter().position(|&i| i == id).map(|p| p + 1).unwrap_or(0)
    }
    pub fn bbox(&self) -> Option<(f64, f64, f64, f64)> {
        if self.frames.is_empty() {
            return None;
        }
        let l = self.frames.iter().map(|f| f.x).fold(f64::MAX, f64::min);
        let b = self.frames.iter().map(|f| f.y).fold(f64::MAX, f64::min);
        let r = self.frames.iter().map(|f| f.x + f.w).fold(f64::MIN, f64::max);
        let t = self.frames.iter().map(|f| f.y + f.h).fold(f64::MIN, f64::max);
        Some((l, b, r, t))
    }
    /// Average gaps between real neighbours: projections must overlap by 45% of the shorter frame.
    pub fn avg_gaps(&self) -> (Option<f64>, Option<f64>) {
        let mut hg = vec![];
        let mut vg = vec![];
        for a in &self.frames {
            let mut best_h: Option<f64> = None;
            let mut best_v: Option<f64> = None;
            for b in &self.frames {
                if a.id == b.id {
                    continue;
                }
                let vo = (a.y + a.h).min(b.y + b.h) - a.y.max(b.y);
                if vo >= 0.45 * a.h.min(b.h) && b.x >= a.x + a.w - 0.01 {
                    let g = b.x - (a.x + a.w);
                    best_h = Some(best_h.map_or(g, |c: f64| c.min(g)));
                }
                let ho = (a.x + a.w).min(b.x + b.w) - a.x.max(b.x);
                if ho >= 0.45 * a.w.min(b.w) && b.y >= a.y + a.h - 0.01 {
                    let g = b.y - (a.y + a.h);
                    best_v = Some(best_v.map_or(g, |c: f64| c.min(g)));
                }
            }
            hg.extend(best_h);
            vg.extend(best_v);
        }
        let avg = |v: &Vec<f64>| if v.is_empty() { None } else { Some(v.iter().sum::<f64>() / v.len() as f64) };
        (avg(&hg), avg(&vg))
    }
    pub fn neighbour_gaps(&self, f: &Frame) -> (Option<f64>, Option<f64>) {
        let mut l: Option<f64> = None;
        let mut r: Option<f64> = None;
        for b in &self.frames {
            if b.id == f.id {
                continue;
            }
            let vo = (f.y + f.h).min(b.y + b.h) - f.y.max(b.y);
            if vo <= 0.0 {
                continue;
            }
            if b.x + b.w <= f.x + 0.01 {
                let g = f.x - (b.x + b.w);
                l = Some(l.map_or(g, |c: f64| c.min(g)));
            }
            if b.x >= f.x + f.w - 0.01 {
                let g = b.x - (f.x + f.w);
                r = Some(r.map_or(g, |c: f64| c.min(g)));
            }
        }
        (l, r)
    }
    /// The highest a frame top may reach between x0 and x1 (no limit: the wall top).
    pub fn max_top(&self, x0: f64, x1: f64) -> f64 {
        let Some(l) = &self.limit else { return f64::MAX };
        if self.stair.is_none() {
            return l.h;
        }
        let off = l.h + if l.from_rail { self.rail.as_ref().map(|r| r.height).unwrap_or(0.0) } else { 0.0 };
        let mut xs = vec![x0, x1];
        xs.extend(self.profile_breaks_x().into_iter().filter(|v| *v > x0 && *v < x1));
        xs.iter().map(|&x| self.stair_y(x).unwrap_or(0.0) + off).fold(f64::MAX, f64::min)
    }
    /// The upper limit line's height at x, if a limit is set.
    pub fn limit_y(&self, x: f64) -> Option<f64> {
        let l = self.limit.as_ref()?;
        if self.stair.is_none() {
            return Some(l.h);
        }
        let off = l.h + if l.from_rail { self.rail.as_ref().map(|r| r.height).unwrap_or(0.0) } else { 0.0 };
        Some(self.stair_y(x).unwrap_or(0.0) + off)
    }
    pub fn over_limit(&self, f: &Frame) -> bool {
        self.limit.is_some() && f.y + f.h > self.max_top(f.x, f.x + f.w) + 0.05
    }
    /// A copy of the plan for Auto fit in which every unlocked group is one
    /// frame the size of the group. Returns the copy and, for each block,
    /// (block id, width, height, members as (id, offset x, offset y, w, h)).
    pub fn autofit_proxy(&self) -> (Plan, Vec<Block>) {
        let mut p = self.clone();
        for f in p.frames.iter_mut() {
            f.locked = self.held(f);
        }
        let mut blocks = vec![];
        let mut groups: Vec<u32> = self.frames.iter().map(|f| f.group).filter(|g| *g > 0).collect();
        groups.sort();
        groups.dedup();
        for g in groups {
            let fs: Vec<&Frame> = self.frames.iter().filter(|f| f.group == g).collect();
            if fs.len() < 2 || fs.iter().any(|f| self.held(f)) {
                continue;
            }
            let l = fs.iter().map(|f| f.x).fold(f64::MAX, f64::min);
            let b = fs.iter().map(|f| f.y).fold(f64::MAX, f64::min);
            let r = fs.iter().map(|f| f.x + f.w).fold(f64::MIN, f64::max);
            let t = fs.iter().map(|f| f.y + f.h).fold(f64::MIN, f64::max);
            let members: Vec<(u32, f64, f64, f64, f64)> = fs.iter().map(|f| (f.id, f.x - l, f.y - b, f.w, f.h)).collect();
            p.frames.retain(|f| f.group != g);
            let id = 1_000_000 + g;
            p.frames.push(Frame {
                id,
                label: format!("group G{g}"),
                w: r - l,
                h: t - b,
                x: l,
                y: b,
                hooks: 0,
                drop: 0.0,
                inset: 1.0,
                locked: false,
                img: String::new(),
                group: 0,
                mat: 0,
                fstyle: 0,
                tbd: false,
                area: 0,
            });
            blocks.push((id, r - l, t - b, members));
        }
        (p, blocks)
    }

    /// Whether a frame must stay where it is: locked itself, or in a locked fill area.
    pub fn held(&self, f: &Frame) -> bool {
        f.locked || (f.area != 0 && self.areas.iter().any(|a| a.id == f.area && a.locked))
    }
    /// The locked area holding a frame, if any.
    pub fn locked_area_of(&self, f: &Frame) -> Option<&Area> {
        self.areas.iter().find(|a| a.id == f.area && a.locked)
    }

    /// Ids that act together with `id`: its whole group, or just itself.
    pub fn group_of(&self, id: u32) -> Vec<u32> {
        let g = self.idx(id).map(|i| self.frames[i].group).unwrap_or(0);
        if g == 0 {
            return vec![id];
        }
        self.frames.iter().filter(|f| f.group == g).map(|f| f.id).collect()
    }
    /// The frames the next command acts on: the multi-selection, or the selected frame.
    pub fn targets(&self) -> Vec<u32> {
        if self.multi.len() > 1 { self.multi.clone() } else { self.sel.into_iter().collect() }
    }
    fn off_wall(&self, f: &Frame) -> bool {
        f.x < -0.01 || f.y < -0.01 || f.x + f.w > self.ww + 0.01 || f.y + f.h > self.wh + 0.01
    }
    /// Problems found by the fit check.
    pub fn problems(&self) -> Vec<String> {
        let mut v = vec![];
        for f in &self.frames {
            if self.off_wall(f) {
                v.push(format!("Frame {} ({}) runs off the wall.", self.number(f.id), self.lab(f)));
            }
            if let Some(why) = self.floor_problem(f) {
                v.push(format!("Frame {} {why}.", self.number(f.id)));
            }
            if self.over_limit(f) {
                v.push(format!("Frame {} rises above the upper hanging limit.", self.number(f.id)));
            }
        }
        for (i, a) in self.frames.iter().enumerate() {
            for b in self.frames.iter().skip(i + 1) {
                if overlap(a.r(), b.r()) {
                    v.push(format!("Frames {} and {} collide.", self.number(a.id), self.number(b.id)));
                }
            }
            for z in &self.zones {
                if overlap(a.r(), z.r()) {
                    v.push(format!("Frame {} crosses the {} zone.", self.number(a.id), z.kind.to_lowercase()));
                } else if overlap(a.r(), z.keep()) {
                    v.push(format!(
                        "Frame {} is closer than {} to the {} zone.",
                        self.number(a.id),
                        crate::fmt::len_text(z.clear, self.cm),
                        z.kind.to_lowercase()
                    ));
                }
            }
        }
        v
    }
    pub fn bad_ids(&self) -> Vec<u32> {
        let mut v = vec![];
        for (i, a) in self.frames.iter().enumerate() {
            let hit = self.frames.iter().enumerate().any(|(j, b)| j != i && overlap(a.r(), b.r()))
                || self.zones.iter().any(|z| overlap(a.r(), z.keep()));
            if self.off_wall(a) || hit || self.floor_problem(a).is_some() || self.over_limit(a) {
                v.push(a.id);
            }
        }
        v
    }
    /// How far across a point is, as it is measured on the real wall: from the
    /// left or right end of the wall it is on. On a staircase that turns, each
    /// unfolded wall segment is measured from its own end, never around a corner.
    pub fn across(&self, x: f64) -> f64 {
        let (l, r) = self.wall_span(x);
        if self.from_right { r - x } else { x - l }
    }
    /// The left and right ends (plan x) of the wall segment that x is on.
    pub fn wall_span(&self, x: f64) -> (f64, f64) {
        let mut cuts: Vec<f64> = self.corners_x();
        cuts.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let mut l = 0.0;
        for c in cuts {
            if x < c {
                return (l, c);
            }
            l = c;
        }
        (l, self.ww)
    }
    /// How many walls the plan shows side by side (1 unless a staircase turns).
    pub fn wall_count(&self) -> usize {
        self.corners_x().len() + 1
    }
    /// Which wall (1 = where the stair starts) a point is on.
    pub fn wall_no(&self, x: f64) -> usize {
        let u = self.to_u(x);
        1 + self.corners_u().iter().filter(|c| u >= **c).count()
    }
    /// "the left end of its wall" style phrase for the measuring corner.
    pub fn across_from(&self) -> &'static str {
        match (self.wall_count() > 1, self.from_right) {
            (false, false) => "across from the left edge of the wall",
            (false, true) => "across from the right edge of the wall",
            (true, false) => "across from the left end of the wall it hangs on",
            (true, true) => "across from the right end of the wall it hangs on",
        }
    }
    pub fn up(&self, y: f64) -> f64 {
        if self.from_ceiling { self.wh - y } else { y }
    }
    /// The first point that gets marked: the hook (the left one of a pair), or
    /// the frame corner while no hook is entered.
    pub fn mark(&self, f: &Frame) -> (f64, f64, &'static str) {
        self.marks(f)[0]
    }
    /// Every point that gets marked for a frame: one per hook, or its corner.
    pub fn marks(&self, f: &Frame) -> Vec<(f64, f64, &'static str)> {
        let top = f.y + f.h;
        let y = top - f.drop;
        match f.hooks {
            1 => vec![(f.x + f.w / 2.0, y, "hook")],
            2 => {
                let i = f.inset.clamp(0.0, f.w / 2.0);
                vec![(f.x + i, y, "left hook"), (f.x + f.w - i, y, "right hook")]
            }
            _ => vec![(if self.from_right { f.x + f.w } else { f.x }, top, if self.from_right { "top-right corner, no hook yet" } else { "top-left corner, no hook yet" })],
        }
    }
    pub fn corner_name(&self) -> &'static str {
        if self.from_right { "top-right corner" } else { "top-left corner" }
    }
    pub fn across_word(&self) -> &'static str {
        match (self.wall_count() > 1, self.from_right) {
            (false, false) => "Across from left edge",
            (false, true) => "Across from right edge",
            (true, false) => "Across from left end of its wall",
            (true, true) => "Across from right end of its wall",
        }
    }
    pub fn up_word(&self) -> &'static str {
        if self.from_ceiling { "Down from ceiling" } else { "Up from floor" }
    }
    fn snapv(&self, v: f64) -> f64 {
        if self.snap > 0.0 { (v / self.snap).round() * self.snap } else { v }
    }

    /// The plan as project JSON, without pictures (used for undo).
    pub fn to_json(&self) -> String {
        self.to_json_with(false)
    }

    /// The plan as project JSON; with `images` the wall photo and the artwork
    /// pictures are included too (saved projects and project files).
    pub fn to_json_with(&self, images: bool) -> String {
        let mut o = format!(
            "{{\"app\":\"picture-wall-planner\",\"version\":1,\"unit\":\"{}\",\"wall\":{{\"width_mm\":{},\"height_mm\":{}}},\"frames\":[",
            if self.cm { "cm" } else { "in" },
            dec2(self.ww * 25.4),
            dec2(self.wh * 25.4)
        );
        for (i, f) in self.frames.iter().enumerate() {
            if i > 0 {
                o.push(',');
            }
            let _ = write!(
                o,
                "{{\"label\":{},\"width_mm\":{},\"height_mm\":{},\"left_mm\":{},\"bottom_mm\":{},\"hooks\":{},\"drop_mm\":{},\"inset_mm\":{},\"area\":{},\"locked\":{},\"group\":{},\"mat\":{},\"frame_style\":{},\"size_to_decide\":{}{}}}",
                quote(&f.label),
                dec2(f.w * 25.4),
                dec2(f.h * 25.4),
                dec2(f.x * 25.4),
                dec2(f.y * 25.4),
                f.hooks,
                dec2(f.drop * 25.4),
                dec2(f.inset * 25.4),
                f.area,
                f.locked,
                f.group,
                f.mat,
                f.fstyle,
                f.tbd,
                if images && !f.img.is_empty() { format!(",\"image\":{}", quote(&f.img)) } else { String::new() }
            );
        }
        o.push_str("],\"zones\":[");
        for (i, z) in self.zones.iter().enumerate() {
            if i > 0 {
                o.push(',');
            }
            let _ = write!(
                o,
                "{{\"kind\":{},\"width_mm\":{},\"height_mm\":{},\"left_mm\":{},\"bottom_mm\":{},\"keep_mm\":{}}}",
                quote(&z.kind),
                dec2(z.w * 25.4),
                dec2(z.h * 25.4),
                dec2(z.x * 25.4),
                dec2(z.y * 25.4),
                dec2(z.clear * 25.4)
            );
        }
        o.push_str("],\"areas\":[");
        for (i, a) in self.areas.iter().enumerate() {
            if i > 0 {
                o.push(',');
            }
            let _ = write!(
                o,
                "{{\"id\":{},\"name\":{},\"width_mm\":{},\"height_mm\":{},\"left_mm\":{},\"bottom_mm\":{},\"locked\":{},\"style\":{}{}{}}}",
                a.id,
                quote(&a.name),
                dec2(a.w * 25.4),
                dec2(a.h * 25.4),
                dec2(a.x * 25.4),
                dec2(a.y * 25.4),
                a.locked,
                quote(&a.style),
                a.gap.map(|g| format!(",\"gap_mm\":{}", dec2(g * 25.4))).unwrap_or_default(),
                if a.edge > 0.0 { format!(",\"edges\":{},\"edge_mm\":{}", quote(if a.overlap { "overlap" } else { "keep" }), dec2(a.edge * 25.4)) } else { String::new() }
            );
        }
        o.push_str("],\"lines\":[");
        for (i, l) in self.lines.iter().enumerate() {
            if i > 0 {
                o.push(',');
            }
            let _ = write!(o, "{{\"kind\":{},\"value_mm\":{},\"label\":{}}}", quote(&l.kind), dec2(l.v * 25.4), quote(&l.label));
        }
        o.push(']');
        if let Some(st) = &self.stair {
            let _ = write!(
                o,
                ",\"stair\":{{\"rise_mm\":{},\"run_mm\":{},\"steps\":{},\"rtl\":{},\"landing_mm\":{},\"base_mm\":{},\"wall1_mm\":{},\"turns\":[",
                dec2(st.rise * 25.4),
                dec2(st.run * 25.4),
                st.steps,
                st.rtl,
                dec2(st.land * 25.4),
                dec2(st.base * 25.4),
                dec2(st.wall1 * 25.4)
            );
            for (i, t) in st.turns.iter().enumerate() {
                if i > 0 {
                    o.push(',');
                }
                let _ = write!(
                    o,
                    "{{\"width_mm\":{},\"steps\":{},\"landing_mm\":{},\"right\":{}}}",
                    dec2(t.width * 25.4),
                    t.steps,
                    dec2(t.landing * 25.4),
                    t.right
                );
            }
            o.push_str("]}");
        }
        if let Some(r) = &self.rail {
            let _ = write!(o, ",\"rail\":{{\"height_mm\":{},\"clear_mm\":{}}}", dec2(r.height * 25.4), dec2(r.clear * 25.4));
        }
        let _ = write!(
            o,
            ",\"linear\":{{\"on\":{},\"datum_mm\":{},\"spacing_mm\":{},\"offset_mm\":{}}}",
            self.linear_on,
            dec2(self.linear.datum * 25.4),
            dec2(self.linear.spacing * 25.4),
            dec2(self.linear.offset * 25.4)
        );
        if let Some(l) = &self.limit {
            let _ = write!(o, ",\"limit\":{{\"height_mm\":{},\"from\":{}}}", dec2(l.h * 25.4), quote(if l.from_rail { "rail" } else if self.stair.is_some() { "stairs" } else { "floor" }));
        }
        if images && !self.photo.is_empty() {
            let (x, y, w, h) = self.photo_rect.unwrap_or((0.0, 0.0, self.ww, self.wh));
            let _ = write!(
                o,
                ",\"photo\":{{\"data\":{},\"left_mm\":{},\"bottom_mm\":{},\"width_mm\":{},\"height_mm\":{}}}",
                quote(&self.photo),
                dec2(x * 25.4),
                dec2(y * 25.4),
                dec2(w * 25.4),
                dec2(h * 25.4)
            );
        }
        let _ = write!(o, ",\"name\":{},\"template\":{}}}", quote(&self.name), quote(&self.tpl));
        o
    }

    pub fn from_json(s: &str) -> Option<Plan> {
        let j = json::parse(s)?;
        Plan::from_value(&j)
    }

    pub fn from_value(j: &json::J) -> Option<Plan> {
        let wall = j.get("wall")?;
        let mm = |v: Option<f64>| v.map(|x| x / 25.4);
        let mut p = Plan::empty(mm(wall.num("width_mm"))?.max(1.0), mm(wall.num("height_mm"))?.max(1.0));
        p.cm = j.str("unit") == Some("cm");
        p.tpl = j.str("template").unwrap_or("").to_string();
        p.name = j.str("name").unwrap_or("").chars().take(40).collect();
        if let Some(ph) = j.get("photo") {
            if let Some(d) = ph.str("data").filter(|d| d.starts_with("data:image/")) {
                p.photo = d.to_string();
                if let (Some(x), Some(y), Some(w), Some(h)) = (mm(ph.num("left_mm")), mm(ph.num("bottom_mm")), mm(ph.num("width_mm")), mm(ph.num("height_mm"))) {
                    p.photo_rect = Some((x, y, w.max(1.0), h.max(1.0)));
                }
            }
        }
        for f in j.arr("frames") {
            let (Some(w), Some(h), Some(x), Some(y)) =
                (mm(f.num("width_mm")), mm(f.num("height_mm")), mm(f.num("left_mm")), mm(f.num("bottom_mm")))
            else {
                continue;
            };
            p.add_frame(w.max(0.5), h.max(0.5), x, y);
            let fr = p.frames.last_mut().unwrap();
            if let Some(l) = f.str("label") {
                fr.label = l.chars().take(40).collect();
            }
            // older project files name a hardware type; only the hook count matters
            fr.hooks = match f.num("hooks") {
                Some(n) => n.clamp(0.0, 2.0) as u8,
                None => match f.str("hardware") {
                    Some("sawtooth") | Some("wire") => 1,
                    Some("dring") => 2,
                    _ => 0,
                },
            };
            fr.drop = mm(f.num("drop_mm")).unwrap_or(0.0);
            fr.inset = mm(f.num("inset_mm")).unwrap_or(1.0);
            fr.area = f.num("area").unwrap_or(0.0).max(0.0) as u32;
            fr.locked = f.boolean("locked").unwrap_or(false);
            fr.group = f.num("group").unwrap_or(0.0).max(0.0) as u32;
            fr.mat = f.num("mat").unwrap_or(0.0).clamp(0.0, 5.0) as u8;
            fr.fstyle = f.num("frame_style").unwrap_or(0.0).clamp(0.0, 4.0) as u8;
            fr.tbd = f.boolean("size_to_decide").unwrap_or(false);
            if let Some(im) = f.str("image") {
                if im.starts_with("data:image/") {
                    fr.img = im.to_string();
                }
            }
        }
        for z in j.arr("zones") {
            if let (Some(w), Some(h), Some(x), Some(y)) =
                (mm(z.num("width_mm")), mm(z.num("height_mm")), mm(z.num("left_mm")), mm(z.num("bottom_mm")))
            {
                let kind = z.str("kind").unwrap_or("Zone").to_string();
                let clear = mm(z.num("keep_mm")).unwrap_or_else(|| default_clear(&kind)).max(0.0);
                p.zones.push(Zone { kind, w, h, x, y, clear });
            }
        }
        for a in j.arr("areas") {
            if let (Some(w), Some(h), Some(x), Some(y)) =
                (mm(a.num("width_mm")), mm(a.num("height_mm")), mm(a.num("left_mm")), mm(a.num("bottom_mm")))
            {
                let id = a.num("id").unwrap_or(0.0).max(1.0) as u32;
                p.areas.push(Area {
                    id,
                    name: a.str("name").map(|s| s.to_string()).unwrap_or_else(|| format!("Area {id}")),
                    x,
                    y,
                    w: w.max(1.0),
                    h: h.max(1.0),
                    locked: a.boolean("locked").unwrap_or(false),
                    style: a.str("style").unwrap_or("best").to_string(),
                    gap: mm(a.num("gap_mm")),
                    overlap: a.str("edges") == Some("overlap"),
                    edge: mm(a.num("edge_mm")).unwrap_or(0.0).max(0.0),
                });
            }
        }
        for f in p.frames.iter_mut() {
            match p.areas.iter().find(|a| a.id == f.area) {
                None => f.area = 0,
                // the area's lock holds the frame; its own lock was only a copy of it
                Some(a) if a.locked => f.locked = false,
                _ => {}
            }
        }
        for l in j.arr("lines") {
            if let (Some(k), Some(v)) = (l.str("kind"), mm(l.num("value_mm"))) {
                p.lines.push(GuideLine { kind: k.to_string(), v, label: l.str("label").unwrap_or("").to_string() });
            }
        }
        if let Some(l) = j.get("limit") {
            if let Some(h) = mm(l.num("height_mm")) {
                p.limit = Some(LimitSpec { h: h.max(1.0), from_rail: l.str("from") == Some("rail") });
            }
        }
        if let Some(st) = j.get("stair") {
            if let (Some(rise), Some(run)) = (mm(st.num("rise_mm")), mm(st.num("run_mm"))) {
                p.stair = Some(StairSpec {
                    rise: rise.max(0.1),
                    run: run.max(0.1),
                    steps: st.num("steps").unwrap_or(12.0).clamp(1.0, 60.0) as usize,
                    rtl: st.boolean("rtl").unwrap_or(false),
                    land: mm(st.num("landing_mm")).unwrap_or(0.0),
                    base: mm(st.num("base_mm")).unwrap_or(0.0),
                    wall1: mm(st.num("wall1_mm")).unwrap_or(0.0),
                    turns: st
                        .arr("turns")
                        .iter()
                        .take(2)
                        .filter_map(|t| {
                            Some(TurnSeg {
                                width: mm(t.num("width_mm"))?.max(10.0),
                                steps: t.num("steps").unwrap_or(0.0).clamp(0.0, 60.0) as usize,
                                landing: mm(t.num("landing_mm")).unwrap_or(0.0).max(0.0),
                                right: t.boolean("right").unwrap_or(true),
                            })
                        })
                        .collect(),
                });
            }
        }
        if let Some(r) = j.get("rail") {
            if let Some(h) = mm(r.num("height_mm")) {
                p.rail = Some(RailSpec { height: h, clear: mm(r.num("clear_mm")).unwrap_or(4.0) });
            }
        }
        if let Some(l) = j.get("linear") {
            p.linear_on = l.boolean("on").unwrap_or(false);
            if let Some(v) = mm(l.num("datum_mm")) {
                p.linear.datum = v;
            }
            if let Some(v) = mm(l.num("spacing_mm")) {
                p.linear.spacing = v;
            }
            if let Some(v) = mm(l.num("offset_mm")) {
                p.linear.offset = v;
            }
        }
        p.sel = p.frames.first().map(|f| f.id);
        Some(p)
    }
}

fn render(sess: &Session, out: &mut Out, with_sel: bool) {
    let p = &sess.plan;
    out.html("lp-canvas", &p.canvas());
    out.html("lp-head", &p.head_html());
    out.html("lp-fit", &p.fit_html());
    out.html("lp-marks", &p.marks_html());
    out.html("lp-notes", &p.notes_html());
    out.html("lp-status", &p.status_html(&sess.msg));
    out.html("lp-numbers", &p.numbers_html());
    out.html("lp-tpls", &p.tpls_html());
    out.html("lp-zones", &p.zones_html());
    out.html("lp-areas", &p.areas_html());
    out.html("lp-areafit", &p.areas_fit_html());
    out.html("lp-lines", &p.lines_html());
    out.html("lp-stairinfo", &p.stair_info_html());
    out.html("lp-frames", &p.frames_html());
    out.html("lp-walltabs", &sess.tabs_html());
    out.html(
        "lp-afsel",
        &if p.multi.len() > 1 {
            format!("<button type=\"button\" class=\"btn sm\" data-cmd=\"autofit\" data-only=\"1\" title=\"Arrange only the selected frames; the others stay where they are\">Auto fit selection ({})</button>", p.multi.len())
        } else {
            String::new()
        },
    );
    for (k, b) in p.flow_badges().iter().enumerate() {
        out.html(&format!("fl-b{}", k + 1), b);
    }
    out.html(
        "lp-markssub",
        &format!(
            "{}, {}",
            p.across_from(),
            if p.from_ceiling { "down from the ceiling" } else { "up from the floor" }
        ),
    );
    if with_sel {
        out.html("lp-sel", &p.sel_html());
    }
}

impl Session {
    /// Copy the active wall back into the project list.
    fn sync(&mut self) {
        if !self.walls.is_empty() {
            let a = self.active.min(self.walls.len() - 1);
            self.walls[a] = self.plan.clone();
            self.walls[a].hints.clear();
        }
    }
    /// The whole project: one wall, or every wall with the active one marked.
    fn project_json(&mut self, images: bool) -> String {
        if self.walls.len() < 2 {
            return self.plan.to_json_with(images);
        }
        self.sync();
        let parts: Vec<String> = self.walls.iter().map(|w| w.to_json_with(images)).collect();
        format!("{{\"app\":\"picture-wall-planner\",\"version\":2,\"active\":{},\"walls\":[{}]}}", self.active, parts.join(","))
    }
    /// Make wall `i` the active one, keeping view settings.
    fn switch_to(&mut self, i: usize) {
        if i >= self.walls.len() || i == self.active {
            return;
        }
        self.sync();
        let (vw, vh, grid, snap, photo) = (self.plan.view_w, self.plan.view_h, self.plan.grid, self.plan.snap, self.plan.photo.clone());
        let _ = photo;
        // every wall keeps its own undo history
        self.stacks.resize(self.walls.len(), (vec![], vec![]));
        let a = self.active.min(self.stacks.len() - 1);
        self.stacks[a] = (std::mem::take(&mut self.undo), std::mem::take(&mut self.redo));
        self.active = i;
        self.plan = self.walls[i].clone();
        self.plan.view_w = vw;
        self.plan.view_h = vh;
        self.plan.grid = grid;
        self.plan.snap = snap;
        let (u, r) = std::mem::take(&mut self.stacks[i]);
        self.undo = u;
        self.redo = r;
        self.drag = None;
        self.zdrag = None;
        self.ldrag = None;
        self.af_sig.clear();
    }
    /// Load a project (one wall or several).
    fn load_project(&mut self, data: &str) -> bool {
        let Some(j) = json::parse(data) else { return false };
        let ws: Vec<Plan> = j.arr("walls").iter().filter_map(Plan::from_value).collect();
        let (vw, vh, grid, snap) = (self.plan.view_w, self.plan.view_h, self.plan.grid, self.plan.snap);
        let mut fix = |mut p: Plan| {
            p.view_w = vw;
            p.view_h = vh;
            p.grid = grid;
            p.snap = snap;
            p
        };
        if ws.len() > 1 {
            let a = (j.num("active").unwrap_or(0.0).max(0.0) as usize).min(ws.len() - 1);
            self.walls = ws.into_iter().map(&mut fix).collect();
            self.active = a;
            self.plan = self.walls[a].clone();
        } else if let Some(p) = ws.into_iter().next().or_else(|| Plan::from_value(&j)) {
            self.walls.clear();
            self.active = 0;
            self.plan = fix(p);
        } else {
            return false;
        }
        if self.plan.name.is_empty() {
            self.plan.name = if self.plan.stair.is_some() { "Staircase".into() } else { "Wall 1".into() };
        }
        self.undo.clear();
        self.redo.clear();
        self.stacks.clear();
        true
    }
    /// Tabs for the walls of the project.
    fn tabs_html(&self) -> String {
        let names: Vec<String> = if self.walls.len() < 2 {
            vec![self.plan.name.clone()]
        } else {
            self.walls.iter().enumerate().map(|(i, w)| if i == self.active { self.plan.name.clone() } else { w.name.clone() }).collect()
        };
        let mut o = String::from("<div class=\"wt-list\" role=\"tablist\" aria-label=\"Walls in this project\">");
        for (i, n) in names.iter().enumerate() {
            let on = i == self.active || self.walls.len() < 2;
            let label = if n.trim().is_empty() { format!("Wall {}", i + 1) } else { n.clone() };
            if on && self.renaming {
                let _ = write!(
                    o,
                    "<span class=\"wt on\"><input class=\"wt-in\" id=\"lp-wtname\" value=\"{}\" maxlength=\"40\" aria-label=\"Wall name\" placeholder=\"Wall {}\" data-autofocus></span>",
                    crate::esc(n),
                    i + 1
                );
                continue;
            }
            let _ = write!(
                o,
                "<span class=\"wt{}\"><button type=\"button\" role=\"tab\" aria-selected=\"{on}\" data-cmd=\"wsel\" data-arg=\"{i}\" title=\"Double-click to rename\">{}</button>{}</span>",
                if on { " on" } else { "" },
                crate::esc(&label),
                match (names.len() > 1, self.armed == format!("wdel:{i}")) {
                    (false, _) => String::new(),
                    (true, false) => format!("<button type=\"button\" class=\"wt-x\" data-cmd=\"wdel\" data-arg=\"{i}\" aria-label=\"Remove {}\" title=\"Remove this wall\">×</button>", crate::esc(&label)),
                    (true, true) => format!("<button type=\"button\" class=\"wt-x armed\" data-cmd=\"wdel\" data-arg=\"{i}\" aria-label=\"Confirm: remove {}\" title=\"Click to remove this wall\">Remove?</button>", crate::esc(&label)),
                }
            );
        }
        o.push_str("<button type=\"button\" class=\"wt-add\" data-cmd=\"wadd\" title=\"Add another wall to this project\">+ Wall</button></div>");
        o
    }
}

fn new_session() -> Session {
    session_for("plan")
}

fn session_for(scene: &str) -> Session {
    let plan = if scene == "stair" { Plan::default_stair() } else { Plan::default_plan() };
    let mut plan = plan;
    plan.name = if scene == "stair" { "Staircase".into() } else { "Wall 1".into() };
    Session { plan, undo: vec![], redo: vec![], msg: String::new(), drag: None, zdrag: None, ldrag: None, adrag: None, moved: false, af_next: 0, af_sig: String::new(), walls: vec![], active: 0, stacks: vec![], armed: String::new(), renaming: false }
}

/// The first, static state of the planner for the site generator.
pub fn initial(out: &mut Out) {
    initial_scene("plan", out);
}

/// The first state of a scene ("plan" or "stair") for the site generator.
pub fn initial_scene(scene: &str, out: &mut Out) {
    let s = session_for(scene);
    render(&s, out, true);
    out.html("lp-std", &s.plan.std_options_html());
    if s.plan.stair.is_some() {
        out.html("sc-walls", &s.plan.walls_html());
    }
}

fn write_sel_values(p: &Plan, out: &mut Out) {
    if let Some(f) = p.selected() {
        out.value("lp-x", &input_val(f.x, p.cm));
        out.value("lp-y", &input_val(f.y, p.cm));
        out.value("lp-w", &input_val(f.w, p.cm));
        out.value("lp-h", &input_val(f.h, p.cm));
    }
}

fn write_wall_values(p: &Plan, out: &mut Out) {
    out.value("lp-wname", &p.name);
    if let Some((x, y, _, _)) = p.photo_rect {
        out.value("lp-phx", &input_val(x, p.cm));
        out.value("lp-phy", &input_val(y, p.cm));
    }
    out.value("lp-ww", &input_val(p.ww, p.cm));
    out.value("lp-wh", &input_val(p.wh, p.cm));
    out.value("lp-unit", if p.cm { "cm" } else { "in" });
    out.value("lp-snap", &input_val(p.snap, p.cm));
    out.action("units", unit_word(p.cm));
    out.html("lp-std", &p.std_options_html());
    let v = |x: f64| input_val(x, p.cm);
    if let Some(st) = &p.stair {
        out.value("sc-rise", &v(st.rise));
        out.value("sc-run", &v(st.run));
        out.value("sc-steps", &st.steps.to_string());
        out.value("sc-dir", if st.rtl { "rtl" } else { "ltr" });
        out.value("sc-land", &v(st.land));
        out.html("sc-walls", &p.walls_html());
    }
    out.value("sc-rail-h", &v(p.rail.as_ref().map(|r| r.height).unwrap_or(90.0 / 2.54)));
    out.value("sc-rail-c", &v(p.rail.as_ref().map(|r| r.clear).unwrap_or(10.0 / 2.54)));
    out.value("sc-datum", &v(p.linear.datum));
    out.value("sc-spacing", &v(p.linear.spacing));
    out.value("sc-offset", &v(p.linear.offset));
    out.action("toggle", &format!("mode:{}", if p.linear_on { "linear" } else { "planner" }));
    out.action("check", &format!("lim-on:{}", if p.limit.is_some() { "1" } else { "0" }));
    out.value("lim-h", &v(p.limit.as_ref().map(|l| l.h).unwrap_or(200.0 / 2.54)));
    out.value("lim-ref", if p.limit.as_ref().is_some_and(|l| l.from_rail) { "rail" } else { "stairs" });
    out.action("check", &format!("sc-rail:{}", if p.rail.is_some() { "1" } else { "0" }));
    // sensible starting values for the "add" fields in the new unit
    let (cw, ch, zw, zh, lv) = if p.cm { ("25", "30", "50", "50", "90") } else { ("10", "12", "20", "20", "36") };
    out.value("lp-zc", "");
    out.value("lp-cw", cw);
    out.value("lp-ch", ch);
    out.value("lp-zw", zw);
    out.value("lp-zh", zh);
    out.value("lp-lv", lv);
}

fn pointer_inches(p: &Plan, prm: &Params) -> (f64, f64) {
    svg_inches(p, prm.f("x", 0.0), prm.f("y", 0.0))
}

/// A measuring point, pulled onto the nearest feature within `thr` inches: a
/// frame corner, edge middle or nail first, else each axis onto the nearest
/// edge of a frame, zone, area, guide line or the wall.
fn measure_snap(p: &Plan, x: f64, y: f64, thr: f64) -> (f64, f64) {
    let mut pts: Vec<(f64, f64)> = vec![(0.0, 0.0), (p.ww, 0.0), (0.0, p.wh), (p.ww, p.wh)];
    let mut xs: Vec<f64> = vec![0.0, p.ww];
    let mut ys: Vec<f64> = vec![0.0, p.wh];
    for f in &p.frames {
        let (l, b, r, t) = (f.x, f.y, f.x + f.w, f.y + f.h);
        let (cx, cy) = ((l + r) / 2.0, (b + t) / 2.0);
        pts.extend([(l, b), (r, b), (l, t), (r, t), (cx, b), (cx, t), (l, cy), (r, cy)]);
        if f.hooks > 0 {
            pts.extend(p.marks(f).iter().map(|m| (m.0, m.1)));
        }
        xs.extend([l, r, cx]);
        ys.extend([b, t, cy]);
    }
    for z in &p.zones {
        pts.extend([(z.x, z.y), (z.x + z.w, z.y), (z.x, z.y + z.h), (z.x + z.w, z.y + z.h)]);
        xs.extend([z.x, z.x + z.w]);
        ys.extend([z.y, z.y + z.h]);
    }
    for a in &p.areas {
        xs.extend([a.x, a.x + a.w]);
        ys.extend([a.y, a.y + a.h]);
    }
    for l in &p.lines {
        match l.kind.as_str() {
            "v" => xs.push(l.v),
            "h" => ys.push(l.v),
            _ => {}
        }
    }
    let near = pts.iter().map(|q| ((q.0 - x).hypot(q.1 - y), *q)).min_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    if let Some((d, q)) = near {
        if d <= thr {
            return q;
        }
    }
    let pull = |v: f64, list: &[f64]| list.iter().copied().filter(|c| (c - v).abs() <= thr).min_by(|a, b| (a - v).abs().partial_cmp(&(b - v).abs()).unwrap_or(std::cmp::Ordering::Equal)).unwrap_or(v);
    (pull(x, &xs).clamp(0.0, p.ww), pull(y, &ys).clamp(0.0, p.wh))
}

fn svg_inches(p: &Plan, x: f64, y: f64) -> (f64, f64) {
    let pl = Plot::new(p.ww, p.wh, p.view_w, p.view_h, p.cm, true);
    ((x - pl.lx) / pl.s(), (pl.ph - y) / pl.s())
}

pub fn run(prm: &Params, out: &mut Out) {
    S.with(|cell| {
        let mut guard = cell.borrow_mut();
        let sess = guard.get_or_insert_with(new_session);
        let cmd = prm.s("cmd");
        let arg = prm.s("arg");
        let mut with_sel = false;
        let mut redraw = true;
        let snapshot = sess.plan.to_json();
        let mut record = false;
        sess.msg.clear();
        if prm.has("pxw") {
            sess.plan.view_w = (prm.f("pxw", 673.0) - 35.0).clamp(150.0, 16000.0);
        }
        if prm.has("pxh") {
            sess.plan.view_h = (prm.f("pxh", 10030.0) - 30.0).clamp(120.0, 16000.0);
        }
        let cm = sess.plan.cm;
        if cmd != "move" {
            sess.plan.hints.clear();
        }
        // a pending "press again to confirm" survives only redraws of the window
        let armed = if cmd == "resize" { sess.armed.clone() } else { std::mem::take(&mut sess.armed) };
        let confirmed = |key: &str| armed == key || prm.s("sure") == "1";
        // the rename field on a tab also stays only through window redraws
        if cmd != "resize" && cmd != "wrename" {
            sess.renaming = false;
        }
        match cmd {
            "init" => {
                if prm.s("scene") == "stair" && sess.plan.stair.is_none() {
                    let vw = (sess.plan.view_w, sess.plan.view_h);
                    *sess = session_for("stair");
                    sess.plan.view_w = vw.0;
                    sess.plan.view_h = vw.1;
                }
                let data = prm.s("data");
                if !data.is_empty() && sess.load_project(data) {
                    sess.msg = "Your plan is back as you left it. File > New plan starts again.".into();
                }
                let t = prm.s("tpl");
                if let Some(tp) = tpl::find(t) {
                    sess.plan.apply_template(t);
                    sess.msg = format!("{} applied to the wall.", tp.name);
                }
                with_sel = true;
                write_wall_values(&sess.plan, out);
            }
            "resize" => {}
            "sel" => {
                if let Ok(id) = arg.parse::<u32>() {
                    let members = sess.plan.group_of(id);
                    if prm.s("shift") == "1" {
                        if sess.plan.multi.contains(&id) {
                            sess.plan.multi.retain(|m| !members.contains(m));
                        } else {
                            if sess.plan.multi.is_empty() {
                                sess.plan.multi.extend(sess.plan.sel);
                            }
                            for m in members {
                                if !sess.plan.multi.contains(&m) {
                                    sess.plan.multi.push(m);
                                }
                            }
                        }
                    } else {
                        sess.plan.multi = if members.len() > 1 { members } else { vec![] };
                    }
                    sess.plan.sel = Some(id);
                    with_sel = true;
                }
            }
            "selall" => {
                sess.plan.multi = sess.plan.frames.iter().map(|f| f.id).collect();
                if sess.plan.sel.is_none() {
                    sess.plan.sel = sess.plan.frames.first().map(|f| f.id);
                }
                sess.msg = format!("{} frames selected.", sess.plan.multi.len());
                with_sel = true;
            }
            "selnone" => {
                sess.plan.multi.clear();
                with_sel = true;
            }
            "boxsel" => {
                // frames touched by a box dragged on the wall (svg coordinates)
                let a = svg_inches(&sess.plan, prm.f("x0", 0.0), prm.f("y0", 0.0));
                let b = svg_inches(&sess.plan, prm.f("x1", 0.0), prm.f("y1", 0.0));
                let r = (a.0.min(b.0), a.1.min(b.1), (a.0 - b.0).abs(), (a.1 - b.1).abs());
                let mut hit: Vec<u32> = vec![];
                for f in &sess.plan.frames {
                    if overlap(r, f.r()) {
                        for m in sess.plan.group_of(f.id) {
                            if !hit.contains(&m) {
                                hit.push(m);
                            }
                        }
                    }
                }
                if prm.s("shift") == "1" {
                    if sess.plan.multi.is_empty() {
                        sess.plan.multi.extend(sess.plan.sel);
                    }
                    for m in hit {
                        if !sess.plan.multi.contains(&m) {
                            sess.plan.multi.push(m);
                        }
                    }
                } else {
                    sess.plan.multi = hit;
                }
                if let Some(&first) = sess.plan.multi.first() {
                    if !sess.plan.sel.is_some_and(|s| sess.plan.multi.contains(&s)) {
                        sess.plan.sel = Some(first);
                    }
                }
                let n = sess.plan.multi.len();
                if n == 1 {
                    sess.plan.sel = sess.plan.multi.first().copied();
                    sess.plan.multi.clear();
                }
                sess.msg = match n {
                    0 => "No frames in that box.".into(),
                    1 => "1 frame selected.".into(),
                    _ => format!("{n} frames selected. Drag one to move them together, or press Group."),
                };
                with_sel = true;
            }
            "group" => {
                let ids = sess.plan.targets();
                if ids.len() > 1 {
                    let g = sess.plan.frames.iter().map(|f| f.group).max().unwrap_or(0) + 1;
                    for f in sess.plan.frames.iter_mut().filter(|f| ids.contains(&f.id)) {
                        f.group = g;
                    }
                    sess.msg = format!("{} frames grouped. They now move together, and Auto fit keeps their arrangement.", ids.len());
                    record = true;
                } else {
                    sess.msg = "Select two or more frames to group (drag a box on the wall, or Shift+click).".into();
                }
            }
            "ungroup" => {
                let ids = sess.plan.targets();
                let gs: Vec<u32> = sess.plan.frames.iter().filter(|f| ids.contains(&f.id) && f.group != 0).map(|f| f.group).collect();
                if gs.is_empty() {
                    sess.msg = "The selection is not grouped.".into();
                } else {
                    for f in sess.plan.frames.iter_mut().filter(|f| gs.contains(&f.group)) {
                        f.group = 0;
                    }
                    sess.msg = "Group released.".into();
                    record = true;
                }
            }
            "delone" => {
                if let Ok(id) = arg.parse::<u32>() {
                    if sess.plan.idx(id).is_some() {
                        sess.plan.frames.retain(|f| f.id != id);
                        sess.plan.multi.retain(|m| *m != id);
                        if sess.plan.sel == Some(id) {
                            sess.plan.sel = sess.plan.frames.first().map(|f| f.id);
                        }
                        sess.plan.tpl.clear();
                        record = true;
                        with_sel = true;
                    }
                }
            }
            "limit" => {
                if prm.s("on") == "1" {
                    let h = to_in(prm.f("h", 200.0), cm).max(1.0);
                    sess.plan.limit = Some(LimitSpec { h, from_rail: prm.s("ref") == "rail" && sess.plan.rail.is_some() });
                    sess.msg = "Upper limit set. Frames above it are flagged and Auto fit stays below it.".into();
                } else {
                    sess.plan.limit = None;
                }
                record = true;
            }
            "down" => {
                if let Ok(id) = arg.parse::<u32>() {
                    with_sel = sess.plan.sel != Some(id);
                    let members = sess.plan.group_of(id);
                    if prm.s("shift") == "1" {
                        if !sess.plan.multi.contains(&id) {
                            if sess.plan.multi.is_empty() {
                                sess.plan.multi.extend(sess.plan.sel);
                            }
                            for m in members {
                                if !sess.plan.multi.contains(&m) {
                                    sess.plan.multi.push(m);
                                }
                            }
                        }
                        with_sel = true;
                    } else if !sess.plan.multi.contains(&id) {
                        sess.plan.multi = if members.len() > 1 { members } else { vec![] };
                        with_sel = true;
                    }
                    sess.plan.sel = Some(id);
                    let (px, py) = pointer_inches(&sess.plan, prm);
                    if let Some(f) = sess.plan.selected() {
                        if let Some(a) = sess.plan.locked_area_of(f) {
                            sess.msg = format!("That frame is held by the locked {}. Unlock it to move the frame.", a.name);
                        } else if f.locked {
                            sess.msg = "That frame is locked. Unlock it to move it.".to_string();
                        } else {
                            sess.drag = Some((id, px - f.x, py - f.y, snapshot.clone()));
                            sess.moved = false;
                        }
                    }
                }
            }
            "adown" => {
                if let Ok(id) = arg.parse::<u32>() {
                    if let Some(a) = sess.plan.areas.iter().find(|a| a.id == id) {
                        let handle: String = prm.s("h").chars().filter(|c| matches!(c, 'n' | 's' | 'e' | 'w')).take(2).collect();
                        if a.locked {
                            sess.msg = format!("{} is locked. Unlock it to {} it.", a.name, if handle.is_empty() { "move" } else { "resize" });
                        } else {
                            let (px, py) = pointer_inches(&sess.plan, prm);
                            sess.adrag = Some(AreaDrag { id, ox: px - a.x, oy: py - a.y, handle, start: sess.plan.areas.clone(), snapshot: snapshot.clone() });
                            sess.moved = false;
                        }
                    }
                }
                redraw = sess.adrag.is_none();
            }
            "move" if sess.adrag.is_some() => {
                let d = sess.adrag.clone().unwrap();
                let (px, py) = pointer_inches(&sess.plan, prm);
                let (ww, wh) = (sess.plan.ww, sess.plan.wh);
                if d.handle.is_empty() {
                    // the area moves with its frames
                    let nx = sess.plan.snapv(px - d.ox);
                    let ny = sess.plan.snapv(py - d.oy);
                    if let Some(a) = sess.plan.areas.iter_mut().find(|a| a.id == d.id) {
                        let (x, y) = (nx.clamp(0.0, (ww - a.w).max(0.0)), ny.clamp(0.0, (wh - a.h).max(0.0)));
                        let (dx, dy) = (x - a.x, y - a.y);
                        a.x = x;
                        a.y = y;
                        for f in sess.plan.frames.iter_mut().filter(|f| f.area == d.id && !f.locked) {
                            f.x += dx;
                            f.y += dy;
                        }
                        sess.moved = true;
                    }
                } else {
                    // a handle moves one or two edges; the frames stay where they are.
                    // A neighbour whose edge touched the dragged edge follows it (Alt: only this area)
                    let (px, py) = (sess.plan.snapv(px).clamp(0.0, ww), sess.plan.snapv(py).clamp(0.0, wh));
                    resize_area(&mut sess.plan.areas, &d.start, d.id, &d.handle, px, py, prm.s("alt") != "1");
                    sess.moved = true;
                }
            }
            "up" if sess.adrag.is_some() => {
                let d = sess.adrag.take().unwrap();
                if sess.moved {
                    sess.undo.push(d.snapshot);
                    sess.redo.clear();
                    let name = sess.plan.areas.iter().find(|a| a.id == d.id).map(|a| a.name.clone()).unwrap_or_default();
                    sess.msg = if d.handle.is_empty() {
                        format!("{name} moved with its frames.")
                    } else {
                        let outside = sess.plan.frames.iter().filter(|f| f.area == d.id && sess.plan.areas.iter().any(|a| a.id == d.id && !a.holds(f))).count();
                        if outside > 0 {
                            format!("{name} resized. {outside} of its frames are outside it now: press Fit to arrange them again.")
                        } else {
                            format!("{name} resized. Press Fit to fill it again.")
                        }
                    };
                    with_sel = true;
                }
            }
            "zdown" => {
                if let Ok(i) = arg.parse::<usize>() {
                    if let Some(z) = sess.plan.zones.get(i) {
                        let (px, py) = pointer_inches(&sess.plan, prm);
                        sess.zdrag = Some((i, px - z.x, py - z.y, snapshot.clone()));
                        sess.moved = false;
                    }
                }
                redraw = false;
            }
            "mdown" | "mmove" | "mup" => {
                let (px, py) = pointer_inches(&sess.plan, prm);
                let thr = 9.0 / Plot::new(sess.plan.ww, sess.plan.wh, sess.plan.view_w, sess.plan.view_h, cm, true).s();
                let (x, y) = measure_snap(&sess.plan, px, py, thr);
                match (cmd, sess.plan.measure) {
                    ("mdown", _) | (_, None) => sess.plan.measure = Some((x, y, x, y)),
                    (_, Some((x0, y0, _, _))) => {
                        // Shift keeps the line level or plumb
                        let (x, y) = if prm.s("shift") == "1" {
                            if (x - x0).abs() >= (y - y0).abs() { (x, y0) } else { (x0, y) }
                        } else {
                            (x, y)
                        };
                        sess.plan.measure = Some((x0, y0, x, y));
                    }
                }
                sess.msg = match sess.plan.measure {
                    Some((x0, y0, x1, y1)) if (x1 - x0).hypot(y1 - y0) > 0.02 => {
                        let (dx, dy) = ((x1 - x0).abs(), (y1 - y0).abs());
                        let mut m = format!("Measured {}", crate::fmt::len_text(dx.hypot(dy), cm));
                        if dx > 0.02 && dy > 0.02 {
                            let _ = write!(m, ": {} across, {} {}", crate::fmt::len_text(dx, cm), crate::fmt::len_text(dy, cm), if y1 >= y0 { "up" } else { "down" });
                        }
                        m.push_str(". Ends snap to frames, zones and edges; Shift keeps it level or plumb; Esc ends measuring.");
                        m
                    }
                    _ => "Measuring: drag from one point to another on the wall.".into(),
                };
            }
            "mclear" => {
                sess.plan.measure = None;
                sess.msg = "Measuring ended: drag frames to move them again.".into();
            }
            "tool" => {
                // the page switched a canvas tool: say what dragging does now
                sess.msg = match arg {
                    "select" => "Selection box on: dragging, even on a frame, selects frames instead of moving them. Press S or Esc, or click the dashed-box button, to move frames again.",
                    "measure" => "Measuring: drag from one point to another on the wall. Press M or Esc to move frames again.",
                    _ => "Back to moving frames: drag a frame to move it.",
                }
                .into();
            }
            "ldown" => {
                if let Ok(i) = arg.parse::<usize>() {
                    if i < sess.plan.lines.len() {
                        sess.ldrag = Some((i, snapshot.clone()));
                        sess.moved = false;
                    }
                }
                redraw = false;
            }
            "move" if sess.zdrag.is_some() => {
                let (i, ox, oy, _) = sess.zdrag.clone().unwrap();
                let (px, py) = pointer_inches(&sess.plan, prm);
                let (ww, wh) = (sess.plan.ww, sess.plan.wh);
                let nx = sess.plan.snapv(px - ox);
                let ny = sess.plan.snapv(py - oy);
                if let Some(z) = sess.plan.zones.get_mut(i) {
                    z.x = nx.clamp(0.0, (ww - z.w).max(0.0));
                    z.y = ny.clamp(0.0, (wh - z.h).max(0.0));
                    sess.moved = true;
                }
            }
            "move" if sess.ldrag.is_some() => {
                let (i, _) = sess.ldrag.clone().unwrap();
                let (px, py) = pointer_inches(&sess.plan, prm);
                let (ww, wh) = (sess.plan.ww, sess.plan.wh);
                let along = sess.plan.stair_y(px.clamp(0.0, ww)).unwrap_or(0.0);
                let snap = |v: f64| sess.plan.snapv(v);
                let v = match sess.plan.lines.get(i).map(|l| l.kind.clone()).as_deref() {
                    Some("v") => snap(px.clamp(0.0, ww)),
                    Some("s") => snap(py - along),
                    _ => snap(py.clamp(0.0, wh)),
                };
                if let Some(l) = sess.plan.lines.get_mut(i) {
                    l.v = v;
                    sess.moved = true;
                }
            }
            "up" if sess.zdrag.is_some() || sess.ldrag.is_some() => {
                let snap = sess.zdrag.take().map(|z| z.3).or_else(|| sess.ldrag.take().map(|l| l.1));
                if sess.moved {
                    if let Some(sn) = snap {
                        sess.undo.push(sn);
                        sess.redo.clear();
                    }
                    sess.msg = "Moved.".into();
                }
            }
            "stairlines" => {
                // two guide lines along the stair angle: through the frame tops and bottoms
                if sess.plan.stair.is_some() && !sess.plan.frames.is_empty() {
                    let p = &sess.plan;
                    let offs: Vec<f64> = p.frames.iter().map(|f| f.y + f.h / 2.0 - p.stair_y(f.x + f.w / 2.0).unwrap_or(0.0)).collect();
                    let mid = if p.linear_on { p.linear.datum } else { offs.iter().sum::<f64>() / offs.len() as f64 };
                    let half = p.frames.iter().map(|f| f.h / 2.0).fold(0.0, f64::max);
                    let r = |v: f64| (v * 2.54).round() / 2.54;
                    let (lo, hi) = (r(mid - half), r(mid + half));
                    sess.plan.lines.retain(|l| !(l.kind == "s" && (l.label == "Frame tops" || l.label == "Frame bottoms")));
                    sess.plan.lines.push(GuideLine { kind: "s".into(), v: hi, label: "Frame tops".into() });
                    sess.plan.lines.push(GuideLine { kind: "s".into(), v: lo, label: "Frame bottoms".into() });
                    sess.msg = "Added two guide lines along the stair angle.".into();
                    record = true;
                }
            }
            "zone" => {
                // edit a zone's position or size from its fields
                if let Ok(i) = arg.parse::<usize>() {
                    let f = prm.s("name");
                    let v = to_in(prm.f("value", f64::NAN), cm);
                    if let (Some(z), true) = (sess.plan.zones.get_mut(i), v.is_finite()) {
                        match f {
                            "x" => z.x = v,
                            "y" => z.y = v,
                            "w" if v > 0.0 => z.w = v,
                            "h" if v > 0.0 => z.h = v,
                            "c" if v >= 0.0 => z.clear = v,
                            _ => {}
                        }
                        record = true;
                    }
                }
            }
            "move" => {
                if let Some((id, ox, oy, _)) = sess.drag.clone() {
                    let (px, py) = pointer_inches(&sess.plan, prm);
                    let (ww, wh) = (sess.plan.ww, sess.plan.wh);
                    let nx = sess.plan.snapv(px - ox);
                    let ny = sess.plan.snapv(py - oy);
                    redraw = false;
                    if let Some(i) = sess.plan.idx(id) {
                        // the whole selection moves by the same amount, kept on the wall
                        let ids: Vec<u32> = if sess.plan.multi.len() > 1 && sess.plan.multi.contains(&id) { sess.plan.multi.clone() } else { vec![id] };
                        let movers: Vec<usize> = ids.iter().filter_map(|m| sess.plan.idx(*m)).filter(|&k| !sess.plan.held(&sess.plan.frames[k])).collect();
                        let (mut dx, mut dy) = (nx - sess.plan.frames[i].x, ny - sess.plan.frames[i].y);
                        // snap to neighbours' edges and centres, the wall centre and the usual gap
                        if prm.s("alt") != "1" {
                            let pl = Plot::new(sess.plan.ww, sess.plan.wh, sess.plan.view_w, sess.plan.view_h, cm, true);
                            let thr = 7.0 / pl.s().max(0.01);
                            let (sx, sy, hints) = snap_drag(&sess.plan, &movers, dx, dy, thr);
                            dx = sx;
                            dy = sy;
                            sess.plan.hints = hints;
                        } else {
                            sess.plan.hints.clear();
                        }
                        let (mut lo_x, mut hi_x, mut lo_y, mut hi_y) = (f64::MIN, f64::MAX, f64::MIN, f64::MAX);
                        for &k in &movers {
                            let g = &sess.plan.frames[k];
                            lo_x = lo_x.max(-g.x);
                            hi_x = hi_x.min(ww - g.w - g.x);
                            lo_y = lo_y.max(-g.y);
                            hi_y = hi_y.min(wh - g.h - g.y);
                        }
                        if lo_x <= hi_x {
                            dx = dx.clamp(lo_x, hi_x);
                        }
                        if lo_y <= hi_y {
                            dy = dy.clamp(lo_y, hi_y);
                        }
                        if dx.abs() > 1e-9 || dy.abs() > 1e-9 {
                            for &k in &movers {
                                sess.plan.frames[k].x += dx;
                                sess.plan.frames[k].y += dy;
                            }
                            sess.moved = true;
                            if sess.plan.linear_on {
                                sess.plan.linear_on = false;
                                out.action("toggle", "mode:planner");
                            }
                            redraw = true;
                            sess.plan.tpl.clear();
                        }
                    }
                    if redraw {
                        write_sel_values(&sess.plan, out);
                    }
                } else {
                    redraw = false;
                }
            }
            "up" => {
                if let Some((_, _, _, snap)) = sess.drag.take() {
                    if sess.moved {
                        sess.undo.push(snap);
                        sess.redo.clear();
                        sess.msg = "Moved. Every reading updates from the bottom-left datum.".into();
                    }
                }
            }
            "key" => {
                let step = sess.plan.snap.max(0.0625) * if prm.s("shift") == "1" { 10.0 } else { 1.0 };
                let (dx, dy) = match arg {
                    "ArrowLeft" => (-step, 0.0),
                    "ArrowRight" => (step, 0.0),
                    "ArrowUp" => (0.0, step),
                    "ArrowDown" => (0.0, -step),
                    _ => (0.0, 0.0),
                };
                for id in sess.plan.targets() {
                    if let Some(k) = sess.plan.idx(id) {
                        let held = sess.plan.held(&sess.plan.frames[k]);
                        let f = &mut sess.plan.frames[k];
                        if !held {
                            f.x += dx;
                            f.y += dy;
                            record = true;
                        }
                    }
                }
                write_sel_values(&sess.plan, out);
            }
            "field" if matches!(prm.s("name"), "mat" | "fstyle") => {
                // border choices apply to every selected frame
                let (name, v) = (prm.s("name"), prm.s("value").parse::<u8>().unwrap_or(0));
                let ids = sess.plan.targets();
                for f in sess.plan.frames.iter_mut().filter(|f| ids.contains(&f.id)) {
                    if name == "mat" {
                        f.mat = v.min(5);
                    } else {
                        f.fstyle = v.min(4);
                    }
                }
                record = true;
                with_sel = true;
                if ids.len() > 1 {
                    sess.msg = format!("Applied to {} frames.", ids.len());
                }
            }
            "field" => {
                let v = prm.s("value");
                let num = to_in(prm.f("value", f64::NAN), cm);
                let name = prm.s("name");
                if let Some(f) = sess.plan.selected_mut() {
                    match name {
                        "label" => f.label = v.chars().take(40).collect(),
                        "w" if num > 0.0 => {
                            f.w = num;
                            f.tbd = false;
                        }
                        "h" if num > 0.0 => {
                            f.h = num;
                            f.tbd = false;
                        }
                        "x" if num.is_finite() => f.x = num,
                        "y" if num.is_finite() => f.y = num,
                        "drop" if num >= 0.0 => f.drop = num.min(f.h),
                        "inset" if num >= 0.0 => f.inset = num.min(f.w / 2.0),
                        "mat" => {
                            f.mat = v.parse::<u8>().unwrap_or(0).min(5);
                            with_sel = true;
                        }
                        "hooks" => {
                            f.hooks = v.parse::<u8>().unwrap_or(0).min(2);
                            default_hook(f);
                            with_sel = true;
                        }
                        "area" => {
                            f.area = v.parse::<u32>().unwrap_or(0);
                            with_sel = true;
                        }
                        _ => redraw = false,
                    }
                    record = redraw;
                }
            }
            "hooks" => {
                if let Some(f) = sess.plan.selected_mut() {
                    let n = arg.parse::<u8>().unwrap_or(0).min(2);
                    if f.hooks != n {
                        f.hooks = n;
                        default_hook(f);
                        record = true;
                    }
                    with_sel = true;
                }
            }
            "hook" => {
                if let Some(f) = sess.plan.selected_mut() {
                    if f.hooks == 0 {
                        f.hooks = 1;
                        default_hook(f);
                        record = true;
                    }
                    with_sel = true;
                    out.action("focus", "lp-drop");
                }
            }
            "img" => {
                if let Some(f) = sess.plan.selected_mut() {
                    f.img = prm.s("data").to_string();
                    sess.msg = "Artwork attached on this device only.".into();
                }
            }
            "photo" => {
                sess.plan.photo = prm.s("data").to_string();
                // fit the photo to the wall width, keeping its proportions
                let asp = prm.f("aspect", 0.0);
                let (ww, wh) = (sess.plan.ww, sess.plan.wh);
                sess.plan.photo_rect = Some(if asp > 0.05 {
                    let h = ww / asp;
                    (0.0, (wh - h) / 2.0, ww, h)
                } else {
                    (0.0, 0.0, ww, wh)
                });
                if let Some((x, y, _, _)) = sess.plan.photo_rect {
                    out.value("lp-phx", &input_val(x, cm));
                    out.value("lp-phy", &input_val(y, cm));
                }
                sess.msg = "Wall photo shown behind the plan, on this device only.".into();
            }
            "wall" => {
                let new_cm = prm.s("unit") == "cm";
                let w = to_in(prm.f("ww", sess.plan.ww), cm);
                let h = to_in(prm.f("wh", sess.plan.wh), cm);
                if w > 1.0 && h > 1.0 {
                    let multi = sess.plan.stair.as_ref().is_some_and(|s| !s.turns.is_empty());
                    if multi {
                        // with several wall segments the width is the sum of the segments
                        if (w - sess.plan.ww).abs() > 0.01 {
                            sess.msg = "With several wall segments, set each wall's width under Wall segments & turns.".into();
                            out.value("lp-ww", &input_val(sess.plan.ww, cm));
                        }
                    } else {
                        sess.plan.ww = w;
                    }
                    sess.plan.wh = h;
                }
                if new_cm != cm {
                    sess.plan.cm = new_cm;
                    write_wall_values(&sess.plan, out);
                    with_sel = true;
                } else {
                    record = true;
                }
            }
            "stair" => {
                let corner_before = sess.plan.stair_from_right();
                let rise = to_in(prm.f("rise", 0.0), cm);
                let run = to_in(prm.f("run", 0.0), cm);
                if rise > 0.0 && run > 0.0 {
                    let old_n = sess.plan.stair.as_ref().map(|s| s.segment_count()).unwrap_or(1);
                    let nw = prm.f("nw", old_n as f64).round().clamp(1.0, 3.0) as usize;
                    let w1 = to_in(prm.f("w1", 0.0), cm);
                    let mut turns = vec![];
                    for k in 2..=nw {
                        let prev = sess.plan.stair.as_ref().and_then(|s| s.turns.get(k - 2).cloned());
                        let width = to_in(prm.f(&format!("w{k}"), prev.as_ref().map(|t| t.width * if cm { 2.54 } else { 1.0 }).unwrap_or(if cm { 300.0 } else { 120.0 })), cm).max(10.0);
                        let steps = prm.f(&format!("n{k}"), prev.as_ref().map(|t| t.steps as f64).unwrap_or(6.0)).round().clamp(0.0, 60.0) as usize;
                        let mut landing = to_in(prm.f(&format!("l{k}"), prev.as_ref().map(|t| t.landing * if cm { 2.54 } else { 1.0 }).unwrap_or(if cm { 90.0 } else { 36.0 })), cm).max(0.0);
                        // winder steps turn the corner without a flat landing
                        match prm.s(&format!("k{k}")) {
                            "winder" => landing = 0.0,
                            "landing" if landing < 1.0 => landing = 90.0 / 2.54,
                            _ => {}
                        }
                        let right = if prm.has(&format!("t{k}")) { prm.s(&format!("t{k}")) != "left" } else { prev.map(|t| t.right).unwrap_or(true) };
                        turns.push(TurnSeg { width, steps, landing, right });
                    }
                    let old_wall1 = sess.plan.stair.as_ref().map(|s| s.wall1).unwrap_or(0.0);
                    if nw == 1 && old_n > 1 && old_wall1 > 1.0 {
                        // back to a straight flight: the wall is the first segment again
                        sess.plan.ww = old_wall1;
                        out.value("lp-ww", &input_val(old_wall1, cm));
                    }
                    let wall1 = if nw > 1 { if w1 > 1.0 { w1 } else { sess.plan.ww.max(60.0) } } else { 0.0 };
                    sess.plan.stair = Some(StairSpec {
                        rise,
                        run,
                        steps: prm.f("steps", 12.0).round().clamp(0.0, 60.0) as usize,
                        rtl: prm.s("dir") == "rtl",
                        land: to_in(prm.f("land", 0.0), cm),
                        base: sess.plan.stair.as_ref().map(|s| s.base).unwrap_or(0.0),
                        wall1,
                        turns,
                    });
                    if nw > 1 {
                        let total = wall1 + sess.plan.stair.as_ref().unwrap().turns.iter().map(|t| t.width).sum::<f64>();
                        sess.plan.ww = total;
                        out.value("lp-ww", &input_val(total, cm));
                    }
                    out.html("sc-walls", &sess.plan.walls_html());
                    // a stair that turns left (or climbs right to left) is measured
                    // from its bottom-right corner, one that turns right from the left
                    let corner = sess.plan.stair_from_right();
                    if corner != corner_before {
                        if let Some(right) = corner {
                            sess.plan.from_right = right;
                            out.action("toggle", &format!("from:{}", if right { "right" } else { "left" }));
                            sess.msg = format!("Marks are now measured from the bottom-{} corner, where this stair is easiest to measure from.", if right { "right" } else { "left" });
                        }
                    }
                    record = true;
                }
            }
            "rail" => {
                if prm.s("on") == "1" {
                    let h = to_in(prm.f("height", 90.0), cm).max(0.0);
                    let c = to_in(prm.f("clear", 10.0), cm).max(0.0);
                    sess.plan.rail = Some(RailSpec { height: h, clear: c });
                } else {
                    sess.plan.rail = None;
                }
                record = true;
            }
            "mode" => {
                sess.plan.linear_on = arg == "linear";
                out.action("toggle", &format!("mode:{arg}"));
                sess.msg = if sess.plan.linear_on {
                    "Linear: frames follow the stairs at one spacing along the baseline.".into()
                } else {
                    "Planner: drag frames anywhere, or use Auto fit. The stairs and handrail stay respected.".into()
                };
                record = true;
            }
            "linear" => {
                let d = to_in(prm.f("datum", 0.0), cm);
                let sp = to_in(prm.f("spacing", 0.0), cm);
                if d > 0.0 {
                    sess.plan.linear.datum = d;
                }
                if sp > 0.0 {
                    sess.plan.linear.spacing = sp;
                }
                sess.plan.linear.offset = to_in(prm.f("offset", 0.0), cm);
                if !sess.plan.linear_on {
                    sess.plan.linear_on = true;
                    out.action("toggle", "mode:linear");
                }
                record = true;
            }
            "addline" => {
                let v = to_in(prm.f("value", f64::NAN), cm);
                let kind = match arg {
                    "v" | "s" => arg,
                    _ => "h",
                };
                if v.is_finite() && (kind != "s" || sess.plan.stair.is_some()) {
                    let label = prm.s("label").trim().chars().take(30).collect::<String>();
                    sess.plan.lines.push(GuideLine { kind: kind.to_string(), v, label });
                    record = true;
                    sess.msg = "Guide line added.".into();
                } else {
                    sess.msg = if kind == "s" { "Lines along the stairs need a staircase.".into() } else { "Enter where the line goes first.".into() };
                }
            }
            "delline" => {
                if let Ok(i) = arg.parse::<usize>() {
                    if i < sess.plan.lines.len() {
                        sess.plan.lines.remove(i);
                        record = true;
                    }
                }
            }
            "from" => {
                sess.plan.from_right = arg == "right";
                out.action("toggle", &format!("from:{arg}"));
            }
            "height" => {
                sess.plan.from_ceiling = arg == "ceiling";
                out.action("toggle", &format!("height:{arg}"));
            }
            "addstd" | "addcustom" => {
                let (w, h) = if cmd == "addstd" {
                    let (metric, a) = match arg.strip_prefix("c:") {
                        Some(rest) => (true, rest),
                        None => (false, arg),
                    };
                    let mut it = a.split('x').map(|s| s.trim().parse::<f64>().unwrap_or(0.0));
                    let (w, h) = (it.next().unwrap_or(0.0), it.next().unwrap_or(0.0));
                    if metric { (w / 2.54, h / 2.54) } else { (w, h) }
                } else {
                    (to_in(prm.f("w", 0.0), cm), to_in(prm.f("h", 0.0), cm))
                };
                if w > 0.0 && h > 0.0 {
                    let n = prm.f("n", 1.0).round().clamp(1.0, 50.0) as usize;
                    let mut ids = vec![];
                    for _ in 0..n {
                        let (x, y) = place_free(&sess.plan, w, h);
                        ids.push(sess.plan.add_frame(w, h, x, y));
                    }
                    sess.plan.sel = ids.first().copied();
                    sess.plan.multi = if n > 1 { ids } else { vec![] };
                    sess.plan.tpl.clear();
                    record = true;
                    with_sel = true;
                    sess.msg = if n == 1 {
                        format!("Added a {} frame.", size_label_u(w, h, cm))
                    } else {
                        format!("Added {n} × {} frames. They are selected: press Auto fit to arrange them.", size_label_u(w, h, cm))
                    };
                } else {
                    sess.msg = "Enter a width and a height first.".into();
                }
            }
            "newplan" if !confirmed("newplan") => {
                sess.armed = "newplan".into();
                sess.msg = "Press New plan again to replace this plan with an empty one. Export the project first if you want to keep it; anything else cancels.".into();
            }
            "newplan" => {
                // start again on this page (the other page keeps its own plan)
                let scene = if sess.plan.stair.is_some() { "stair" } else { "plan" };
                let keep = (sess.plan.view_w, sess.plan.view_h, sess.plan.grid, sess.plan.snap);
                *sess = session_for(scene);
                sess.plan.view_w = keep.0;
                sess.plan.view_h = keep.1;
                sess.plan.grid = keep.2;
                sess.plan.snap = keep.3;
                write_wall_values(&sess.plan, out);
                with_sel = true;
                sess.msg = "New plan started.".into();
            }
            "wadd" => {
                // another wall in the same project, of the same kind as this page
                if sess.walls.is_empty() {
                    sess.walls.push(sess.plan.clone());
                    sess.active = 0;
                }
                sess.sync();
                let n = sess.walls.len() + 1;
                let mut w = if sess.plan.stair.is_some() { Plan::default_stair() } else { Plan::empty(sess.plan.ww, sess.plan.wh) };
                w.cm = sess.plan.cm;
                w.name = if sess.plan.stair.is_some() { format!("Staircase {n}") } else { format!("Wall {n}") };
                sess.walls.push(w);
                let i = sess.walls.len() - 1;
                sess.switch_to(i);
                write_wall_values(&sess.plan, out);
                with_sel = true;
                sess.msg = format!("{} added. Switch walls with the tabs above the drawing.", sess.plan.name);
            }
            "wsel" => {
                if let Ok(i) = arg.parse::<usize>() {
                    if i != sess.active && i < sess.walls.len() {
                        sess.switch_to(i);
                        write_wall_values(&sess.plan, out);
                        with_sel = true;
                        sess.msg = format!("Now planning {}.", sess.plan.name);
                    }
                }
            }
            "wdel" if !confirmed(&format!("wdel:{arg}")) => {
                // removing a wall cannot be undone: the first press asks
                if let Ok(i) = arg.parse::<usize>() {
                    if sess.walls.len() > 1 && i < sess.walls.len() {
                        sess.sync();
                        let w = &sess.walls[i];
                        let name = if w.name.trim().is_empty() { format!("Wall {}", i + 1) } else { w.name.clone() };
                        let n = w.frames.len();
                        sess.armed = format!("wdel:{i}");
                        let what = match n {
                            0 => name,
                            1 => format!("{name} and its frame"),
                            _ => format!("{name} and its {n} frames"),
                        };
                        sess.msg = format!("Press Remove? on the tab again to remove {what} from the project. This cannot be undone; anything else cancels.");
                    }
                }
            }
            "wdel" => {
                if let Ok(i) = arg.parse::<usize>() {
                    if sess.walls.len() > 1 && i < sess.walls.len() {
                        sess.sync();
                        let gone = sess.walls.remove(i).name;
                        sess.stacks.resize(sess.walls.len() + 1, (vec![], vec![]));
                        let was_active = sess.active == i;
                        if !was_active {
                            let a = sess.active.min(sess.stacks.len() - 1);
                            sess.stacks[a] = (std::mem::take(&mut sess.undo), std::mem::take(&mut sess.redo));
                        }
                        sess.stacks.remove(i);
                        let a = if sess.active > i || sess.active >= sess.walls.len() { sess.active.saturating_sub(1) } else { sess.active };
                        // load the wall that becomes active
                        let keep = (sess.plan.view_w, sess.plan.view_h, sess.plan.grid, sess.plan.snap);
                        sess.active = a.min(sess.walls.len() - 1);
                        sess.plan = sess.walls[sess.active].clone();
                        sess.plan.view_w = keep.0;
                        sess.plan.view_h = keep.1;
                        sess.plan.grid = keep.2;
                        sess.plan.snap = keep.3;
                        let (u, r) = sess.stacks.get_mut(sess.active).map(std::mem::take).unwrap_or_default();
                        sess.undo = u;
                        sess.redo = r;
                        if sess.walls.len() == 1 {
                            sess.walls.clear();
                            sess.stacks.clear();
                            sess.active = 0;
                        }
                        write_wall_values(&sess.plan, out);
                        with_sel = true;
                        sess.msg = format!("{gone} removed from the project.");
                    }
                }
            }
            "wname" => {
                let name: String = prm.s("value").trim().chars().take(40).collect();
                if name != sess.plan.name {
                    sess.plan.name = name;
                    record = true;
                }
                out.value("lp-wname", &sess.plan.name);
            }
            "wrename" => {
                // double-click on a tab: rename the active wall in place
                sess.renaming = arg != "cancel";
                redraw = false;
                out.html("lp-walltabs", &sess.tabs_html());
            }
            "fedit" => {
                // edit a picture straight from the list
                if let Ok(id) = arg.parse::<u32>() {
                    if let Some(i) = sess.plan.idx(id) {
                        let v = to_in(prm.f("value", f64::NAN), cm);
                        let f = &mut sess.plan.frames[i];
                        match prm.s("name") {
                            "label" => f.label = prm.s("value").chars().take(40).collect(),
                            "w" if v > 0.0 => {
                                if f.label == size_label(f.w, f.h) {
                                    f.label.clear();
                                }
                                f.w = v;
                                f.tbd = false;
                            }
                            "h" if v > 0.0 => {
                                if f.label == size_label(f.w, f.h) {
                                    f.label.clear();
                                }
                                f.h = v;
                                f.tbd = false;
                            }
                            "size" => {
                                // a standard size from the list, turned to match the picture
                                let a = prm.s("value");
                                let (metric, rest) = match a.strip_prefix("c:") {
                                    Some(r) => (true, r),
                                    None => (false, a),
                                };
                                let mut it = rest.split('x').map(|t| t.trim().parse::<f64>().unwrap_or(0.0));
                                let (mut w, mut h) = (it.next().unwrap_or(0.0), it.next().unwrap_or(0.0));
                                if metric {
                                    w /= 2.54;
                                    h /= 2.54;
                                }
                                if w > 0.0 && h > 0.0 {
                                    if (f.w > f.h) != (w > h) && (w - h).abs() > 0.01 {
                                        std::mem::swap(&mut w, &mut h);
                                    }
                                    let (cx, cy) = (f.x + f.w / 2.0, f.y + f.h / 2.0);
                                    if f.label == size_label(f.w, f.h) {
                                        f.label.clear();
                                    }
                                    f.w = w;
                                    f.h = h;
                                    f.x = cx - w / 2.0;
                                    f.y = cy - h / 2.0;
                                    f.tbd = false;
                                }
                            }
                            "mat" => f.mat = prm.s("value").parse::<u8>().unwrap_or(0).min(5),
                            _ => {}
                        }
                        sess.plan.tpl.clear();
                        record = true;
                        with_sel = sess.plan.sel == Some(id);
                    }
                }
            }
            "addimg" => {
                // a picture file added at a provisional size: long side 30 cm (12 in),
                // proportions from the picture; the real size is decided later
                let asp = prm.f("aspect", 0.75).clamp(0.2, 5.0);
                let long = if cm { 30.0 / 2.54 } else { 12.0 };
                let (mut w, mut h) = if asp >= 1.0 { (long, long / asp) } else { (long * asp, long) };
                let r = |v: f64| if cm { (v * 2.54).round() / 2.54 } else { (v * 4.0).round() / 4.0 };
                w = r(w).max(1.0);
                h = r(h).max(1.0);
                let (x, y) = place_free(&sess.plan, w, h);
                let id = sess.plan.add_frame(w, h, x, y);
                if let Some(i) = sess.plan.idx(id) {
                    let f = &mut sess.plan.frames[i];
                    f.label = prm.s("name").chars().take(40).collect();
                    f.img = prm.s("data").to_string();
                    f.tbd = true;
                    // a photo from a file shows edge to edge in a thin frame, no mat
                    f.mat = 1;
                }
                if prm.s("last") == "1" {
                    let n = sess.plan.frames.iter().filter(|f| f.tbd).count();
                    sess.plan.multi = sess.plan.frames.iter().filter(|f| f.tbd).map(|f| f.id).collect();
                    sess.plan.sel = sess.plan.multi.first().copied();
                    sess.msg = format!("{n} picture(s) added at a provisional size (marked “size?”). Pick each size in the list when you know it, or arrange them now.");
                    with_sel = true;
                } else {
                    redraw = false;
                }
                sess.plan.tpl.clear();
                record = true;
            }
            "photoscale" => {
                // two points on the photo a known distance apart: scale the photo to match
                let d = to_in(prm.f("d", 0.0), cm);
                let a = svg_inches(&sess.plan, prm.f("x0", 0.0), prm.f("y0", 0.0));
                let b = svg_inches(&sess.plan, prm.f("x1", 0.0), prm.f("y1", 0.0));
                let m = (a.0 - b.0).hypot(a.1 - b.1);
                match sess.plan.photo_rect {
                    Some((x, y, w, h)) if d > 0.0 && m > 0.2 => {
                        let k = d / m;
                        sess.plan.photo_rect = Some((a.0 + (x - a.0) * k, a.1 + (y - a.1) * k, w * k, h * k));
                        sess.msg = format!("Photo scaled ×{:.2}: the marked distance is now {}.", k, crate::fmt::len_text(d, cm));
                        out.value("lp-phx", &input_val(a.0 + (x - a.0) * k, cm));
                        out.value("lp-phy", &input_val(a.1 + (y - a.1) * k, cm));
                    }
                    None => sess.msg = "Add a wall photo first.".into(),
                    _ => sess.msg = "Enter the real distance and click two points further apart.".into(),
                }
            }
            "photopos" => {
                if let Some((_, _, w, h)) = sess.plan.photo_rect {
                    let x = to_in(prm.f("x", 0.0), cm);
                    let y = to_in(prm.f("y", 0.0), cm);
                    sess.plan.photo_rect = Some((x, y, w, h));
                }
            }
            "photodel" => {
                sess.plan.photo.clear();
                sess.plan.photo_rect = None;
                sess.msg = "Wall photo removed.".into();
            }
            "addzone" => {
                let w = to_in(prm.f("w", 0.0), cm);
                let h = to_in(prm.f("h", 0.0), cm);
                if w > 0.0 && h > 0.0 {
                    let kind = if arg.is_empty() { "No-drill zone" } else { arg };
                    let x = ((sess.plan.ww - w) / 2.0).max(0.0);
                    let clear = if prm.s("c").trim().is_empty() { default_clear(kind) } else { to_in(prm.f("c", 0.0), cm).max(0.0) };
                    // windows, switches and no-drill zones start at eye level, furniture and doors on the floor
                    let y = if kind.eq_ignore_ascii_case("Furniture") || kind.eq_ignore_ascii_case("Door") {
                        0.0
                    } else {
                        (57.0 - h / 2.0).clamp(0.0, (sess.plan.wh - h).max(0.0))
                    };
                    sess.plan.zones.push(Zone { kind: kind.to_string(), w, h, x, y, clear });
                    record = true;
                    sess.msg = format!("{kind} added. Drag it into place; frames keep {} away from it.", crate::fmt::len_text(clear, cm));
                }
            }
            "delzone" => {
                if let Ok(i) = arg.parse::<usize>() {
                    if i < sess.plan.zones.len() {
                        sess.plan.zones.remove(i);
                        record = true;
                    }
                }
            }
            "undo" | "redo" => {
                let from = if cmd == "undo" { sess.undo.pop() } else { sess.redo.pop() };
                if let Some(state) = from {
                    if cmd == "undo" {
                        sess.redo.push(snapshot.clone());
                    } else {
                        sess.undo.push(snapshot.clone());
                    }
                    restore(sess, &state);
                    with_sel = true;
                    sess.msg = if cmd == "undo" { "Undone.".into() } else { "Redone.".into() };
                }
            }
            "dup" => {
                if let Some(f) = sess.plan.selected().cloned() {
                    let (x, y) = place_free(&sess.plan, f.w, f.h);
                    let id = sess.plan.add_frame(f.w, f.h, x, y);
                    let i = sess.plan.idx(id).unwrap();
                    let n = &mut sess.plan.frames[i];
                    n.label = f.label.clone();
                    n.hooks = f.hooks;
                    n.area = f.area;
                    n.drop = f.drop;
                    n.inset = f.inset;
                    n.img = f.img.clone();
                    n.mat = f.mat;
                    n.fstyle = f.fstyle;
                    sess.plan.sel = Some(id);
                    sess.plan.multi.clear();
                    record = true;
                    with_sel = true;
                }
            }
            "del" => {
                let ids: Vec<u32> = if sess.plan.multi.len() > 1 { sess.plan.multi.clone() } else { sess.plan.sel.into_iter().collect() };
                if !ids.is_empty() {
                    sess.plan.frames.retain(|f| !ids.contains(&f.id));
                    sess.plan.multi.clear();
                    sess.plan.sel = sess.plan.frames.first().map(|f| f.id);
                    sess.plan.tpl.clear();
                    record = true;
                    with_sel = true;
                }
            }
            "lock" => {
                let ids = sess.plan.targets();
                let to = !sess.plan.selected().is_some_and(|f| f.locked);
                let held_by: Vec<String> = {
                    let p = &sess.plan;
                    let mut v: Vec<String> = p.frames.iter().filter(|f| ids.contains(&f.id)).filter_map(|f| p.locked_area_of(f).map(|a| a.name.clone())).collect();
                    v.dedup();
                    v
                };
                let mut n = 0;
                for f in sess.plan.frames.iter_mut().filter(|f| ids.contains(&f.id)) {
                    f.locked = to;
                    n += 1;
                }
                if n > 0 {
                    sess.msg = format!("{} {}.", if n == 1 { "Frame".to_string() } else { format!("{n} frames") }, if to { "locked" } else { "unlocked" });
                    if !to && !held_by.is_empty() {
                        sess.msg = format!("{} {} still holds {}; unlock it there to move {}.", sess.msg, held_by.join(", "), if n == 1 { "it" } else { "them" }, if n == 1 { "it" } else { "them" });
                    }
                    record = true;
                }
            }
            "al_l" | "al_c" | "al_r" | "al_t" | "al_m" | "al_b" | "dist_h" | "dist_v" => {
                align(&mut sess.plan, cmd);
                record = true;
                write_sel_values(&sess.plan, out);
                sess.msg = "Arranged. Check the fit before marking.".into();
            }
            "grid" => sess.plan.grid = arg == "1",
            "snap" => {
                let v = to_in(prm.f("value", 0.5), cm);
                if v >= 0.0 {
                    sess.plan.snap = v;
                }
                redraw = false;
            }
            "autofit" => {
                let opt_len = |k: &str| if prm.s(k).trim().is_empty() { None } else { Some(to_in(prm.f(k, 0.0), cm)) };
                let opts = crate::autofit::FitOptions {
                    style: prm.s("style").to_string(),
                    gap: if prm.s("gap").trim().is_empty() { None } else { Some(to_in(prm.f("gap", 2.0), cm).max(0.0)) },
                    rotate: prm.s("rotate") == "1",
                    symmetric: prm.s("sym") == "1",
                    cx: opt_len("cx"),
                    cy: opt_len("cy"),
                    ..Default::default()
                };
                // only the selected frames, or else every frame that is not in a fill area;
                // all other frames stay put and are avoided
                let only: Vec<u32> = if prm.s("only") == "1" && sess.plan.multi.len() > 1 {
                    sess.plan.multi.clone()
                } else {
                    sess.plan.frames.iter().filter(|f| f.area == 0).map(|f| f.id).collect()
                };
                let sig = format!("{}|{}|{:?}|{}", snapshot, opts.style, opts.gap, opts.rotate);
                // pressing again on an unchanged auto-fit result moves to the next arrangement
                let variant = if !sess.af_sig.is_empty() && sess.af_sig == sig { sess.af_next } else { 0 };
                let res = fit_frames(&mut sess.plan, &opts, &only, variant);
                sess.af_next = if res.count > 0 { (variant + 1) % res.count.max(1) } else { 0 };
                sess.af_sig = format!("{}|{}|{:?}|{}", sess.plan.to_json(), opts.style, opts.gap, opts.rotate);
                record = true;
                with_sel = true;
                sess.msg = if only.is_empty() && !sess.plan.areas.is_empty() {
                    "Every frame belongs to a fill area. Use Fit on an area, or Fit all areas.".into()
                } else {
                    res.message
                };
            }
            "areafit" | "areafitall" => {
                let all = cmd == "areafitall";
                let ids: Vec<u32> = if all {
                    sess.plan.areas.iter().filter(|a| !a.locked).map(|a| a.id).collect()
                } else {
                    arg.parse::<u32>().ok().into_iter().collect()
                };
                let sig = format!("{}|{}", snapshot, arg);
                let variant = if !all && !sess.af_sig.is_empty() && sess.af_sig == sig { sess.af_next } else { 0 };
                let mut msgs = vec![];
                let mut count = 0;
                let mut fitted: Vec<u32> = vec![];
                let mut unplaced: Vec<u32> = vec![];
                for id in ids {
                    let Some(a) = sess.plan.areas.iter().find(|a| a.id == id).cloned() else { continue };
                    if a.locked {
                        msgs.push(format!("{} is locked. Unlock it to fit it again.", a.name));
                        continue;
                    }
                    if !sess.plan.frames.iter().any(|f| f.area == id) {
                        msgs.push(format!("{} has no frames yet: select frames and press Assign.", a.name));
                        continue;
                    }
                    let res = fit_area(&mut sess.plan, id, variant);
                    count = res.count;
                    fitted.push(id);
                    unplaced.extend(res.unplaced.iter().copied());
                    if !all {
                        msgs.push(format!("{}: {}", a.name, res.message.trim_start_matches("Auto fit: ")));
                    }
                }
                if all {
                    // frames an area had no room for go to another area that has room
                    let moved = rebalance_areas(&mut sess.plan, &unplaced);
                    unplaced.retain(|f| !moved.iter().any(|m| m.0 == *f));
                    let parked = park_leftovers(&mut sess.plan, &unplaced);
                    msgs.push(fit_all_summary(&sess.plan, &fitted, &moved, &unplaced, parked));
                } else if let Some(&id) = fitted.first() {
                    let left = unplaced;
                    let parked = park_leftovers(&mut sess.plan, &left);
                    if !left.is_empty() {
                        let name = sess.plan.areas.iter().find(|a| a.id == id).map(|a| a.name.clone()).unwrap_or_default();
                        msgs = vec![format!(
                            "{name} is too small for its frames: {} {} not fit{}. Drag its edges to make it bigger, move {} to another area with its Fill area field, or press Fit all areas, which moves frames to areas that have room.",
                            frame_list(&sess.plan, &left),
                            if left.len() == 1 { "does" } else { "do" },
                            parked_note(parked, left.len()),
                            if left.len() == 1 { "it" } else { "them" }
                        )];
                    }
                }
                if all {
                    sess.af_sig.clear();
                } else {
                    sess.af_next = if count > 0 { (variant + 1) % count.max(1) } else { 0 };
                    sess.af_sig = format!("{}|{}", sess.plan.to_json(), arg);
                }
                sess.msg = if msgs.is_empty() { "No unlocked area to fit. Add an area first.".into() } else { msgs.join(" ") };
                record = true;
                with_sel = true;
            }
            "addarea" => {
                let id = sess.plan.areas.iter().map(|a| a.id).max().unwrap_or(0) + 1;
                let sel = sess.plan.targets();
                let (ww, wh) = (sess.plan.ww, sess.plan.wh);
                let pad = 2.0;
                // around the selected frames, or a box in the middle of the wall at eye level
                let r = if sel.is_empty() {
                    let (w, h) = ((ww * 0.4).round(), (wh * 0.4).min(40.0).round());
                    ((ww - w) / 2.0, (57.0 - h / 2.0).clamp(0.0, (wh - h).max(0.0)), w, h)
                } else {
                    let fs: Vec<&Frame> = sess.plan.frames.iter().filter(|f| sel.contains(&f.id)).collect();
                    let l = fs.iter().map(|f| f.x).fold(f64::MAX, f64::min) - pad;
                    let b = fs.iter().map(|f| f.y).fold(f64::MAX, f64::min) - pad;
                    let rr = fs.iter().map(|f| f.x + f.w).fold(f64::MIN, f64::max) + pad;
                    let t = fs.iter().map(|f| f.y + f.h).fold(f64::MIN, f64::max) + pad;
                    (l.max(0.0), b.max(0.0), rr.min(ww) - l.max(0.0), t.min(wh) - b.max(0.0))
                };
                sess.plan.areas.push(Area::new(id, format!("Area {id}"), r));
                for f in sess.plan.frames.iter_mut().filter(|f| sel.contains(&f.id)) {
                    f.area = id;
                }
                sess.msg = if sel.is_empty() {
                    format!("Area {id} added. Drag its tab to move it, select frames and press Assign, then Fit.")
                } else {
                    format!("Area {id} added around the {} selected frame{}.", sel.len(), if sel.len() == 1 { "" } else { "s" })
                };
                record = true;
            }
            "segments" => {
                // split the flight into segments, numbered from where the plan starts
                let locked: Vec<String> = sess.plan.areas.iter().filter(|a| a.locked).map(|a| a.name.clone()).collect();
                if !locked.is_empty() {
                    sess.msg = format!("{} {} locked. Unlock or remove {} first, so no finished segment is lost.", locked.join(", "), if locked.len() == 1 { "is" } else { "are" }, if locked.len() == 1 { "it" } else { "them" });
                } else if let (Some((a, b)), true) = (sess.plan.flight_range(), sess.plan.stair.is_some()) {
                    let n = (prm.f("n", 2.0).round() as usize).clamp(1, 8);
                    let from_top = prm.s("start") == "top";
                    // what the segments do at their edges: overlap a neighbour, or keep a distance
                    let overlap = prm.s("edges") == "overlap";
                    let edge = if prm.s("edge").trim().is_empty() { 0.0 } else { to_in(prm.f("edge", 0.0), cm).max(0.0) };
                    let (ua, ub) = {
                        let (u1, u2) = (sess.plan.to_u(a), sess.plan.to_u(b));
                        (u1.min(u2), u1.max(u2))
                    };
                    let seg = (ub - ua) / n as f64;
                    let wh = sess.plan.wh;
                    for f in sess.plan.frames.iter_mut() {
                        f.area = 0;
                    }
                    sess.plan.areas.clear();
                    for k in 0..n {
                        // k counts from the starting end of the flight
                        let i = if from_top { n - 1 - k } else { k };
                        let (u0, u1) = (ua + seg * i as f64, ua + seg * (i + 1) as f64);
                        let (x0, x1) = (sess.plan.from_u(u0), sess.plan.from_u(u1));
                        let r = |v: f64| (v * 2.54 * 10.0).round() / 10.0 / 2.54;
                        let (x, w) = (r(x0.min(x1)), r((x1 - x0).abs()));
                        let id = k as u32 + 1;
                        let mut a = Area::new(id, format!("Segment {id}"), (x, 0.0, w, wh));
                        a.overlap = overlap;
                        a.edge = edge;
                        sess.plan.areas.push(a);
                    }
                    let k = share_out(&mut sess.plan);
                    sess.msg = format!(
                        "Flight split into {n} segment{} from the {}; {k} frame{} shared out. Fit each segment, then lock it.",
                        if n == 1 { "" } else { "s" },
                        if from_top { "top" } else { "bottom" },
                        if k == 1 { "" } else { "s" }
                    );
                    record = true;
                }
            }
            "sharearea" => {
                let k = share_out(&mut sess.plan);
                sess.msg = format!("{k} frame{} shared out over the areas.", if k == 1 { "" } else { "s" });
                record = true;
            }
            "assign" => {
                let id = arg.parse::<u32>().unwrap_or(0);
                let sel = sess.plan.targets();
                let locked = sess.plan.areas.iter().any(|a| a.id == id && a.locked);
                if sel.is_empty() {
                    sess.msg = "Select the frames to put in this area first.".into();
                } else if locked {
                    sess.msg = "That area is locked. Unlock it to change its frames.".into();
                } else {
                    for f in sess.plan.frames.iter_mut().filter(|f| sel.contains(&f.id)) {
                        f.area = id;
                    }
                    sess.msg = format!("{} frame{} assigned.", sel.len(), if sel.len() == 1 { "" } else { "s" });
                    record = true;
                    with_sel = true;
                }
            }
            "arealock" => {
                if let Ok(id) = arg.parse::<u32>() {
                    if let Some(a) = sess.plan.areas.iter_mut().find(|a| a.id == id) {
                        a.locked = !a.locked;
                        let (lk, name) = (a.locked, a.name.clone());
                        sess.msg = if lk { format!("{name} locked: its frames stay where they are.") } else { format!("{name} unlocked.") };
                        record = true;
                        with_sel = true;
                    }
                }
            }
            "delarea" => {
                if let Ok(id) = arg.parse::<u32>() {
                    if let Some(i) = sess.plan.areas.iter().position(|a| a.id == id) {
                        sess.plan.areas.remove(i);
                        for f in sess.plan.frames.iter_mut().filter(|f| f.area == id) {
                            f.area = 0;
                        }
                        record = true;
                        with_sel = true;
                    }
                }
            }
            "area" => {
                // edit an area from its fields
                if let Ok(id) = arg.parse::<u32>() {
                    let name = prm.s("name");
                    let raw = prm.s("value").to_string();
                    let v = to_in(prm.f("value", f64::NAN), cm);
                    if let Some(a) = sess.plan.areas.iter_mut().find(|a| a.id == id) {
                        match name {
                            "x" if v.is_finite() => a.x = v,
                            "y" if v.is_finite() => a.y = v,
                            "w" if v > 0.0 => a.w = v,
                            "h" if v > 0.0 => a.h = v,
                            "style" => a.style = raw,
                            "gap" => a.gap = if raw.trim().is_empty() { None } else { Some(v.max(0.0)) },
                            "edges" => a.overlap = raw == "overlap",
                            "edge" => a.edge = if v.is_finite() { v.max(0.0) } else { 0.0 },
                            "label" => a.name = raw.chars().take(30).collect(),
                            _ => {}
                        }
                        record = true;
                    }
                }
            }
            "rotate" => {
                let ids: Vec<u32> = if sess.plan.multi.len() > 1 { sess.plan.multi.clone() } else { sess.plan.sel.into_iter().collect() };
                let mut turned = 0;
                for id in ids {
                    if let Some(i) = sess.plan.idx(id) {
                        if sess.plan.held(&sess.plan.frames[i]) {
                            continue;
                        }
                        let f = &mut sess.plan.frames[i];
                        let (cx, cy) = (f.x + f.w / 2.0, f.y + f.h / 2.0);
                        if f.label == size_label(f.w, f.h) {
                            f.label = size_label(f.h, f.w);
                        }
                        std::mem::swap(&mut f.w, &mut f.h);
                        f.x = ((cx - f.w / 2.0) * 16.0).round() / 16.0;
                        f.y = ((cy - f.h / 2.0) * 16.0).round() / 16.0;
                        f.inset = f.inset.min(f.w / 2.0);
                        f.drop = f.drop.min(f.h);
                        turned += 1;
                    }
                }
                if turned > 0 {
                    record = true;
                    with_sel = true;
                    sess.plan.tpl.clear();
                    sess.msg = if turned == 1 { "Frame turned a quarter turn around its centre.".into() } else { format!("{turned} frames turned a quarter turn around their centres.") };
                } else {
                    sess.msg = "Select an unlocked frame to turn it.".into();
                }
            }
            "tpl" => {
                sess.plan.apply_template(arg);
                record = true;
                with_sel = true;
                if let Some(t) = tpl::find(arg) {
                    sess.msg = format!("{} applied, scaled to the wall and centred.", t.name);
                }
            }
            "save" => {
                let pj = sess.project_json(true);
                out.action("store", &pj);
                sess.msg = "Saved in this browser.".into();
            }
            "load" | "import" => {
                if sess.load_project(prm.s("data")) {
                    with_sel = true;
                    write_wall_values(&sess.plan, out);
                    sess.msg = if sess.walls.len() > 1 { format!("Project loaded: {} walls.", sess.walls.len()) } else { "Project loaded.".into() };
                } else {
                    sess.msg = "Nothing to load: that is not a planner project.".into();
                }
            }
            "file" => {
                let pj = sess.project_json(true);
                out.action("download", &format!("wall-plan.json\x1d{pj}"));
                redraw = false;
            }
            "copy" => {
                out.action("copy", &sess.plan.plan_text());
                sess.msg = "Plan copied.".into();
            }
            "download" => {
                out.action("download", &format!("wall-plan.txt\x1d{}", sess.plan.plan_text()));
                redraw = false;
            }
            "sheet" | "papertpl" | "nail" | "prepare" => {
                let kind = match cmd {
                    "papertpl" | "nail" => "template",
                    "prepare" => "hang",
                    _ => "sheet",
                };
                out.action("print", &sess.plan.sheet(kind));
                redraw = false;
            }
            _ => {}
        }
        // Linear mode keeps frames on the stair baseline; moving a frame by hand switches to Planner
        if sess.plan.stair.is_some() && sess.plan.linear_on {
            let manual = matches!(cmd, "key" | "al_l" | "al_c" | "al_r" | "al_t" | "al_m" | "al_b" | "dist_h" | "dist_v" | "autofit" | "areafit" | "areafitall")
                || (cmd == "field" && matches!(prm.s("name"), "x" | "y"))
                || (cmd == "move" && sess.adrag.as_ref().is_some_and(|d| d.handle.is_empty()));
            if manual {
                sess.plan.linear_on = false;
                out.action("toggle", "mode:planner");
            } else {
                sess.plan.place_linear();
                write_sel_values(&sess.plan, out);
            }
        }
        // keep this page's plan in the browser after every change, so moving between
        // the planner and the staircase (or reloading) never loses work
        let touched = matches!(
            cmd,
            "up" | "img" | "photo" | "addimg" | "photodel" | "photoscale" | "photopos" | "wadd" | "wsel" | "wdel" | "wname" | "load" | "import" | "newplan" | "init"
        );
        if cmd != "move" && (touched || sess.plan.to_json() != snapshot) {
            let pj = sess.project_json(true);
            out.action("autosave", &pj);
        }
        if record && snapshot != sess.plan.to_json() {
            sess.undo.push(snapshot);
            sess.redo.clear();
            if sess.undo.len() > 100 {
                sess.undo.remove(0);
            }
        }
        if redraw {
            render(sess, out, with_sel);
        }
    });
}

/// Run Auto fit on `movable` frames (the others stay put and are avoided),
/// keeping groups together, and move the frames to the result.
fn fit_frames(plan: &mut Plan, opts: &crate::autofit::FitOptions, movable: &[u32], variant: usize) -> crate::autofit::FitResult {
    fit_frames_ignoring(plan, opts, movable, &[], variant)
}

/// Like `fit_frames`, but the frames in `ignore` stay where they are without
/// being avoided (they move later, with their own area).
fn fit_frames_ignoring(plan: &mut Plan, opts: &crate::autofit::FitOptions, movable: &[u32], ignore: &[u32], variant: usize) -> crate::autofit::FitResult {
    // grouped frames are fitted as one block that keeps its arrangement
    let (mut proxy, blocks) = plan.autofit_proxy();
    proxy.frames.retain(|f| {
        if movable.contains(&f.id) {
            return true;
        }
        match blocks.iter().find(|b| b.0 == f.id) {
            Some(b) => !b.3.iter().all(|m| ignore.contains(&m.0)),
            None => !ignore.contains(&f.id),
        }
    });
    for f in proxy.frames.iter_mut() {
        let member = movable.contains(&f.id) || (f.id >= 1_000_000 && blocks.iter().any(|b| b.0 == f.id && b.3.iter().any(|m| movable.contains(&m.0))));
        if !member {
            f.locked = true;
        }
    }
    let mut res = crate::autofit::run(&proxy, variant, opts);
    let mut expanded = vec![];
    for &(id, x, y, w, h) in &res.moves {
        if let Some((bw, bh, members)) = blocks.iter().find(|b| b.0 == id).map(|b| (b.1, b.2, &b.3)) {
            let turned = (w - bw).abs() > 1e-6 && (w - bh).abs() < 1e-6;
            for &(mid, ox, oy, mw, mh) in members {
                if turned {
                    // a quarter turn of the whole group: (u, v) -> (v, bw - u)
                    expanded.push((mid, x + oy, y + (bw - ox - mw), mh, mw));
                } else {
                    expanded.push((mid, x + ox, y + oy, mw, mh));
                }
            }
        } else {
            expanded.push((id, x, y, w, h));
        }
    }
    res.moves = expanded;
    res.unplaced = res
        .unplaced
        .iter()
        .flat_map(|id| match blocks.iter().find(|b| b.0 == *id) {
            Some(b) => b.3.iter().map(|m| m.0).collect::<Vec<_>>(),
            None => vec![*id],
        })
        .collect();
    for &(id, x, y, w, h) in &res.moves {
        if let Some(i) = plan.idx(id) {
            let f = &mut plan.frames[i];
            if (f.w - w).abs() > 1e-9 || (f.h - h).abs() > 1e-9 {
                if f.label == size_label(f.w, f.h) {
                    f.label = size_label(w, h);
                }
                f.w = w;
                f.h = h;
                f.inset = f.inset.min(f.w / 2.0);
            }
            f.x = x;
            f.y = y;
        }
    }
    if !res.moves.is_empty() {
        plan.tpl.clear();
    }
    res
}

/// Smallest side of a fill area, in inches (about 10 cm).
const AREA_MIN: f64 = 4.0;

/// Resize area `id` by dragging the edges named in `handle` ("n", "se", ...)
/// to the pointer `(px, py)`. `start` holds the areas as they were when the
/// drag began. With `follow`, an unlocked neighbour whose opposite edge
/// touched the dragged edge (as split segments do) keeps touching it.
fn resize_area(areas: &mut [Area], start: &[Area], id: u32, handle: &str, px: f64, py: f64, follow: bool) {
    let Some(a0) = start.iter().find(|a| a.id == id) else { return };
    let touch = |u: f64, v: f64| (u - v).abs() < 0.05;
    // how far each dragged edge may go: keep this area and every following neighbour at least AREA_MIN
    let neighbours = |edge: char| -> Vec<&Area> {
        if !follow {
            return vec![];
        }
        start
            .iter()
            .filter(|b| b.id != id && !b.locked)
            .filter(|b| {
                let across = b.y < a0.y + a0.h && a0.y < b.y + b.h;
                let along = b.x < a0.x + a0.w && a0.x < b.x + b.w;
                match edge {
                    'e' => across && touch(b.x, a0.x + a0.w),
                    'w' => across && touch(b.x + b.w, a0.x),
                    'n' => along && touch(b.y, a0.y + a0.h),
                    _ => along && touch(b.y + b.h, a0.y),
                }
            })
            .collect()
    };
    let (mut l, mut r, mut b, mut t) = (a0.x, a0.x + a0.w, a0.y, a0.y + a0.h);
    let mut moves: Vec<(u32, char, f64)> = vec![];
    for edge in handle.chars() {
        let ns = neighbours(edge);
        match edge {
            'e' => {
                let max = ns.iter().map(|n| n.x + n.w - AREA_MIN).fold(f64::MAX, f64::min);
                r = px.clamp(l + AREA_MIN, max.max(l + AREA_MIN));
                moves.extend(ns.iter().map(|n| (n.id, 'w', r)));
            }
            'w' => {
                let min = ns.iter().map(|n| n.x + AREA_MIN).fold(f64::MIN, f64::max);
                l = px.clamp(min.min(r - AREA_MIN), r - AREA_MIN);
                moves.extend(ns.iter().map(|n| (n.id, 'e', l)));
            }
            'n' => {
                let max = ns.iter().map(|n| n.y + n.h - AREA_MIN).fold(f64::MAX, f64::min);
                t = py.clamp(b + AREA_MIN, max.max(b + AREA_MIN));
                moves.extend(ns.iter().map(|n| (n.id, 's', t)));
            }
            's' => {
                let min = ns.iter().map(|n| n.y + AREA_MIN).fold(f64::MIN, f64::max);
                b = py.clamp(min.min(t - AREA_MIN), t - AREA_MIN);
                moves.extend(ns.iter().map(|n| (n.id, 'n', b)));
            }
            _ => {}
        }
    }
    // neighbours start from where they were, so letting go of Alt or going back undoes them
    for a in areas.iter_mut() {
        if let Some(s) = start.iter().find(|s| s.id == a.id) {
            a.x = s.x;
            a.y = s.y;
            a.w = s.w;
            a.h = s.h;
        }
        if a.id == id {
            a.x = l;
            a.y = b;
            a.w = r - l;
            a.h = t - b;
        }
    }
    for (nid, edge, v) in moves {
        if let Some(n) = areas.iter_mut().find(|a| a.id == nid) {
            let (nl, nr, nb, nt) = (n.x, n.x + n.w, n.y, n.y + n.h);
            match edge {
                'w' => (n.x, n.w) = (v, nr - v),
                'e' => n.w = v - nl,
                's' => (n.y, n.h) = (v, nt - v),
                _ => n.h = v - nb,
            }
        }
    }
}

/// Fit one fill area: its frames go where its edge setting allows (into a
/// neighbour by the overlap, or the keep distance inside), aimed at the area
/// itself. Frames already in place in other areas are kept clear; frames still
/// waiting for their own area's Fit do not block this one.
fn fit_area(plan: &mut Plan, id: u32, variant: usize) -> crate::autofit::FitResult {
    let Some(a) = plan.areas.iter().find(|a| a.id == id).cloned() else {
        return crate::autofit::FitResult { moves: vec![], unplaced: vec![], message: String::new(), count: 0 };
    };
    let members: Vec<u32> = plan.frames.iter().filter(|f| f.area == id).map(|f| f.id).collect();
    let opts = crate::autofit::FitOptions { style: a.style.clone(), gap: a.gap, bounds: Some(a.fit_box()), aim: Some(a.r()), fill: true, ..Default::default() };
    let waiting: Vec<u32> = plan
        .frames
        .iter()
        .filter(|f| f.area != 0 && f.area != id && !plan.held(f))
        .filter(|f| plan.areas.iter().find(|o| o.id == f.area).is_some_and(|o| !o.holds(f)))
        .map(|f| f.id)
        .collect();
    fit_frames_ignoring(plan, &opts, &members, &waiting, variant)
}

/// Park frames their area could not take, each near its own area: first in
/// free wall space outside all fill areas, else in any free spot on the wall.
/// Returns false when some frame found no free spot and still overlaps another.
fn park_leftovers(plan: &mut Plan, ids: &[u32]) -> bool {
    for &fid in ids {
        let Some(i) = plan.idx(fid) else { continue };
        let area = plan.frames[i].area;
        let r = plan.areas.iter().find(|a| a.id == area).map(|a| a.r()).unwrap_or((0.0, 0.0, plan.ww, plan.wh));
        park(plan, &[fid], r, true);
        if clashes(plan, fid) {
            park(plan, &[fid], r, false);
        }
    }
    !ids.iter().any(|f| clashes(plan, *f))
}

/// Where the frames that did not fit went: set aside, or still overlapping.
fn parked_note(parked: bool, n: usize) -> &'static str {
    match (parked, n == 1) {
        (true, true) => " and was set aside on free wall space",
        (true, false) => " and were set aside on free wall space",
        (false, true) => "; there is no free wall space to set it aside, so it still overlaps another frame",
        (false, false) => "; there is no free wall space to set them all aside, so some still overlap other frames",
    }
}

/// The frame overlaps another frame.
fn clashes(plan: &Plan, id: u32) -> bool {
    plan.idx(id).is_some_and(|i| plan.frames.iter().any(|g| g.id != id && frames_clash(&plan.frames[i], g)))
}

/// Move frames to the nearest free spot on the wall (outside every fill area
/// when `outside_areas`), keeping a small gap to frames and zones. A frame with
/// no such spot stays where it is.
fn park(plan: &mut Plan, ids: &[u32], near: (f64, f64, f64, f64), outside_areas: bool) {
    let gap = if plan.cm { 2.0 / 2.54 } else { 1.0 };
    let step = 0.5;
    let (cx, cy) = (near.0 + near.2 / 2.0, near.1 + near.3 / 2.0);
    let hit = |a: (f64, f64, f64, f64), b: (f64, f64, f64, f64)| a.0 < b.0 + b.2 && b.0 < a.0 + a.2 && a.1 < b.1 + b.3 && b.1 < a.1 + a.3;
    for &id in ids {
        let Some(i) = plan.idx(id) else { continue };
        let (w, h) = (plan.frames[i].w, plan.frames[i].h);
        if !(w > 0.0 && h > 0.0) || w > plan.ww || h > plan.wh {
            continue;
        }
        let mut best: Option<(f64, f64, f64)> = None;
        let nx = ((plan.ww - w) / step).floor() as usize;
        let ny = ((plan.wh - h) / step).floor() as usize;
        for ky in 0..=ny {
            for kx in 0..=nx {
                let (x, y) = (kx as f64 * step, ky as f64 * step);
                let d = (x + w / 2.0 - cx).powi(2) + (y + h / 2.0 - cy).powi(2);
                if best.is_some_and(|b| b.0 <= d) {
                    continue;
                }
                let r = (x, y, w, h);
                let padded = (x - gap, y - gap, w + 2.0 * gap, h + 2.0 * gap);
                if (outside_areas && plan.areas.iter().any(|a| hit(r, a.r())))
                    || plan.zones.iter().any(|z| hit(padded, (z.x, z.y, z.w, z.h)))
                    || plan.frames.iter().any(|g| g.id != id && hit(padded, (g.x, g.y, g.w, g.h)))
                {
                    continue;
                }
                let mut trial = plan.frames[i].clone();
                trial.x = x;
                trial.y = y;
                if plan.stair.is_some() && plan.floor_problem(&trial).is_some() {
                    continue;
                }
                best = Some((d, x, y));
            }
        }
        if let Some((_, x, y)) = best {
            plan.frames[i].x = x;
            plan.frames[i].y = y;
        }
    }
}

/// Two frames overlap (touching edges do not count).
fn frames_clash(a: &Frame, b: &Frame) -> bool {
    a.x < b.x + b.w - 1e-6 && b.x < a.x + a.w - 1e-6 && a.y < b.y + b.h - 1e-6 && b.y < a.y + a.h - 1e-6
}

/// "frame 3", "frames 3 and 5", "frames 2, 4 and 7" (by their numbers on the plan).
fn frame_list(plan: &Plan, ids: &[u32]) -> String {
    let mut n: Vec<usize> = ids.iter().map(|id| plan.number(*id)).collect();
    n.sort_unstable();
    let t: Vec<String> = n.iter().map(|k| k.to_string()).collect();
    match t.len() {
        0 => String::new(),
        1 => format!("frame {}", t[0]),
        _ => format!("frames {} and {}", t[..t.len() - 1].join(", "), t[t.len() - 1]),
    }
}

/// After Fit all: offer every frame an area had no room for (`unplaced`) to the other
/// unlocked areas, the roomiest first, and keep the move only when that area
/// still takes all of its frames. Returns (frame, from area, to area).
fn rebalance_areas(plan: &mut Plan, unplaced: &[u32]) -> Vec<(u32, u32, u32)> {
    let mut moved = vec![];
    let open: Vec<u32> = plan.areas.iter().filter(|a| !a.locked).map(|a| a.id).collect();
    let mut left: Vec<u32> = unplaced.to_vec();
    // the biggest frames are the hardest to place: they choose first
    left.sort_by(|a, b| {
        let s = |id: &u32| plan.idx(*id).map(|i| plan.frames[i].w * plan.frames[i].h).unwrap_or(0.0);
        s(b).partial_cmp(&s(a)).unwrap_or(std::cmp::Ordering::Equal)
    });
    for fid in left {
        let Some(i) = plan.idx(fid) else { continue };
        let from = plan.frames[i].area;
        // free space left in each other area: usable box minus its frames
        let mut cands: Vec<(u32, f64)> = open
            .iter()
            .filter(|id| **id != from)
            .filter_map(|id| {
                let a = plan.areas.iter().find(|a| a.id == *id)?;
                let b = a.fit_box();
                let used: f64 = plan.frames.iter().filter(|f| f.area == *id).map(|f| f.w * f.h).sum();
                Some((*id, b.2 * b.3 - used))
            })
            .collect();
        cands.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        for (to, _) in cands {
            let mut trial = plan.clone();
            if let Some(j) = trial.idx(fid) {
                trial.frames[j].area = to;
            }
            if fit_area(&mut trial, to, 0).unplaced.is_empty() {
                *plan = trial;
                moved.push((fid, from, to));
                break;
            }
        }
    }
    moved
}

/// What Fit all did, in a sentence or three.
fn fit_all_summary(plan: &Plan, fitted: &[u32], moved: &[(u32, u32, u32)], stuck: &[u32], parked: bool) -> String {
    let name = |id: u32| plan.areas.iter().find(|a| a.id == id).map(|a| a.name.clone()).unwrap_or_default();
    if fitted.is_empty() {
        return "No unlocked area with frames to fit.".into();
    }
    let mut o = format!(
        "Fitted {}.",
        fitted
            .iter()
            .map(|id| {
                let n = plan.frames.iter().filter(|f| f.area == *id && !stuck.contains(&f.id)).count();
                format!("{} ({} {})", name(*id), n, if n == 1 { "frame" } else { "frames" })
            })
            .collect::<Vec<_>>()
            .join(", ")
    );
    for (f, from, to) in moved {
        let _ = write!(o, " {} did not fit in {}: moved to {}, which had room.", frame_list(plan, &[*f]).replacen('f', "F", 1), name(*from), name(*to));
    }
    if !stuck.is_empty() {
        let _ = write!(
            o,
            " {} {} not fit in any area{}. Make an area bigger by dragging its edges, add an area, or use smaller frames.",
            frame_list(plan, stuck).replacen('f', "F", 1),
            if stuck.len() == 1 { "does" } else { "do" },
            parked_note(parked, stuck.len())
        );
    }
    o
}

/// Share the frames that are in no locked area out over the unlocked areas, in
/// list order, each area taking a share of the frame widths in proportion to
/// its own width. Areas are filled in their numbered order (on a staircase,
/// from the end the plan starts at). Returns how many frames were shared out.
fn share_out(plan: &mut Plan) -> usize {
    // each area's usable space (after its keep distance or overlap)
    let open: Vec<(u32, f64)> = plan
        .areas
        .iter()
        .filter(|a| !a.locked)
        .map(|a| {
            let b = a.fit_box();
            (a.id, b.2 * b.3)
        })
        .collect();
    if open.is_empty() {
        return 0;
    }
    let ids: Vec<u32> = plan.frames.iter().filter(|f| !plan.held(f)).map(|f| f.id).collect();
    for f in plan.frames.iter_mut().filter(|f| ids.contains(&f.id)) {
        f.area = 0;
    }
    // frames are measured by the wall they cover, so a tall area takes more than a short one of the same width
    let size = |plan: &Plan, id: u32| plan.idx(id).map(|i| plan.frames[i].w * plan.frames[i].h).unwrap_or(0.0);
    let total_space: f64 = open.iter().map(|a| a.1).sum::<f64>().max(1.0);
    let frame_space: f64 = ids.iter().map(|id| size(plan, *id)).sum();
    let mut k = 0;
    let mut acc = 0.0;
    let mut bound = 0.0;
    for (ai, (aid, space)) in open.iter().enumerate() {
        bound += space / total_space * frame_space;
        let last = ai + 1 == open.len();
        let left = open.len() - ai - 1;
        while k < ids.len() {
            let i = plan.idx(ids[k]).unwrap();
            let s = size(plan, ids[k]);
            // move on once this area has its share, but leave every later area at least one frame
            let frames_left = ids.len() - k;
            if !last && (acc + s / 2.0 > bound || frames_left <= left) && plan.frames.iter().any(|f| f.area == *aid && ids.contains(&f.id)) {
                break;
            }
            plan.frames[i].area = *aid;
            acc += s;
            k += 1;
        }
    }
    k
}

fn restore(sess: &mut Session, json: &str) {
    if let Some(mut p) = Plan::from_json(json) {
        let old = &sess.plan;
        p.from_right = old.from_right;
        p.from_ceiling = old.from_ceiling;
        p.grid = old.grid;
        p.view_w = old.view_w;
        p.view_h = old.view_h;
        p.snap = old.snap;
        p.photo = old.photo.clone();
        p.photo_rect = old.photo_rect;
        for (nf, of) in p.frames.iter_mut().zip(old.frames.iter()) {
            nf.img = of.img.clone();
        }
        sess.plan = p;
    }
}

/// Snap a dragged selection (frame indices `movers`, moved by dx, dy) to the
/// other frames: matching edges or centres, the wall centre, or the plan's
/// usual gap. Returns the adjusted move and the hints to draw.
fn snap_drag(p: &Plan, movers: &[usize], dx: f64, dy: f64, thr: f64) -> (f64, f64, Vec<Hint>) {
    if movers.is_empty() {
        return (dx, dy, vec![]);
    }
    let bb = |dx: f64, dy: f64| {
        let mut l = f64::MAX;
        let mut b = f64::MAX;
        let mut r = f64::MIN;
        let mut t = f64::MIN;
        for &k in movers {
            let f = &p.frames[k];
            l = l.min(f.x + dx);
            b = b.min(f.y + dy);
            r = r.max(f.x + f.w + dx);
            t = t.max(f.y + f.h + dy);
        }
        (l, b, r, t)
    };
    let others: Vec<(f64, f64, f64, f64)> = p.frames.iter().enumerate().filter(|(k, _)| !movers.contains(k)).map(|(_, f)| f.r()).collect();
    let (hg, vg) = p.avg_gaps();
    let gap0 = hg.or(vg).unwrap_or(2.0).max(0.25);
    let (l, b, r, t) = bb(dx, dy);
    // across: (correction, line x, other rect index or usize::MAX for the wall)
    let mut bx: Option<(f64, f64, usize)> = None;
    let mut by: Option<(f64, f64, usize)> = None;
    let mut try_x = |d: f64, line: f64, o: usize| {
        if d.abs() < thr && bx.is_none_or(|c| d.abs() < c.0.abs() - 1e-9) {
            bx = Some((d, line, o));
        }
    };
    for (oi, o) in others.iter().enumerate() {
        for mv in [l, (l + r) / 2.0, r] {
            for tv in [o.0, o.0 + o.2 / 2.0, o.0 + o.2] {
                try_x(tv - mv, tv, oi);
            }
        }
        let vo = t.min(o.1 + o.3) - b.max(o.1);
        if vo > 0.0 {
            try_x(o.0 + o.2 + gap0 - l, f64::NAN, oi);
            try_x(o.0 - gap0 - r, f64::NAN, oi);
        }
    }
    try_x(p.ww / 2.0 - (l + r) / 2.0, p.ww / 2.0, usize::MAX);
    let mut try_y = |d: f64, line: f64, o: usize| {
        if d.abs() < thr && by.is_none_or(|c| d.abs() < c.0.abs() - 1e-9) {
            by = Some((d, line, o));
        }
    };
    for (oi, o) in others.iter().enumerate() {
        for mv in [b, (b + t) / 2.0, t] {
            for tv in [o.1, o.1 + o.3 / 2.0, o.1 + o.3] {
                try_y(tv - mv, tv, oi);
            }
        }
        let ho = r.min(o.0 + o.2) - l.max(o.0);
        if ho > 0.0 {
            try_y(o.1 + o.3 + gap0 - b, f64::NAN, oi);
            try_y(o.1 - gap0 - t, f64::NAN, oi);
        }
    }
    let (dx, dy) = (dx + bx.map_or(0.0, |c| c.0), dy + by.map_or(0.0, |c| c.0));
    let (l, b, r, t) = bb(dx, dy);
    let mut hints = vec![];
    if let Some((_, line, oi)) = bx {
        if line.is_finite() {
            let (y0, y1) = match others.get(oi) {
                Some(o) => (b.min(o.1), t.max(o.1 + o.3)),
                None => (0.0, p.wh),
            };
            hints.push(Hint::V(line, y0 - 2.0, y1 + 2.0));
        }
    }
    if let Some((_, line, oi)) = by {
        if line.is_finite() {
            if let Some(o) = others.get(oi) {
                hints.push(Hint::H(line, l.min(o.0) - 2.0, r.max(o.0 + o.2) + 2.0));
            }
        }
    }
    // gaps to the nearest neighbour on each side
    let mut left: Option<(f64, f64)> = None;
    let mut right: Option<(f64, f64)> = None;
    let mut below: Option<(f64, f64)> = None;
    let mut above: Option<(f64, f64)> = None;
    for o in &others {
        let vo = (t.min(o.1 + o.3), b.max(o.1));
        if vo.0 > vo.1 {
            let mid = (vo.0 + vo.1) / 2.0;
            let gl = l - (o.0 + o.2);
            if gl >= -0.01 && left.is_none_or(|c| gl < c.0) {
                left = Some((gl, mid));
            }
            let gr = o.0 - r;
            if gr >= -0.01 && right.is_none_or(|c| gr < c.0) {
                right = Some((gr, mid));
            }
        }
        let ho = (r.min(o.0 + o.2), l.max(o.0));
        if ho.0 > ho.1 {
            let mid = (ho.0 + ho.1) / 2.0;
            let gb = b - (o.1 + o.3);
            if gb >= -0.01 && below.is_none_or(|c| gb < c.0) {
                below = Some((gb, mid));
            }
            let ga = o.1 - t;
            if ga >= -0.01 && above.is_none_or(|c| ga < c.0) {
                above = Some((ga, mid));
            }
        }
    }
    if let Some((g, y)) = left {
        hints.push(Hint::Gap(l - g, y, l, y));
    }
    if let Some((g, y)) = right {
        hints.push(Hint::Gap(r, y, r + g, y));
    }
    if let Some((g, x)) = below {
        hints.push(Hint::Gap(x, b - g, x, b));
    }
    if let Some((g, x)) = above {
        hints.push(Hint::Gap(x, t, x, t + g));
    }
    (dx, dy, hints)
}

/// Find a free spot for a new frame, scanning from the top-left.
fn place_free(p: &Plan, w: f64, h: f64) -> (f64, f64) {
    let mut y = (p.wh - h - 2.0).max(0.0);
    while y >= 0.0 {
        let mut x = 2.0_f64.min((p.ww - w).max(0.0));
        while x + w <= p.ww + 0.01 {
            let pad = (x - 1.0, y - 1.0, w + 2.0, h + 2.0);
            let free = !p.frames.iter().any(|f| overlap(pad, f.r())) && !p.zones.iter().any(|z| overlap((x, y, w, h), z.keep())) && y + h <= p.max_top(x, x + w) + 0.01;
            if free {
                return (x, y);
            }
            x += 1.0;
        }
        y -= 1.0;
    }
    (((p.ww - w) / 2.0).max(0.0), ((p.wh - h) / 2.0).max(0.0))
}

fn align(p: &mut Plan, how: &str) {
    let ids: Vec<u32> = if p.multi.len() > 1 { p.multi.clone() } else { p.sel.into_iter().collect() };
    if ids.is_empty() {
        return;
    }
    let group: Vec<usize> = ids.iter().filter_map(|id| p.idx(*id)).filter(|&i| !p.held(&p.frames[i])).collect();
    let (l, b, r, t) = if ids.len() > 1 {
        let fs: Vec<&Frame> = ids.iter().filter_map(|id| p.idx(*id)).map(|i| &p.frames[i]).collect();
        (
            fs.iter().map(|f| f.x).fold(f64::MAX, f64::min),
            fs.iter().map(|f| f.y).fold(f64::MAX, f64::min),
            fs.iter().map(|f| f.x + f.w).fold(f64::MIN, f64::max),
            fs.iter().map(|f| f.y + f.h).fold(f64::MIN, f64::max),
        )
    } else {
        (0.0, 0.0, p.ww, p.wh)
    };
    match how {
        "al_l" => group.iter().for_each(|&i| p.frames[i].x = l),
        "al_r" => group.iter().for_each(|&i| p.frames[i].x = r - p.frames[i].w),
        "al_c" => group.iter().for_each(|&i| p.frames[i].x = (l + r) / 2.0 - p.frames[i].w / 2.0),
        "al_b" => group.iter().for_each(|&i| p.frames[i].y = b),
        "al_t" => group.iter().for_each(|&i| p.frames[i].y = t - p.frames[i].h),
        "al_m" => group.iter().for_each(|&i| p.frames[i].y = (b + t) / 2.0 - p.frames[i].h / 2.0),
        _ => {
            let hz = how == "dist_h";
            let mut g: Vec<usize> =
                if group.len() >= 3 { group.clone() } else { (0..p.frames.len()).filter(|&i| !p.held(&p.frames[i])).collect() };
            if g.len() < 3 {
                return;
            }
            let key = |p: &Plan, i: usize| if hz { p.frames[i].x } else { p.frames[i].y };
            let size = |p: &Plan, i: usize| if hz { p.frames[i].w } else { p.frames[i].h };
            g.sort_by(|&a, &c| key(p, a).partial_cmp(&key(p, c)).unwrap());
            let first = g[0];
            let last = *g.last().unwrap();
            let start = key(p, first) + size(p, first);
            let end = key(p, last);
            let inner: f64 = g[1..g.len() - 1].iter().map(|&i| size(p, i)).sum();
            let gap = (end - start - inner) / (g.len() - 1) as f64;
            let mut cur = start + gap;
            for &i in &g[1..g.len() - 1] {
                let s = size(p, i);
                if hz {
                    p.frames[i].x = cur;
                } else {
                    p.frames[i].y = cur;
                }
                cur += s + gap;
            }
        }
    }
}
