//! The printable hanging guide behind "Prepare to hang".
use geom::{handle, Out};

fn plan(cmd: &str) -> Out {
    Out(handle("plan", cmd))
}
fn msg(o: &Out) -> String {
    let s = o.get("lp-status");
    let a = s.find("lp-msg\">").map(|i| i + 8).unwrap_or(0);
    let b = s[a..].find("</p>").map(|i| a + i).unwrap_or(s.len());
    s[a..b].to_string()
}
fn guide() -> String {
    plan("cmd=prepare").get("!print").to_string()
}

#[test]
fn guide_has_a_card_per_frame_with_its_marks_and_checks() {
    plan("cmd=init\nscene=plan");
    let g = guide();
    let frames = plan("cmd=file").get("!download").matches("\"width_mm\"").count() - 1; // minus the wall
    let n = g.matches("class=\"card\"").count();
    assert!(n > 1, "one card per frame");
    assert_eq!(n, frames);
    for part in ["Hanging guide", "What you need", "Before you start", "Hanging order", "Frame by frame", "Check once it hangs", "Hung and level", "<svg"] {
        assert!(g.contains(part), "missing {part}");
    }
    // the hanging order names every frame once
    let order = g.split("<p class=\"order\">").nth(1).and_then(|s| s.split("</p>").next()).unwrap();
    assert_eq!(order.split(" → ").count(), n, "{order}");
    // no stair column on a plain wall
    assert!(!g.contains("Above step"));
}

#[test]
fn frames_without_hooks_are_flagged_and_explained() {
    plan("cmd=init\nscene=plan");
    plan("cmd=sel\narg=1");
    plan("cmd=hooks\narg=0");
    let g = guide();
    assert!(g.contains("Not final yet"), "warning box");
    assert!(g.contains("No hook entered yet"), "card explains how to measure the hook");
}

#[test]
fn a_pair_of_hooks_gives_its_spacing_and_shared_heights_make_level_lines() {
    // the sample wall: frames with their tops in line and no hooks yet
    plan("cmd=init\nscene=plan");
    plan("cmd=sel\narg=1");
    plan("cmd=hooks\narg=2");
    let g = guide();
    assert!(g.contains("Two hooks"), "pair described");
    assert!(g.contains(" apart"), "pair spacing given");
    assert!(!g.contains("Draw the shared level lines"), "one hooked frame shares no line");
    // two frames of the same size with their tops in line: one level line
    for id in [2, 3] {
        plan(&format!("cmd=sel\narg={id}"));
        plan("cmd=hooks\narg=1");
    }
    let g = guide();
    assert!(g.contains("Draw the shared level lines"), "same-height hooks share a level line");
}

#[test]
fn staircase_guide_gives_heights_above_the_steps() {
    plan("cmd=init\nscene=stair");
    let g = guide();
    assert!(g.contains("Above step"));
    assert!(g.contains("On the stairs"));
    assert!(g.contains("<polygon"), "the stairs are drawn");
}

/// (left, width) of every frame in cm, read from the project file.
fn frames_cm() -> Vec<(f64, f64)> {
    let d = plan("cmd=file").get("!download").to_string();
    let f = d.split("\"frames\":[").nth(1).unwrap().split("],\"zones\"").next().unwrap().to_string();
    let num = |s: &str, k: &str| s.split(&format!("\"{k}\":")).nth(1).and_then(|t| t.split([',', '}']).next()).and_then(|t| t.parse::<f64>().ok()).unwrap();
    f.split("},{").map(|fr| (num(fr, "left_mm") / 10.0, num(fr, "width_mm") / 10.0)).collect()
}

#[test]
fn a_stair_turning_left_is_measured_from_the_bottom_right_of_each_wall() {
    plan("cmd=init\nscene=stair");
    // two walls: 250 cm, then a left turn onto a 300 cm wall
    let o = plan("cmd=stair\nrise=18\nrun=28\nsteps=6\ndir=ltr\nland=30\nnw=2\nw1=250\nw2=300\nn2=6\nl2=90\nt2=left\nk2=landing");
    assert!(msg(&o).contains("bottom-right"), "{}", msg(&o));
    plan("cmd=linear\ndatum=140\nspacing=110\noffset=40");
    let sheet = plan("cmd=sheet").get("!print").to_string();
    assert!(sheet.contains("Measuring corner: bottom-right of each wall"), "corner named");
    assert!(sheet.contains("<th>Wall</th>"), "wall column on a turning stair");
    // the bottom ruler counts from the right end of each wall
    let canvas = plan("cmd=resize\npxw=1100\npxh=800").get("lp-canvas").to_string();
    let rl = canvas.split("class=\"rl\"").nth(1).unwrap_or("").to_string();
    assert!(rl.contains("text-anchor=\"end\""), "ruler numbers read from the right");
    assert!(!sheet.contains("lp-stage") && !sheet.contains("class=\"bar\""), "no app canvas, no template bars");

    // every mark: across = right end of its own wall minus the nail's x
    let text = plan("cmd=download").get("!download").to_string();
    let rows: Vec<Vec<String>> = text.lines().skip(4).map(|l| l.split('\t').map(String::from).collect()).filter(|r: &Vec<String>| r.len() >= 6).collect();
    let mut frames = frames_cm();
    frames.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    assert_eq!(rows.len(), frames.len(), "{text}");
    let mut walls = std::collections::BTreeSet::new();
    for (row, (left, w)) in rows.iter().zip(frames.iter()) {
        let x = left + w / 2.0; // one centred hook
        let (wall, end) = if x < 250.0 { (1, 250.0) } else { (2, 550.0) };
        walls.insert(wall);
        assert_eq!(row[3], wall.to_string(), "{row:?}");
        let across: f64 = row[4].trim_end_matches(" cm").parse().unwrap();
        assert!((across - (end - x)).abs() < 0.11, "frame at {x}: across {across}, expected {}", end - x);
    }
    assert!(walls.len() == 2, "frames on both walls: {walls:?}");
}

#[test]
fn a_stair_turning_right_is_measured_from_the_bottom_left() {
    plan("cmd=init\nscene=stair");
    plan("cmd=stair\nrise=18\nrun=28\nsteps=6\ndir=ltr\nland=30\nnw=2\nw1=250\nw2=300\nn2=6\nl2=90\nt2=left\nk2=landing");
    let o = plan("cmd=stair\nrise=18\nrun=28\nsteps=6\ndir=ltr\nland=30\nnw=2\nw1=250\nw2=300\nn2=6\nl2=90\nt2=right\nk2=landing");
    assert!(msg(&o).contains("bottom-left"), "{}", msg(&o));
    assert!(plan("cmd=sheet").get("!print").contains("Measuring corner: bottom-left of each wall"));
    let canvas = plan("cmd=resize\npxw=1100\npxh=800").get("lp-canvas").to_string();
    let rl = canvas.split("class=\"rl\"").nth(1).unwrap_or("").to_string();
    assert!(!rl.contains("text-anchor=\"end\""), "ruler numbers read from the left again");
}
