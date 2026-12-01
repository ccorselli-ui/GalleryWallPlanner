//! Prints auto-fit results as ASCII so arrangements can be eyeballed.
use geom::plan::Plan;
use geom::autofit::{run, FitOptions};

fn draw(p: &Plan, moves: &[(u32, f64, f64, f64, f64)]) {
    let (cols, rows) = (96usize, 30usize);
    let sx = cols as f64 / p.ww;
    let sy = rows as f64 / p.wh;
    let mut g = vec![vec!['.'; cols]; rows];
    for (n, &(_, x, y, w, h)) in moves.iter().enumerate() {
        let c = char::from_digit((n + 1) as u32 % 36, 36).unwrap();
        for (r, row) in g.iter_mut().enumerate() {
            for (k, cell) in row.iter_mut().enumerate() {
                let px = (k as f64 + 0.5) / sx;
                let py = p.wh - (r as f64 + 0.5) / sy;
                if px >= x && px <= x + w && py >= y && py <= y + h {
                    *cell = c;
                }
            }
        }
    }
    for r in g {
        println!("{}", r.into_iter().collect::<String>());
    }
}

#[test]
fn show() {
    let mut p = Plan::default_plan();
    for style in ["best", "salon", "grid", "rows", "anchor"] {
        for v in 0..2 {
            let r = run(&p, v, &FitOptions { style: style.into(), gap: None, rotate: false, ..Default::default() });
            println!("== {style} v{v}: {}", r.message);
            draw(&p, &r.moves);
        }
    }
    // a mixed salon set
    p.apply_template("salon");
    let r = run(&p, 0, &FitOptions { style: "salon".into(), gap: None, rotate: false, ..Default::default() });
    println!("== salon set: {}", r.message);
    draw(&p, &r.moves);
    let r = run(&p, 0, &FitOptions { style: "best".into(), gap: None, rotate: true, ..Default::default() });
    println!("== salon set best+rotate: {}", r.message);
    draw(&p, &r.moves);
}

fn draw_stair(p: &Plan, moves: &[(u32, f64, f64, f64, f64)]) {
    let (cols, rows) = (110usize, 34usize);
    let sx = cols as f64 / p.ww;
    let sy = rows as f64 / p.wh;
    let mut g = vec![vec![' '; cols]; rows];
    for k in 0..cols {
        let px = (k as f64 + 0.5) / sx;
        let y = p.stair_y(px).unwrap_or(0.0);
        let r = ((p.wh - y) * sy) as usize;
        let top = r.min(rows - 1);
        for (rr, row) in g.iter_mut().enumerate().skip(top) {
            row[k] = if rr == top { '#' } else { ':' };
        }
        if let Some(ry) = p.rail_y(px) {
            let r = ((p.wh - ry) * sy) as usize;
            if r < rows {
                g[r][k] = '-';
            }
        }
        if p.corners_x().iter().any(|c| (c * sx) as usize == k) {
            for row in g.iter_mut() {
                row[k] = '|';
            }
        }
    }
    for (n, &(_, x, y, w, h)) in moves.iter().enumerate() {
        let c = char::from_digit((n + 1) as u32 % 36, 36).unwrap();
        for (r, row) in g.iter_mut().enumerate() {
            for (k, cell) in row.iter_mut().enumerate() {
                let px = (k as f64 + 0.5) / sx;
                let py = p.wh - (r as f64 + 0.5) / sy;
                if px >= x && px <= x + w && py >= y && py <= y + h {
                    *cell = c;
                }
            }
        }
    }
    for r in g {
        println!("{}", r.into_iter().collect::<String>());
    }
}

#[test]
fn show_stairs() {
    use geom::plan::TurnSeg;
    let c = |v: f64| v / 2.54;
    let mut p = Plan::default_stair();
    p.linear_on = false;
    for v in 0..3 {
        let r = run(&p, v, &FitOptions { style: "best".into(), gap: None, rotate: false, ..Default::default() });
        println!("== stair 5 frames v{v}: {}", r.message);
        draw_stair(&p, &r.moves);
    }
    for _ in 0..5 {
        p.add_frame(c(30.0), c(40.0), 0.0, 0.0);
    }
    let r = run(&p, 0, &FitOptions { style: "best".into(), gap: None, rotate: false, ..Default::default() });
    println!("== stair 10 frames: {}", r.message);
    draw_stair(&p, &r.moves);
    p.stair.as_mut().unwrap().rtl = true;
    let r = run(&p, 0, &FitOptions { style: "best".into(), gap: None, rotate: false, ..Default::default() });
    println!("== stair 10 frames rtl: {}", r.message);
    draw_stair(&p, &r.moves);
    // three walls: right turn, then left turn
    let st = p.stair.as_mut().unwrap();
    st.rtl = false;
    st.steps = 8;
    st.wall1 = c(330.0);
    st.turns = vec![TurnSeg { width: c(300.0), steps: 5, landing: c(90.0), right: true }, TurnSeg { width: c(300.0), steps: 4, landing: c(90.0), right: false }];
    p.ww = c(930.0);
    let r = run(&p, 0, &FitOptions { style: "best".into(), gap: None, rotate: false, ..Default::default() });
    println!("== 3 walls 10 frames: {}", r.message);
    draw_stair(&p, &r.moves);
}

fn draw_z(p: &Plan, moves: &[(u32, f64, f64, f64, f64)]) {
    let (cols, rows) = (96usize, 30usize);
    let sx = cols as f64 / p.ww;
    let sy = rows as f64 / p.wh;
    let mut g = vec![vec!['.'; cols]; rows];
    for (r, row) in g.iter_mut().enumerate() {
        for (k, cell) in row.iter_mut().enumerate() {
            let px = (k as f64 + 0.5) / sx;
            let py = p.wh - (r as f64 + 0.5) / sy;
            for z in &p.zones {
                let (x, y, w, h) = z.keep();
                if px >= x && px <= x + w && py >= y && py <= y + h {
                    *cell = ',';
                }
                if px >= z.x && px <= z.x + z.w && py >= z.y && py <= z.y + z.h {
                    *cell = 'X';
                }
            }
            if p.limit.as_ref().is_some_and(|l| (py - l.h).abs() < 0.5 / sy) {
                *cell = '~';
            }
        }
    }
    for (n, &(_, x, y, w, h)) in moves.iter().enumerate() {
        let c = char::from_digit((n + 1) as u32 % 36, 36).unwrap();
        for (r, row) in g.iter_mut().enumerate() {
            for (k, cell) in row.iter_mut().enumerate() {
                let px = (k as f64 + 0.5) / sx;
                let py = p.wh - (r as f64 + 0.5) / sy;
                if px >= x && px <= x + w && py >= y && py <= y + h {
                    *cell = c;
                }
            }
        }
    }
    for r in g {
        println!("{}", r.into_iter().collect::<String>());
    }
}

#[test]
fn show_zones_and_limit() {
    use geom::plan::{LimitSpec, Zone};
    let c = |v: f64| v / 2.54;
    let mut p = Plan::default_plan();
    p.zones.push(Zone { kind: "No-drill zone".into(), w: c(40.0), h: c(30.0), x: c(100.0), y: c(60.0), clear: c(5.0) });
    for v in 0..3 {
        let r = run(&p, v, &FitOptions { style: "best".into(), gap: None, rotate: false, ..Default::default() });
        println!("== zone in the middle v{v}: {}", r.message);
        assert!(r.unplaced.is_empty());
        draw_z(&p, &r.moves);
    }
    p.zones.push(Zone { kind: "Window".into(), w: c(60.0), h: c(90.0), x: c(10.0), y: c(40.0), clear: c(10.0) });
    p.limit = Some(LimitSpec { h: c(130.0), from_rail: false });
    let r = run(&p, 0, &FitOptions { style: "best".into(), gap: None, rotate: false, ..Default::default() });
    println!("== two zones + limit 130: {}", r.message);
    draw_z(&p, &r.moves);
    for &(_, x, y, w, h) in &r.moves {
        assert!(y + h <= c(130.0) + 0.01, "frame above the limit");
        for z in &p.zones {
            assert!(!geom::plan::overlap((x, y, w, h), z.keep()), "frame inside a keep distance");
        }
    }
}

/// Neighbour gaps of a result: nearest facing frame to the right and above.
fn gaps_of(m: &[(u32, f64, f64, f64, f64)]) -> Vec<f64> {
    let mut v = vec![];
    for (i, a) in m.iter().enumerate() {
        let mut r: Option<f64> = None;
        let mut u: Option<f64> = None;
        for (j, b) in m.iter().enumerate() {
            if i == j {
                continue;
            }
            if (a.2 + a.4).min(b.2 + b.4) - a.2.max(b.2) >= 0.3 * a.4.min(b.4) {
                let g = b.1 - (a.1 + a.3);
                if g > -0.01 && g < 12.0 && r.is_none_or(|x| g < x) {
                    r = Some(g);
                }
            }
            if (a.1 + a.3).min(b.1 + b.3) - a.1.max(b.1) >= 0.3 * a.3.min(b.3) {
                let g = b.2 - (a.2 + a.4);
                if g > -0.01 && g < 12.0 && u.is_none_or(|x| g < x) {
                    u = Some(g);
                }
            }
        }
        v.extend(r);
        v.extend(u);
    }
    v
}

#[test]
fn show_even_gaps() {
    use geom::plan::Zone;
    let c = |v: f64| v / 2.54;
    let mut p = Plan::default_plan();
    p.apply_template("salon");
    for (k, _) in [0, 1, 2].iter().enumerate() {
        let r = run(&p, k, &FitOptions { style: "best".into(), gap: None, rotate: false, ..Default::default() });
        let g = gaps_of(&r.moves);
        let cm: Vec<String> = g.iter().map(|x| format!("{:.1}", x * 2.54)).collect();
        println!("== salon v{k}: {}\n   neighbour gaps (cm): {}", r.message, cm.join(" "));
        draw(&p, &r.moves);
    }
    p.zones.push(Zone { kind: "No-drill zone".into(), w: c(40.0), h: c(30.0), x: c(100.0), y: c(60.0), clear: c(5.0) });
    let r = run(&p, 0, &FitOptions { style: "flow".into(), gap: None, rotate: false, ..Default::default() });
    let g = gaps_of(&r.moves);
    println!("== flow around zone: {}\n   neighbour gaps (cm): {}", r.message, g.iter().map(|x| format!("{:.1}", x * 2.54)).collect::<Vec<_>>().join(" "));
    // no gap may end up below the target gap
    let target = r.message.split(", ").find(|s| s.ends_with("cm gaps")).and_then(|s| s.trim_end_matches(" cm gaps").parse::<f64>().ok()).unwrap_or(0.0);
    assert!(g.iter().all(|x| x * 2.54 >= target - 0.2), "a gap went below the target {target}: {g:?}");
}
