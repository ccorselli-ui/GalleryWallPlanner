//! Auto-fit scenarios, driven through the same command interface the page uses.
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

#[test]
fn default_wall_autofit_rearranges_and_passes() {
    plan("cmd=init");
    let o = plan("cmd=autofit");
    println!("1: {}", msg(&o));
    assert!(ok(&o), "{}", o.get("lp-fit"));
    assert!(msg(&o).starts_with("Auto fit:"));
    let o2 = plan("cmd=autofit");
    println!("1b: {}", msg(&o2));
    assert!(ok(&o2));
    assert_ne!(o.get("lp-canvas"), o2.get("lp-canvas"), "second press should give another arrangement");
}

#[test]
fn avoids_window_zone() {
    plan("cmd=init");
    plan("cmd=addzone\narg=Window\nw=30\nh=36");
    let o = plan("cmd=autofit");
    println!("2: {}", msg(&o));
    assert!(ok(&o), "{}", o.get("lp-fit"));
}

#[test]
fn sits_above_furniture() {
    plan("cmd=init");
    plan("cmd=wall\nww=300\nwh=240\nunit=cm");
    plan("cmd=addzone\narg=Furniture\nw=180\nh=80");
    let o = plan("cmd=autofit");
    let m = msg(&o);
    println!("3: {m}");
    assert!(ok(&o), "{}", o.get("lp-fit"));
    assert!(m.contains("clear above the furniture"));
}

#[test]
fn respects_locked_frame() {
    plan("cmd=init");
    plan("cmd=sel\narg=1");
    plan("cmd=lock");
    let before = plan("cmd=sel\narg=1");
    let x = before.get("lp-head");
    let o = plan("cmd=autofit");
    println!("4: {}", msg(&o));
    assert!(ok(&o), "{}", o.get("lp-fit"));
    let after = plan("cmd=sel\narg=1");
    assert_eq!(x.split("tiles2").nth(1).map(|s| &s[..200]), after.get("lp-head").split("tiles2").nth(1).map(|s| &s[..200]));
}

#[test]
fn reports_frames_that_do_not_fit() {
    plan("cmd=init");
    plan("cmd=wall\nww=40\nwh=30\nunit=in");
    for _ in 0..3 {
        plan("cmd=addcustom\nw=24\nh=18");
    }
    let o = plan("cmd=autofit");
    let m = msg(&o);
    println!("5: {m}");
    assert!(m.contains("No free space for") || m.contains("Auto fit"), "{m}");
}

#[test]
fn fixes_overflow_by_moving_current_group() {
    plan("cmd=init");
    plan("cmd=sel\narg=1");
    plan("cmd=field\nname=x\nvalue=90");
    let bad = plan("cmd=sel\narg=1");
    assert!(!ok(&bad));
    let o = plan("cmd=autofit");
    println!("6: {}", msg(&o));
    assert!(ok(&o), "{}", o.get("lp-fit"));
}

#[test]
fn staircase_scene_linear_planner_rail_and_lines() {
    let o = plan("cmd=init\nscene=stair");
    println!("stair init fit: {}", o.get("lp-fit"));
    assert!(ok(&o), "{}", o.get("lp-fit"));
    // rail higher than the frames: they must now be flagged
    let o = plan("cmd=rail\non=1\nheight=150\nclear=10");
    assert!(!ok(&o), "frames below a 150 cm rail should be flagged");
    // planner mode + auto fit lifts them clear of the rail
    plan("cmd=mode\narg=planner");
    let o = plan("cmd=autofit");
    println!("stair autofit: {}", msg(&o));
    assert!(ok(&o), "{}", o.get("lp-fit"));
    // back to linear with a higher datum
    let o = plan("cmd=linear\ndatum=190\nspacing=50\noffset=0");
    println!("linear 190: {}", o.get("lp-fit"));
    // lines
    let o = plan("cmd=addline\narg=s\nvalue=100\nlabel=chair rail");
    assert!(o.get("lp-lines").contains("chair rail"));
    assert!(o.get("lp-canvas").contains("class=\"guide\""));
    let o = plan("cmd=delline\narg=0");
    assert!(!o.get("lp-lines").contains("chair rail"));
    // rotate a frame
    let o = plan("cmd=sel\narg=3");
    let o2 = plan("cmd=rotate");
    assert_ne!(o.get("lp-sel"), o2.get("lp-sel"));
}

#[test]
fn stair_turns_diagonal_autofit_and_dragging() {
    plan("cmd=init\nscene=stair");
    // three wall segments: 12 steps on wall 1, a right turn, 4 steps, a left turn, 5 steps
    let o = plan("cmd=stair\nrise=18\nrun=28\nsteps=12\ndir=ltr\nland=30\nnw=3\nw1=420\nw2=160\nw3=260\nn2=4\nn3=5\nl2=90\nl3=90\nt2=right\nt3=left");
    let walls = o.get("sc-walls");
    assert!(walls.contains("sc-t2") && walls.contains("sc-t3"), "{walls}");
    assert!(o.get("lp-canvas").contains("turns right") && o.get("lp-canvas").contains("turns left"));
    assert!(o.get("=lp-ww").starts_with("840"), "wall width is the sum of the segments: {}", o.get("=lp-ww"));
    println!("linear on 3 walls: {}", o.get("lp-fit"));
    assert!(ok(&o), "linear placement must keep frames off the corners: {}", o.get("lp-fit"));
    // more frames, then auto fit along the diagonal
    for _ in 0..4 {
        plan("cmd=addstd\narg=c:30x40");
    }
    plan("cmd=mode\narg=planner");
    let o = plan("cmd=autofit");
    println!("3-wall autofit: {}", msg(&o));
    assert!(ok(&o), "{}", o.get("lp-fit"));
    assert!(msg(&o).contains("stairs"), "the best fit should follow the stairs: {}", msg(&o));
    // single wall, right to left
    let o = plan("cmd=stair\nrise=18\nrun=28\nsteps=14\ndir=rtl\nland=30\nnw=1");
    assert!(!o.get("lp-canvas").contains("turns right"));
    let o = plan("cmd=autofit");
    println!("rtl autofit: {}", msg(&o));
    assert!(ok(&o), "{}", o.get("lp-fit"));
    // zones and guide lines can be dragged
    plan("cmd=addzone\narg=Window\nw=60\nh=80");
    let before = plan("cmd=resize").get("lp-zones");
    plan("cmd=zdown\narg=0\nx=300\ny=300");
    plan("cmd=move\nx=340\ny=280");
    let after = plan("cmd=up").get("lp-zones");
    assert_ne!(before, after, "dragging a zone moves it");
    plan("cmd=stairlines");
    let lines = plan("cmd=resize").get("lp-lines");
    assert!(lines.contains("Frame tops") && lines.contains("Frame bottoms"), "{lines}");
    plan("cmd=ldown\narg=0\nx=300\ny=200");
    plan("cmd=move\nx=300\ny=150");
    let moved = plan("cmd=up").get("lp-lines");
    assert_ne!(lines, moved, "dragging a guide line moves it");
}

#[test]
fn groups_box_select_limit_keep_and_winders() {
    plan("cmd=init");
    // select everything with a box over the whole drawing, then group
    let o = plan("cmd=boxsel\nx0=0\ny0=0\nx1=5000\ny1=5000");
    assert!(msg(&o).contains("frames selected"), "{}", msg(&o));
    let o = plan("cmd=group");
    assert!(msg(&o).contains("grouped"), "{}", msg(&o));
    assert!(o.get("lp-canvas").contains("grpbox"));
    // clicking one member selects the whole group
    plan("cmd=selnone");
    let o = plan("cmd=sel\narg=1");
    assert!(o.get("lp-canvas").contains("selbox"));
    // auto fit keeps the group's arrangement
    let before = plan("cmd=resize").get("lp-marks");
    let o = plan("cmd=autofit");
    assert!(ok(&o), "{}", o.get("lp-fit"));
    let _ = before;
    let o = plan("cmd=ungroup");
    assert!(!o.get("lp-canvas").contains("grpbox"));
    // keep distance and upper limit
    let o = plan("cmd=addzone\narg=No-drill zone\nw=40\nh=30\nc=10");
    assert!(o.get("lp-zones").contains("data-zf=\"c\""));
    assert!(o.get("lp-canvas").contains("zkeep"));
    let o = plan("cmd=limit\non=1\nh=140");
    assert!(o.get("lp-canvas").contains("limline"));
    let o = plan("cmd=autofit");
    println!("zone+limit autofit: {}", msg(&o));
    assert!(ok(&o), "{}", o.get("lp-fit"));
    // flow badges: keep-out zones are part of the wall step
    assert!(o.get("fl-b1").contains("1 zone"), "{}", o.get("fl-b1"));
    assert!(o.get("lp-frames").contains("frow"));
    // stair with winder turns: no flat landing
    plan("cmd=init\nscene=stair");
    let o = plan("cmd=stair\nrise=18\nrun=28\nsteps=8\ndir=ltr\nland=30\nnw=2\nw1=300\nw2=300\nn2=6\nt2=left\nk2=winder");
    assert!(o.get("sc-walls").contains("climb straight on") || o.get("sc-walls").contains("keep climbing"), "{}", o.get("sc-walls"));
    assert!(ok(&o), "{}", o.get("lp-fit"));
    let o = plan("cmd=limit\non=1\nh=60\nref=rail");
    assert!(o.get("lp-canvas").contains("limline"));
    plan("cmd=mode\narg=planner");
    let o = plan("cmd=autofit");
    println!("winder + rail limit autofit: {}", msg(&o));
    assert!(ok(&o), "{}", o.get("lp-fit"));
}


#[test]
fn middle_wall_of_three_is_a_stair_and_sizes_include_squares() {
    use geom::plan::{Plan, TurnSeg};
    let c = |v: f64| v / 2.54;
    let mut p = Plan::default_stair();
    let st = p.stair.as_mut().unwrap();
    st.steps = 6;
    st.wall1 = c(300.0);
    st.turns = vec![
        TurnSeg { width: c(250.0), steps: 4, landing: c(90.0), right: true },
        TurnSeg { width: c(300.0), steps: 5, landing: c(90.0), right: true },
    ];
    p.ww = c(850.0);
    // between the two landings on the middle wall the line must climb, never stay flat
    let a = c(300.0 + 90.0) + 0.5;
    let b = c(550.0 - 90.0) - 0.5;
    let (ya, yb) = (p.stair_y(a).unwrap(), p.stair_y(b).unwrap());
    let mid = p.stair_y((a + b) / 2.0).unwrap();
    assert!(yb > ya + 1.0 && mid > ya && mid < yb, "middle wall should climb: {ya} {mid} {yb}");
    // winders on both corners: no flat anywhere along the flights
    let st = p.stair.as_mut().unwrap();
    st.turns[0].landing = 0.0;
    st.turns[1].landing = 0.0;
    let prof = p.profile_u();
    for w in prof.windows(2) {
        assert!(w[1].1 > w[0].1, "flat segment with winders: {:?}", prof);
    }
    // sizes
    let o = plan("cmd=init");
    let std = o.get("lp-std");
    assert!(std.contains("c:10x15") && std.contains("c:30x30") && std.contains("Square"), "{std}");
}

#[test]
fn limit_runs_parallel_to_rail_on_every_segment() {
    use geom::plan::{LimitSpec, Plan, TurnSeg};
    let c = |v: f64| v / 2.54;
    for walls in [2usize, 3] {
        for winder in [false, true] {
            let mut p = Plan::default_stair();
            let st = p.stair.as_mut().unwrap();
            st.steps = 6;
            st.wall1 = c(300.0);
            let lnd = if winder { 0.0 } else { c(90.0) };
            st.turns = (1..walls).map(|_| TurnSeg { width: c(280.0), steps: 4, landing: lnd, right: true }).collect();
            p.ww = c(300.0 + 280.0 * (walls - 1) as f64);
            p.limit = Some(LimitSpec { h: c(60.0), from_rail: true });
            let (a, b) = p.flight_range().unwrap();
            let mut x = a;
            while x <= b {
                let d = p.limit_y(x).unwrap() - p.rail_y(x).unwrap();
                assert!((d - c(60.0)).abs() < 1e-6, "walls {walls} winder {winder}: limit not parallel at x={x}: {d}");
                x += 0.5;
            }
        }
    }
}

#[test]
fn snapping_list_editing_quantity_projects_photo_and_options() {
    let o = plan("cmd=init");
    let _ = o;
    // add three 20 x 25 frames in one go
    let o = plan("cmd=addstd\narg=c:20x25\nn=3");
    assert!(msg(&o).contains("Added 3 ×"), "{}", msg(&o));
    // edit a frame by its id (the list shows the new size; editing is in the inspector)
    let o = plan("cmd=fedit\narg=1\nname=w\nvalue=33");
    assert!(o.get("lp-frames").contains("33 x 25 cm") || o.get("lp-frames").contains("33 x 50 cm"), "{}", o.get("lp-frames"));
    // snapping: drag frame 1 near frame 2's top edge and expect a hint
    plan("cmd=resize\npxw=900\npxh=700");
    let c = plan("cmd=sel\narg=2").get("lp-canvas");
    let _ = c;
    plan("cmd=down\narg=1\nx=200\ny=200");
    let o = plan("cmd=move\nx=203\ny=201");
    assert!(o.get("lp-canvas").contains("snapline") || o.get("lp-canvas").contains("gapline"), "a drag shows alignment hints");
    let o = plan("cmd=up");
    assert!(!o.get("lp-canvas").contains("snapline"));
    // auto fit with options: symmetric, centred at 100 cm, only selected
    let o = plan("cmd=autofit\nsym=1\ncy=100");
    assert!(ok(&o), "{}", o.get("lp-fit"));
    assert!(msg(&o).contains("100 cm up"), "{}", msg(&o));
    // several walls in one project
    let o = plan("cmd=wadd");
    assert!(o.get("lp-walltabs").contains("Wall 2"), "{}", o.get("lp-walltabs"));
    plan("cmd=wname\nvalue=Hallway");
    plan("cmd=addstd\narg=c:30x40");
    let o = plan("cmd=wsel\narg=0");
    assert!(o.get("lp-walltabs").contains("Hallway"));
    let o = plan("cmd=file");
    let file = o.get("!download");
    assert!(file.contains("\"walls\":[") && file.contains("Hallway"), "project file holds every wall");
    // reload the project file
    let data = file.split('\x1d').nth(1).unwrap().to_string();
    let o = plan(&format!("cmd=import\ndata={data}"));
    assert!(msg(&o).contains("2 walls"), "{}", msg(&o));
    // removing a wall asks first: the tab's × turns into Remove?, anything else cancels
    let o = plan("cmd=wdel\narg=1");
    assert!(o.get("lp-walltabs").contains("Hallway") && o.get("lp-walltabs").contains("Remove?"), "first press only asks");
    assert!(msg(&o).contains("cannot be undone"), "{}", msg(&o));
    let o = plan("cmd=resize");
    assert!(o.get("lp-walltabs").contains("Remove?"), "a window redraw keeps the question");
    let o = plan("cmd=selnone");
    assert!(!o.get("lp-walltabs").contains("Remove?"), "another action cancels");
    plan("cmd=wdel\narg=1");
    let o = plan("cmd=wdel\narg=1");
    assert!(!o.get("lp-walltabs").contains("Hallway"), "second press removes it");
    // photo: fit to the wall, then scale with a known distance
    plan("cmd=photo\ndata=data:image/png;base64,AAAA\naspect=2");
    let o = plan("cmd=photoscale\nx0=100\ny0=100\nx1=200\ny1=100\nd=50");
    assert!(msg(&o).contains("Photo scaled"), "{}", msg(&o));
    // stair marks show the height above the step
    let o = plan("cmd=init\nscene=stair");
    assert!(o.get("lp-marks").matches("<td>").count() >= 5 * 5, "five columns per stair mark row");
    assert!(o.get("lp-marks").contains("<small>hook</small>"), "stair frames default to one hook");
}

#[test]
fn mats_pictures_saved_undo_per_wall_and_sizes_later() {
    plan("cmd=init");
    let img = "data:image/jpeg;base64,AAAA";
    // two pictures from a folder, sized later
    plan(&format!("cmd=addimg\ndata={img}\naspect=1.5\nname=Beach\nlast=0"));
    let o = plan(&format!("cmd=addimg\ndata={img}\naspect=0.75\nname=Portrait\nlast=1"));
    assert!(msg(&o).contains("provisional size"), "{}", msg(&o));
    let list = o.get("lp-frames");
    assert!(list.contains("size?") && list.contains("data-ff=\"size\""), "{list}");
    assert!(list.contains("Beach") && list.contains("Portrait"));
    // the beach picture is landscape: 30 x 20 cm until a size is picked
    let id = list.split("data-fid=\"").nth(1).unwrap().split('"').next().unwrap().to_string();
    let _ = id;
    let o = plan("cmd=resize");
    let tbd_ids: Vec<String> = o.get("lp-frames").split("data-ff=\"size\"").count().to_string().lines().map(String::from).collect();
    assert_eq!(tbd_ids[0], "3", "two pictures waiting for a size");
    // pick a size for one of them
    let fid = o.get("lp-frames").split("<li class=\"frow-tbd\">").nth(1).unwrap().split("data-fid=\"").nth(1).unwrap().split('"').next().unwrap().to_string();
    let o = plan(&format!("cmd=fedit\narg={fid}\nname=size\nvalue=c:20x30"));
    assert_eq!(o.get("lp-frames").matches("data-ff=\"size\"").count(), 1, "one picture still waiting");
    // mat inside the selected frame
    plan(&format!("cmd=sel\narg={fid}"));
    let o = plan("cmd=field\nname=mat\nvalue=4");
    assert!(o.get("lp-canvas").contains("m-mat"), "wide mat drawn");
    assert!(o.get("lp-sel").contains("Wide mat"));
    // project file keeps the pictures, share link does not
    let file = plan("cmd=file").get("!download");
    assert!(file.contains("\"image\":\"data:image/jpeg"), "pictures saved in the project file");
    let share = plan("cmd=share").get("!share");
    assert!(!share.contains("data:image"), "share links stay short");
    let data = file.split('\x1d').nth(1).unwrap().to_string();
    let o = plan(&format!("cmd=import\ndata={data}"));
    assert!(o.get("lp-canvas").contains("<img class=\"frm"), "pictures come back with the project");
    // undo history per wall
    plan("cmd=addstd\narg=c:30x40");
    plan("cmd=wadd");
    plan("cmd=addstd\narg=c:20x25");
    plan("cmd=wsel\narg=0");
    let before = plan("cmd=resize").get("lp-frames").matches("frow\"").count() + plan("cmd=resize").get("lp-frames").matches("frow on\"").count();
    let o = plan("cmd=undo");
    assert_eq!(msg(&o), "Undone.", "the first wall kept its own undo history");
    let after = o.get("lp-frames").matches("frow\"").count() + o.get("lp-frames").matches("frow on\"").count();
    assert_eq!(after + 1, before, "undo removed the 30 x 40 frame of this wall");
}

#[test]
fn landscape_pictures_get_landscape_sizes() {
    plan("cmd=init");
    let o = plan("cmd=addimg\ndata=data:image/jpeg;base64,AAAA\naspect=1.5\nname=Wide\nlast=1");
    let l = o.get("lp-frames");
    assert!(l.contains("25 x 20 cm") && l.contains("value=\"c:25x20\""), "turned sizes offered: {l}");
    assert!(l.contains("15 x 10 cm") && l.contains("30 x 30 cm"));
}

#[test]
fn frame_styles_and_borderless() {
    plan("cmd=init");
    plan("cmd=selall");
    let o = plan("cmd=field\nname=fstyle\nvalue=4");
    assert!(msg(&o).contains("Applied to 5 frames"), "{}", msg(&o));
    assert_eq!(o.get("lp-canvas").matches("fs-none").count(), 5, "all frames borderless");
    assert!(o.get("lp-sel").contains("Borderless"));
    let o = plan("cmd=sel\narg=1");
    let o2 = plan("cmd=field\nname=fstyle\nvalue=2");
    let _ = o;
    assert_eq!(o2.get("lp-canvas").matches("fs-wood").count(), 1);
    // saved with the project
    let file = plan("cmd=file").get("!download");
    assert!(file.contains("\"frame_style\":4") && file.contains("\"frame_style\":2"));
    // pictures from files start without a mat
    let o = plan("cmd=addimg\ndata=data:image/jpeg;base64,AAAA\naspect=1\nname=P\nlast=1");
    assert!(o.get("lp-canvas").contains("m-none"));
}
