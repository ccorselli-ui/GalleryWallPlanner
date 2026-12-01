//! The measuring tool and the split between defining areas (Wall step) and
//! fitting them (Layout step).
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
/// The svg point of a wall position (inches), the way the page sends it: read
/// from the drawn wall rectangle (left edge at its x, floor at its bottom).
fn svg_of(x: f64, y: f64) -> (f64, f64) {
    let c = plan("cmd=resize\npxw=1000\npxh=800").get("lp-canvas").to_string();
    let r = c.split("<rect").nth(1).unwrap_or("").to_string();
    let num = |k: &str| r.split(&format!(" {k}=\"")).nth(1).and_then(|t| t.split('"').next()).and_then(|t| t.parse::<f64>().ok()).unwrap_or(0.0);
    let (lx, top, w, h) = (num("x"), num("y"), num("width"), num("height"));
    let s = w / (240.0 / 2.54);
    (lx + x * s, top + h - y * s)
}

#[test]
fn measuring_snaps_to_the_wall_corners_and_reports_the_distance() {
    plan("cmd=init\nscene=plan");
    plan("cmd=newplan\nsure=1");
    // drag from near the bottom-left corner to near the bottom-right corner
    let (x0, y0) = svg_of(0.3, 0.2);
    let (x1, y1) = svg_of(240.0 / 2.54 - 0.3, 0.3);
    plan(&format!("cmd=mdown\nx={x0}\ny={y0}"));
    let o = plan(&format!("cmd=mup\nx={x1}\ny={y1}"));
    let m = msg(&o);
    assert!(m.starts_with("Measured 240 cm"), "{m}");
    assert!(o.get("lp-canvas").contains("measline"), "the line is drawn");
    assert!(o.get("lp-canvas").contains("meastag"), "the length is shown on the wall");
    // a slanted measure gives its across and up legs
    let (x2, y2) = svg_of(30.0, 40.0);
    plan(&format!("cmd=mdown\nx={x0}\ny={y0}"));
    let o = plan(&format!("cmd=mmove\nx={x2}\ny={y2}"));
    assert!(msg(&o).contains("across"), "{}", msg(&o));
    assert!(o.get("lp-canvas").contains("measleg"));
    // Shift keeps it level
    let o = plan(&format!("cmd=mmove\nx={x2}\ny={y2}\nshift=1"));
    assert!(!msg(&o).contains("across"), "{}", msg(&o));
    // switching the tool off removes the line
    let o = plan("cmd=mclear");
    assert!(!o.get("lp-canvas").contains("measline"));
}

#[test]
fn areas_are_defined_with_the_wall_and_fitted_in_the_layout() {
    plan("cmd=init\nscene=plan");
    plan("cmd=selall");
    let o = plan("cmd=addarea");
    let def = o.get("lp-areas");
    let fit = o.get("lp-areafit");
    assert!(def.contains("data-af=\"x\"") && def.contains("data-af=\"edges\""), "definition: place, size, edges");
    assert!(!def.contains("data-cmd=\"areafit\""), "no fitting in the wall step");
    assert!(fit.contains("data-cmd=\"areafit\"") && fit.contains("data-af=\"style\""), "fitting: style and Fit");
    assert!(!fit.contains("data-af=\"x\""), "no geometry in the layout step");
}

#[test]
fn new_plan_asks_before_it_throws_the_plan_away() {
    plan("cmd=init\nscene=plan");
    let before = plan("cmd=resize").get("lp-frames").to_string();
    let o = plan("cmd=newplan");
    assert!(msg(&o).contains("Press New plan again"), "{}", msg(&o));
    assert_eq!(o.get("lp-frames"), before, "nothing replaced yet");
    let o = plan("cmd=newplan");
    assert_eq!(msg(&o), "New plan started.");
}

#[test]
fn a_wall_tab_is_renamed_in_place() {
    plan("cmd=init\nscene=plan");
    let o = plan("cmd=wrename");
    assert!(o.get("lp-walltabs").contains("id=\"lp-wtname\""), "the tab turns into a name field");
    assert!(plan("cmd=resize").get("lp-walltabs").contains("lp-wtname"), "a window redraw keeps it open");
    let o = plan("cmd=wname\nvalue=Hallway");
    assert!(!o.get("lp-walltabs").contains("lp-wtname") && o.get("lp-walltabs").contains("Hallway"), "the new name shows on the tab");
    assert_eq!(o.get("=lp-wname"), "Hallway", "the Wall name field follows");
    plan("cmd=wrename");
    let o = plan("cmd=wrename\narg=cancel");
    assert!(!o.get("lp-walltabs").contains("lp-wtname"), "Esc closes the field");
}

#[test]
fn the_status_says_which_canvas_tool_is_on() {
    plan("cmd=init\nscene=plan");
    assert!(msg(&plan("cmd=tool\narg=select")).contains("Press S or Esc"));
    assert!(msg(&plan("cmd=tool\narg=measure")).contains("Press M or Esc"));
    assert!(msg(&plan("cmd=tool\narg=off")).starts_with("Back to moving frames"));
    assert!(msg(&plan("cmd=mclear")).contains("move them again"));
}
