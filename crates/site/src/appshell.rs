//! The application shell: top bar, tool rail, left panel, workspace, right
//! panel (inspector and guide) and status bar.

use crate::content::{inline, Doc};
use crate::layout::{article, cta_reviewed, faq_html, keep_list, toc, BRAND, FOOT, LOGO};
use geom::esc;
use std::fmt::Write;

/// The pieces of one application screen.
pub struct Parts {
    /// data-tool value for the browser bridge ("plan", "stair", "hang", "tpl", "" for reading views)
    pub tool: &'static str,
    pub left_title: &'static str,
    pub left: String,
    pub center: String,
    /// inspector content; empty means the right panel only shows the guide
    pub right: String,
    /// buttons in the top bar
    pub actions: String,
    pub status: String,
}

fn rail_icon(href: &str) -> &'static str {
    match href {
        "/layout-planner" => "<rect x=\"2.5\" y=\"2.5\" width=\"15\" height=\"15\" rx=\"1.5\"/><rect x=\"5\" y=\"5\" width=\"4\" height=\"5\"/><rect x=\"11\" y=\"5\" width=\"4\" height=\"3\"/><rect x=\"11\" y=\"10\" width=\"4\" height=\"5\"/><rect x=\"5\" y=\"12\" width=\"4\" height=\"3\"/>",
        "/hanging-calculator" => "<rect x=\"3.5\" y=\"2.5\" width=\"13\" height=\"15\" rx=\"1.5\"/><path d=\"M6 6h8M6.5 10h1M9.5 10h1M12.5 10h1M6.5 13h1M9.5 13h1M12.5 13h1\"/>",
        "/templates" => "<rect x=\"2.5\" y=\"2.5\" width=\"6\" height=\"6\" rx=\"1\"/><rect x=\"11.5\" y=\"2.5\" width=\"6\" height=\"6\" rx=\"1\"/><rect x=\"2.5\" y=\"11.5\" width=\"6\" height=\"6\" rx=\"1\"/><rect x=\"11.5\" y=\"11.5\" width=\"6\" height=\"6\" rx=\"1\"/>",
        "/staircase" => "<path d=\"M2.5 17.5h4v-4h4v-4h4v-4h3\"/><rect x=\"5\" y=\"4\" width=\"3\" height=\"3.5\"/><rect x=\"10\" y=\"2\" width=\"3\" height=\"3.5\"/>",
        _ => "<path d=\"M10 2.5a5 5 0 0 0-3 9v2h6v-2a5 5 0 0 0-3-9zM7.5 16h5M8.5 18h3\"/>",
    }
}

const RAIL: [(&str, &str); 5] = [
    ("Planner", "/layout-planner"),
    ("Staircase", "/staircase"),
    ("Calculator", "/hanging-calculator"),
    ("Templates", "/templates"),
    ("Ideas", "/ideas"),
];

const PANEL_L: &str = "<svg viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.4\" aria-hidden=\"true\"><rect x=\"1.5\" y=\"2.5\" width=\"13\" height=\"11\" rx=\"1.5\"/><path d=\"M6 2.5v11\"/></svg>";
const PANEL_R: &str = "<svg viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.4\" aria-hidden=\"true\"><rect x=\"1.5\" y=\"2.5\" width=\"13\" height=\"11\" rx=\"1.5\"/><path d=\"M10 2.5v11\"/></svg>";
const THEME: &str = "<svg viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.4\" aria-hidden=\"true\"><circle cx=\"8\" cy=\"8\" r=\"5.5\"/><path d=\"M8 2.5v11a5.5 5.5 0 0 0 0-11z\" fill=\"currentColor\"/></svg>";
const CLOSE: &str = "<svg viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.4\" aria-hidden=\"true\"><path d=\"M4 4l8 8M12 4l-8 8\"/></svg>";

/// One application screen.
pub fn app_page(path: &str, title: &str, desc: &str, heading: &str, parts: &Parts, guide: &str) -> String {
    let mut o = String::with_capacity(parts.center.len() + guide.len() + 20000);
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
    let cls = if has_left { "app" } else { "app app-noleft" };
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
         <button type=\"button\" class=\"tb-icon\" data-ui=\"right\" aria-label=\"Show or hide the right panel\" title=\"Right panel\">{PANEL_R}</button></header>",
        menubar(parts),
        esc(heading),
        parts.actions,
        app_menu(parts.tool)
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

    o.push_str("<aside class=\"side side-right\" aria-label=\"Details\">");
    if has_insp {
        let _ = write!(
            o,
            "<div class=\"side-head tabs\" role=\"tablist\"><button type=\"button\" role=\"tab\" id=\"tab-insp\" aria-selected=\"true\" data-tab=\"insp\">Inspector</button><button type=\"button\" role=\"tab\" id=\"tab-guide\" aria-selected=\"false\" data-tab=\"guide\">Guide</button><button type=\"button\" class=\"tb-icon sm\" data-ui=\"right\" aria-label=\"Hide panel\">{CLOSE}</button></div>\
             <div class=\"side-scroll\" role=\"tabpanel\" data-panel=\"insp\" aria-labelledby=\"tab-insp\">{}</div><div class=\"side-scroll\" role=\"tabpanel\" data-panel=\"guide\" aria-labelledby=\"tab-guide\" hidden>{guide}</div>",
            parts.right
        );
    } else {
        let _ = write!(o, "<div class=\"side-head\"><span>Guide</span><button type=\"button\" class=\"tb-icon sm\" data-ui=\"right\" aria-label=\"Hide panel\">{CLOSE}</button></div><div class=\"side-scroll\">{guide}</div>");
    }
    o.push_str("</aside>");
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
<tr><td><kbd>Del</kbd></td><td>Delete</td></tr><tr><td><kbd>F</kbd></td><td>Auto fit</td></tr><tr><td><kbd>Ctrl</kbd> <kbd>Z</kbd></td><td>Undo</td></tr><tr><td><kbd>Ctrl</kbd> <kbd>Y</kbd></td><td>Redo</td></tr>\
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
    match parts.tool {
        "plan" => {
            o.push_str(&menu("File", &[
                c("newplan", "New plan", ""), sep(),
                c("save", "Save in this browser", ""), c("load", "Open saved plan", ""), sep(),
                c("import", "Import project file…", ""), c("file", "Export project file", ""), sep(),
                c("share", "Copy share link", ""), c("copy", "Copy plan as text", ""), c("download", "Download plan", ""), sep(),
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
        "hang" => {
            o.push_str(&menu("File", &[c("copy", "Copy measurements", ""), c("download", "Download measurements", ""), c("print", "Print", "")]));
        }
        _ => {}
    }
    let mut view = vec![ui("left", "Left panel", ""), ui("right", "Right panel", ""), ui("theme", "Light / dark theme", "")];
    if parts.tool == "plan" {
        view.push(sep());
        for (k, t) in ["Step 1 · Wall", "Step 2 · Keep-out", "Step 3 · Pictures", "Step 4 · Layout"].iter().enumerate() {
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
    let mut help = vec![];
    if !parts.right.is_empty() {
        help.push(ui("guide", "Show the guide", ""));
    }
    if parts.tool == "plan" {
        help.push(ui("shortcuts", "Keyboard shortcuts", "?"));
    }
    help.push(format!("<a role=\"menuitem\" class=\"mi\" aria-label=\"Ideas &amp; guides\" title=\"Ideas &amp; guides\" href=\"/ideas\"><span>Ideas &amp; guides</span></a>"));
    o.push_str(&menu("Help", &help));
    o.push_str("</nav>");
    o
}

/// The phone menu: every tool and guide, as a fold-out.
fn app_menu(tool: &str) -> String {
    let mut o = String::from("<details class=\"appmenu\"><summary class=\"tb-icon\" aria-label=\"Open navigation\"><svg viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.4\" aria-hidden=\"true\"><path d=\"M2.5 4h11M2.5 8h11M2.5 12h11\"/></svg><span class=\"sr-only\">Open navigation</span></summary><nav class=\"appmenu-panel\" aria-label=\"Menu\">");
    if tool == "plan" {
        o.push_str("<p>Project</p>");
        for (cmd, label) in [("save", "Save in this browser"), ("load", "Open saved plan"), ("import", "Import project file"), ("file", "Export project file"), ("share", "Copy share link"), ("sheet", "Install sheet")] {
            let _ = write!(o, "<button type=\"button\" class=\"am-b\" data-cmd=\"{cmd}\">{label}</button>");
        }
        o.push_str("<p>Tools</p>");
    }
    for (label, href) in RAIL {
        let _ = write!(o, "<a href=\"{href}\">{label}</a>");
    }
    for (head, links) in FOOT.iter().skip(1) {
        let _ = write!(o, "<p>{head}</p>");
        for (l, h) in links.iter().take(4) {
            let _ = write!(o, "<a href=\"{h}\">{}</a>", esc(l));
        }
    }
    o.push_str("</nav></details>");
    o
}

/// A page without a tool: the reading view in the workspace.
pub fn reading_page(path: &str, title: &str, desc: &str, heading: &str, left: String, body: &str, aside: &str) -> String {
    let parts = Parts {
        tool: "",
        left_title: "On this page",
        left,
        center: format!("<div class=\"reader\"><div class=\"reader-col\">{body}</div></div>"),
        right: String::new(),
        actions: String::from("<a class=\"btn primary sm\" href=\"/layout-planner\">Open the planner</a>"),
        status: String::new(),
    };
    app_page(path, title, desc, heading, &parts, aside)
}

/// Intro block for guide panels and reading views.
pub fn intro(d: &Doc) -> String {
    let mut o = format!(
        "<header class=\"intro\"><p class=\"eyebrow\">{}</p><h2 class=\"intro-h\">{}</h2><p class=\"lede\">{}</p><div class=\"btn-row\">",
        esc(&d.eyebrow),
        esc(&d.h1),
        inline(&d.lede)
    );
    for (label, href, dark) in &d.btns {
        let _ = write!(o, "<a class=\"btn {}\" href=\"{href}\">{}</a>", if *dark { "primary" } else { "" }, esc(label));
    }
    o.push_str("</div></header>");
    o
}

/// The quick-facts cards as a compact list.
pub fn facts(d: &Doc) -> String {
    if d.cards.is_empty() {
        return String::new();
    }
    let mut o = String::from("<dl class=\"facts\">");
    for (h, p) in &d.cards {
        let _ = write!(o, "<div><dt>{}</dt><dd>{}</dd></div>", esc(h), inline(p));
    }
    o.push_str("</dl>");
    o
}

/// Everything a tool page explains, for the Guide panel or a reading view.
pub fn guide(d: &Doc, with_toc: bool, with_faq: bool) -> String {
    let mut o = String::from("<div class=\"guide\">");
    o.push_str(&intro(d));
    o.push_str(&facts(d));
    if d.toc && with_toc {
        o.push_str(&toc(d));
    }
    o.push_str(&article(d));
    if with_faq {
        o.push_str(&faq_html(d));
    }
    o.push_str(&cta_reviewed(d));
    if !d.keep.is_empty() {
        let _ = write!(o, "<section class=\"kp\"><h2>Keep planning</h2>{}</section>", keep_list(d));
    }
    o.push_str("</div>");
    o
}

/// "On this page" links for a reading view's left panel.
pub fn toc_list(d: &Doc) -> String {
    let mut o = String::from("<nav class=\"jump\" aria-label=\"On this page\">");
    for s in d.sections.iter().filter(|s| !s.standalone) {
        let _ = write!(o, "<a href=\"#{}\"><b>{}</b></a>", s.id, esc(&s.title));
    }
    for s in d.sections.iter().filter(|s| s.standalone) {
        let _ = write!(o, "<a href=\"#{}\"><b>{}</b></a>", s.id, esc(&s.title));
    }
    if !d.table.is_empty() {
        o.push_str("<a href=\"#measurements\"><b>Measurement reference</b></a>");
    }
    if !d.faq.is_empty() {
        let _ = write!(o, "<a href=\"#faq\"><b>{}</b></a>", esc(&d.faq_title));
    }
    o.push_str("</nav>");
    o
}
