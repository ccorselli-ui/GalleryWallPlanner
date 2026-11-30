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
    assert!(p.areas[0].locked && p.frames.iter().filter(|f| f.area == 1).all(|f| f.locked));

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
