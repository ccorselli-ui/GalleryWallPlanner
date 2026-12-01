//! Picture Wall Planner as a desktop app for macOS, Windows and Linux: the same
//! pages as the website (the planner engine is Rust compiled to WebAssembly),
//! shown in a native window.
//! The app adds what a browser tab does by itself: a real Save dialog for
//! project files and plans, and opening printable sheets in the default browser.

use std::fs;
use std::process::Command;
use tauri::menu::{AboutMetadata, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::Manager;

/// Save text to a file the person chooses. Returns false when they cancel.
#[tauri::command]
fn save_file(name: String, contents: String) -> Result<bool, String> {
    let ext = name.rsplit('.').next().unwrap_or("txt").to_string();
    let picked = rfd::FileDialog::new()
        .set_file_name(&name)
        .add_filter(ext.to_uppercase(), &[ext.as_str()])
        .save_file();
    match picked {
        Some(path) => fs::write(&path, contents).map(|_| true).map_err(|e| e.to_string()),
        None => Ok(false),
    }
}

/// Open a printable sheet (a complete HTML page) in the default browser, where
/// it prints at true scale.
#[tauri::command]
fn open_sheet(name: String, html: String) -> Result<(), String> {
    let safe: String = name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '.' { c } else { '-' })
        .collect();
    let file = if safe.ends_with(".html") { safe } else { format!("{safe}.html") };
    let path = std::env::temp_dir().join(file);
    fs::write(&path, html).map_err(|e| e.to_string())?;
    open_in_browser(&path).spawn().map(|_| ()).map_err(|e| e.to_string())
}

/// The system's own way to open a file in its default app.
fn open_in_browser(path: &std::path::Path) -> Command {
    if cfg!(target_os = "macos") {
        let mut c = Command::new("open");
        c.arg(path);
        c
    } else if cfg!(target_os = "windows") {
        // `start` is built into cmd; the empty "" is the window title
        let mut c = Command::new("cmd");
        c.args(["/C", "start", ""]).arg(path);
        c
    } else {
        let mut c = Command::new("xdg-open");
        c.arg(path);
        c
    }
}

/// Self-test (only when PWP_SELFTEST names a report file): the page reports
/// what it shows; after the staircase page the app quits.
#[tauri::command]
fn self_test_report(app: tauri::AppHandle, line: String, done: bool) {
    if let Ok(path) = std::env::var("PWP_SELFTEST") {
        let mut old = fs::read_to_string(&path).unwrap_or_default();
        old.push_str(&line);
        old.push('\n');
        let _ = fs::write(&path, old);
        if done {
            app.exit(0);
        }
    }
}

const SELF_TEST_JS: &str = r##"setTimeout(function () {
  var d = document, onStair = location.pathname.indexOf("staircase") >= 0;
  var line = location.pathname + " title=" + d.title + " frames=" + d.querySelectorAll(".frb").length +
    " drawing=" + !!d.querySelector("#lp-svgel") + " steps=" + d.querySelectorAll(".flow-s").length +
    " stairs=" + !!d.querySelector(".plot .stairline") + " app=" + !!window.__TAURI__ +
    " in-app=" + d.documentElement.classList.contains("in-app") +
    " page-menu-visible=" + !!(d.querySelector(".menubar") && d.querySelector(".menubar").offsetWidth > 0);
  if (window.__pwpMenu) { window.__pwpMenu("plan:selall"); line += " menu-selall=" + d.querySelectorAll(".frb.multi, .frb.sel").length; }
  window.__TAURI__.core.invoke("self_test_report", { line: line, done: onStair }).then(function () {
    if (!onStair) location.href = "/staircase";
  });
}, 2500);"##;

/// The macOS menu bar. Item ids are passed to the page, which runs the same
/// command as its own buttons: "plan:<cmd>", "ui:<what>", "zoom:<how>", "go:<page>".
fn build_menu<R: tauri::Runtime>(h: &tauri::AppHandle<R>) -> tauri::Result<Menu<R>> {
    let item = |id: &str, text: &str, accel: Option<&str>| MenuItem::with_id(h, id, text, true, accel);
    let sep = || PredefinedMenuItem::separator(h);
    let about = AboutMetadata {
        name: Some("Picture Wall Planner".into()),
        version: Some(env!("CARGO_PKG_VERSION").into()),
        comments: Some("Plan picture walls and staircase galleries to the millimetre.".into()),
        ..Default::default()
    };
    // macOS: the app menu; Windows and Linux: About goes to Help and Quit to File
    let mac = cfg!(target_os = "macos");
    let about_item = PredefinedMenuItem::about(h, Some("About Picture Wall Planner"), Some(about.clone()))?;
    let quit_item = PredefinedMenuItem::quit(h, None)?;
    let app_menu = Submenu::with_items(
        h,
        "Picture Wall Planner",
        true,
        &[
            &about_item,
            &sep()?,
            &PredefinedMenuItem::services(h, None)?,
            &sep()?,
            &PredefinedMenuItem::hide(h, None)?,
            &PredefinedMenuItem::hide_others(h, None)?,
            &PredefinedMenuItem::show_all(h, None)?,
            &sep()?,
            &quit_item,
        ],
    )?;
    let file = Submenu::with_items(
        h,
        "File",
        true,
        &[
            &item("plan:newplan", "New Plan", Some("CmdOrCtrl+N"))?,
            &item("plan:import", "Open Project…", Some("CmdOrCtrl+O"))?,
            &item("plan:file", "Save Project As…", Some("CmdOrCtrl+S"))?,
            &sep()?,
            &item("plan:addpics", "Add Pictures from a Folder…", Some("CmdOrCtrl+Shift+O"))?,
            &item("plan:photo", "Wall Photo…", None)?,
            &sep()?,
            &item("plan:sheet", "Install Sheet…", Some("CmdOrCtrl+P"))?,
            &item("plan:papertpl", "Full-size Paper Template…", None)?,
            &item("plan:nail", "Nail Template…", None)?,
            &item("plan:download", "Export Plan as Text…", None)?,
            &sep()?,
            &PredefinedMenuItem::close_window(h, None)?,
        ],
    )?;
    if !mac {
        file.append(&sep()?)?;
        file.append(&PredefinedMenuItem::quit(h, Some("Quit"))?)?;
    }
    let edit = Submenu::with_items(
        h,
        "Edit",
        true,
        &[
            &item("plan:undo", "Undo", Some("CmdOrCtrl+Z"))?,
            &item("plan:redo", "Redo", Some("CmdOrCtrl+Shift+Z"))?,
            &sep()?,
            &PredefinedMenuItem::cut(h, None)?,
            &PredefinedMenuItem::copy(h, None)?,
            &PredefinedMenuItem::paste(h, None)?,
            &PredefinedMenuItem::select_all(h, None)?,
            &sep()?,
            &item("plan:selall", "Select All Frames", Some("CmdOrCtrl+Shift+A"))?,
            &item("plan:selnone", "Clear Selection", None)?,
            &item("plan:dup", "Duplicate", Some("CmdOrCtrl+D"))?,
            &item("plan:del", "Delete Frame", None)?,
            &item("plan:lock", "Lock / Unlock", Some("CmdOrCtrl+L"))?,
            &sep()?,
            &item("plan:group", "Group", Some("CmdOrCtrl+G"))?,
            &item("plan:ungroup", "Ungroup", Some("CmdOrCtrl+Shift+G"))?,
        ],
    )?;
    let arrange = Submenu::with_items(
        h,
        "Arrange",
        true,
        &[
            &item("plan:autofit", "Auto Fit", Some("CmdOrCtrl+Shift+F"))?,
            &item("plan:rotate", "Turn 90°", Some("CmdOrCtrl+R"))?,
            &sep()?,
            &item("plan:al_l", "Align Left", None)?,
            &item("plan:al_c", "Align Centres", None)?,
            &item("plan:al_r", "Align Right", None)?,
            &item("plan:al_t", "Align Top", None)?,
            &item("plan:al_m", "Align Middles", None)?,
            &item("plan:al_b", "Align Bottom", None)?,
            &sep()?,
            &item("plan:dist_h", "Distribute Across", None)?,
            &item("plan:dist_v", "Distribute Up", None)?,
        ],
    )?;
    let view = Submenu::with_items(
        h,
        "View",
        true,
        &[
            &item("zoom:in", "Zoom In", Some("CmdOrCtrl+="))?,
            &item("zoom:out", "Zoom Out", Some("CmdOrCtrl+-"))?,
            &item("zoom:fit", "Zoom to Fit", Some("CmdOrCtrl+0"))?,
            &sep()?,
            &item("ui:left", "Show / Hide Left Panel", Some("CmdOrCtrl+Alt+1"))?,
            &item("ui:right", "Show / Hide Right Panel", Some("CmdOrCtrl+Alt+2"))?,
            &item("ui:grid", "Grid", None)?,
            &item("ui:theme", "Light / Dark", None)?,
            &sep()?,
            &item("go:/layout-planner", "Wall Planner", Some("CmdOrCtrl+1"))?,
            &item("go:/staircase", "Staircase", Some("CmdOrCtrl+2"))?,
            &item("go:/templates", "Templates", Some("CmdOrCtrl+3"))?,
            &sep()?,
            &PredefinedMenuItem::fullscreen(h, None)?,
        ],
    )?;
    let window = Submenu::with_items(
        h,
        "Window",
        true,
        &[&PredefinedMenuItem::minimize(h, None)?, &PredefinedMenuItem::maximize(h, None)?],
    )?;
    let help = Submenu::with_items(
        h,
        "Help",
        true,
        &[&item("ui:shortcuts", "Keyboard Shortcuts", Some("CmdOrCtrl+/"))?],
    )?;
    if mac {
        Menu::with_items(h, &[&app_menu, &file, &edit, &arrange, &view, &window, &help])
    } else {
        help.append(&sep()?)?;
        help.append(&PredefinedMenuItem::about(h, Some("About Picture Wall Planner"), Some(about))?)?;
        Menu::with_items(h, &[&file, &edit, &arrange, &view, &window, &help])
    }
}

fn main() {
    let self_test = std::env::var("PWP_SELFTEST").is_ok();
    tauri::Builder::default()
        .menu(build_menu)
        .on_menu_event(|app, event| {
            // hand the menu choice to the page
            if let Some(w) = app.get_webview_window("main") {
                let id = event.id().as_ref().replace(['\\', '"'], "");
                let _ = w.eval(format!("window.__pwpMenu && window.__pwpMenu(\"{id}\")"));
            }
        })
        .on_page_load(move |webview, payload| {
            if self_test && matches!(payload.event(), tauri::webview::PageLoadEvent::Finished) {
                let _ = webview.eval(SELF_TEST_JS);
            }
        })
        .invoke_handler(tauri::generate_handler![save_file, open_sheet, self_test_report])
        .run(tauri::generate_context!())
        .expect("Picture Wall Planner could not start");
}
