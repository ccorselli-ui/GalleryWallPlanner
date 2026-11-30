//! Static site generator for the Picture Wall Planner application.
//!
//! Usage: site <content dir> <static dir> <planner.wasm> <out dir>

mod appshell;
mod content;
mod layout;
mod tools;

use appshell::app_page;
use content::{parse, Doc};
use layout::LOGO;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

fn read_doc(dir: &Path, name: &str) -> Doc {
    let p = dir.join(format!("{name}.txt"));
    let src = fs::read_to_string(&p).unwrap_or_else(|e| panic!("cannot read {}: {e}", p.display()));
    parse(&src)
}

fn write(out: &Path, path: &str, html: &str) {
    let dir = if path == "/" { out.to_path_buf() } else { out.join(path.trim_start_matches('/')) };
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("index.html"), html).unwrap();
}

/// A short fingerprint of the files a page loads (FNV-1a), so every build
/// gets new addresses for them and no browser keeps running an old copy.
fn build_version(files: &[&Path]) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for f in files {
        for b in fs::read(f).unwrap_or_default() {
            h ^= b as u64;
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
    }
    format!("{:08x}", h >> 32)
}

/// Point a page at this build's script, styles and engine.
fn stamp(html: &str, v: &str) -> String {
    html.replacen("<meta charset=\"utf-8\">", &format!("<meta charset=\"utf-8\"><meta name=\"pwp-build\" content=\"{v}\">"), 1)
        .replace("href=\"/style.css\"", &format!("href=\"/style.css?v={v}\""))
        .replace("src=\"/app.js\"", &format!("src=\"/app.js?v={v}\""))
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let p = e.path();
        if p.is_dir() {
            copy_dir(&p, &to.join(e.file_name()));
        } else {
            fs::copy(&p, to.join(e.file_name())).unwrap();
        }
    }
}

/// The page for an address that does not exist: a short note and the tools.
fn not_found() -> String {
    let parts = appshell::Parts {
        tool: "",
        left_title: "",
        left: String::new(),
        center: "<div class=\"reader\"><div class=\"reader-col\"><header class=\"intro\"><h2 class=\"intro-h\">Page not found</h2><p class=\"lede\">There is nothing at this address. Pick a tool from the rail, or open the planner.</p>\
                 <div class=\"btn-row\"><a class=\"btn primary\" href=\"/layout-planner\">Open the planner</a><a class=\"btn\" href=\"/staircase\">Staircase</a><a class=\"btn\" href=\"/templates\">Templates</a></div></header></div></div>"
            .into(),
        right: String::new(),
        actions: String::new(),
        status: String::new(),
    };
    app_page("/page-not-found", "Page not found", "This page does not exist.", "Page not found", &parts)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 5 {
        eprintln!("usage: site <content dir> <static dir> <planner.wasm> <out dir>");
        std::process::exit(2);
    }
    let cdir = Path::new(&args[1]);
    let sdir = Path::new(&args[2]);
    let wasm = Path::new(&args[3]);
    let out = Path::new(&args[4]);
    if out.exists() {
        fs::remove_dir_all(out).unwrap();
    }
    fs::create_dir_all(out).unwrap();
    copy_dir(sdir, out);
    fs::copy(wasm, out.join("planner.wasm")).expect("copy planner.wasm");
    fs::write(out.join("favicon.svg"), LOGO.replace("<svg ", "<svg xmlns=\"http://www.w3.org/2000/svg\" ")).unwrap();

    let mut pages: Vec<(String, String)> = Vec::new();

    // the planner is the application's home
    let d = read_doc(cdir, "layout-planner");
    let parts = tools::planner("plan");
    pages.push(("/layout-planner".into(), app_page("/layout-planner", &d.title, &d.desc, "Layout planner", &parts)));

    let d = read_doc(cdir, "staircase");
    let parts = tools::planner("stair");
    let stair = app_page("/staircase", &d.title, &d.desc, "Staircase", &parts);
    pages.push(("/staircase".into(), stair.clone()));
    pages.push(("/".into(), stair));

    let d = read_doc(cdir, "templates");
    let parts = tools::templates(&d.printnote);
    pages.push(("/templates".into(), app_page("/templates", &d.title, &d.desc, "Templates", &parts)));

    // every internal link must lead to a page: a missing one is a leftover link
    let have: BTreeSet<String> = pages.iter().map(|(p, _)| p.clone()).collect();
    let mut missing = BTreeSet::new();
    for (from, html) in &pages {
        for part in html.split("href=\"/").skip(1) {
            let target = part.split(['"', '#', '?']).next().unwrap_or("");
            let target = format!("/{}", target.trim_end_matches('/'));
            if target.len() > 1 && !target.contains('.') && !have.contains(&target) {
                missing.insert(format!("{target} (linked from {from})"));
            }
        }
    }
    if !missing.is_empty() {
        eprintln!("links to pages that do not exist:");
        for m in &missing {
            eprintln!("  {m}");
        }
        std::process::exit(1);
    }
    let v = build_version(&[&sdir.join("app.js"), &sdir.join("style.css"), wasm]);
    for (p, html) in &pages {
        write(out, p, &stamp(html, &v));
    }
    fs::write(out.join("404.html"), stamp(&not_found(), &v)).unwrap();
    println!("wrote {} pages to {}", pages.len(), out.display());
}
