//! The four tools as application panels. Their first state is drawn here by
//! the same Rust code that the WebAssembly module runs in the browser.

use crate::appshell::Parts;
use geom::{esc, tpl, Out};
use std::fmt::Write;

pub fn ico(path: &str) -> String {
    format!("<svg viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.4\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\">{path}</svg>")
}

pub fn icon_download() -> String {
    ico("<path d=\"M8 2v8M4.5 6.5 8 10l3.5-3.5M2.5 11.5v2h11v-2\"/>")
}
pub fn icon_print() -> String {
    ico("<path d=\"M4.5 6V2.5h7V6M4.5 11.5h-2v-5h11v5h-2M4.5 9.5h7v4h-7z\"/>")
}
pub fn icon_copy() -> String {
    ico("<rect x=\"5.5\" y=\"5.5\" width=\"8\" height=\"8\" rx=\"1\"/><path d=\"M10.5 5.5v-3h-8v8h3\"/>")
}
pub fn icon_photo() -> String {
    ico("<rect x=\"2\" y=\"3\" width=\"12\" height=\"10\" rx=\"1\"/><path d=\"M2.5 11l3.5-3.5 3 3 2-2 2.5 2.5\"/><circle cx=\"10.5\" cy=\"6\" r=\"1\"/>")
}
pub fn icon_rotate() -> String {
    ico("<path d=\"M12.5 6.5A5 5 0 1 0 13 9.5\"/><path d=\"M13 2.5v4h-4\"/>")
}
pub fn icon_magic() -> String {
    ico("<path d=\"M3 13l7-7M9.5 3v2M12.5 6.5h2M11.6 4.4l1.4-1.4M6 2.5l.5 1.5M2.5 6l1.5.5\"/>")
}
pub fn icon_save() -> String {
    ico("<path d=\"M3 2.5h8l2.5 2.5v8.5H3z\"/><path d=\"M5.5 2.5v3h5v-3M5.5 13.5v-4h5v4\"/>")
}
pub fn icon_open() -> String {
    ico("<path d=\"M2.5 4.5v8h11v-6h-6l-1.5-2z\"/>")
}

fn num(id: &str, name: &str, label: &str, value: &str) -> String {
    format!(
        "<label class=\"fld\"><span>{label}</span><input class=\"num\" inputmode=\"decimal\" id=\"{id}\" name=\"{name}\" value=\"{value}\" autocomplete=\"off\"></label>"
    )
}

/// A collapsible side-panel section that belongs to one planning step.
fn sec_in(step: u8, title: &str, body: &str) -> String {
    sec(title, body).replacen("<details class=\"sec\"", &format!("<details class=\"sec\" data-st=\"{step}\""), 1)
}

/// The planning steps, KiCad style: each one shows only its own tools.
const STEPS: [(&str, &str); 3] = [("Wall", "Size, keep-out zones and upper limit"), ("Pictures", "Frames to hang"), ("Layout", "Arrange and check")];

fn flow_nav() -> String {
    let mut o = String::from("<nav class=\"flow\" aria-label=\"Planning steps\"><ol>");
    for (i, (t, d)) in STEPS.iter().enumerate() {
        let k = i + 1;
        let _ = write!(
            o,
            "<li><button type=\"button\" class=\"flow-s{}\" data-goto=\"{k}\" aria-current=\"{}\" title=\"{d}\"><b>{k}</b><span>{t}</span><small id=\"fl-b{k}\"></small></button></li>",
            if k == 1 { " on" } else { "" },
            if k == 1 { "step" } else { "false" }
        );
    }
    o.push_str("</ol></nav>");
    o
}

fn flow_next(step: usize) -> String {
    let back = if step > 1 { format!("<button type=\"button\" class=\"btn\" data-goto=\"{}\">← {}</button>", step - 1, STEPS[step - 2].0) } else { String::new() };
    let next = if step < STEPS.len() {
        format!("<button type=\"button\" class=\"btn primary\" data-goto=\"{}\">Next: {} →</button>", step + 1, STEPS[step].0)
    } else {
        "<button type=\"button\" class=\"btn primary\" data-cmd=\"prepare\">Prepare to hang</button>".to_string()
    };
    format!("<div class=\"flow-next\" data-st=\"{step}\">{back}{next}</div>")
}

fn sec(title: &str, body: &str) -> String {
    format!("<details class=\"sec\" open><summary class=\"sec-h\"><h3 class=\"sec-t\">{title}</h3><svg class=\"chev\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.6\" aria-hidden=\"true\"><path d=\"M4 6l4 4 4-4\"/></svg></summary><div class=\"sec-b\">{body}</div></details>")
}

// ---------------------------------------------------------------- staircase

#[allow(dead_code)]
pub fn stair() -> Parts {
    let o = Out(geom::handle("stair", "_changed=init"));
    let u = "<span class=\"uw\">in</span>";
    let mut a = String::from("<input type=\"hidden\" name=\"u0\" id=\"st-u0\" value=\"in\">");
    let _ = write!(
        a,
        "<div class=\"row-unit\">{}<label class=\"fld\"><span>Unit</span><select class=\"sel\" name=\"unit\" id=\"st-unit\"><option value=\"in\">inches</option><option value=\"cm\">cm</option></select></label></div>",
        num("st-ww", "ww", "Wall width", "144")
    );
    a.push_str(&num("st-wh", "wh", "Wall height", "108"));
    let _ = write!(
        a,
        "<div class=\"row2\">{}{}</div>",
        num("st-rise", "rise", &format!("Step rise ({u})"), "7"),
        num("st-run", "run", &format!("Step run ({u})"), "11")
    );
    a.push_str(&num("st-steps", "steps", "Number of steps", "12"));
    a.push_str("<label class=\"fld\"><span>Ascending direction</span><select class=\"sel\" name=\"dir\" id=\"st-dir\"><option value=\"ltr\">Left to right</option><option value=\"rtl\">Right to left</option></select></label>");
    let _ = write!(a, "<p class=\"box pitch\" id=\"st-pitch\" aria-live=\"polite\">{}</p>", o.get("st-pitch"));
    let mut b = String::new();
    b.push_str(&num("st-land", "land", &format!("Landing edge from left ({u})"), "72"));
    b.push_str(&num("st-off", "off", &format!("Frame 1 offset from landing ({u})"), "0"));
    let _ = write!(b, "<p class=\"box derived\" id=\"st-derived\">{}</p>", o.get("st-derived"));
    b.push_str(&num("st-cf", "cf", &format!("Frame 1 centre from floor ({u})"), "46"));
    b.push_str("<label class=\"chk\"><input type=\"checkbox\" name=\"follow\" id=\"st-follow\" checked> Follow measured stair pitch</label><div id=\"st-angle-wrap\"></div>");
    b.push_str(&num("st-spacing", "spacing", &format!("Centre spacing along baseline ({u})"), "19"));
    let mut c = num("st-count", "count", "Frame count", "5");
    let _ = write!(c, "<div class=\"sizes\"><span class=\"lbl\">Actual frame sizes ({u})</span><div class=\"sizes-scroll\" id=\"st-sizes\">{}</div></div>", o.get("st-sizes"));
    let left = [sec("Rise, run &amp; direction", &a), sec("Physical datum", &b), sec("Frames", &c)].concat();

    let center = format!(
        "<div class=\"stage-wrap\" data-stage><div class=\"stage-card\"><div class=\"stage-title\"><span class=\"eyebrow\">Live geometry</span><h2>Level frames on a measured baseline</h2></div><div id=\"st-svg\" class=\"plotbox\">{}</div><p class=\"note\">The dashed line joins the frame centres. Every frame stays level to the floor; the rise, run, direction and first centre set the real coordinates.</p></div></div>",
        o.get("st-svg")
    );

    let right = format!(
        "<div class=\"insp\"><div class=\"insp-sec\"><p class=\"eyebrow\">Coordinate output</p><h2 class=\"insp-h\">Install reference</h2><div id=\"st-status\" aria-live=\"polite\">{}</div></div>\
         <div class=\"insp-sec\"><div class=\"tiles\" id=\"st-stats\">{}</div></div><div class=\"insp-sec\" id=\"st-table\">{}</div>\
         <div class=\"insp-sec\"><p class=\"note\">These numbers place level frame rectangles. They become a nail map once measured hardware offsets are added in the planner.</p>\
         <div class=\"btn-col\"><button type=\"button\" class=\"btn wide\" data-cmd=\"download\">{}Download stair plan</button>\
         <button type=\"button\" class=\"btn wide\" data-cmd=\"print\">{}Print / PDF</button><a class=\"btn primary wide\" href=\"/layout-planner#t=stair\">Open in the planner</a></div></div>\
         <div class=\"insp-sec\"><h2 class=\"sub-h\">Frame-edge layout plan</h2><div class=\"facts\"><div><h3>Reference datum</h3><p>The centre of frame 1 is the physical reference; every later centre is projected along the baseline.</p></div><div><h3>Two directions</h3><p>Left-to-right and right-to-left climbs mirror x while height keeps rising.</p></div><div><h3>Scope boundary</h3><p>This plans wall art. It is not advice on building codes, stairs, guards or handrails.</p></div></div></div></div>",
        o.get("st-status"),
        o.get("st-stats"),
        o.get("st-table"),
        icon_download(),
        icon_print()
    );
    Parts { tool: "stair", left_title: "Stair inputs", left, center, right, actions: String::new(), status: String::new() }
}

// ---------------------------------------------------------------- calculator

pub fn hang() -> Parts {
    let o = Out(geom::handle("hang", "_changed=init"));
    let u = "<span class=\"uw\">cm</span>";
    let mut a = String::from("<input type=\"hidden\" name=\"u0\" id=\"hg-u0\" value=\"cm\">");
    let _ = write!(
        a,
        "<div class=\"row2\">{}<label class=\"fld\"><span>Unit</span><select class=\"sel\" name=\"unit\" id=\"hg-unit\"><option value=\"cm\">centimetres</option><option value=\"in\">inches</option></select></label></div>",
        num("hg-ww", "ww", &format!("Wall width ({u})"), "240")
    );
    let _ = write!(a, "<div class=\"row2\">{}{}</div>", num("hg-n", "n", "Number of frames", "4"), num("hg-ch", "ch", &format!("Centre height ({u})"), "145"));
    let _ = write!(a, "<div class=\"row2\">{}{}</div>", num("hg-fw", "fw", &format!("Frame width ({u})"), "30"), num("hg-fh", "fh", &format!("Frame height ({u})"), "40"));
    let mut b = String::from("<label class=\"fld\"><span>Spacing method</span><select class=\"sel\" name=\"method\" id=\"hg-method\"><option value=\"gap\">Hold the gap, read the margins</option><option value=\"total\">Hold the total width, read the gap</option></select></label>");
    let _ = write!(b, "<div id=\"hg-mwrap\">{}</div>", o.get("hg-mwrap"));
    let c = format!(
        "<label class=\"fld\"><span>Measured drop from frame top ({u}, optional)</span><input class=\"num\" inputmode=\"decimal\" id=\"hg-drop\" name=\"drop\" value=\"\" placeholder=\"e.g. 5\" autocomplete=\"off\"></label>\
         <p class=\"note\">Pull the wire or sawtooth tight as if loaded, measure from the frame's top edge down to the hook point and enter it here. Without it the result stays a frame-edge plan.</p>"
    );
    let left = [sec("Wall and frames", &a), sec("Spacing", &b), sec("Hook", &c)].concat();
    let center = format!(
        "<div class=\"stage-wrap\" data-stage><div class=\"stage-card\"><div class=\"stage-title\"><span class=\"eyebrow\">Measured result</span><h2>Row drawn to scale</h2></div><div id=\"hg-svg\" class=\"plotbox\">{}</div><p class=\"note\" id=\"hg-caption\">{}</p></div></div>",
        o.get("hg-svg"),
        o.get("hg-caption")
    );
    let right = format!(
        "<div class=\"insp\"><div class=\"insp-sec\"><p class=\"eyebrow\">Result</p><h2 class=\"insp-h\">Measured result</h2><div class=\"tiles tiles3\" id=\"hg-tiles\" aria-live=\"polite\">{}</div><div id=\"hg-warn\">{}</div></div>\
         <div class=\"insp-sec\" id=\"hg-table\">{}</div>\
         <div class=\"insp-sec\"><p class=\"note\">Inch values are rounded to the nearest 1/16 in, as a tape reads. Each left edge is measured from the wall's left corner, so rounding never adds up.</p>\
         <div class=\"btn-col\"><button type=\"button\" class=\"btn wide\" data-cmd=\"copy\">{}Copy measurements</button><a class=\"btn primary wide\" href=\"/layout-planner#t=linear\">Open in the planner</a></div></div></div>",
        o.get("hg-tiles"),
        o.get("hg-warn"),
        o.get("hg-table"),
        icon_copy()
    );
    Parts { tool: "hang", left_title: "Calculator inputs", left, center, right, actions: String::new(), status: String::new() }
}

// ---------------------------------------------------------------- templates

pub fn templates(printnote: &str) -> Parts {
    let mut o = Out::default();
    tpl::render_cards(240.0 / 2.54, 150.0 / 2.54, true, 270.0, &mut o);
    let a = format!(
        "<p class=\"note\">Outside sizes, frame sizes and the previews all come from the same template data the planner uses.</p>\
         <div class=\"row2\">{}{}</div><label class=\"fld\"><span>Unit</span><select class=\"sel\" name=\"unit\" id=\"tp-unit\"><option value=\"cm\">cm</option><option value=\"in\">inches</option></select></label><input type=\"hidden\" name=\"u0\" id=\"tp-u0\" value=\"cm\">\
         <button type=\"button\" class=\"btn wide\" data-cmd=\"print\">{}Print template set</button>",
        num("tp-ww", "ww", "Wall width (cm)", "240"),
        num("tp-wh", "wh", "Wall height (cm)", "150"),
        icon_print()
    );
    let mut list = String::from("<nav class=\"jump\" aria-label=\"Templates\">");
    for t in tpl::TEMPLATES.iter() {
        let _ = write!(list, "<a href=\"#{}\"><b>{}</b><small>{} frames</small></a>", t.id, esc(t.name), t.frames.len());
    }
    list.push_str("</nav>");
    let mut left = sec("Scale the set to your wall", &a);
    left.push_str(&sec("Templates", &list));
    if !printnote.is_empty() {
        left.push_str(&sec("Printing", &format!("<p class=\"note\">{}</p>", crate::content::inline(printnote))));
    }

    let mut center = String::from("<div class=\"cards-wrap\"><div class=\"tp-cards\">");
    for t in tpl::TEMPLATES.iter() {
        let id = t.id;
        let guide = match id {
            "grid" => "/grid-layout",
            "salon" => "/arrangements",
            "balanced" => "/above-couch",
            "linear" => "/hallway",
            _ => "/staircase",
        };
        let _ = write!(
            center,
            "<article class=\"tpc\" id=\"{id}\"><div class=\"tpc-top\"><div><p class=\"eyebrow\">{} frames · dimensioned</p><h2>{}</h2><p class=\"blurb\">{}</p>\
             <div class=\"tiles\"><div class=\"tile\"><p>Outside width</p><div id=\"tp-{id}-w\">{}</div></div><div class=\"tile\"><p>Outside height</p><div id=\"tp-{id}-h\">{}</div></div></div>\
             <p class=\"best\"><b>Best for</b><span>{}</span></p></div>\
             <div class=\"tpc-prev\"><div id=\"tp-{id}-svg\">{}</div><p class=\"note\" id=\"tp-{id}-cap\">{}</p></div></div>\
             <div class=\"tpc-bot\"><p class=\"note\" id=\"tp-{id}-sizes\">{}</p><div class=\"btn-row\"><a class=\"btn primary\" href=\"/layout-planner#t={id}\">Open in planner</a><a class=\"btn ghost\" href=\"{guide}\">Related guide</a></div></div></article>",
            t.frames.len(),
            esc(t.name),
            esc(t.blurb),
            o.get(&format!("tp-{id}-w")),
            o.get(&format!("tp-{id}-h")),
            esc(t.best),
            o.get(&format!("tp-{id}-svg")),
            o.get(&format!("tp-{id}-cap")),
            o.get(&format!("tp-{id}-sizes")),
        );
    }
    center.push_str("</div></div>");
    Parts { tool: "tpl", left_title: "Template set", left, center, right: String::new(), actions: String::new(), status: String::new() }
}

// ---------------------------------------------------------------- planner

fn ib(cmd: &str, label: &str, path: &str) -> String {
    format!("<button type=\"button\" class=\"ib\" data-cmd=\"{cmd}\" aria-label=\"{label}\" title=\"{label}\">{}</button>", ico(path))
}

pub fn planner(scene: &str) -> Parts {
    let mut o = Out::default();
    geom::plan::initial_scene(scene, &mut o);
    let stair = scene == "stair";
    let u = "<span class=\"uw\">cm</span>";
    let (ww0, wh0) = if stair { ("400", "480") } else { ("240", "150") };

    // ---- left panel
    let wall = format!(
        "<label class=\"fld\"><span>Wall name</span><input class=\"txt\" id=\"lp-wname\" value=\"{}\" placeholder=\"e.g. Living room\"></label><div class=\"row3\"><label class=\"fld\"><span>Width</span><input class=\"num\" inputmode=\"decimal\" id=\"lp-ww\" value=\"{ww0}\"></label>\
         <label class=\"fld\"><span>Height</span><input class=\"num\" inputmode=\"decimal\" id=\"lp-wh\" value=\"{wh0}\"></label>\
         <label class=\"fld\"><span>Unit</span><select class=\"sel\" id=\"lp-unit\"><option value=\"cm\">cm</option><option value=\"in\">in</option></select></label></div>\
         <input type=\"file\" class=\"vh\" tabindex=\"-1\" aria-label=\"Wall photo file\" id=\"lp-photofile\" accept=\"image/*\"><button type=\"button\" class=\"btn wide\" data-cmd=\"photo\">{}Wall photo</button>\
         <details class=\"subsec\"><summary>Scale and place the photo</summary><div class=\"stack\">\
         <p class=\"note\">Enter a distance you know on the photo (a door width, a tile, a measured line), press Measure, then click its two ends on the wall.</p>\
         <div class=\"row2\"><label class=\"fld\"><span>Known distance ({u})</span><input class=\"num\" inputmode=\"decimal\" id=\"lp-pd\" value=\"\" placeholder=\"e.g. 80\"></label><button type=\"button\" class=\"btn\" id=\"lp-pmeasure\" aria-label=\"Measure on photo\">Measure on photo</button></div>\
         <div class=\"row2\"><label class=\"fld\"><span>Photo left ({u})</span><input class=\"num\" inputmode=\"decimal\" id=\"lp-phx\" value=\"0\"></label><label class=\"fld\"><span>Photo bottom ({u})</span><input class=\"num\" inputmode=\"decimal\" id=\"lp-phy\" value=\"0\"></label></div>\
         <button type=\"button\" class=\"btn\" data-cmd=\"photodel\" aria-label=\"Remove photo\">Remove photo</button></div></details>\
         <span class=\"lbl\">Measure across from</span><div class=\"seg\" role=\"group\" data-toggle=\"from\"><button type=\"button\" class=\"on\" aria-pressed=\"true\" data-cmd=\"from\" data-arg=\"left\">Left edge</button><button type=\"button\" aria-pressed=\"false\" data-cmd=\"from\" data-arg=\"right\">Right edge</button></div>\
         <span class=\"lbl\">Measure height from</span><div class=\"seg\" role=\"group\" data-toggle=\"height\"><button type=\"button\" class=\"on\" aria-pressed=\"true\" data-cmd=\"height\" data-arg=\"floor\">Floor</button><button type=\"button\" aria-pressed=\"false\" data-cmd=\"height\" data-arg=\"ceiling\">Ceiling</button></div>\
         <p class=\"note\">Readings only. The plan and printouts always measure from the bottom-left corner.</p>",
        if stair { "Staircase" } else { "Wall 1" },
        icon_photo()
    );
    let mut add = format!("<div class=\"row-qty\"><label class=\"fld\"><span>How many</span><input class=\"num\" inputmode=\"numeric\" id=\"lp-qty\" value=\"1\"></label><label class=\"fld\"><span>Standard size</span><select class=\"sel\" id=\"lp-std\">{}", o.get("lp-std"));
    let _ = write!(
        add,
        "</select></label></div><div class=\"row2\"><label class=\"fld\"><span>Custom width ({u})</span><input class=\"num\" inputmode=\"decimal\" id=\"lp-cw\" value=\"25\"></label><label class=\"fld\"><span>Custom height ({u})</span><input class=\"num\" inputmode=\"decimal\" id=\"lp-ch\" value=\"30\"></label></div>\
         <button type=\"button\" class=\"btn wide\" data-cmd=\"addcustom\">Add custom frame(s)</button><p class=\"note\">Set “How many” first to add several of a size at once, e.g. 3 × 20 × 25.</p>\
         <input type=\"file\" class=\"vh\" tabindex=\"-1\" aria-label=\"Folder of pictures\" id=\"lp-dirfile\" webkitdirectory multiple>\
         <input type=\"file\" class=\"vh\" tabindex=\"-1\" aria-label=\"Picture files\" id=\"lp-imgsfile\" accept=\"image/*\" multiple>\
         <div class=\"btn-grid\"><button type=\"button\" class=\"btn\" id=\"lp-adddir\" aria-label=\"Add pictures from a folder\">Pictures from a folder…</button><button type=\"button\" class=\"btn\" id=\"lp-addimgs\" aria-label=\"Add picture files\">Picture files…</button></div>\
         <p class=\"note\">Each picture becomes a frame at a provisional size (30 cm on its long side), marked “size?”. Pick the real size in the list below whenever you know it.</p>"
    );
    let mut zones = String::from("<label class=\"fld\"><span>Kind</span><select class=\"sel\" id=\"lp-zkind\">");
    for k in ["No-drill zone", "Window", "Door", "Furniture", "Outlet / control"] {
        let _ = write!(zones, "<option>{k}</option>");
    }
    let _ = write!(
        zones,
        "</select></label><div class=\"row2\"><label class=\"fld\"><span>Width ({u})</span><input class=\"num\" inputmode=\"decimal\" id=\"lp-zw\" value=\"50\"></label><label class=\"fld\"><span>Height ({u})</span><input class=\"num\" inputmode=\"decimal\" id=\"lp-zh\" value=\"50\"></label></div>\
         <label class=\"fld\"><span>Keep frames away by ({u})</span><input class=\"num\" inputmode=\"decimal\" id=\"lp-zc\" placeholder=\"auto: 5, furniture 20\" value=\"\"></label>\
         <button type=\"button\" class=\"btn wide\" data-cmd=\"addzone\">Add zone</button><p class=\"note\">Drag a zone on the wall to move it, or type its position, size and keep distance below. The shaded border is the distance frames must keep.</p><ul class=\"zones\" id=\"lp-zones\">{}</ul>",
        o.get("lp-zones")
    );
    let autofit = format!(
        "<label class=\"fld\"><span>Style</span><select class=\"sel\" id=\"af-style\"><option value=\"best\">Best fit (try everything)</option><option value=\"salon\">Balanced salon</option><option value=\"grid\">Grid / justified rows</option><option value=\"rows\">Rows on a centre line</option><option value=\"cols\">Columns</option><option value=\"anchor\">Centre anchor</option><option value=\"flow\">Cluster flowing around zones</option>{}</select></label>\
         <div class=\"row2\"><label class=\"fld\"><span>Gap ({u})</span><input class=\"num\" inputmode=\"decimal\" id=\"af-gap\" placeholder=\"auto\" value=\"\"></label><label class=\"chk chk-tight\"><input type=\"checkbox\" id=\"af-rotate\"> May turn frames</label></div>\
         <details class=\"subsec\"><summary>More options</summary><div class=\"stack\">\
         <label class=\"chk\"><input type=\"checkbox\" id=\"af-sym\"> Keep it symmetric</label>\
         <label class=\"chk\"><input type=\"checkbox\" id=\"af-only\"> Only the selected frames (others stay put)</label>\
         <div class=\"row2\"><label class=\"fld\"><span>Centre across ({u})</span><input class=\"num\" inputmode=\"decimal\" id=\"af-cx\" placeholder=\"auto\" value=\"\"></label><label class=\"fld\"><span>{}</span><input class=\"num\" inputmode=\"decimal\" id=\"af-cy\" placeholder=\"auto\" value=\"\"></label></div>\
         </div></details>\
         <button type=\"button\" class=\"btn primary wide\" data-cmd=\"autofit\">{}Auto fit</button>\
         <p class=\"note\">Keeps real frame sizes and even gaps, stays clear of no-go zones, locked frames, the stairs and the handrail, and sits 20 cm above furniture. Press again for the next arrangement.</p>",
        if stair { "<option value=\"stairs\">Line following the stairs</option><option value=\"stairs2\">Two staggered rows along the stairs</option>" } else { "" },
        if stair { format!("Centre above the stairs ({u})") } else { format!("Centre height ({u})") },
        icon_magic()
    );
    let segments = if stair {
        "<div class=\"row2\"><label class=\"fld\"><span>Plan starts at</span><select class=\"sel\" id=\"ar-start\"><option value=\"bottom\">the bottom of the stairs</option><option value=\"top\">the top of the stairs</option></select></label>\
         <label class=\"fld\"><span>Segments</span><input class=\"num\" inputmode=\"numeric\" id=\"ar-n\" value=\"3\"></label></div>\
         <button type=\"button\" class=\"btn wide\" data-cmd=\"segments\">Split the flight into segments</button>\
         <p class=\"note\">Segment 1 is where the plan starts. The frames are shared out over the segments in list order; move one with its Fill area field in the inspector.</p>"
    } else {
        ""
    };
    let areas = format!(
        "{segments}<div class=\"btn-grid\"><button type=\"button\" class=\"btn\" data-cmd=\"addarea\" title=\"A new area, around the selected frames if any\">Add area</button><button type=\"button\" class=\"btn\" data-cmd=\"sharearea\" title=\"Share the frames of unlocked areas out again, in list order\">Share frames out</button></div>\
         <ul class=\"zones\" id=\"lp-areas\">{}</ul>\
         <button type=\"button\" class=\"btn primary wide\" data-cmd=\"areafitall\">{}Fit all areas</button>\
         <p class=\"note\">An area is a part of the wall with its own frames and its own Auto fit, which fills it as far as the frames allow. Lock an area once you like it: its frames stay put while you work on the rest. The main Auto fit only moves frames that are in no area.</p>",
        o.get("lp-areas"),
        icon_magic()
    );
    let project = format!(
        "<div class=\"btn-grid\"><button type=\"button\" class=\"btn\" data-cmd=\"save\">{}Save</button><button type=\"button\" class=\"btn\" data-cmd=\"load\">{}Load</button>\
         <button type=\"button\" class=\"btn\" data-cmd=\"file\">{}Project file</button><input type=\"file\" class=\"vh\" tabindex=\"-1\" aria-label=\"Project file to import\" id=\"lp-importfile\" accept=\".json,application/json\"><button type=\"button\" class=\"btn\" data-cmd=\"import\">Import</button>\
         <button type=\"button\" class=\"btn\" data-cmd=\"copy\">{}Copy plan</button><button type=\"button\" class=\"btn\" data-cmd=\"download\">Download plan</button></div>\
         <p class=\"note\">Everything stays on this device: no account and no upload.</p>",
        icon_save(),
        icon_open(),
        icon_download(),
        icon_copy()
    );
    let line_kinds = if stair {
        "<option value=\"s\" selected>Along the stair angle, above the nosings</option><option value=\"h\">Horizontal, at a height</option><option value=\"v\">Vertical, at a distance from the left</option>"
    } else {
        "<option value=\"h\">Horizontal, at a height</option><option value=\"v\">Vertical, at a distance from the left</option>"
    };
    let lines = format!(
        "<label class=\"fld\"><span>Line</span><select class=\"sel\" id=\"lp-lk\">{line_kinds}</select></label>\
         <div class=\"row2\"><label class=\"fld\"><span>Position ({u})</span><input class=\"num\" inputmode=\"decimal\" id=\"lp-lv\" value=\"90\"></label><label class=\"fld\"><span>Name (optional)</span><input class=\"txt\" id=\"lp-ll\" placeholder=\"e.g. dado rail\"></label></div>\
         <button type=\"button\" class=\"btn wide\" data-cmd=\"addline\">Add guide line</button>{}<p class=\"note\">Drag a line by its tag on the wall to move it.</p><ul class=\"zones\" id=\"lp-lines\">{}</ul>",
        if stair { "<button type=\"button\" class=\"btn wide\" data-cmd=\"stairlines\">Lines at the frame tops &amp; bottoms</button>" } else { "" },
        o.get("lp-lines")
    );
    let mut left = String::new();
    left.push_str(&flow_nav());
    let limit_ref = if stair {
        "<label class=\"fld\"><span>Measured from</span><select class=\"sel\" id=\"lim-ref\"><option value=\"stairs\">the stair line (nosings)</option><option value=\"rail\">the handrail</option></select></label>"
    } else {
        "<input type=\"hidden\" id=\"lim-ref\" value=\"floor\">"
    };
    let limit = format!(
        "<label class=\"chk\"><input type=\"checkbox\" id=\"lim-on\"> Limit how high pictures may go</label>\
         <label class=\"fld\"><span>Highest picture top {} ({u})</span><input class=\"num\" inputmode=\"decimal\" id=\"lim-h\" value=\"200\"></label>{limit_ref}\
         <p class=\"note\">Everything above the dashed line stays empty. Auto fit stays below it and frames above it are flagged.</p>",
        if stair { "above the line below" } else { "above the floor" }
    );
    let frames_list = format!(
        "<ul class=\"frames\" id=\"lp-frames\">{}</ul>",
        o.get("lp-frames")
    );
    let groups = "<div class=\"btn-grid\"><button type=\"button\" class=\"btn\" data-cmd=\"selall\">Select all</button><button type=\"button\" class=\"btn\" data-cmd=\"selnone\">Clear selection</button>\
         <button type=\"button\" class=\"btn\" data-cmd=\"group\">Group</button><button type=\"button\" class=\"btn\" data-cmd=\"ungroup\">Ungroup</button></div>\
         <p class=\"note\">Drag a box on an empty part of the wall to select several frames (Shift adds to the selection). Selected frames move together; a group stays together, also in Auto fit.</p>";
    // step 1: the wall (and on the staircase page, the stairs and the rail)
    if stair {
        let stairs = format!(
            "<div class=\"row2\"><label class=\"fld\"><span>Step rise ({u})</span><input class=\"num\" inputmode=\"decimal\" id=\"sc-rise\" value=\"18\"></label><label class=\"fld\"><span>Tread depth / run ({u})</span><input class=\"num\" inputmode=\"decimal\" id=\"sc-run\" value=\"28\"></label></div>\
             <div class=\"row2\"><label class=\"fld\"><span>Number of steps</span><input class=\"num\" inputmode=\"decimal\" id=\"sc-steps\" value=\"12\"></label><label class=\"fld\"><span>Climbs</span><select class=\"sel\" id=\"sc-dir\"><option value=\"ltr\">Left to right</option><option value=\"rtl\">Right to left</option></select></label></div>\
             <label class=\"fld\"><span>Bottom landing: first riser from the start edge ({u})</span><input class=\"num\" inputmode=\"decimal\" id=\"sc-land\" value=\"30\"></label><div id=\"lp-stairinfo\" class=\"stack\">{}</div>",
            o.get("lp-stairinfo")
        );
        let rail = format!(
            "<label class=\"chk\"><input type=\"checkbox\" id=\"sc-rail\" checked> Handrail on this wall</label>\
             <div class=\"row2\"><label class=\"fld\"><span>Rail height above nosings ({u})</span><input class=\"num\" inputmode=\"decimal\" id=\"sc-rail-h\" value=\"90\"></label><label class=\"fld\"><span>Clear space above rail ({u})</span><input class=\"num\" inputmode=\"decimal\" id=\"sc-rail-c\" value=\"10\"></label></div>\
             <p class=\"note\">Frames are kept above the rail plus this clearance, so hands and shoulders never knock them.</p>"
        );
        let arrange = format!(
            "<div class=\"seg\" role=\"group\" data-toggle=\"mode\"><button type=\"button\" class=\"on\" aria-pressed=\"true\" data-cmd=\"mode\" data-arg=\"linear\">Linear</button><button type=\"button\" aria-pressed=\"false\" data-cmd=\"mode\" data-arg=\"planner\">Planner</button></div>\
             <p class=\"note\">Linear: frames follow the stair pitch at one spacing. Planner: drag frames anywhere and use Auto fit.</p>\
             <label class=\"fld\"><span>Frame 1 centre above the nosings ({u})</span><input class=\"num\" inputmode=\"decimal\" id=\"sc-datum\" value=\"140\"></label>\
             <div class=\"row2\"><label class=\"fld\"><span>Spacing along the stairs ({u})</span><input class=\"num\" inputmode=\"decimal\" id=\"sc-spacing\" value=\"48\"></label><label class=\"fld\"><span>Frame 1 offset from the first riser ({u})</span><input class=\"num\" inputmode=\"decimal\" id=\"sc-offset\" value=\"100\"></label></div>\
             <button type=\"button\" class=\"btn primary wide\" data-cmd=\"linear\">Place along the stairs</button>"
        );
        left.push_str(&sec_in(1, "Wall", &wall));
        left.push_str(&sec_in(1, "Rise, run &amp; direction", &stairs));
        left.push_str(&sec_in(1, "Wall segments &amp; turns", &format!("<div id=\"sc-walls\" class=\"stack\">{}</div>", o.get("sc-walls"))));
        left.push_str(&sec_in(1, "Handrail", &rail));
        left.push_str(&sec_in(1, "No-go zones", &zones));
        left.push_str(&sec_in(1, "Upper limit", &limit));
        left.push_str(&flow_next(1));
        left.push_str(&sec_in(2, "Add pictures", &add));
        left.push_str(&sec_in(2, "Pictures on the wall", &frames_list));
        left.push_str("<div id=\"lp-tpls\" hidden></div>");
        left.push_str(&flow_next(2));
        left.push_str(&sec_in(3, "Arrange frames", &arrange));
    } else {
        left.push_str(&sec_in(1, "Wall", &wall));
        left.push_str(&sec_in(1, "No-go zones", &zones));
        left.push_str(&sec_in(1, "Upper limit", &limit));
        left.push_str(&flow_next(1));
        left.push_str(&sec_in(2, "Add pictures", &add));
        left.push_str(&sec_in(2, "Start from a template", &format!("<div id=\"lp-tpls\" class=\"tpl-list\">{}</div>", o.get("lp-tpls"))));
        left.push_str(&sec_in(2, "Pictures on the wall", &frames_list));
        left.push_str(&flow_next(2));
    }
    left.push_str(&sec_in(3, "Auto fit", &autofit));
    left.push_str(&sec_in(3, "Fill areas", &areas));
    left.push_str(&sec_in(3, "Selection &amp; groups", groups));
    left.push_str(&sec_in(3, "Guide lines", &lines));
    left.push_str(&flow_next(3));
    let _ = &project;
    let left = format!("<div class=\"flow-body\" data-active=\"1\">{left}</div>");

    // ---- workspace
    let mut tools = String::from("<div class=\"toolbar\" role=\"toolbar\" aria-label=\"Arrange frames\"><div class=\"tgroup\"><button type=\"button\" class=\"ib\" id=\"lp-seltool\" aria-pressed=\"false\" aria-label=\"Selection tool: drag a box over frames to select them (S)\" title=\"Selection tool: drag a box over frames, even starting on a frame (S)\"><svg viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.4\" aria-hidden=\"true\"><rect x=\"2.5\" y=\"2.5\" width=\"11\" height=\"11\" rx=\"1\" stroke-dasharray=\"2 2\"/><path d=\"M8 7l5 2-2 1-1 2z\" fill=\"currentColor\"/></svg></button></div><div class=\"tgroup\">");
    tools.push_str(&ib("undo", "Undo (Ctrl+Z)", "<path d=\"M5.5 4 2.5 7l3 3M2.5 7h7a4 4 0 0 1 0 8H8\"/>"));
    tools.push_str(&ib("redo", "Redo (Ctrl+Shift+Z)", "<path d=\"M10.5 4l3 3-3 3M13.5 7h-7a4 4 0 0 0 0 8H8\"/>"));
    tools.push_str("</div><div class=\"tgroup\">");
    tools.push_str(&ib("dup", "Duplicate (D)", "<rect x=\"5.5\" y=\"5.5\" width=\"8\" height=\"8\" rx=\"1\"/><path d=\"M10.5 5.5v-3h-8v8h3\"/>"));
    tools.push_str(&format!("<button type=\"button\" class=\"ib\" data-cmd=\"rotate\" aria-label=\"Turn 90° (R)\" title=\"Turn 90° (R)\">{}</button>", icon_rotate()));
    tools.push_str(&ib("lock", "Lock or unlock (L)", "<rect x=\"3.5\" y=\"7\" width=\"9\" height=\"6.5\" rx=\"1\"/><path d=\"M5.5 7V5a2.5 2.5 0 0 1 5 0v2\"/>"));
    tools.push_str(&ib("del", "Delete (Del)", "<path d=\"M2.5 4.5h11M6 4.5V2.5h4v2M4 4.5l.7 9h6.6l.7-9M6.5 7v4M9.5 7v4\"/>"));
    tools.push_str("</div><div class=\"tgroup\">");
    tools.push_str(&ib("al_l", "Align left", "<path d=\"M2.5 2v12\"/><rect x=\"4.5\" y=\"4\" width=\"6\" height=\"3\"/><rect x=\"4.5\" y=\"9\" width=\"9\" height=\"3\"/>"));
    tools.push_str(&ib("al_c", "Align centres", "<path d=\"M8 2v12\"/><rect x=\"5\" y=\"4\" width=\"6\" height=\"3\"/><rect x=\"3.5\" y=\"9\" width=\"9\" height=\"3\"/>"));
    tools.push_str(&ib("al_r", "Align right", "<path d=\"M13.5 2v12\"/><rect x=\"5.5\" y=\"4\" width=\"6\" height=\"3\"/><rect x=\"2.5\" y=\"9\" width=\"9\" height=\"3\"/>"));
    tools.push_str(&ib("al_t", "Align top", "<path d=\"M2 2.5h12\"/><rect x=\"4\" y=\"4.5\" width=\"3\" height=\"6\"/><rect x=\"9\" y=\"4.5\" width=\"3\" height=\"9\"/>"));
    tools.push_str(&ib("al_m", "Align middles", "<path d=\"M2 8h12\"/><rect x=\"4\" y=\"5\" width=\"3\" height=\"6\"/><rect x=\"9\" y=\"3.5\" width=\"3\" height=\"9\"/>"));
    tools.push_str(&ib("al_b", "Align bottom", "<path d=\"M2 13.5h12\"/><rect x=\"4\" y=\"5.5\" width=\"3\" height=\"6\"/><rect x=\"9\" y=\"2.5\" width=\"3\" height=\"9\"/>"));
    tools.push_str(&ib("dist_h", "Distribute across", "<path d=\"M2.5 2v12M13.5 2v12\"/><rect x=\"6\" y=\"5\" width=\"4\" height=\"6\"/>"));
    tools.push_str(&ib("dist_v", "Distribute up", "<path d=\"M2 2.5h12M2 13.5h12\"/><rect x=\"5\" y=\"6\" width=\"6\" height=\"4\"/>"));
    tools.push_str("</div><div class=\"tgroup\"><label class=\"tchk\" title=\"Show grid\"><input type=\"checkbox\" id=\"lp-grid\" checked> Grid</label><label class=\"tsnap\" title=\"Snap step\">Snap <input class=\"num\" inputmode=\"decimal\" id=\"lp-snap\" value=\"1\" aria-label=\"Snap increment\"> <span class=\"uw\">cm</span></label></div>");
    tools.push_str("<div class=\"tgroup\" role=\"group\" aria-label=\"Zoom\"><button type=\"button\" class=\"ib\" data-zoom=\"out\" aria-label=\"Zoom out (−)\" title=\"Zoom out (−)\"><svg viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.4\" aria-hidden=\"true\"><circle cx=\"7\" cy=\"7\" r=\"4.5\"/><path d=\"M5 7h4M10.5 10.5l3 3\"/></svg></button>\
        <button type=\"button\" class=\"zoomlbl\" id=\"lp-zoom\" data-zoom=\"fit\" aria-label=\"Zoom to fit (0)\" title=\"Zoom to fit (0)\">100%</button>\
        <button type=\"button\" class=\"ib\" data-zoom=\"in\" aria-label=\"Zoom in (+)\" title=\"Zoom in (+, or Ctrl + scroll)\"><svg viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.4\" aria-hidden=\"true\"><circle cx=\"7\" cy=\"7\" r=\"4.5\"/><path d=\"M5 7h4M7 5v4M10.5 10.5l3 3\"/></svg></button></div>");
    let _ = write!(tools, "<div class=\"tgroup\"><span id=\"lp-afsel\"></span><button type=\"button\" class=\"btn primary sm\" data-cmd=\"autofit\" title=\"Auto fit (F)\">{}Auto fit</button></div></div>", icon_magic());
    let center = format!(
        "<h2 class=\"sr-only\">{}</h2><input type=\"file\" class=\"vh\" tabindex=\"-1\" aria-label=\"Project file to import\" id=\"lp-importfile\" accept=\".json,application/json\"><div class=\"ws-head\">{tools}<div class=\"walltabs\" id=\"lp-walltabs\">{}</div></div><div class=\"canvas-wrap\" data-stage><div id=\"lp-canvas\" tabindex=\"0\" aria-label=\"Wall canvas. Select a frame, then use the arrow keys to move it, R to turn it.\">{}</div></div>",
        if stair { "Level frames on a measured baseline" } else { "Build the wall from the floor up." },
        o.get("lp-walltabs"),
        o.get("lp-canvas")
    );

    // ---- inspector
    let right = format!(
        "<div class=\"insp\"><div class=\"insp-sec\" id=\"lp-head\" aria-live=\"polite\">{}</div>\
         <div class=\"insp-sec\"><input type=\"file\" class=\"vh\" tabindex=\"-1\" aria-label=\"Artwork image file\" id=\"lp-imgfile\" accept=\"image/*\"><div id=\"lp-sel\" class=\"stack\">{}</div></div>\
         <div class=\"insp-sec\"><p class=\"eyebrow\">Verify</p><h2 class=\"insp-h\">Fit &amp; install</h2><div id=\"lp-fit\">{}</div></div>\
         <div class=\"insp-sec flush\"><div class=\"marks-h\"><h2 class=\"sub-h\">{}</h2><h3>Marks, in hanging order</h3><p id=\"lp-markssub\">across from the left edge, up from the floor</p></div>\
         <table class=\"marks\"><thead><tr><th>No.</th><th>Frame</th><th>Across</th><th>Up</th>{}</tr></thead><tbody id=\"lp-marks\">{}</tbody></table></div>\
         <div class=\"insp-sec\"><div class=\"btn-col\"><button type=\"button\" class=\"btn wide\" data-cmd=\"sheet\">{}Install sheet</button><button type=\"button\" class=\"btn wide\" data-cmd=\"papertpl\">Full-size paper template</button></div>\
         <div class=\"lp-notes\" id=\"lp-notes\">{}</div></div>\
         <div class=\"insp-sec\"><h3 class=\"sub-h\">Plan numbers</h3><div id=\"lp-numbers\">{}</div></div>{}</div>",
        o.get("lp-head"),
        o.get("lp-sel"),
        o.get("lp-fit"),
        if stair { "Install reference" } else { "Frame-edge layout plan" },
        if stair { "<th title=\"Measured straight up from the step below the nail\">Above step</th>" } else { "" },
        o.get("lp-marks"),
        icon_print(),
        o.get("lp-notes"),
        o.get("lp-numbers"),
        if stair {
            "<div class=\"insp-sec\"><h2 class=\"sub-h\">Frame-edge layout plan</h2><div class=\"facts\"><div><h3>Reference datum</h3><p>The centre of frame 1 is the physical reference; in Linear mode every later centre is projected along the stair baseline.</p></div><div><h3>Two directions</h3><p>Left-to-right and right-to-left climbs mirror the layout while height keeps rising.</p></div><div><h3>Scope boundary</h3><p>This plans wall art. It is not advice on building codes, stairs, guards or handrails.</p></div></div></div>"
        } else {
            ""
        }
    );
    let actions = format!(
        "<button type=\"button\" class=\"btn sm hide-s\" data-cmd=\"nail\">{}Print template</button><button type=\"button\" class=\"btn primary sm\" data-cmd=\"prepare\">Prepare to hang</button>",
        icon_print()
    );
    Parts { tool: "plan", left_title: if stair { "Staircase wall" } else { "Wall & pieces" }, left, center, right, actions, status: format!("<div id=\"lp-status\" aria-live=\"polite\">{}</div>", o.get("lp-status")) }
}
