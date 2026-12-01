//! Fill areas, staircase segments and hook positions, driven through the
//! same command interface the page uses.
use geom::plan::Plan;
use geom::{handle, Out};

fn plan(cmd: &str) -> Out {
    Out(handle("plan", cmd))
}
fn ok(o: &Out) -> bool {
    o.get("lp-fit").contains("Layout checks passed")
}
fn msg(o: &Out) -> String {
    let s = o.get("lp-status");
    let a = s.find("lp-msg\">").map(|i| i + 8).unwrap_or(0);
    let b = s[a..].find("</p>").map(|i| a + i).unwrap_or(s.len());
    s[a..b].to_string()
}
/// The current wall, read back from an exported project file.
fn current() -> Plan {
    let o = plan("cmd=file");
    let d = o.get("!download");
    let json = &d[d.find('\x1d').expect("download payload") + 1..];
    let start = json.find("\"walls\":[").map(|i| i + 9).unwrap_or(0);
    // a project holds its walls in a list; the first one is the active wall here
    Plan::from_json(&json[start..]).or_else(|| Plan::from_json(json)).expect("project parses")
}
fn inside(p: &Plan, area: u32) -> bool {
    let a = p.areas.iter().find(|a| a.id == area).unwrap();
    p.frames.iter().filter(|f| f.area == area).all(|f| a.holds(f))
}

#[test]
fn area_fit_fills_its_box_and_lock_keeps_it() {
    plan("cmd=init");
    plan("cmd=selall");
    let o = plan("cmd=addarea");
    assert!(msg(&o).contains("Area 1 added around"), "{}", msg(&o));
    // a box on the left of the wall (cm)
    for (k, v) in [("x", "10"), ("y", "60"), ("w", "120"), ("h", "70")] {
        plan(&format!("cmd=area\narg=1\nname={k}\nvalue={v}"));
    }
    let o = plan("cmd=areafit\narg=1");
    println!("area: {}", msg(&o));
    assert!(msg(&o).contains("of the area width"), "{}", msg(&o));
    assert!(ok(&o), "{}", o.get("lp-fit"));
    let p = current();
    let members = p.frames.iter().filter(|f| f.area == 1).count();
    assert!(members > 1);
    assert!(inside(&p, 1), "every frame of the area stays inside it");
    // fill: the group covers most of the area's width
    let l = p.frames.iter().map(|f| f.x).fold(f64::MAX, f64::min);
    let r = p.frames.iter().map(|f| f.x + f.w).fold(f64::MIN, f64::max);
    assert!((r - l) > 0.6 * 120.0 / 2.54, "group width {} of area {}", r - l, 120.0 / 2.54);

    // pressing Fit again gives another arrangement, still inside
    let o2 = plan("cmd=areafit\narg=1");
    assert_ne!(o.get("lp-canvas"), o2.get("lp-canvas"));
    assert!(inside(&current(), 1));

    // lock: frames stay put, Fit refuses, main Auto fit leaves them alone
    plan("cmd=arealock\narg=1");
    let before: Vec<(f64, f64)> = current().frames.iter().map(|f| (f.x, f.y)).collect();
    let o = plan("cmd=areafit\narg=1");
    assert!(msg(&o).contains("locked"), "{}", msg(&o));
    let o = plan("cmd=autofit");
    assert!(msg(&o).contains("Every frame belongs to a fill area"), "{}", msg(&o));
    // a new frame outside any area is placed around the locked ones
    plan("cmd=addcustom\nw=30\nh=40\nn=1");
    let o = plan("cmd=autofit");
    println!("rest: {}", msg(&o));
    assert!(ok(&o), "{}", o.get("lp-fit"));
    let p = current();
    let after: Vec<(f64, f64)> = p.frames.iter().filter(|f| f.area == 1).map(|f| (f.x, f.y)).collect();
    assert_eq!(before, after, "a locked area's frames never move");
    assert!(p.areas[0].locked && p.frames.iter().filter(|f| f.area == 1).all(|f| p.held(f) && !f.locked), "the area holds its frames; their own locks are untouched");

    // unlock and remove: frames are free again
    plan("cmd=arealock\narg=1");
    plan("cmd=delarea\narg=1");
    let p = current();
    assert!(p.areas.is_empty());
    assert!(p.frames.iter().all(|f| f.area == 0 && !f.locked));
}

#[test]
fn stair_segments_start_from_the_top_and_fit_each_segment() {
    plan("cmd=init\nscene=stair");
    let o = plan("cmd=segments\nstart=top\nn=2");
    println!("segments: {}", msg(&o));
    assert!(msg(&o).contains("2 segments from the top"), "{}", msg(&o));
    let p = current();
    assert_eq!(p.areas.len(), 2);
    // the default stair climbs left to right, so the top is on the right: segment 1 is there
    assert!(p.areas[0].x > p.areas[1].x, "segment 1 starts at the top of the flight");
    assert!(p.frames.iter().all(|f| f.area != 0), "every frame is shared out");
    assert!(p.areas.iter().all(|a| p.frames.iter().any(|f| f.area == a.id)), "no empty segment");
    // every frame shows which segment it belongs to: a coloured tag on the drawing and in its label
    let c = o.get("lp-canvas");
    let n1 = p.frames.iter().filter(|f| f.area == 1).count();
    let n2 = p.frames.iter().filter(|f| f.area == 2).count();
    assert_eq!(c.matches("<span class=\"fra\">S1</span>").count(), n1, "segment 1 tags");
    assert_eq!(c.matches("<span class=\"fra\">S2</span>").count(), n2, "segment 2 tags");
    assert_eq!(c.matches(", in Segment 1").count(), n1);

    let o = plan("cmd=areafitall");
    println!("fit all: {}", msg(&o));
    assert!(ok(&o), "{}", o.get("lp-fit"));
    let p = current();
    assert!(inside(&p, 1) && inside(&p, 2));

    // lock segment 1, refit all: only segment 2 moves
    plan("cmd=arealock\narg=1");
    let s1: Vec<(f64, f64)> = current().frames.iter().filter(|f| f.area == 1).map(|f| (f.x, f.y)).collect();
    plan("cmd=area\narg=2\nname=style\nvalue=stairs");
    let o = plan("cmd=areafitall");
    assert!(ok(&o), "{}", o.get("lp-fit"));
    let s1b: Vec<(f64, f64)> = current().frames.iter().filter(|f| f.area == 1).map(|f| (f.x, f.y)).collect();
    assert_eq!(s1, s1b);
    assert!(inside(&current(), 2));
}

#[test]
fn hooks_are_one_centred_or_a_mirrored_pair() {
    plan("cmd=init");
    plan("cmd=hooks\narg=2");
    let p = current();
    let f = p.frames.iter().find(|f| Some(f.id) == p.sel).unwrap();
    assert_eq!(f.hooks, 2);
    assert!(f.drop > 0.0 && f.inset > 0.0 && f.inset < f.w / 2.0, "sensible defaults");
    let m = p.marks(f);
    assert_eq!(m.len(), 2);
    assert!((m[0].1 - m[1].1).abs() < 1e-9, "both hooks at the same height");
    assert!(((m[0].0 - f.x) - (f.x + f.w - m[1].0)).abs() < 1e-9, "mirrored about the centre");
    let o = plan("cmd=copy");
    let text = o.get("!copy");
    assert!(text.contains("left hook") && text.contains("right hook"), "{text}");

    plan("cmd=field\nname=inset\nvalue=4");
    plan("cmd=field\nname=drop\nvalue=6");
    let p = current();
    let f = p.frames.iter().find(|f| Some(f.id) == p.sel).unwrap();
    assert!((f.inset - 4.0 / 2.54).abs() < 0.01 && (f.drop - 6.0 / 2.54).abs() < 0.01);

    let o = plan("cmd=hooks\narg=1");
    let p = current();
    let f = p.frames.iter().find(|f| Some(f.id) == p.sel).unwrap();
    let m = p.marks(f);
    assert_eq!(m.len(), 1);
    assert!((m[0].0 - (f.x + f.w / 2.0)).abs() < 1e-9, "one hook is centred");
    assert!(o.get("lp-sel").contains("Down from frame top"));
    assert!(!o.get("lp-sel").contains("Hardware model"));
}

#[test]
fn old_project_files_keep_their_hooks() {
    let old = r#"{"wall":{"width_mm":2400,"height_mm":1500},"frames":[
        {"label":"a","width_mm":300,"height_mm":400,"left_mm":100,"bottom_mm":900,"hardware":"wire","drop_mm":50},
        {"label":"b","width_mm":500,"height_mm":400,"left_mm":600,"bottom_mm":900,"hardware":"dring","drop_mm":60,"inset_mm":50},
        {"label":"c","width_mm":300,"height_mm":400,"left_mm":1200,"bottom_mm":900,"hardware":"edge"}]}"#;
    let p = Plan::from_json(old).expect("old file parses");
    let hooks: Vec<u8> = p.frames.iter().map(|f| f.hooks).collect();
    assert_eq!(hooks, vec![1, 2, 0]);
}

#[test]
fn segment_locks_stay_separate_from_frame_locks() {
    plan("cmd=init\nscene=stair");
    plan("cmd=segments\nstart=bottom\nn=2");
    plan("cmd=areafitall");
    // one frame of segment 1 is locked on its own before the segment is locked
    let p = current();
    let own = p.frames.iter().find(|f| f.area == 1).unwrap().id;
    plan(&format!("cmd=sel\narg={own}"));
    plan("cmd=lock");
    plan("cmd=arealock\narg=1");
    let seg1: Vec<(u32, f64, f64)> = current().frames.iter().filter(|f| f.area == 1).map(|f| (f.id, f.x, f.y)).collect();

    // L on a frame in a locked segment does not free it
    let other = seg1.iter().find(|s| s.0 != own).unwrap().0;
    plan(&format!("cmd=sel\narg={other}"));
    plan("cmd=lock");
    let o = plan("cmd=lock");
    assert!(msg(&o).contains("Segment 1 still holds it"), "{}", msg(&o));
    for cmd in ["cmd=key\narg=ArrowRight\nshift=1", "cmd=rotate", "cmd=al_l"] {
        plan(cmd);
    }
    // dragging it is refused too
    let o = plan(&format!("cmd=down\narg={other}\nx=100\ny=100"));
    assert!(msg(&o).contains("held by the locked Segment 1"), "{}", msg(&o));
    plan("cmd=up");

    // splitting again would throw the finished segment away: refused
    let o = plan("cmd=segments\nstart=top\nn=3");
    assert!(msg(&o).contains("Segment 1 is locked"), "{}", msg(&o));
    // fitting everything, placing along the stairs, sharing out: segment 1 stays
    plan("cmd=areafitall");
    plan("cmd=autofit");
    plan("cmd=sharearea");
    plan("cmd=linear\ndatum=140\nspacing=48\noffset=100");
    let p = current();
    let now: Vec<(u32, f64, f64)> = p.frames.iter().filter(|f| f.area == 1).map(|f| (f.id, f.x, f.y)).collect();
    assert_eq!(seg1, now, "a locked segment never moves");

    // unlocking the segment keeps the frame's own lock, frees the rest
    plan("cmd=arealock\narg=1");
    let p = current();
    for f in p.frames.iter().filter(|f| f.area == 1) {
        assert_eq!(p.held(f), f.id == own, "frame {} held after unlock", f.id);
    }
    // the split works again once nothing is locked... except the frame's own lock, which is not a segment
    let o = plan("cmd=segments\nstart=top\nn=3");
    assert!(msg(&o).contains("3 segments from the top"), "{}", msg(&o));
    assert!(current().frames.iter().any(|f| f.id == own && f.locked));
}

#[test]
fn projects_from_the_first_area_version_unlock_cleanly() {
    // the first version also locked the frames of a locked area
    let old = r#"{"wall":{"width_mm":2400,"height_mm":1500},"frames":[
        {"label":"a","width_mm":300,"height_mm":400,"left_mm":100,"bottom_mm":900,"locked":true,"area":1},
        {"label":"b","width_mm":300,"height_mm":400,"left_mm":600,"bottom_mm":900,"locked":true}],
        "areas":[{"id":1,"name":"Area 1","width_mm":1000,"height_mm":800,"left_mm":0,"bottom_mm":700,"locked":true,"style":"best"}]}"#;
    let p = Plan::from_json(old).expect("parses");
    assert!(!p.frames[0].locked && p.held(&p.frames[0]), "held by its area only");
    assert!(p.frames[1].locked, "a frame outside any area keeps its own lock");
}

/// Two frames overlap (touching edges do not count).
fn clash(a: &geom::plan::Frame, b: &geom::plan::Frame) -> bool {
    a.x < b.x + b.w - 1e-6 && b.x < a.x + a.w - 1e-6 && a.y < b.y + b.h - 1e-6 && b.y < a.y + a.h - 1e-6
}

#[test]
fn segments_keep_a_distance_from_their_edges() {
    plan("cmd=init\nscene=stair\nunit=cm");
    let o = plan("cmd=segments\nstart=bottom\nn=2\nedges=keep\nedge=10");
    assert!(msg(&o).contains("2 segments"), "{}", msg(&o));
    let p = current();
    let d = 10.0 / 2.54;
    assert!(p.areas.iter().all(|a| !a.overlap && (a.edge - d).abs() < 0.01), "every segment keeps the distance");
    let o = plan("cmd=areafitall");
    println!("keep: {}", msg(&o));
    let p = current();
    for a in &p.areas {
        for f in p.frames.iter().filter(|f| f.area == a.id) {
            assert!(f.x >= a.x + d - 0.05 && f.x + f.w <= a.x + a.w - d + 0.05, "{} keeps {d} in from its sides: frame at {}..{}, area {}..{}", a.name, f.x, f.x + f.w, a.x, a.x + a.w);
        }
    }
    // one segment can be changed on its own, and the setting survives the project file
    plan("cmd=area\narg=2\nname=edges\nvalue=overlap");
    plan("cmd=area\narg=2\nname=edge\nvalue=15");
    let p = current();
    assert!(p.areas[1].overlap && (p.areas[1].edge - 15.0 / 2.54).abs() < 0.01);
    assert!(!p.areas[0].overlap);
    // clearing the field means exactly the segment
    plan("cmd=area\narg=2\nname=edge\nvalue=");
    assert_eq!(current().areas[1].edge, 0.0);
}

#[test]
fn overlapping_segments_avoid_the_frames_of_their_neighbours() {
    plan("cmd=init\nscene=stair\nunit=cm");
    plan("cmd=segments\nstart=bottom\nn=3\nedges=overlap\nedge=20");
    let o = plan("cmd=areafitall");
    println!("overlap: {}", msg(&o));
    let p = current();
    let d = 20.0 / 2.54;
    assert!(p.areas.iter().all(|a| a.overlap && (a.edge - d).abs() < 0.01));
    for a in &p.areas {
        assert!(inside(&p, a.id), "{} stays within its overlap", a.name);
    }
    // frames of different segments never collide, even where the segments overlap
    for (i, f) in p.frames.iter().enumerate() {
        for g in &p.frames[i + 1..] {
            assert!(!clash(f, g), "frames {} (segment {}) and {} (segment {}) overlap", f.id, f.area, g.id, g.area);
        }
    }
    // refitting the middle segment keeps clear of both placed neighbours
    for _ in 0..3 {
        plan("cmd=areafit\narg=2");
        let p = current();
        for f in p.frames.iter().filter(|f| f.area == 2) {
            assert!(p.frames.iter().filter(|g| g.area != 2).all(|g| !clash(f, g)), "segment 2 frame {} hits a neighbour", f.id);
        }
    }
}

/// Wall inches to the drawing's coordinates, as the page sends a pointer.
fn at(p: &Plan, x: f64, y: f64) -> String {
    let pl = geom::svg::Plot::new(p.ww, p.wh, p.view_w, p.view_h, p.cm, true);
    format!("x={}\ny={}", pl.lx + x * pl.s(), pl.ph - y * pl.s())
}
/// Drag area `id` by handle `h` from `from` to `to` (wall inches).
fn drag_handle(id: u32, h: &str, from: (f64, f64), to: (f64, f64), alt: bool) -> Out {
    let p = current();
    plan(&format!("cmd=adown\narg={id}\nh={h}\n{}", at(&p, from.0, from.1)));
    plan(&format!("cmd=move\nalt={}\n{}", if alt { 1 } else { 0 }, at(&p, to.0, to.1)));
    plan("cmd=up")
}

#[test]
fn areas_resize_by_their_handles_and_neighbours_follow() {
    plan("cmd=init\nscene=stair");
    plan("cmd=snap\nvalue=0");
    plan("cmd=segments\nstart=bottom\nn=2");
    let p0 = current();
    let (a1, a2) = (p0.areas[0].clone(), p0.areas[1].clone());
    assert!((a1.x + a1.w - a2.x).abs() < 0.05, "split segments touch");
    let frames0: Vec<(f64, f64)> = p0.frames.iter().map(|f| (f.x, f.y)).collect();
    // every unlocked area has eight handles
    let c = plan("cmd=sel").get("lp-canvas");
    assert_eq!(c.matches("class=\"ah ").count(), 16, "8 handles on each of 2 areas");

    // drag the shared edge 10 in to the right: segment 2 gives way
    let edge = a1.x + a1.w;
    let o = drag_handle(1, "e", (edge, a1.y + a1.h / 2.0), (edge + 10.0, a1.y + a1.h / 2.0), false);
    assert!(msg(&o).contains("Segment 1 resized"), "{}", msg(&o));
    let p = current();
    assert!((p.areas[0].w - (a1.w + 10.0)).abs() < 0.01, "segment 1 is wider: {}", p.areas[0].w);
    assert!((p.areas[1].x - (a2.x + 10.0)).abs() < 0.01, "segment 2 starts where segment 1 ends");
    assert!((p.areas[1].x + p.areas[1].w - (a2.x + a2.w)).abs() < 0.01, "segment 2 keeps its far edge");
    assert_eq!(frames0, p.frames.iter().map(|f| (f.x, f.y)).collect::<Vec<_>>(), "resizing never moves frames");

    // undo puts both back in one step
    plan("cmd=undo");
    let p = current();
    assert!((p.areas[0].w - a1.w).abs() < 0.01 && (p.areas[1].x - a2.x).abs() < 0.01);

    // Alt: only this area changes, so the two overlap
    drag_handle(1, "e", (edge, 50.0), (edge + 10.0, 50.0), true);
    let p = current();
    assert!((p.areas[0].w - (a1.w + 10.0)).abs() < 0.01);
    assert!((p.areas[1].x - a2.x).abs() < 0.01, "with Alt the neighbour stays");
    plan("cmd=undo");

    // a neighbour is never squeezed below the smallest size
    drag_handle(1, "e", (edge, 50.0), (a2.x + a2.w + 50.0, 50.0), false);
    let p = current();
    assert!(p.areas[1].w >= 4.0 - 1e-9, "segment 2 keeps at least 4 in: {}", p.areas[1].w);
    assert!((p.areas[1].x + p.areas[1].w - (a2.x + a2.w)).abs() < 0.01);
    plan("cmd=undo");

    // a corner moves two edges; the area never turns inside out
    let o = drag_handle(2, "sw", (a2.x, a2.y), (a2.x + a2.w + 30.0, a2.y + 20.0), true);
    assert!(msg(&o).contains("resized"), "{}", msg(&o));
    let p = current();
    assert!(p.areas[1].w >= 4.0 - 1e-9 && p.areas[1].h > 0.0);
    assert!((p.areas[1].y - (a2.y + 20.0)).abs() < 0.01, "bottom edge followed the pointer");
    plan("cmd=undo");

    // a locked area cannot be resized and shows no handles
    plan("cmd=arealock\narg=1");
    let p = current();
    let o = plan(&format!("cmd=adown\narg=1\nh=e\n{}", at(&p, edge, 50.0)));
    assert!(msg(&o).contains("Unlock it to resize it"), "{}", msg(&o));
    plan("cmd=up");
    let c = plan("cmd=sel").get("lp-canvas");
    assert_eq!(c.matches("class=\"ah ").count(), 8, "only the unlocked area has handles");
    // ...and a locked neighbour does not follow
    drag_handle(2, "w", (a2.x, 50.0), (a2.x - 10.0, 50.0), false);
    let p = current();
    assert!((p.areas[0].w - a1.w).abs() < 0.01, "locked segment 1 kept its size");
    assert!((p.areas[1].x - (a2.x - 10.0)).abs() < 0.01);
}

/// Side-by-side areas across a plain wall, each `keep` cm from its edges, with
/// `extra` more 30 x 40 cm frames shared out over them.
fn side_by_side(n: u32, keep: &str, extra: usize) {
    plan("cmd=init\nscene=plan");
    plan("cmd=newplan\nsure=1");
    for _ in 0..extra {
        plan("cmd=addcustom\nw=30\nh=40\nn=1");
    }
    plan("cmd=selnone");
    let p = current();
    let w = p.ww / n as f64;
    for k in 0..n {
        plan("cmd=addarea");
        let id = k + 1;
        for (name, v) in [("x", k as f64 * w), ("y", p.wh * 0.25), ("w", w), ("h", p.wh * 0.5)] {
            plan(&format!("cmd=area\narg={id}\nname={name}\nvalue={}", v * if p.cm { 2.54 } else { 1.0 }));
        }
        plan(&format!("cmd=area\narg={id}\nname=edge\nvalue={keep}"));
    }
    plan("cmd=sharearea");
}

#[test]
fn fit_all_moves_frames_to_areas_with_room_and_never_stacks_them() {
    // four narrow areas: Area 3 cannot take both of its frames side by side
    side_by_side(4, "10", 0);
    let o = plan("cmd=areafitall");
    let m = msg(&o);
    assert!(m.contains("moved to"), "{m}");
    assert!(ok(&o), "{m} / {}", o.get("lp-fit"));
    let p = current();
    for a in &p.areas {
        assert!(inside(&p, a.id), "{} keeps its frames inside: {m}", a.name);
    }

    // too many frames for the areas: the ones left over are set aside on free
    // wall space and named, never left on top of a placed frame
    for (n, keep, extra) in [(2, "0", 4), (1, "10", 4), (3, "10", 4)] {
        side_by_side(n, keep, extra);
        let o = plan("cmd=areafitall");
        let m = msg(&o);
        assert!(m.contains("not fit in any area and w"), "{n} areas: {m}");
        let p = current();
        for (i, f) in p.frames.iter().enumerate() {
            for g in &p.frames[i + 1..] {
                assert!(!clash(f, g), "{n} areas: frames {} and {} overlap: {m}", f.id, g.id);
            }
        }
    }
}

#[test]
fn fitting_an_area_that_is_too_small_names_the_frames_and_sets_them_aside() {
    side_by_side(4, "10", 0);
    let o = plan("cmd=areafit\narg=3");
    let m = msg(&o);
    assert!(m.starts_with("Area 3 is too small for its frames"), "{m}");
    assert!(m.contains("set aside"), "{m}");
    // the frame set aside sits clear of every other frame (frames of other
    // areas that are still waiting for their own Fit may overlap each other)
    let p = current();
    let a = p.areas.iter().find(|a| a.id == 3).unwrap();
    let aside: Vec<_> = p.frames.iter().filter(|f| f.area == 3 && !a.holds(f)).collect();
    assert_eq!(aside.len(), 1, "{m}");
    for g in p.frames.iter().filter(|g| g.id != aside[0].id) {
        assert!(!clash(aside[0], g), "set-aside frame {} overlaps {}: {m}", aside[0].id, g.id);
    }
}
