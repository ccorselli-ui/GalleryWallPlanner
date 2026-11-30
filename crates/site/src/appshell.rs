//! The application shell: top bar, tool rail, left panel, workspace, right
//! panel (inspector) and status bar.

use crate::layout::{BRAND, LOGO};
use geom::esc;
use std::fmt::Write;

/// The pieces of one application screen.
pub struct Parts {
    /// data-tool value for the browser bridge ("plan", "tpl", or "" for a page without a tool)
    pub tool: &'static str,
    pub left_title: &'static str,
    pub left: String,
    pub center: String,
    /// inspector content; empty means the page has no right panel
    pub right: String,
    /// buttons in the top bar
    pub actions: String,
    pub status: String,
}

fn rail_icon(href: &str) -> &'static str {
    match href {
        "/layout-planner" => "<rect x=\"2.5\" y=\"2.5\" width=\"15\" height=\"15\" rx=\"1.5\"/><rect x=\"5\" y=\"5\" width=\"4\" height=\"5\"/><rect x=\"11\" y=\"5\" width=\"4\" height=\"3\"/><rect x=\"11\" y=\"10\" width=\"4\" height=\"5\"/><rect x=\"5\" y=\"12\" width=\"4\" height=\"3\"/>",
        "/templates" => "<rect x=\"2.5\" y=\"2.5\" width=\"6\" height=\"6\" rx=\"1\"/><rect x=\"11.5\" y=\"2.5\" width=\"6\" height=\"6\" rx=\"1\"/><rect x=\"2.5\" y=\"11.5\" width=\"6\" height=\"6\" rx=\"1\"/><rect x=\"11.5\" y=\"11.5\" width=\"6\" height=\"6\" rx=\"1\"/>",
        "/staircase" => "<path d=\"M2.5 17.5h4v-4h4v-4h4v-4h3\"/><rect x=\"5\" y=\"4\" width=\"3\" height=\"3.5\"/><rect x=\"10\" y=\"2\" width=\"3\" height=\"3.5\"/>",
        _ => "<path d=\"M10 2.5a5 5 0 0 0-3 9v2h6v-2a5 5 0 0 0-3-9zM7.5 16h5M8.5 18h3\"/>",
    }
}

const RAIL: [(&str, &str); 3] = [("Planner", "/layout-planner"), ("Staircase", "/staircase"), ("Templates", "/templates")];

const PANEL_L: &str = "<svg viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.4\" aria-hidden=\"true\"><rect x=\"1.5\" y=\"2.5\" width=\"13\" height=\"11\" rx=\"1.5\"/><path d=\"M6 2.5v11\"/></svg>";
const PANEL_R: &str = "<svg viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.4\" aria-hidden=\"true\"><rect x=\"1.5\" y=\"2.5\" width=\"13\" height=\"11\" rx=\"1.5\"/><path d=\"M10 2.5v11\"/></svg>";
const THEME: &str = "<svg viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.4\" aria-hidden=\"true\"><circle cx=\"8\" cy=\"8\" r=\"5.5\"/><path d=\"M8 2.5v11a5.5 5.5 0 0 0 0-11z\" fill=\"currentColor\"/></svg>";
const CLOSE: &str = "<svg viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.4\" aria-hidden=\"true\"><path d=\"M4 4l8 8M12 4l-8 8\"/></svg>";

/// One application screen.
pub fn app_page(path: &str, title: &str, desc: &str, heading: &str, parts: &Parts) -> String {
    let mut o = String::with_capacity(parts.center.len() + parts.right.len() + 20000);
    let _ = write!(
        o,
        "<!doctype html><html lang=\"en\" data-theme=\"dark\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\
         <title>{} · {BRAND}</title><meta name=\"description\" content=\"{}\"><meta name=\"color-scheme\" content=\"dark light\">\
         <script>try{{var t=localStorage.getItem('pwp-theme');if(t)document.documentElement.setAttribute('data-theme',t);var u=JSON.parse(localStorage.getItem('pwp-ui')||'{{}}');if(window.innerWidth>900){{if(u.l===false)document.documentElement.classList.add('no-left');if(u.r===false)document.documentElement.classList.add('no-right');}}}}catch(e){{}}</script>\
         <link rel=\"preload\" href=\"/fonts/geist-latin.woff2\" as=\"font\" type=\"font/woff2\" crossorigin>\
         <link rel=\"stylesheet\" href=\"/style.css\"><link rel=\"icon\" href=\"/favicon.svg\" type=\"image/svg+xml\"></head><body>",
        esc(title),
        esc(desc)
    );
    let has_left = !parts.left.is_empty();
    let has_insp = !parts.right.is_empty();
    let mut cls = String::from(if has_left { "app" } else { "app app-noleft" });
    if !has_insp {
        cls.push_str(" app-noright");
    }
    let tool_attr = if parts.tool.is_empty() { String::new() } else { format!(" data-tool=\"{}\"", parts.tool) };
    let _ = write!(o, "<a class=\"skip\" href=\"#main-content\">Skip to content</a><div class=\"{cls}\"{tool_attr}>");

    o.push_str("<header class=\"topbar\">");
    if has_left {
        let _ = write!(o, "<button type=\"button\" class=\"tb-icon\" data-ui=\"left\" aria-label=\"Show or hide the left panel\" title=\"Left panel\">{PANEL_L}</button>");
    }
    let _ = write!(
        o,
        "<a class=\"brand\" href=\"/layout-planner\">{LOGO}<span>{BRAND}</span></a>{}<span class=\"crumb\" aria-hidden=\"true\">/</span><h1 class=\"doc-title\">{}</h1><div class=\"tb-actions\">{}</div>{}\
         <button type=\"button\" class=\"tb-icon\" data-ui=\"theme\" aria-label=\"Switch light or dark theme\" title=\"Light / dark\">{THEME}</button>\
         {}</header>",
        menubar(parts),
        esc(heading),
        parts.actions,
        app_menu(parts.tool),
        if has_insp { format!("<button type=\"button\" class=\"tb-icon\" data-ui=\"right\" aria-label=\"Show or hide the right panel\" title=\"Right panel\">{PANEL_R}</button>") } else { String::new() }
    );

    o.push_str("<nav class=\"rail\" aria-label=\"Tools\">");
    for (label, href) in RAIL {
        let cur = if href == path || (path == "/" && href == "/layout-planner") { " aria-current=\"page\"" } else { "" };
        let _ = write!(
            o,
            "<a href=\"{href}\"{cur} title=\"{label}\"><svg viewBox=\"0 0 20 20\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.5\" stroke-linejoin=\"round\" stroke-linecap=\"round\" aria-hidden=\"true\">{}</svg><span>{label}</span></a>",
            rail_icon(href)
        );
    }
    o.push_str("</nav>");

    if has_left {
        let _ = write!(
            o,
            "<aside class=\"side side-left\" aria-label=\"{0}\"><div class=\"side-head\"><h2 class=\"side-title\">{0}</h2><button type=\"button\" class=\"tb-icon sm\" data-ui=\"left\" aria-label=\"Hide panel\">{CLOSE}</button></div><div class=\"side-scroll\">{1}</div></aside>",
            parts.left_title,
            parts.left
        );
    }
    let _ = write!(o, "<main class=\"work\" id=\"main-content\">{}</main>", parts.center);

    if has_insp {
        let _ = write!(
            o,
            "<aside class=\"side side-right\" aria-label=\"Inspector\"><div class=\"side-head\"><h2 class=\"side-title\">Inspector</h2><button type=\"button\" class=\"tb-icon sm\" data-ui=\"right\" aria-label=\"Hide panel\">{CLOSE}</button></div><div class=\"side-scroll\">{}</div></aside>",
            parts.right
        );
    }
    let status = if parts.status.is_empty() {
        "<span>Ready.</span><span class=\"sb-right\">Everything stays on this device</span>".to_string()
    } else {
        parts.status.clone()
    };
    let _ = write!(o, "<footer class=\"statusbar\">{status}</footer><div class=\"scrim\" data-ui=\"close\"></div></div>");
    if parts.tool == "plan" {
        o.push_str(SHORTCUTS);
    }
    o.push_str("<script src=\"/app.js\" defer></script></body></html>");
    o
}

const SHORTCUTS: &str = "<dialog class=\"kbd\" id=\"kbd\" aria-labelledby=\"kbd-h\"><h2 id=\"kbd-h\">Keyboard shortcuts</h2><table><tbody>\
<tr><td><kbd>←</kbd> <kbd>→</kbd> <kbd>↑</kbd> <kbd>↓</kbd></td><td>Nudge the selected frame (Shift: bigger steps)</td></tr>\
<tr><td><kbd>R</kbd></td><td>Turn the frame 90°</td></tr><tr><td><kbd>D</kbd></td><td>Duplicate</td></tr><tr><td><kbd>L</kbd></td><td>Lock or unlock</td></tr>\
<tr><td><kbd>Del</kbd></td><td>Delete</td></tr><tr><td><kbd>F</kbd></td><td>Auto fit</td></tr><tr><td><kbd>M</kbd></td><td>Measure on the wall (Esc ends it)</td></tr><tr><td><kbd>S</kbd></td><td>Selection box</td></tr><tr><td><kbd>1</kbd>–<kbd>4</kbd></td><td>Wall, Pictures, Layout, Hang</td></tr><tr><td><kbd>Ctrl</kbd> <kbd>Z</kbd></td><td>Undo</td></tr><tr><td><kbd>Ctrl</kbd> <kbd>Y</kbd></td><td>Redo</td></tr>\
</tbody></table><form method=\"dialog\"><button class=\"btn primary\">Close</button></form></dialog>";

fn mi(attr: &str, label: &str, key: &str) -> String {
    let k = if key.is_empty() { String::new() } else { format!("<kbd>{key}</kbd>") };
    format!("<button type=\"button\" role=\"menuitem\" class=\"mi\" aria-label=\"{label}\" title=\"{label}\" {attr}><span>{label}</span>{k}</button>")
}

fn menu(title: &str, items: &[String]) -> String {
    format!("<details class=\"mb\"><summary>{title}</summary><div class=\"mb-pop\" role=\"menu\" aria-label=\"{title}\">{}</div></details>", items.concat())
}

/// The regular application menu bar: File, Edit, Arrange, View, Tools, Help.
fn menubar(parts: &Parts) -> String {
    let sep = || "<hr>".to_string();
    let c = |cmd: &str, label: &str, key: &str| mi(&format!("data-cmd=\"{cmd}\""), label, key);
    let ca = |cmd: &str, arg: &str, label: &str| mi(&format!("data-cmd=\"{cmd}\" data-arg=\"{arg}\""), label, "");
    let ui = |what: &str, label: &str, key: &str| mi(&format!("data-ui=\"{what}\""), label, key);
    let stair = parts.left.contains("id=\"sc-rise\"");
    let mut o = String::from("<nav class=\"menubar\" aria-label=\"Main menu\">");
    if parts.tool == "plan" {
        o.push_str(&menu("File", &[
            c("newplan", "New plan", ""), sep(),
            c("save", "Save in this browser", ""), c("load", "Open saved plan", ""), sep(),
            c("import", "Import project file…", ""), c("file", "Export project file", ""), sep(),
            c("copy", "Copy plan as text", ""), c("download", "Download plan", ""), sep(),
            c("sheet", "Install sheet", ""), c("papertpl", "Full-size paper template", ""), c("nail", "Print nail template", ""),
        ]));
        o.push_str(&menu("Edit", &[
            c("undo", "Undo", "Ctrl Z"), c("redo", "Redo", "Ctrl Y"), sep(),
            c("dup", "Duplicate frame", "D"), c("del", "Delete selection", "Del"), c("lock", "Lock / unlock", "L"), sep(),
            c("selall", "Select all", "Ctrl A"), c("selnone", "Clear selection", "Esc"), c("group", "Group selection", "Ctrl G"), c("ungroup", "Ungroup", "Ctrl ⇧ G"),
        ]));
        let mut arr = vec![c("autofit", "Auto fit", "F"), c("rotate", "Turn 90°", "R"), sep()];
        if stair {
            arr.push(c("linear", "Place along the stairs", ""));
            arr.push(ca("mode", "linear", "Linear mode"));
            arr.push(ca("mode", "planner", "Planner mode"));
            arr.push(c("stairlines", "Guide lines at the stair angle", ""));
            arr.push(sep());
        }
        for (cmd, label) in [("al_l", "Align left"), ("al_c", "Align centres"), ("al_r", "Align right"), ("al_t", "Align top"), ("al_m", "Align middles"), ("al_b", "Align bottom"), ("dist_h", "Distribute across"), ("dist_v", "Distribute up")] {
            if cmd == "al_t" || cmd == "dist_h" {
                arr.push(sep());
            }
            arr.push(c(cmd, label, ""));
        }
        o.push_str(&menu("Arrange", &arr));
    }
    let mut view = vec![ui("left", "Left panel", "")];
    if !parts.right.is_empty() {
        view.push(ui("right", "Right panel", ""));
    }
    view.push(ui("theme", "Light / dark theme", ""));
    if parts.tool == "plan" {
        view.push(sep());
        for (k, t) in ["Step 1 · Wall", "Step 2 · Pictures", "Step 3 · Layout"].iter().enumerate() {
            view.push(mi(&format!("data-goto=\"{}\"", k + 1), t, &(k + 1).to_string()));
        }
        view.push(sep());
        view.push(mi("data-zoom=\"in\"", "Zoom in", "+"));
        view.push(mi("data-zoom=\"out\"", "Zoom out", "−"));
        view.push(mi("data-zoom=\"fit\"", "Zoom to fit", "0"));
        view.push(sep());
        view.push(ui("grid", "Grid", ""));
        view.push(ui("collapse", "Collapse all sections", ""));
        view.push(ui("expand", "Expand all sections", ""));
    }
    o.push_str(&menu("View", &view));
    let tools: Vec<String> = RAIL.iter().map(|(l, h)| format!("<a role=\"menuitem\" class=\"mi\" aria-label=\"{l}\" title=\"{l}\" href=\"{h}\"><span>{l}</span></a>")).collect();
    o.push_str(&menu("Tools", &tools));
    if parts.tool == "plan" {
        o.push_str(&menu("Help", &[ui("shortcuts", "Keyboard shortcuts", "?")]));
    }
    o.push_str("</nav>");
    o
}

/// The phone menu: the project commands and every tool, as a fold-out.
fn app_menu(tool: &str) -> String {
    let mut o = String::from("<details class=\"appmenu\"><summary class=\"tb-icon\" aria-label=\"Open navigation\"><svg viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.4\" aria-hidden=\"true\"><path d=\"M2.5 4h11M2.5 8h11M2.5 12h11\"/></svg><span class=\"sr-only\">Open navigation</span></summary><nav class=\"appmenu-panel\" aria-label=\"Menu\">");
    if tool == "plan" {
        o.push_str("<p>Project</p>");
        for (cmd, label) in [("save", "Save in this browser"), ("load", "Open saved plan"), ("import", "Import project file"), ("file", "Export project file"), ("sheet", "Install sheet")] {
            let _ = write!(o, "<button type=\"button\" class=\"am-b\" data-cmd=\"{cmd}\">{label}</button>");
        }
        o.push_str("<p>Tools</p>");
    }
    for (label, href) in RAIL {
        let _ = write!(o, "<a href=\"{href}\">{label}</a>");
    }
    o.push_str("</nav></details>");
    o
}
