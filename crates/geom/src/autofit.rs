//! Constrained auto fit.
//!
//! Places every unlocked frame on the wall as one tidy arrangement, keeping
//! real frame sizes, uniform gaps, and staying clear of keep-clear zones,
//! locked frames and the wall edges. It follows the planner's rules of thumb:
//!   * 2–3 in between frames (1.5 in for small frames, up to 4 in for large ones)
//!   * the group centred on the wall, or centred over furniture with 8 in of
//!     clear wall above it
//!   * the group's centre near 57 in above the floor when the wall is tall enough
//!   * width coverage around 55–70 % of the wall
//!
//! Arrangement styles: rows on a shared centre line, justified rows (outer
//! edges aligned), an exact grid for matching frames, columns, a centre anchor
//! with side columns, and a packed salon. Frames may optionally be turned
//! (portrait/landscape) when that gives a better fit. All candidates are
//! scored; the best one that fits is used and repeated presses step through
//! the others. A frame that cannot be placed anywhere is left where it was
//! and reported.

use crate::fmt::len_text;
use crate::plan::{overlap, Frame, Plan};

type Rect = (f64, f64, f64, f64);

/// A frame as auto fit sees it: possibly turned.
#[derive(Clone, Copy)]
pub struct Piece {
    pub id: u32,
    pub w: f64,
    pub h: f64,
    pub turned: bool,
}

/// One candidate arrangement, positions relative to its bottom-left corner.
#[derive(Clone)]
pub struct Layout {
    pub kind: &'static str,
    pub name: String,
    /// (id, x, y, w, h)
    pub items: Vec<(u32, f64, f64, f64, f64)>,
    pub w: f64,
    pub h: f64,
    pub score: f64,
}

pub struct FitResult {
    /// (id, x, y, w, h)
    pub moves: Vec<(u32, f64, f64, f64, f64)>,
    pub unplaced: Vec<u32>,
    pub message: String,
    pub count: usize,
}

/// What the person asked for.
#[derive(Clone, Default)]
pub struct FitOptions {
    /// "best", "rows", "grid", "cols", "anchor", "salon"
    pub style: String,
    /// fixed gap in inches, or None for the suggested gap
    pub gap: Option<f64>,
    /// allow turning frames between portrait and landscape
    pub rotate: bool,
    /// prefer mirror-symmetric arrangements
    pub symmetric: bool,
    /// centre the arrangement at this point (inches from the left edge / floor;
    /// on a staircase `cy` is the height above the stair line)
    pub cx: Option<f64>,
    pub cy: Option<f64>,
    /// keep every frame inside this part of the wall (x, y, w, h): a fill area
    pub bounds: Option<Rect>,
    /// the part of the wall to centre on and fill (a fill area without its
    /// edge overlap or keep distance); defaults to `bounds`
    pub aim: Option<Rect>,
    /// fill the bounds: prefer arrangements that cover them, with wider gaps if that helps
    pub fill: bool,
}

const EYE_LEVEL: f64 = 57.0;
const ABOVE_FURNITURE: f64 = 8.0;

/// The gap the planner's rules suggest for this set of frames.
pub fn suggested_gap(frames: &[Piece]) -> f64 {
    if frames.is_empty() {
        return 2.0;
    }
    let n = frames.len() as f64;
    let avg_w = frames.iter().map(|f| f.w.max(f.h)).sum::<f64>() / n;
    let min_side = frames.iter().map(|f| f.w.min(f.h)).fold(f64::MAX, f64::min);
    if frames.iter().all(|f| f.w.max(f.h) < 8.0) {
        1.5
    } else if min_side >= 20.0 {
        4.0
    } else if avg_w > 16.0 {
        3.0
    } else {
        2.0
    }
}

fn round16(v: f64) -> f64 {
    (v * 16.0).round() / 16.0
}

fn area(p: &Piece) -> f64 {
    p.w * p.h
}

/// Largest in the centre, the next ones alternating to either side.
fn middle_out<T: Clone>(sorted_desc: &[T]) -> Vec<T> {
    let mut v: std::collections::VecDeque<T> = std::collections::VecDeque::new();
    for (i, x) in sorted_desc.iter().enumerate() {
        if i % 2 == 0 {
            v.push_back(x.clone());
        } else {
            v.push_front(x.clone());
        }
    }
    v.into_iter().collect()
}

/// Split pieces into `k` bins with balanced sizes (largest first).
fn balance(items: &[Piece], k: usize, size: impl Fn(&Piece) -> f64, gap: f64) -> Vec<Vec<Piece>> {
    let mut sorted: Vec<Piece> = items.to_vec();
    sorted.sort_by(|a, b| area(b).partial_cmp(&area(a)).unwrap());
    let mut bins: Vec<Vec<Piece>> = vec![vec![]; k];
    let mut load = vec![0.0; k];
    for f in sorted {
        let i = (0..k).min_by(|&a, &b| load[a].partial_cmp(&load[b]).unwrap()).unwrap();
        load[i] += size(&f) + if bins[i].is_empty() { 0.0 } else { gap };
        bins[i].push(f);
    }
    bins.retain(|b| !b.is_empty());
    bins
}

/// Rows of frames sharing a centre line. With `justify`, every row is spread
/// to the widest row so the outer edges line up (the gap never grows past 3×).
fn rows_layout(pieces: &[Piece], r: usize, gap: f64, justify: bool) -> Option<Layout> {
    if r == 0 || r > pieces.len() {
        return None;
    }
    let bins = balance(pieces, r, |f| f.w, gap);
    if bins.len() != r {
        return None;
    }
    let mut rows: Vec<(Vec<Piece>, f64, f64)> = bins
        .into_iter()
        .map(|mut b| {
            b.sort_by(|a, c| c.h.partial_cmp(&a.h).unwrap().then(c.w.partial_cmp(&a.w).unwrap()));
            let ordered = middle_out(&b);
            let w = ordered.iter().map(|f| f.w).sum::<f64>() + gap * (ordered.len() as f64 - 1.0);
            let h = ordered.iter().map(|f| f.h).fold(0.0, f64::max);
            (ordered, w, h)
        })
        .collect();
    rows.sort_by(|a, b| (b.1 * b.2).partial_cmp(&(a.1 * a.2)).unwrap());
    let rows = if rows.len() == 2 { rows } else { middle_out(&rows) };
    let total_w = rows.iter().map(|r| r.1).fold(0.0, f64::max);
    let total_h = rows.iter().map(|r| r.2).sum::<f64>() + gap * (rows.len() as f64 - 1.0);
    let mut items = vec![];
    let mut y = 0.0;
    let mut ragged = 0.0;
    for (row, _w, h) in &rows {
        let k = row.len() as f64;
        let sum: f64 = row.iter().map(|f| f.w).sum();
        let row_gap = if justify && k > 1.0 { ((total_w - sum) / (k - 1.0)).min(gap * 3.0) } else { gap };
        let used = sum + row_gap * (k - 1.0);
        ragged += (total_w - used) / total_w;
        let mut x = (total_w - used) / 2.0;
        for f in row {
            items.push((f.id, x, y + (h - f.h) / 2.0, f.w, f.h));
            x += f.w + row_gap;
        }
        y += h + gap;
    }
    let (kind, name) = if r == 1 {
        ("rows", "one row on a shared centre line".to_string())
    } else if justify {
        ("grid", format!("{r} justified rows with aligned outer edges"))
    } else {
        ("rows", format!("{r} rows on shared centre lines"))
    };
    Some(Layout { kind, name, items, w: total_w, h: total_h, score: ragged * 0.5 })
}

/// An exact grid, only when every frame has the same size.
fn exact_grid(pieces: &[Piece], cols: usize, gap: f64) -> Option<Layout> {
    let first = pieces.first()?;
    if pieces.iter().any(|p| (p.w - first.w).abs() > 0.01 || (p.h - first.h).abs() > 0.01) {
        return None;
    }
    let n = pieces.len();
    if cols == 0 || cols > n || !n.is_multiple_of(cols) {
        return None;
    }
    let rows = n / cols;
    let mut items = vec![];
    for (i, p) in pieces.iter().enumerate() {
        let c = i % cols;
        let r = i / cols;
        items.push((p.id, c as f64 * (p.w + gap), (rows - 1 - r) as f64 * (p.h + gap), p.w, p.h));
    }
    Some(Layout {
        kind: "grid",
        name: format!("a {rows} × {cols} grid"),
        items,
        w: cols as f64 * first.w + (cols as f64 - 1.0) * gap,
        h: rows as f64 * first.h + (rows as f64 - 1.0) * gap,
        score: -0.15,
    })
}

/// Columns sharing vertical centre lines, side by side.
fn cols_layout(columns: Vec<Vec<Piece>>, gap: f64, anchor: bool) -> Option<Layout> {
    if columns.is_empty() {
        return None;
    }
    let mut cols: Vec<(Vec<Piece>, f64, f64)> = columns
        .into_iter()
        .map(|mut c| {
            c.sort_by(|a, b| b.w.partial_cmp(&a.w).unwrap().then(b.h.partial_cmp(&a.h).unwrap()));
            let ordered = middle_out(&c);
            let w = ordered.iter().map(|f| f.w).fold(0.0, f64::max);
            let h = ordered.iter().map(|f| f.h).sum::<f64>() + gap * (ordered.len() as f64 - 1.0);
            (ordered, w, h)
        })
        .collect();
    if !anchor {
        cols.sort_by(|a, b| (b.1 * b.2).partial_cmp(&(a.1 * a.2)).unwrap());
        cols = middle_out(&cols);
    }
    let total_h = cols.iter().map(|c| c.2).fold(0.0, f64::max);
    let total_w = cols.iter().map(|c| c.1).sum::<f64>() + gap * (cols.len() as f64 - 1.0);
    let mut items = vec![];
    let mut x = 0.0;
    for (col, w, h) in &cols {
        let mut y = (total_h - h) / 2.0;
        for f in col {
            items.push((f.id, x + (w - f.w) / 2.0, y, f.w, f.h));
            y += f.h + gap;
        }
        x += w + gap;
    }
    let heights: Vec<f64> = cols.iter().map(|c| c.2).collect();
    let spread = (heights.iter().cloned().fold(0.0, f64::max) - heights.iter().cloned().fold(f64::MAX, f64::min)) / total_h;
    let (kind, name) = if anchor {
        ("anchor", "a centre anchor with balanced side columns".to_string())
    } else {
        ("cols", format!("{} columns", cols.len()))
    };
    Some(Layout { kind, name, items, w: total_w, h: total_h, score: spread * 0.5 })
}

/// Salon packing: pieces packed into a target width with a skyline, biggest
/// first, so mixed sizes interlock with even gaps and a flat bottom edge.
fn salon_layout(pieces: &[Piece], target_w: f64, gap: f64) -> Option<Layout> {
    let widest = pieces.iter().map(|p| p.w).fold(0.0, f64::max);
    let tw = target_w.max(widest);
    let mut sorted = pieces.to_vec();
    sorted.sort_by(|a, b| b.h.partial_cmp(&a.h).unwrap().then(b.w.partial_cmp(&a.w).unwrap()));
    // skyline: (x, width, top)
    let mut sky: Vec<(f64, f64, f64)> = vec![(0.0, tw + gap, 0.0)];
    let mut placed: Vec<(u32, f64, f64, f64, f64)> = vec![];
    for p in &sorted {
        let need = p.w + gap;
        let mut best: Option<(f64, f64)> = None;
        for i in 0..sky.len() {
            let x = sky[i].0;
            if x + need > tw + gap + 1e-6 {
                break;
            }
            let mut covered = 0.0;
            let mut top: f64 = 0.0;
            let mut j = i;
            while covered < need - 1e-6 && j < sky.len() {
                top = top.max(sky[j].2);
                covered += sky[j].1;
                j += 1;
            }
            if covered < need - 1e-6 {
                continue;
            }
            if best.is_none_or(|(by, bx)| top < by - 1e-6 || ((top - by).abs() < 1e-6 && x < bx)) {
                best = Some((top, x));
            }
        }
        let (y, x) = best?;
        placed.push((p.id, x, y, p.w, p.h));
        // rebuild skyline with the new segment
        let (s0, s1) = (x, x + need);
        let mut next: Vec<(f64, f64, f64)> = vec![];
        for &(sx, sw, st) in &sky {
            let ex = sx + sw;
            if ex <= s0 + 1e-9 || sx >= s1 - 1e-9 {
                next.push((sx, sw, st));
            } else {
                if sx < s0 {
                    next.push((sx, s0 - sx, st));
                }
                if ex > s1 {
                    next.push((s1, ex - s1, st));
                }
            }
        }
        next.push((s0, need, y + p.h + gap));
        next.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        // merge equal neighbours
        let mut merged: Vec<(f64, f64, f64)> = vec![];
        for s in next {
            if let Some(last) = merged.last_mut() {
                if (last.2 - s.2).abs() < 1e-9 && (last.0 + last.1 - s.0).abs() < 1e-9 {
                    last.1 += s.1;
                    continue;
                }
            }
            merged.push(s);
        }
        sky = merged;
    }
    let w = placed.iter().map(|i| i.1 + i.3).fold(0.0, f64::max);
    let h = placed.iter().map(|i| i.2 + i.4).fold(0.0, f64::max);
    let used: f64 = pieces.iter().map(area).sum();
    let fill = used / (w * h).max(0.01);
    Some(Layout {
        kind: "salon",
        name: "a packed salon with even gaps".to_string(),
        items: placed,
        w,
        h,
        score: (1.0 - fill) * 0.3 - 0.05,
    })
}

/// Balanced salon: start with the largest piece in the middle and add each
/// next piece (largest first) beside, above or below an existing one, aligned
/// to its edge or centre, choosing the spot that keeps the group compact,
/// close to the target proportions and visually balanced.
fn grown_salon(pieces: &[Piece], gap: f64, target_aspect: f64) -> Option<Layout> {
    let mut sorted = pieces.to_vec();
    sorted.sort_by(|a, b| area(b).partial_cmp(&area(a)).unwrap());
    let first = *sorted.first()?;
    let mut placed: Vec<(u32, f64, f64, f64, f64)> = vec![(first.id, -first.w / 2.0, -first.h / 2.0, first.w, first.h)];
    let total_area: f64 = pieces.iter().map(area).sum();
    for p in sorted.iter().skip(1) {
        let mut best: Option<(f64, f64, f64)> = None;
        for q in placed.clone() {
            let (_, qx, qy, qw, qh) = q;
            let ys = [qy, qy + qh - p.h, qy + (qh - p.h) / 2.0];
            let xs = [qx, qx + qw - p.w, qx + (qw - p.w) / 2.0];
            let mut spots: Vec<(f64, f64)> = vec![];
            for &y in &ys {
                spots.push((qx + qw + gap, y));
                spots.push((qx - gap - p.w, y));
            }
            for &x in &xs {
                spots.push((x, qy + qh + gap));
                spots.push((x, qy - gap - p.h));
            }
            for (x, y) in spots {
                let r = (x - gap + 0.01, y - gap + 0.01, p.w + 2.0 * gap - 0.02, p.h + 2.0 * gap - 0.02);
                if placed.iter().any(|o| overlap(r, (o.1, o.2, o.3, o.4))) {
                    continue;
                }
                let l = placed.iter().map(|o| o.1).fold(x, f64::min);
                let b = placed.iter().map(|o| o.2).fold(y, f64::min);
                let rr = placed.iter().map(|o| o.1 + o.3).fold(x + p.w, f64::max);
                let t = placed.iter().map(|o| o.2 + o.4).fold(y + p.h, f64::max);
                let (w, h) = (rr - l, t - b);
                let mut ax = (x + p.w / 2.0) * area(p);
                let mut ay = (y + p.h / 2.0) * area(p);
                let mut a = area(p);
                for o in &placed {
                    let oa = o.3 * o.4;
                    ax += (o.1 + o.3 / 2.0) * oa;
                    ay += (o.2 + o.4 / 2.0) * oa;
                    a += oa;
                }
                let off = ((ax / a - (l + w / 2.0)).abs() / w) + ((ay / a - (b + h / 2.0)).abs() / h);
                let cost = (w * h) / total_area * 0.35 + ((w / h) / target_aspect).ln().abs() * 0.8 + off * 2.5;
                if best.is_none_or(|(c, _, _)| cost < c) {
                    best = Some((cost, x, y));
                }
            }
        }
        let (_, x, y) = best?;
        placed.push((p.id, x, y, p.w, p.h));
    }
    let l = placed.iter().map(|o| o.1).fold(f64::MAX, f64::min);
    let b = placed.iter().map(|o| o.2).fold(f64::MAX, f64::min);
    let r = placed.iter().map(|o| o.1 + o.3).fold(f64::MIN, f64::max);
    let t = placed.iter().map(|o| o.2 + o.4).fold(f64::MIN, f64::max);
    Some(Layout {
        kind: "salon",
        name: "a balanced salon grown around the largest piece".to_string(),
        items: placed.into_iter().map(|(id, x, y, w, h)| (id, x - l, y - b, w, h)).collect(),
        w: r - l,
        h: t - b,
        score: -0.1,
    })
}

/// A rising line that follows the stair pitch, frames level, with at least
/// one gap between neighbours across.
fn stairs_layout(pieces: &[Piece], pitch: f64, rtl: bool, gap: f64) -> Option<Layout> {
    if pieces.is_empty() {
        return None;
    }
    let (c, sn) = (pitch.cos().max(0.05), pitch.sin());
    let mut centres: Vec<(f64, f64)> = vec![(0.0, 0.0)];
    for i in 1..pieces.len() {
        let dx = (pieces[i - 1].w + pieces[i].w) / 2.0 + gap;
        let along = dx / c;
        let (px, py) = centres[i - 1];
        centres.push((px + along * c, py + along * sn));
    }
    let mut items: Vec<(u32, f64, f64, f64, f64)> = pieces
        .iter()
        .zip(centres.iter())
        .map(|(p, (cx, cy))| (p.id, if rtl { -cx } else { *cx } - p.w / 2.0, cy - p.h / 2.0, p.w, p.h))
        .collect();
    let l = items.iter().map(|i| i.1).fold(f64::MAX, f64::min);
    let b = items.iter().map(|i| i.2).fold(f64::MAX, f64::min);
    for i in items.iter_mut() {
        i.1 -= l;
        i.2 -= b;
    }
    let w = items.iter().map(|i| i.1 + i.3).fold(0.0, f64::max);
    let h = items.iter().map(|i| i.2 + i.4).fold(0.0, f64::max);
    Some(Layout { kind: "stairs", name: "a rising line following the stair pitch".to_string(), items, w, h, score: 0.0 })
}

/// Staircase geometry as auto fit uses it: the pitch across the wall, the
/// visible part of the stair, and the nosing height sampled every half inch.
#[derive(Clone)]
struct StairCtx {
    /// slope of the stairs across the wall (dy/dx); negative when climbing right to left
    k: f64,
    a: f64,
    b: f64,
    table: Vec<f64>,
}

const SAMPLE: f64 = 0.5;

impl StairCtx {
    fn new(fp: &Plan) -> Option<StairCtx> {
        let st = fp.stair.as_ref()?;
        let (a, b) = fp.flight_range()?;
        let (a, b) = (a.max(0.0), b.min(fp.ww));
        let n = (fp.ww / SAMPLE).ceil() as usize + 2;
        let table = (0..n).map(|i| fp.stair_y(i as f64 * SAMPLE).unwrap_or(0.0)).collect();
        let k = st.rise / st.run.max(0.01) * if st.rtl { -1.0 } else { 1.0 };
        Some(StairCtx { k, a, b: b.max(a + 1.0), table })
    }
    /// Nosing height at wall x.
    fn sy(&self, x: f64) -> f64 {
        let last = self.table.len() - 1;
        let t = (x / SAMPLE).clamp(0.0, last as f64);
        let i = t.floor() as usize;
        let j = (i + 1).min(last);
        let f = t - i as f64;
        self.table[i] * (1.0 - f) + self.table[j] * f
    }
    fn run_w(&self) -> f64 {
        self.b - self.a
    }
}

fn normalised(kind: &'static str, name: String, mut items: Vec<(u32, f64, f64, f64, f64)>) -> Option<Layout> {
    if items.is_empty() {
        return None;
    }
    let l = items.iter().map(|i| i.1).fold(f64::MAX, f64::min);
    let b = items.iter().map(|i| i.2).fold(f64::MAX, f64::min);
    for i in items.iter_mut() {
        i.1 -= l;
        i.2 -= b;
    }
    let w = items.iter().map(|i| i.1 + i.3).fold(0.0, f64::max);
    let h = items.iter().map(|i| i.2 + i.4).fold(0.0, f64::max);
    Some(Layout { kind, name, items, w, h, score: 0.0 })
}

fn any_overlap(items: &[(u32, f64, f64, f64, f64)], g: f64) -> bool {
    for (i, a) in items.iter().enumerate() {
        for b in items.iter().skip(i + 1) {
            if overlap((a.1 - g / 2.0, a.2 - g / 2.0, a.3 + g, a.4 + g), (b.1 - g / 2.0, b.2 - g / 2.0, b.3 + g, b.4 + g)) {
                return true;
            }
        }
    }
    false
}

/// Frame centres in one line that follows the nosing line itself (flights,
/// landings and turns), never across a wall corner, centred on the visible
/// stair. `fill` spreads the line over that share of the stair.
/// Returns (piece, centre x) pairs.
fn train_centres(fp: &Plan, sc: &StairCtx, pieces: &[Piece], gap: f64, fill: Option<f64>) -> Vec<f64> {
    let n = pieces.len();
    let sumw: f64 = pieces.iter().map(|p| p.w).sum();
    let g = match fill {
        Some(f) if n > 1 => ((f * sc.run_w() - sumw) / (n - 1) as f64).clamp(gap, gap.max(16.0)),
        _ => gap,
    };
    let cg = gap.max(2.0);
    let corners = fp.corners_u();
    let umid = fp.to_u((sc.a + sc.b) / 2.0);
    let mut start = umid - (sumw + g * (n.saturating_sub(1)) as f64) / 2.0;
    let mut us: Vec<f64> = vec![];
    for _ in 0..4 {
        us.clear();
        let mut u = start;
        for p in pieces {
            let mut c = u + p.w / 2.0;
            for cu in &corners {
                if *cu > c - p.w / 2.0 - cg && *cu < c + p.w / 2.0 + cg {
                    c = cu + cg + p.w / 2.0;
                }
            }
            us.push(c);
            u = c + p.w / 2.0 + g;
        }
        let mid = (us[0] - pieces[0].w / 2.0 + us[n - 1] + pieces[n - 1].w / 2.0) / 2.0;
        let shift = umid - mid;
        if shift.abs() < 0.1 {
            break;
        }
        start += shift;
    }
    us.into_iter().map(|u| fp.from_u(u)).collect()
}

/// One line of frames along the stairs (see `train_centres`).
fn profile_train(fp: &Plan, sc: &StairCtx, pieces: &[Piece], gap: f64, datum: f64, fill: Option<f64>) -> Option<Layout> {
    if pieces.is_empty() {
        return None;
    }
    let xs = train_centres(fp, sc, pieces, gap, fill);
    let items: Vec<_> = pieces.iter().zip(xs).map(|(p, cx)| (p.id, cx - p.w / 2.0, sc.sy(cx) + datum - p.h / 2.0, p.w, p.h)).collect();
    let name = match fill {
        None => "a line following the stairs, landings and turns".to_string(),
        Some(f) => format!("a line following the stairs, spread over {:.0}% of the flight", f * 100.0),
    };
    normalised("train", name, items)
}

/// Two staggered rows along the stairs: neighbours alternate above and below
/// the datum line and tuck in behind each other.
fn staggered_train(fp: &Plan, sc: &StairCtx, pieces: &[Piece], gap: f64, datum: f64) -> Option<Layout> {
    let n = pieces.len();
    if n < 4 {
        return None;
    }
    let avg_w = pieces.iter().map(|p| p.w).sum::<f64>() / n as f64;
    // neighbours overlap across by a third of a frame; same-row frames keep the gap
    let tuck = -(avg_w * 0.34);
    let mut best = None;
    for g in [tuck, tuck * 0.5] {
        let xs = {
            // centres along the stairs with a (negative) gap between neighbours
            let sumw: f64 = pieces.iter().map(|p| p.w).sum();
            let span = sumw + g * (n - 1) as f64;
            let cg = gap.max(2.0);
            let corners = fp.corners_u();
            let umid = fp.to_u((sc.a + sc.b) / 2.0);
            let mut u = umid - span / 2.0;
            let mut v = vec![];
            for p in pieces {
                let mut c = u + p.w / 2.0;
                for cu in &corners {
                    if *cu > c - p.w / 2.0 - cg && *cu < c + p.w / 2.0 + cg {
                        c = cu + cg + p.w / 2.0;
                    }
                }
                v.push(c);
                u = c + p.w / 2.0 + g;
            }
            let mid = (v[0] - pieces[0].w / 2.0 + v[n - 1] + pieces[n - 1].w / 2.0) / 2.0;
            v.into_iter().map(|c| fp.from_u(c + umid - mid)).collect::<Vec<f64>>()
        };
        let mut dv = 0.0;
        let mut found = None;
        for _ in 0..120 {
            let items: Vec<_> = pieces
                .iter()
                .zip(xs.iter())
                .enumerate()
                .map(|(i, (p, cx))| {
                    let off = if i % 2 == 0 { -dv } else { dv };
                    (p.id, cx - p.w / 2.0, sc.sy(*cx) + datum + off - p.h / 2.0, p.w, p.h)
                })
                .collect();
            if !any_overlap(&items, gap) {
                found = Some(items);
                break;
            }
            dv += 0.5;
        }
        if let Some(items) = found {
            best = normalised("train2", "two staggered rows following the stairs".to_string(), items);
            break;
        }
    }
    best
}

/// A layout tilted to the stair angle: each frame keeps level, but moves up or
/// down with the stairs. None when that makes frames touch.
fn sheared(l: &Layout, k: f64, gap: f64) -> Option<Layout> {
    let c0 = l.w / 2.0;
    let items: Vec<_> = l.items.iter().map(|&(id, x, y, w, h)| (id, x, y + k * (x + w / 2.0 - c0), w, h)).collect();
    if any_overlap(&items, gap * 0.8) {
        return None;
    }
    normalised("shear", format!("{}, tilted to the stair angle", l.name), items)
}

/// Frames placed one at a time against those already placed, each where the
/// group stays most compact and closest to its ideal spot. The group flows
/// around keep-out zones (and their keep distance) instead of jumping away
/// from them. Returns the layout and where it sits on the wall.
fn flow_layout(field: &Field, pieces: &[Piece], gap: f64, aspect_t: f64, name: &str) -> Option<(Layout, (f64, f64))> {
    let mut placed: Vec<(u32, f64, f64, f64, f64)> = vec![];
    let g = gap - 0.01;
    for p in pieces {
        let free = |r: Rect, placed: &[(u32, f64, f64, f64, f64)]| {
            field.clear(r) && !placed.iter().any(|q| overlap((r.0 - g, r.1 - g, r.2 + 2.0 * g, r.3 + 2.0 * g), (q.1, q.2, q.3, q.4)))
        };
        let mut cands: Vec<(f64, f64)> = vec![];
        if placed.is_empty() {
            let single = Layout { kind: "single", name: String::new(), items: vec![(p.id, 0.0, 0.0, p.w, p.h)], w: p.w, h: p.h, score: 0.0 };
            cands.extend(field.place(&single));
        } else {
            let mut ys = vec![];
            let mut xs = vec![];
            for q in &placed {
                ys.extend([q.2, q.2 + q.4 - p.h, q.2 + (q.4 - p.h) / 2.0]);
                xs.extend([q.1, q.1 + q.3 - p.w, q.1 + (q.3 - p.w) / 2.0]);
            }
            for q in &placed {
                for y in [q.2, q.2 + q.4 - p.h, q.2 + (q.4 - p.h) / 2.0] {
                    cands.push((q.1 + q.3 + gap, y));
                    cands.push((q.1 - gap - p.w, y));
                }
                for x in [q.1, q.1 + q.3 - p.w, q.1 + (q.3 - p.w) / 2.0] {
                    cands.push((x, q.2 + q.4 + gap));
                    cands.push((x, q.2 - gap - p.h));
                }
            }
            // hug the keep-out zones next to the group
            for o in &field.obstacles {
                for &y in &ys {
                    cands.push((o.0 + o.2, y));
                    cands.push((o.0 - p.w, y));
                }
                for &x in &xs {
                    cands.push((x, o.1 + o.3));
                    cands.push((x, o.1 - p.h));
                }
            }
        }
        let mut best: Option<(f64, f64, f64)> = None;
        for (x, y) in cands {
            let (x, y) = (round16(x), round16(y));
            if !free((x, y, p.w, p.h), &placed) {
                continue;
            }
            let l = placed.iter().map(|q| q.1).fold(x, f64::min);
            let b = placed.iter().map(|q| q.2).fold(y, f64::min);
            let r = placed.iter().map(|q| q.1 + q.3).fold(x + p.w, f64::max);
            let t = placed.iter().map(|q| q.2 + q.4).fold(y + p.h, f64::max);
            let (w, h) = (r - l, t - b);
            let asp = (w / h.max(0.1)).max(0.01);
            let cost = w * h * (1.0 + 0.6 * (asp / aspect_t).ln().powi(2)) + field.anchor_cost((l + r) / 2.0, (b + t) / 2.0, h) * 0.8;
            if best.is_none_or(|bb| cost < bb.0) {
                best = Some((cost, x, y));
            }
        }
        if best.is_none() {
            // nothing next to the group: the nearest free spot anywhere
            let mut fld = Field {
                ww: field.ww,
                wh: field.wh,
                margin: field.margin,
                obstacles: field.obstacles.clone(),
                furniture: field.furniture,
                furn_clear: field.furn_clear,
                limit: field.limit,
                floor: field.floor.clone(),
                datum: field.datum,
                stair: field.stair.clone(),
                aim_x: field.aim_x,
                aim_y: field.aim_y,
                sym: field.sym,
                cm: field.cm,
                bounds: field.bounds,
                aim_box: field.aim_box,
                fill: field.fill,
            };
            for q in &placed {
                fld.obstacles.push((q.1 - g, q.2 - g, q.3 + 2.0 * g, q.4 + 2.0 * g));
            }
            let single = Layout { kind: "single", name: String::new(), items: vec![(p.id, 0.0, 0.0, p.w, p.h)], w: p.w, h: p.h, score: 0.0 };
            best = fld.place(&single).map(|(x, y)| (0.0, x, y));
        }
        let (_, x, y) = best?;
        placed.push((p.id, x, y, p.w, p.h));
    }
    let l = placed.iter().map(|q| q.1).fold(f64::MAX, f64::min);
    let b = placed.iter().map(|q| q.2).fold(f64::MAX, f64::min);
    let lay = normalised("flow", name.to_string(), placed)?;
    Some((lay, (l, b)))
}

/// Real neighbours: for each frame, the nearest frame to its right and the
/// nearest frame above that face it (overlapping by at least 30%) and sit
/// within reach. Returns (a, b, gap, across) with `across` true for side by side.
fn neighbour_pairs(items: &[(u32, f64, f64, f64, f64)], reach: f64) -> Vec<(usize, usize, f64, bool)> {
    let mut out = vec![];
    for (i, a) in items.iter().enumerate() {
        let mut right: Option<(usize, f64)> = None;
        let mut up: Option<(usize, f64)> = None;
        for (j, b) in items.iter().enumerate() {
            if i == j {
                continue;
            }
            let vo = (a.2 + a.4).min(b.2 + b.4) - a.2.max(b.2);
            if vo >= 0.3 * a.4.min(b.4) {
                let g = b.1 - (a.1 + a.3);
                if g >= -0.01 && g <= reach && right.is_none_or(|r| g < r.1) {
                    right = Some((j, g));
                }
            }
            let ho = (a.1 + a.3).min(b.1 + b.3) - a.1.max(b.1);
            if ho >= 0.3 * a.3.min(b.3) {
                let g = b.2 - (a.2 + a.4);
                if g >= -0.01 && g <= reach && up.is_none_or(|u| g < u.1) {
                    up = Some((j, g));
                }
            }
        }
        if let Some((j, g)) = right {
            out.push((i, j, g, true));
        }
        if let Some((j, g)) = up {
            out.push((i, j, g, false));
        }
    }
    out
}

/// How far the neighbour gaps are from the target gap, plus a small cost for
/// edges and centres that nearly (but not quite) line up.
fn gap_cost(items: &[(u32, f64, f64, f64, f64)], target: f64) -> f64 {
    let t = target.max(0.5);
    let mut c = 0.0;
    let mut degree = vec![0usize; items.len()];
    for (i, j, g, across) in neighbour_pairs(items, t * 6.0 + 4.0) {
        degree[i] += 1;
        degree[j] += 1;
        // gaps far from the target count more and more, so a frame is never left adrift
        let e = (g - t) / t;
        c += e * e;
        let (a, b) = (items[i], items[j]);
        // side by side: compare tops, bottoms and middles; stacked: lefts, rights and centres
        let d = if across {
            [(a.2 - b.2).abs(), (a.2 + a.4 - b.2 - b.4).abs(), (a.2 + a.4 / 2.0 - b.2 - b.4 / 2.0).abs()]
        } else {
            [(a.1 - b.1).abs(), (a.1 + a.3 - b.1 - b.3).abs(), (a.1 + a.3 / 2.0 - b.1 - b.3 / 2.0).abs()]
        };
        let m = d.iter().copied().fold(f64::MAX, f64::min);
        if m > 0.05 && m < 1.5 {
            c += 0.15 + 0.15 * m / 1.5;
        }
    }
    // a frame with no neighbour within reach floats apart from the group
    if items.len() > 1 {
        c += degree.iter().filter(|d| **d == 0).count() as f64 * 6.0;
    }
    c
}

/// Refine a placed arrangement so that every gap between real neighbours moves
/// towards the target gap: frames are nudged one at a time (2, 1, ½, ¼ in
/// steps), never closer to a neighbour than the target, never into a zone,
/// the stairs or past a limit, and the group stays near its spot.
fn refine_gaps(field: &Field, items: &[(u32, f64, f64, f64, f64)], target: f64) -> Vec<(u32, f64, f64, f64, f64)> {
    let mut cur: Vec<(u32, f64, f64, f64, f64)> = items.to_vec();
    let n = cur.len();
    if n < 2 {
        return cur;
    }
    // never tighter than the target, or than the tightest gap already there
    let pairs0 = neighbour_pairs(&cur, target * 3.0 + 2.0);
    let min_gap = pairs0.iter().map(|p| p.2).fold(target, f64::min).max(0.0) - 0.01;
    let centre = |v: &[(u32, f64, f64, f64, f64)]| {
        let a: f64 = v.iter().map(|i| i.3 * i.4).sum();
        (v.iter().map(|i| (i.1 + i.3 / 2.0) * i.3 * i.4).sum::<f64>() / a, v.iter().map(|i| (i.2 + i.4 / 2.0) * i.3 * i.4).sum::<f64>() / a)
    };
    let c0 = centre(&cur);
    let cost = |v: &[(u32, f64, f64, f64, f64)]| {
        let mut c = gap_cost(v, target);
        let (cx, cy) = centre(v);
        c += 0.002 * ((cx - c0.0).powi(2) + (cy - c0.1).powi(2));
        if let Some(sc) = &field.stair {
            for i in v {
                let r = i.2 + i.4 / 2.0 - sc.sy(i.1 + i.3 / 2.0) - field.datum;
                c += 0.2 * (r / 10.0).powi(2);
            }
        }
        c
    };
    let ok = |v: &[(u32, f64, f64, f64, f64)], k: usize| {
        let a = v[k];
        if !field.clear((a.1, a.2, a.3, a.4)) {
            return false;
        }
        let g = min_gap.max(0.0);
        v.iter().enumerate().all(|(j, b)| j == k || !overlap((a.1 - g, a.2 - g, a.3 + 2.0 * g, a.4 + 2.0 * g), (b.1, b.2, b.3, b.4)))
    };
    let mut best = cost(&cur);
    // whole-millimetre steps on a metric plan keep gaps exact after rounding
    let steps: [f64; 6] = if field.cm { [5.0 / 2.54, 2.0 / 2.54, 1.0 / 2.54, 0.5 / 2.54, 0.2 / 2.54, 0.1 / 2.54] } else { [2.0, 1.0, 0.5, 0.25, 0.125, 0.0625] };
    let snap = |v: f64| if field.cm { (v * 25.4).round() / 25.4 } else { (v * 16.0).round() / 16.0 };
    for (si, step) in steps.into_iter().enumerate() {
        // swap two frames' places (centre for centre), e.g. between columns,
        // when that evens out the gaps better than nudging can
        if si == 0 || si == 2 {
            for _ in 0..3 {
                let mut swapped = false;
                for i in 0..n {
                    for j in i + 1..n {
                        let (a, b) = (cur[i], cur[j]);
                        if (a.3 - b.3).abs() < 0.05 && (a.4 - b.4).abs() < 0.05 {
                            continue; // same size: swapping changes nothing
                        }
                        let (acx, acy) = (a.1 + a.3 / 2.0, a.2 + a.4 / 2.0);
                        let (bcx, bcy) = (b.1 + b.3 / 2.0, b.2 + b.4 / 2.0);
                        cur[i].1 = snap(bcx - a.3 / 2.0);
                        cur[i].2 = snap(bcy - a.4 / 2.0);
                        cur[j].1 = snap(acx - b.3 / 2.0);
                        cur[j].2 = snap(acy - b.4 / 2.0);
                        if ok(&cur, i) && ok(&cur, j) {
                            let c = cost(&cur);
                            if c < best - 1e-9 {
                                best = c;
                                swapped = true;
                                continue;
                            }
                        }
                        cur[i] = a;
                        cur[j] = b;
                    }
                }
                if !swapped {
                    break;
                }
            }
        }
        for _ in 0..40 {
            let mut improved = false;
            for k in 0..n {
                for (dx, dy) in [(step, 0.0), (-step, 0.0), (0.0, step), (0.0, -step)] {
                    let keep = cur[k];
                    cur[k].1 += dx;
                    cur[k].2 += dy;
                    if ok(&cur, k) {
                        let c = cost(&cur);
                        if c < best - 1e-9 {
                            best = c;
                            improved = true;
                            continue;
                        }
                    }
                    cur[k] = keep;
                }
            }
            if !improved {
                break;
            }
        }
    }
    cur
}

/// How good a placed arrangement is (lower is better): its layout score where
/// it sits, plus how evenly its neighbour gaps match the target.
fn placed_quality(field: &Field, v: &[(u32, f64, f64, f64, f64)], gap: f64, kind: &'static str) -> f64 {
    let l = v.iter().map(|i| i.1).fold(f64::MAX, f64::min);
    let b = v.iter().map(|i| i.2).fold(f64::MAX, f64::min);
    let Some(mut lay) = normalised(kind, String::new(), v.to_vec()) else { return f64::MAX };
    let s = match &field.stair {
        Some(sc) => placed_stair_score(&lay, l, b, sc, field.datum, field.free_box().0, field.fill),
        None => {
            score(&mut lay, field);
            lay.score + field.displacement(&lay, l, b)
        }
    };
    s + 0.08 * gap_cost(v, gap)
}

/// One frame's place: (id, x, y, w, h) in inches.
pub type Placement = (u32, f64, f64, f64, f64);

/// Refine the gaps and keep the result only if the arrangement as a whole
/// scores better (layout score plus evenness of the gaps).
fn even_out(field: &Field, placed: Vec<Placement>, gap: f64, kind: &'static str) -> (Vec<Placement>, bool) {
    let refined = refine_gaps(field, &placed, gap);
    let moved = refined.iter().zip(placed.iter()).any(|(a, b)| (a.1 - b.1).abs() > 0.05 || (a.2 - b.2).abs() > 0.05);
    if !moved {
        return (placed, false);
    }
    let quality = |v: &[(u32, f64, f64, f64, f64)]| placed_quality(field, v, gap, kind);
    if quality(&refined) < quality(&placed) - 1e-6 {
        (refined, true)
    } else {
        (placed, false)
    }
}

/// The score on a staircase wall: arrangements should run with the stairs.
fn score_stair(lay: &mut Layout, sc: &StairCtx, free_w: f64, fill: bool) {
    let k = sc.k;
    let n = lay.items.len();
    let used: f64 = lay.items.iter().map(|i| i.3 * i.4).sum();
    // measured with the stair slope taken out
    let boxes: Vec<Rect> = lay.items.iter().map(|&(_, x, y, w, h)| (x, y - k * (x + w / 2.0), w, h)).collect();
    let l = boxes.iter().map(|b| b.0).fold(f64::MAX, f64::min);
    let r = boxes.iter().map(|b| b.0 + b.2).fold(f64::MIN, f64::max);
    let bt = boxes.iter().map(|b| b.1).fold(f64::MAX, f64::min);
    let t = boxes.iter().map(|b| b.1 + b.3).fold(f64::MIN, f64::max);
    let (bw, bh) = ((r - l).max(0.1), (t - bt).max(0.1));
    let empty = 1.0 - used / (bw * bh);
    let run = sc.run_w().min(free_w).max(1.0);
    let cov = lay.w / run;
    let cov_cost = if fill {
        (1.0 - cov.min(1.0)) * 1.6
    } else if cov < 0.4 {
        (0.4 - cov) * 1.5
    } else if cov > 0.95 {
        (cov - 0.95) * 3.0
    } else if (0.55..=0.85).contains(&cov) {
        -0.1
    } else {
        0.0
    };
    let (mut cx, mut cy) = (0.0, 0.0);
    for b in &boxes {
        let a = b.2 * b.3;
        cx += (b.0 + b.2 / 2.0) * a;
        cy += (b.1 + b.3 / 2.0) * a;
    }
    let asym = ((cx / used - (l + r) / 2.0).abs() / bw * 2.0) + ((cy / used - (bt + t) / 2.0).abs() / bh * 1.0);
    // does the group run with the stairs? slope of the frame centres against the pitch
    let slope_cost = if n >= 2 {
        let tot: f64 = used;
        let mx = lay.items.iter().map(|i| (i.1 + i.3 / 2.0) * i.3 * i.4).sum::<f64>() / tot;
        let my = lay.items.iter().map(|i| (i.2 + i.4 / 2.0) * i.3 * i.4).sum::<f64>() / tot;
        let (mut sxx, mut sxy) = (0.0, 0.0);
        for i in &lay.items {
            let a = i.3 * i.4;
            let (dx, dy) = (i.1 + i.3 / 2.0 - mx, i.2 + i.4 / 2.0 - my);
            sxx += a * dx * dx;
            sxy += a * dx * dy;
        }
        let maxw = lay.items.iter().map(|i| i.3).fold(0.0, f64::max);
        if (sxx / tot).sqrt() < maxw * 0.6 {
            0.6
        } else {
            ((sxy / sxx).atan() - k.atan()).abs() * 1.6
        }
    } else {
        0.0
    };
    lay.score += empty * 0.9 + cov_cost + asym + slope_cost;
}

/// The score of a placed arrangement on a staircase wall, measured against
/// the real nosing line (flights, landings and turns): the group should run
/// with the stairs, fill a good share of the flight and sit on the datum line.
fn placed_stair_score(lay: &Layout, x: f64, y: f64, sc: &StairCtx, datum: f64, free_w: f64, fill: bool) -> f64 {
    let n = lay.items.len();
    let used: f64 = lay.items.iter().map(|i| i.3 * i.4).sum();
    // boxes with the stairs taken out: heights above the nosing line under each centre
    let boxes: Vec<Rect> = lay.items.iter().map(|&(_, ix, iy, w, h)| {
        let cx = x + ix + w / 2.0;
        (x + ix, y + iy - sc.sy(cx), w, h)
    }).collect();
    let l = boxes.iter().map(|b| b.0).fold(f64::MAX, f64::min);
    let r = boxes.iter().map(|b| b.0 + b.2).fold(f64::MIN, f64::max);
    let bt = boxes.iter().map(|b| b.1).fold(f64::MAX, f64::min);
    let t = boxes.iter().map(|b| b.1 + b.3).fold(f64::MIN, f64::max);
    let (bw, bh) = ((r - l).max(0.1), (t - bt).max(0.1));
    let empty = 1.0 - used / (bw * bh);
    let run = sc.run_w().min(free_w).max(1.0);
    let cov = lay.w / run;
    let cov_cost = if fill {
        (1.0 - cov.min(1.0)) * 2.0
    } else if cov < 0.5 {
        (0.5 - cov) * 2.0
    } else if cov > 0.95 {
        (cov - 0.95) * 3.0
    } else if (0.55..=0.85).contains(&cov) {
        -0.15
    } else {
        0.0
    };
    let (mut mx, mut my) = (0.0, 0.0);
    for b in &boxes {
        let a = b.2 * b.3;
        mx += (b.0 + b.2 / 2.0) * a;
        my += (b.1 + b.3 / 2.0) * a;
    }
    mx /= used;
    my /= used;
    let asym = ((mx - (l + r) / 2.0).abs() / bw * 2.0) + ((my - (bt + t) / 2.0).abs() / bh * 1.0);
    // a group that runs with the stairs shows no trend in its height above them
    let trend = if n >= 2 {
        let (mut sxx, mut sxy) = (0.0, 0.0);
        for b in &boxes {
            let a = b.2 * b.3;
            let (dx, dy) = (b.0 + b.2 / 2.0 - mx, b.1 + b.3 / 2.0 - my);
            sxx += a * dx * dx;
            sxy += a * dx * dy;
        }
        let maxw = lay.items.iter().map(|i| i.3).fold(0.0, f64::max);
        if (sxx / used).sqrt() < maxw * 0.6 { 0.6 } else { (sxy / sxx).atan().abs() * 1.6 }
    } else {
        0.0
    };
    let off = ((my - datum).abs() / 40.0).min(1.0) * 0.3;
    let bonus = match lay.kind {
        "train" => -0.3,
        "train2" | "stairs" => -0.2,
        "shear" => -0.05,
        _ => 0.0,
    };
    let turned = if lay.name.contains(", all ") { 0.05 } else { 0.0 };
    empty * 0.7 + cov_cost + asym + trend + off + bonus + turned
}

/// The current arrangement, moved as one piece.
fn current_layout(frames: &[&Frame]) -> Option<Layout> {
    for (i, a) in frames.iter().enumerate() {
        for b in frames.iter().skip(i + 1) {
            if overlap(a.r(), b.r()) {
                return None;
            }
        }
    }
    let l = frames.iter().map(|f| f.x).fold(f64::MAX, f64::min);
    let b = frames.iter().map(|f| f.y).fold(f64::MAX, f64::min);
    let r = frames.iter().map(|f| f.x + f.w).fold(f64::MIN, f64::max);
    let t = frames.iter().map(|f| f.y + f.h).fold(f64::MIN, f64::max);
    Some(Layout {
        kind: "current",
        name: "your arrangement, moved clear".to_string(),
        items: frames.iter().map(|f| (f.id, f.x - l, f.y - b, f.w, f.h)).collect(),
        w: r - l,
        h: t - b,
        score: -100.0,
    })
}

/// The wall, its obstacles and where the arrangement should sit.
struct Field {
    ww: f64,
    wh: f64,
    margin: f64,
    obstacles: Vec<Rect>,
    furniture: Option<Rect>,
    /// keep distance above the furniture
    furn_clear: f64,
    /// upper limit: height above the floor (plain wall) or above the stair line
    limit: Option<f64>,
    /// the stairs and handrail of a staircase wall (a light copy of the plan)
    floor: Option<Plan>,
    /// centre height above the stair nosings to aim for
    datum: f64,
    stair: Option<StairCtx>,
    /// where the person asked the arrangement to be centred
    aim_x: Option<f64>,
    aim_y: Option<f64>,
    /// weight of the symmetry term (higher when "keep it symmetric" is on)
    sym: f64,
    /// metric plan: positions are kept on whole millimetres
    cm: bool,
    /// the fill area every frame must stay inside
    bounds: Option<Rect>,
    /// the fill area to centre on and fill (inside or around `bounds`)
    aim_box: Option<Rect>,
    fill: bool,
}

impl Field {
    fn new(p: &Plan, gap: f64, opts: &FitOptions) -> Field {
        let mut obstacles = vec![];
        let mut furniture: Option<Rect> = None;
        let mut furn_clear = ABOVE_FURNITURE;
        for z in &p.zones {
            // every zone is kept clear by its own keep distance
            obstacles.push(z.keep());
            // inside a fill area the area itself sets the target, not the furniture
            if opts.bounds.is_none() && z.kind.eq_ignore_ascii_case("Furniture") && furniture.is_none_or(|f| z.w > f.2) {
                furniture = Some(z.r());
                furn_clear = z.clear;
            }
        }
        for f in p.frames.iter().filter(|f| f.locked) {
            obstacles.push((f.x - gap, f.y - gap, f.w + 2.0 * gap, f.h + 2.0 * gap));
        }
        // frames never hang across (or right against) a corner between wall segments
        for cx in p.corners_x() {
            let g = gap.max(2.0);
            obstacles.push((cx - g, -10.0, 2.0 * g, p.wh + 20.0));
        }
        let floor = p.stair.as_ref().map(|st| {
            let mut f = Plan::empty(p.ww, p.wh);
            f.stair = Some(st.clone());
            f.rail = p.rail.clone();
            f
        });
        let mut stair = floor.as_ref().and_then(StairCtx::new);
        let aim_box = opts.aim.or(opts.bounds);
        if let (Some(sc), Some(b)) = (stair.as_mut(), aim_box) {
            // a segment of the flight: lines along the stairs are centred on it and fill it
            sc.a = sc.a.max(b.0);
            sc.b = sc.b.min(b.0 + b.2).max(sc.a + 1.0);
        }
        let limit = p.limit.as_ref().map(|l| {
            if p.stair.is_some() {
                l.h + if l.from_rail { p.rail.as_ref().map(|r| r.height).unwrap_or(0.0) } else { 0.0 }
            } else {
                l.h
            }
        });
        let datum = if p.stair.is_some() { opts.cy.unwrap_or(p.linear.datum) } else { p.linear.datum };
        let (aim_x, aim_y) = if p.stair.is_some() { (opts.cx, None) } else { (opts.cx, opts.cy) };
        Field {
            ww: p.ww,
            wh: p.wh,
            margin: gap.min(2.0),
            obstacles,
            furniture,
            furn_clear,
            limit,
            floor,
            datum,
            stair,
            aim_x,
            aim_y,
            sym: if opts.symmetric { 3.0 } else { 1.0 },
            cm: p.cm,
            bounds: opts.bounds,
            aim_box,
            fill: opts.fill,
        }
    }

    /// The usable wall top on a plain wall (the upper limit, if lower than the wall).
    fn top(&self) -> f64 {
        match (self.limit, &self.stair) {
            (Some(l), None) => l.min(self.wh),
            _ => self.wh,
        }
    }

    /// The free area the arrangement is aimed at (above furniture, if any).
    fn free_box(&self) -> (f64, f64) {
        if let Some((bx, by, bw, bh)) = self.aim_box {
            let w = (bx + bw).min(self.ww - self.margin) - bx.max(self.margin);
            let h = if self.stair.is_some() {
                // a stair segment: the height left above the stairs at its middle
                let mid = bx + bw / 2.0;
                let floor = self.stair.as_ref().map(|sc| sc.sy(mid)).unwrap_or(0.0);
                let top = match self.limit {
                    Some(l) => (floor + l).min(by + bh),
                    None => by + bh,
                };
                top - floor.max(by)
            } else {
                (by + bh).min(self.top() - self.margin) - by.max(self.margin)
            };
            return (w.max(1.0), h.max(1.0));
        }
        let w = self.ww - 2.0 * self.margin;
        let mut h = self.top() - 2.0 * self.margin;
        if let Some((_, fy, _, fh)) = self.furniture {
            h = (self.top() - self.margin - (fy + fh + self.furn_clear)).max(1.0);
        }
        (w, h)
    }

    fn target(&self, h: f64) -> (f64, f64) {
        if let Some(fp) = &self.floor {
            // over the middle of the flight's visible part (or of the segment), at the datum above the nosings
            let (a, b) = fp.flight_range().unwrap_or((0.0, self.ww));
            let (a, b) = match self.aim_box {
                Some((bx, _, bw, _)) => (a.max(bx), b.min(bx + bw)),
                None => (a, b),
            };
            let (a, b) = (a.max(0.0), b.min(self.ww));
            let tx = self.aim_x.unwrap_or(if b > a { (a + b) / 2.0 } else { self.ww / 2.0 });
            let mut ty = fp.stair_y(tx).unwrap_or(0.0) + self.datum;
            if let Some(off) = self.limit {
                // stay below the upper limit line
                ty = ty.min(fp.stair_y(tx).unwrap_or(0.0) + off - h / 2.0 - self.margin);
            }
            return (tx, ty);
        }
        if self.aim_x.is_some() || self.aim_y.is_some() {
            let (dx, dy) = self.target_auto(h);
            return (self.aim_x.unwrap_or(dx), self.aim_y.unwrap_or(dy));
        }
        self.target_auto(h)
    }

    fn target_auto(&self, h: f64) -> (f64, f64) {
        if let Some((bx, by, bw, bh)) = self.aim_box {
            let top = (by + bh).min(self.top());
            return (bx + bw / 2.0, (by + top) / 2.0);
        }
        if let Some((fx, fy, fw, fh)) = self.furniture {
            let bottom = fy + fh + self.furn_clear;
            return (fx + fw / 2.0, bottom + h / 2.0);
        }
        let tx = self.ww / 2.0;
        let top = self.top();
        let fits_eye_level = EYE_LEVEL + h / 2.0 <= top - self.margin && EYE_LEVEL - h / 2.0 >= self.margin;
        (tx, if fits_eye_level { EYE_LEVEL } else { top / 2.0 })
    }

    fn clear(&self, r: Rect) -> bool {
        let m = self.margin;
        r.0 >= m - 1e-6
            && r.1 >= m - 1e-6
            && r.0 + r.2 <= self.ww - m + 1e-6
            && r.1 + r.3 <= self.top() - m + 1e-6
            && !self.obstacles.iter().any(|o| overlap(r, *o))
            && self.floor.as_ref().is_none_or(|fp| r.1 >= fp.min_bottom(r.0, r.0 + r.2) - 1e-6)
            && self.under_limit(r)
            && self.bounds.is_none_or(|b| r.0 >= b.0 - 1e-6 && r.1 >= b.1 - 1e-6 && r.0 + r.2 <= b.0 + b.2 + 1e-6 && r.1 + r.3 <= b.1 + b.3 + 1e-6)
    }

    /// The frame's top stays under the upper limit (the stair line only rises
    /// along the climb, so its lowest point over a frame is at one of its edges).
    fn under_limit(&self, r: Rect) -> bool {
        let Some(off) = self.limit else { return true };
        let top = match &self.stair {
            Some(sc) => sc.sy(r.0).min(sc.sy(r.0 + r.2)) + off,
            None => off,
        };
        r.1 + r.3 <= top + 1e-6
    }

    /// How far a group centred at (cx, cy) sits from where it should be.
    fn anchor_cost(&self, cx: f64, cy: f64, h: f64) -> f64 {
        let (tx, ty) = self.target(h);
        match &self.stair {
            Some(sc) => {
                let r = cy - sc.sy(cx) - self.datum;
                r * r + (cx - tx).powi(2) * 0.04
            }
            None => (cx - tx).powi(2) + (cy - ty).powi(2) * 1.4,
        }
    }

    /// A placed layout's distance from its ideal spot, as a score penalty.
    fn displacement(&self, lay: &Layout, x: f64, y: f64) -> f64 {
        if self.stair.is_some() {
            return 0.0;
        }
        let (tx, ty) = self.target(lay.h);
        // across: half the outline centre, half the visual weight (area-weighted
        // centre), so one big frame on one side is balanced by the rest
        let area: f64 = lay.items.iter().map(|i| i.3 * i.4).sum::<f64>().max(0.01);
        let wx = lay.items.iter().map(|i| (i.1 + i.3 / 2.0) * i.3 * i.4).sum::<f64>() / area;
        let cx = 0.5 * (x + lay.w / 2.0) + 0.5 * (x + wx);
        let (sw, sh) = match self.aim_box {
            Some(b) => (b.2, b.3),
            None => (self.ww, self.top()),
        };
        let (dx, dy) = ((cx - tx) / sw.max(1.0), (y + lay.h / 2.0 - ty) / sh.max(1.0));
        (dx * dx + dy * dy).sqrt() * 2.5
    }

    /// Nearest spot to the target where every frame of the layout is clear.
    fn place(&self, lay: &Layout) -> Option<(f64, f64)> {
        let m = self.margin;
        let (mut x0, mut x1) = (m, self.ww - m - lay.w);
        let (mut y0, mut y1) = (m, self.wh - m - lay.h);
        if let Some((bx, by, bw, bh)) = self.bounds {
            x0 = x0.max(bx);
            x1 = x1.min(bx + bw - lay.w);
            y0 = y0.max(by);
            y1 = y1.min(by + bh - lay.h);
        }
        if x1 < x0 - 1e-6 || y1 < y0 - 1e-6 {
            return None;
        }
        let (tx, ty) = self.target(lay.h);
        let step = if self.ww.max(self.wh) > 160.0 { 1.0 } else { 0.5 };
        let mut xs = vec![(tx - lay.w / 2.0).clamp(x0, x1.max(x0))];
        let mut x = x0;
        while x <= x1 + 1e-6 {
            xs.push(x);
            x += step;
        }
        let mut ys = vec![(ty - lay.h / 2.0).clamp(y0, y1.max(y0))];
        let mut y = y0;
        while y <= y1 + 1e-6 {
            ys.push(y);
            y += step;
        }
        let mut cands: Vec<(f64, f64, f64)> = Vec::with_capacity(xs.len() * ys.len());
        for &x in &xs {
            for &y in &ys {
                let dx = x + lay.w / 2.0 - tx;
                let cost = if let Some(sc) = &self.stair {
                    // every frame centre as close as possible to the datum line above the nosings
                    let mut c = 0.0;
                    for &(_, ix, iy, w, h) in &lay.items {
                        let cx = x + ix + w / 2.0;
                        let r = y + iy + h / 2.0 - sc.sy(cx) - self.datum;
                        c += r * r;
                    }
                    c / lay.items.len().max(1) as f64 + dx * dx * 0.04
                } else {
                    let dy = y + lay.h / 2.0 - ty;
                    dx * dx + dy * dy * 1.4
                };
                cands.push((cost, x, y));
            }
        }
        cands.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        cands
            .into_iter()
            .find(|&(_, x, y)| lay.items.iter().all(|&(_, dx, dy, w, h)| self.clear((x + dx, y + dy, w, h))))
            .map(|(_, x, y)| (x, y))
    }
}

fn score(lay: &mut Layout, field: &Field) {
    let (free_w, free_h) = field.free_box();
    let target_aspect = if field.fill { free_w / free_h } else { (free_w / free_h).clamp(1.2, 2.4) };
    let aspect = (lay.w / lay.h.max(0.1)).max(0.01);
    let used: f64 = lay.items.iter().map(|i| i.3 * i.4).sum();
    let empty = 1.0 - used / (lay.w * lay.h).max(0.01);
    let cov = lay.w / free_w.max(1.0);
    let cov_cost = if field.fill {
        // fill the area: cover as much of its width and height as the frames allow
        let ch = lay.h / free_h.max(1.0);
        (1.0 - cov.min(1.0)) * 1.6 + (1.0 - ch.min(1.0)) * 1.2
    } else if let Some(f) = field.furniture {
        // over furniture the classic rule is about two thirds of its width
        let r = lay.w / f.2.max(1.0);
        if r < 0.55 {
            (0.55 - r) * 1.5
        } else if r > 0.9 {
            (r - 0.9) * 2.5
        } else if (0.6..=0.78).contains(&r) {
            -0.1
        } else {
            0.0
        }
    } else if cov < 0.45 {
        (0.45 - cov) * 1.5
    } else if cov > 0.8 {
        (cov - 0.8) * 3.0
    } else if (0.55..=0.7).contains(&cov) {
        -0.08
    } else {
        0.0
    };
    // symmetry: how far the area-weighted centre sits from the box centre
    let (mut cx, mut cy) = (0.0, 0.0);
    for i in &lay.items {
        let a = i.3 * i.4;
        cx += (i.1 + i.3 / 2.0) * a;
        cy += (i.2 + i.4 / 2.0) * a;
    }
    let asym = ((cx / used - lay.w / 2.0).abs() / lay.w * 2.5) + ((cy / used - lay.h / 2.0).abs() / lay.h * 1.2);
    // mirror symmetry: every frame should have a twin of the same size across the centre line
    let mirror = if field.sym > 1.0 {
        let mut miss = 0.0;
        for a in &lay.items {
            let mx = lay.w - (a.1 + a.3);
            let twin = lay.items.iter().any(|b| (b.1 - mx).abs() < 0.6 && (b.2 - a.2).abs() < 0.6 && (b.3 - a.3).abs() < 0.3 && (b.4 - a.4).abs() < 0.3);
            if !twin {
                miss += a.3 * a.4;
            }
        }
        miss / used * 1.5
    } else {
        0.0
    };
    lay.score += (aspect / target_aspect).ln().abs() + empty * 0.9 + cov_cost + asym * field.sym + mirror;
}

/// Orientation variants of the movable frames.
fn orientations(movable: &[&Frame], rotate: bool) -> Vec<(Vec<Piece>, &'static str)> {
    let as_is: Vec<Piece> = movable.iter().map(|f| Piece { id: f.id, w: f.w, h: f.h, turned: false }).collect();
    let mut out = vec![(as_is, "")];
    if rotate {
        let portrait: Vec<Piece> = movable
            .iter()
            .map(|f| if f.w > f.h { Piece { id: f.id, w: f.h, h: f.w, turned: true } } else { Piece { id: f.id, w: f.w, h: f.h, turned: false } })
            .collect();
        let landscape: Vec<Piece> = movable
            .iter()
            .map(|f| if f.h > f.w { Piece { id: f.id, w: f.h, h: f.w, turned: true } } else { Piece { id: f.id, w: f.w, h: f.h, turned: false } })
            .collect();
        if portrait.iter().any(|p| p.turned) {
            out.push((portrait, ", all portrait"));
        }
        if landscape.iter().any(|p| p.turned) {
            out.push((landscape, ", all landscape"));
        }
    }
    out
}

/// All arrangements worth trying, best first.
pub fn candidates(p: &Plan, gap: f64, opts: &FitOptions) -> Vec<Layout> {
    let movable: Vec<&Frame> = p.frames.iter().filter(|f| !f.locked).collect();
    let field = Field::new(p, gap, opts);
    let want = |k: &str| opts.style.is_empty() || opts.style == "best" || opts.style == k;
    let mut out: Vec<Layout> = vec![];
    for (pieces, suffix) in orientations(&movable, opts.rotate) {
        let n = pieces.len();
        let mut local: Vec<Layout> = vec![];
        for r in 1..=n.min(4) {
            if want("rows") {
                local.extend(rows_layout(&pieces, r, gap, false));
            }
            if want("grid") && r > 1 {
                local.extend(rows_layout(&pieces, r, gap, true));
            }
        }
        if want("grid") {
            for c in 1..=n {
                local.extend(exact_grid(&pieces, c, gap));
            }
        }
        if want("cols") {
            for c in 2..=n.min(5) {
                let bins = balance(&pieces, c, |f| f.h, gap);
                if bins.len() == c {
                    local.extend(cols_layout(bins, gap, false));
                }
            }
        }
        if want("anchor") && n >= 3 {
            let mut sorted = pieces.clone();
            sorted.sort_by(|a, b| area(b).partial_cmp(&area(a)).unwrap());
            let anchor = sorted[0];
            let sides = balance(&sorted[1..], 2, |f| f.h, gap);
            if sides.len() == 2 {
                local.extend(cols_layout(vec![sides[0].clone(), vec![anchor], sides[1].clone()], gap, true));
            }
        }
        if want("salon") && n >= 3 {
            let (fw, fh) = field.free_box();
            for t in [1.0, 1.4, (fw / fh).clamp(1.2, 2.4), 2.0] {
                local.extend(grown_salon(&pieces, gap, t));
            }
            let total: f64 = pieces.iter().map(|q| (q.w + gap) * (q.h + gap)).sum();
            for aspect in [1.4, 2.0, 2.8] {
                if let Some(mut l) = salon_layout(&pieces, (total * aspect).sqrt(), gap) {
                    l.score += 0.25;
                    l.name = "a packed salon with even gaps".to_string();
                    local.push(l);
                }
            }
        }
        if let (Some(st), Some(sc), Some(fp)) = (&p.stair, &field.stair, &field.floor) {
            // the generic arrangements, tilted to run with the stairs
            let tilted: Vec<Layout> = local.iter().filter_map(|l| sheared(l, sc.k, gap)).collect();
            local.extend(tilted);
            if want("stairs") {
                let mut orders = vec![pieces.clone()];
                let mut by_area = pieces.clone();
                by_area.sort_by(|a, b| area(b).partial_cmp(&area(a)).unwrap());
                orders.push(middle_out(&by_area));
                for ord in &orders {
                    for fill in [None, Some(0.6), Some(0.75), Some(0.9)] {
                        local.extend(profile_train(fp, sc, ord, gap, field.datum, fill));
                    }
                }
                if st.turns.is_empty() {
                    local.extend(stairs_layout(&pieces, st.rise.atan2(st.run), st.rtl, gap));
                }
            }
            if want("stairs2") || want("stairs") {
                let mut by_area = pieces.clone();
                by_area.sort_by(|a, b| area(b).partial_cmp(&area(a)).unwrap());
                local.extend(staggered_train(fp, sc, &pieces, gap, field.datum));
                local.extend(staggered_train(fp, sc, &middle_out(&by_area), gap, field.datum));
            }
        }
        for mut l in local {
            if let Some(sc) = &field.stair {
                score_stair(&mut l, sc, field.free_box().0, field.fill);
            } else {
                score(&mut l, &field);
            }
            match l.kind {
                "train" => l.score -= 0.3,
                "train2" | "stairs" => l.score -= 0.2,
                "shear" => l.score -= 0.05,
                _ => {}
            }
            if !suffix.is_empty() {
                l.name.push_str(suffix);
                l.score += 0.05;
            }
            out.push(l);
        }
    }
    out.sort_by(|a, b| a.score.partial_cmp(&b.score).unwrap());
    let mut uniq: Vec<Layout> = vec![];
    for l in out {
        let same = uniq.iter().any(|u| {
            (u.w - l.w).abs() < 0.01
                && (u.h - l.h).abs() < 0.01
                && u.items.len() == l.items.len()
                && u.items.iter().zip(l.items.iter()).all(|(a, b)| (a.1 - b.1).abs() < 0.01 && (a.2 - b.2).abs() < 0.01)
        });
        if !same {
            uniq.push(l);
        }
    }
    uniq.truncate(if field.stair.is_some() { 24 } else { 12 });
    uniq
}

/// Run auto fit. `variant` picks the n-th best arrangement (repeated presses).
pub fn run(p: &Plan, variant: usize, opts: &FitOptions) -> FitResult {
    let movable: Vec<&Frame> = p.frames.iter().filter(|f| !f.locked).collect();
    if movable.is_empty() {
        return FitResult {
            moves: vec![],
            unplaced: vec![],
            message: if p.frames.is_empty() {
                "Add some frames first, then press Auto fit.".into()
            } else {
                "Every frame is locked. Unlock the ones Auto fit may move.".into()
            },
            count: 0,
        };
    }
    let pieces: Vec<Piece> = movable.iter().map(|f| Piece { id: f.id, w: f.w, h: f.h, turned: false }).collect();
    let preferred = opts
        .gap
        .unwrap_or_else(|| {
            let g = suggested_gap(&pieces);
            // round metric gaps: 4, 5, 7.5 or 10 cm
            if p.cm {
                match g {
                    x if x < 1.75 => 4.0 / 2.54,
                    x if x < 2.5 => 5.0 / 2.54,
                    x if x < 3.5 => 7.5 / 2.54,
                    _ => 10.0 / 2.54,
                }
            } else {
                g
            }
        })
        .max(0.0);
    let mut gaps = vec![];
    if opts.fill && opts.gap.is_none() {
        // filling an area: spread the frames with a wider gap first (at most 10 cm)
        let wide = (preferred * 1.6).min(4.0);
        if wide > preferred + 0.2 {
            gaps.push(if p.cm { (wide * 2.54 * 2.0).round() / 2.0 / 2.54 } else { (wide * 4.0).round() / 4.0 });
        }
    }
    gaps.push(preferred);
    if opts.gap.is_none() && preferred > 1.0 {
        gaps.push(if p.cm { 2.5 / 2.54 } else { 1.0 });
    }
    for (gi, &gap) in gaps.iter().enumerate() {
        let field = Field::new(p, gap, opts);
        let list = candidates(p, gap, opts);
        let fw = field.free_box().0;
        // every arrangement is placed first, then ranked by how good it looks
        // where it actually lands (zones and limits can push it off its spot)
        let rank = |l: &Layout, xy: (f64, f64)| -> f64 {
            match &field.stair {
                Some(sc) => placed_stair_score(l, xy.0, xy.1, sc, field.datum, fw, field.fill),
                None => l.score + field.displacement(l, xy.0, xy.1),
            }
        };
        let mut ranked: Vec<(f64, Layout, (f64, f64))> = vec![];
        for l in list {
            if let Some(xy) = field.place(&l) {
                ranked.push((rank(&l, xy), l, xy));
            }
        }
        // arrangements grown frame by frame, flowing around keep-out zones
        if opts.style.is_empty() || opts.style == "best" || opts.style == "flow" {
            let mut by_area = pieces.clone();
            by_area.sort_by(|a, b| area(b).partial_cmp(&area(a)).unwrap());
            let (ffw, ffh) = field.free_box();
            let orders = [by_area.clone(), middle_out(&by_area), pieces.clone()];
            for (oi, ord) in orders.iter().enumerate() {
                for t in [1.3, (ffw / ffh).clamp(1.2, 2.4), 2.2] {
                    let name = if p.zones.is_empty() { "a compact cluster grown from the centre" } else { "a cluster that flows around the keep-out zones" };
                    if let Some((mut l, xy)) = flow_layout(&field, ord, gap, t, name) {
                        if field.stair.is_none() {
                            score(&mut l, &field);
                            // a clean grid reads better when it fits as well
                            l.score += if p.zones.is_empty() { 0.15 } else { 0.0 } + oi as f64 * 0.01;
                        }
                        let r = rank(&l, xy);
                        ranked.push((r, l, xy));
                    }
                }
            }
        }
        if !p.problems().is_empty() && (opts.style.is_empty() || opts.style == "best") {
            if let Some(cur) = current_layout(&movable) {
                if cur.w <= 0.8 * p.ww && cur.h <= 0.8 * p.wh {
                    if let Some(xy) = field.place(&cur) {
                        let r = rank(&cur, xy) - 0.25;
                        ranked.push((r, cur, xy));
                    }
                }
            }
        }
        ranked.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        let mut uniq: Vec<(f64, Layout, (f64, f64))> = vec![];
        for r in ranked {
            let same = uniq.iter().any(|u| {
                u.1.items.len() == r.1.items.len()
                    && u.1.items.iter().zip(r.1.items.iter()).all(|(a, b)| a.0 == b.0 && (a.1 + u.2 .0 - b.1 - r.2 .0).abs() < 0.3 && (a.2 + u.2 .1 - b.2 - r.2 .1).abs() < 0.3)
            });
            if !same {
                uniq.push(r);
            }
        }
        uniq.truncate(24);
        if uniq.is_empty() {
            continue;
        }
        // even out the gaps of the leading arrangements first and rank them by how
        // good they are after that (lines along the stairs keep their chosen spacing)
        type Placed = Vec<(u32, f64, f64, f64, f64)>;
        let mut cands: Vec<(f64, usize, Placed, bool)> = vec![];
        for (k, (r, lay, (x, y))) in uniq.iter().enumerate() {
            let placed: Placed = lay.items.iter().map(|&(id, dx, dy, w, h)| (id, x + dx, y + dy, w, h)).collect();
            if k < 8 && !matches!(lay.kind, "train" | "train2" | "stairs") {
                let before = placed_quality(&field, &placed, gap, lay.kind);
                let (v, ev) = even_out(&field, placed, gap, lay.kind);
                let gain = if ev { placed_quality(&field, &v, gap, lay.kind) - before } else { 0.0 };
                cands.push((r + gain, k, v, ev));
            } else {
                cands.push((*r, k, placed, false));
            }
        }
        cands.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        // drop near copies (every frame within 2 cm of where it is in a better one)
        let mut kept: Vec<(f64, usize, Placed, bool)> = vec![];
        for c in cands {
            let near = kept.iter().any(|k| {
                k.2.len() == c.2.len()
                    && c.2.iter().all(|q| k.2.iter().any(|pp| pp.0 == q.0 && (pp.1 - q.1).abs() < 0.8 && (pp.2 - q.2).abs() < 0.8))
            });
            if !near {
                kept.push(c);
            }
        }
        // pressing again should show a different style: after the best one,
        // take the next best of another kind
        let mut order: Vec<usize> = vec![];
        let mut left: Vec<usize> = (0..kept.len()).collect();
        while !left.is_empty() {
            let prev = order.last().map(|&i| uniq[kept[i].1].1.kind);
            let pick = left.iter().position(|&i| Some(uniq[kept[i].1].1.kind) != prev).unwrap_or(0);
            order.push(left.remove(pick));
        }
        let count = order.len();
        let shown = variant % count;
        let (_, k, placed, evened) = &kept[order[shown]];
        let (lay, (x, y)) = (&uniq[*k].1, uniq[*k].2);
        let evened = *evened;
        // metric plans land on whole millimetres, so gaps come out exact
        let snap = |v: f64| if p.cm { (v * 25.4).round() / 25.4 } else { round16(v) };
        let moves: Vec<(u32, f64, f64, f64, f64)> = placed.iter().map(|&(id, x, y, w, h)| (id, snap(x), snap(y), w, h)).collect();
        let cx = x + lay.w / 2.0;
        let cy = y + lay.h / 2.0;
        let over = if field.furniture.is_some() {
            format!(", {} clear above the furniture", len_text(field.furn_clear, p.cm))
        } else {
            String::new()
        };
        let tight = if gi > 0 { " (tightened to fit)" } else { "" };
        let message = format!(
            "Auto fit: {}, {} gaps{tight}{}, centred {} across and {} up{}. {:.0}% of the {} width.{}",
            lay.name,
            len_text(gap, p.cm),
            if evened { ", gaps between neighbours evened out" } else { "" },
            len_text(round16(cx), p.cm),
            len_text(round16(cy), p.cm),
            over,
            lay.w / opts.aim.or(opts.bounds).map(|b| b.2).unwrap_or(p.ww).max(1.0) * 100.0,
            if opts.bounds.is_some() { "area" } else { "wall" },
            if count > 1 { format!(" Press again for another arrangement ({} of {}).", shown + 1, count) } else { String::new() }
        );
        return FitResult { moves, unplaced: vec![], message, count };
    }
    let gap = *gaps.last().unwrap();
    let field = Field::new(p, gap, opts);
    // no arrangement fits as a whole: place frames one by one, keeping whichever
    // order (largest first, or smallest first) places more of them
    let greedy = |largest_first: bool| {
        let mut placed: Vec<Rect> = vec![];
        let mut moves = vec![];
        let mut unplaced = vec![];
        let mut sorted = pieces.clone();
        sorted.sort_by(|a, b| area(b).partial_cmp(&area(a)).unwrap());
        if !largest_first {
            sorted.reverse();
        }
        for f in sorted {
            let mut options = vec![(f.w, f.h)];
            if opts.rotate && (f.w - f.h).abs() > 0.01 {
                options.push((f.h, f.w));
            }
            let mut done = false;
            for (w, h) in options {
                let single = Layout { kind: "single", name: String::new(), items: vec![(f.id, 0.0, 0.0, w, h)], w, h, score: 0.0 };
                let mut fld = Field { ww: field.ww, wh: field.wh, margin: field.margin, obstacles: field.obstacles.clone(), furniture: field.furniture, furn_clear: field.furn_clear, limit: field.limit, floor: field.floor.clone(), datum: field.datum, stair: field.stair.clone(), aim_x: field.aim_x, aim_y: field.aim_y, sym: field.sym, cm: field.cm, bounds: field.bounds, aim_box: field.aim_box, fill: field.fill };
                for r in &placed {
                    fld.obstacles.push((r.0 - gap, r.1 - gap, r.2 + 2.0 * gap, r.3 + 2.0 * gap));
                }
                if let Some((x, y)) = fld.place(&single) {
                    let (x, y) = (round16(x), round16(y));
                    placed.push((x, y, w, h));
                    moves.push((f.id, x, y, w, h));
                    done = true;
                    break;
                }
            }
            if !done {
                unplaced.push(f.id);
            }
        }
        (moves, unplaced)
    };
    let (m1, u1) = greedy(true);
    let (moves, unplaced) = if u1.is_empty() {
        (m1, u1)
    } else {
        let (m2, u2) = greedy(false);
        if m2.len() > m1.len() { (m2, u2) } else { (m1, u1) }
    };
    let (moves, _) = if unplaced.is_empty() {
        let (v, e) = even_out(&field, moves.clone(), gap, "single");
        let snap = |v: f64| if p.cm { (v * 25.4).round() / 25.4 } else { round16(v) };
        (v.into_iter().map(|(id, x, y, w, h)| (id, snap(x), snap(y), w, h)).collect::<Vec<_>>(), e)
    } else {
        (moves, false)
    };
    let message = if unplaced.is_empty() {
        format!("Auto fit: no single arrangement fits around the zones, so each frame was placed in the nearest free space with {} gaps, then the gaps were evened out.", len_text(gap, p.cm))
    } else {
        let names: Vec<String> = unplaced
            .iter()
            .map(|id| p.frames.iter().find(|f| f.id == *id).map(|f| p.lab(f)).unwrap_or_default())
            .collect();
        format!(
            "Auto fit placed {} of {} frames. No free space for: {}. They were left where they were; remove a zone, unlock a frame, allow turning frames or use a bigger wall.",
            moves.len(),
            moves.len() + unplaced.len(),
            names.join(", ")
        )
    };
    FitResult { moves, unplaced, message, count: 1 }
}
