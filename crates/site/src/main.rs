//! Static site generator for the Picture Wall Planner application.
//!
//! Usage: site <content dir> <static dir> <planner.wasm> <out dir>

mod appshell;
mod content;
mod layout;
mod tools;

use appshell::{app_page, guide, reading_page, toc_list};
use content::{parse, Doc};
use layout::{FOOT, LOGO};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

fn read_doc(dir: &Path, name: &str) -> Doc {
    let p = dir.join(format!("{name}.txt"));
    let src = fs::read_to_string(&p).unwrap_or_else(|e| panic!("cannot read {}: {e}", p.display()));
    let mut d = parse(&src);
    // the app has no question-and-answer section
    d.faq.clear();
    d
}

fn write(out: &Path, path: &str, html: &str) {
    let dir = if path == "/" { out.to_path_buf() } else { out.join(path.trim_start_matches('/')) };
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("index.html"), html).unwrap();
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

/// The planner's "measured does not mean guessed" note, for its guide.
fn band(d: &Doc) -> String {
    if d.band.is_empty() {
        return String::new();
    }
    let (eb, h) = d.band[0].split_once('|').unwrap_or(("", &d.band[0]));
    let mut o = format!(
        "<section class=\"note-card\"><p class=\"eyebrow\">{}</p><h3>{}</h3><p>{}</p><ul>",
        geom::esc(eb.trim()),
        geom::esc(h.trim()),
        content::inline(d.band.get(1).map(|s| s.as_str()).unwrap_or(""))
    );
    for (l, href) in &d.band_links {
        o.push_str(&format!("<li><a href=\"{href}\">{}</a></li>", geom::esc(l)));
    }
    o.push_str("</ul></section>");
    o
}

fn title_for(path: &str) -> String {
    for (_, links) in FOOT {
        for (l, h) in links {
            if *h == path {
                return l.to_string();
            }
        }
    }
    let last = path.rsplit('/').next().unwrap_or(path);
    let mut s = last.replace('-', " ");
    if let Some(f) = s.get_mut(0..1) {
        f.make_ascii_uppercase();
    }
    s
}

/// Links to every guide topic, used as the left panel of reading views.
fn library() -> String {
    let mut o = String::new();
    for (head, links) in FOOT {
        o.push_str(&format!("<details class=\"sec\" open><summary class=\"sec-h\"><h3 class=\"sec-t\">{head}</h3><svg class=\"chev\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.6\" aria-hidden=\"true\"><path d=\"M4 6l4 4 4-4\"/></svg></summary><div class=\"sec-b\"><nav class=\"jump\">"));
        for (l, h) in links {
            o.push_str(&format!("<a href=\"{h}\"><b>{}</b></a>", geom::esc(l)));
        }
        o.push_str("</nav></div></details>");
    }
    o
}

fn placeholder(path: &str) -> String {
    let t = title_for(path);
    let body = format!(
        "<header class=\"intro\"><p class=\"eyebrow\">Guide</p><h2 class=\"intro-h\">{}</h2><p class=\"lede\">This guide is not part of this version of the planner yet. The tools already do the measuring: start with the layout planner, or use the calculator for a single row.</p>\
         <div class=\"btn-row\"><a class=\"btn primary\" href=\"/layout-planner\">Open the planner</a><a class=\"btn\" href=\"/hanging-calculator\">Hanging calculator</a></div></header>",
        geom::esc(&t)
    );
    reading_page(path, &t, "A guide from the Picture Wall Planner.", &t, library(), &body, "<div class=\"guide\"><p class=\"note\">Pick a topic on the left, or open one of the tools from the rail.</p></div>")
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
    let mut g = guide(&d, true, false);
    g.push_str(&band(&d));
    let parts = tools::planner("plan");
    pages.push(("/layout-planner".into(), app_page("/layout-planner", &d.title, &d.desc, "Layout planner", &parts, &g)));

    let d = read_doc(cdir, "staircase");
    let parts = tools::planner("stair");
    let stair = app_page("/staircase", &d.title, &d.desc, "Staircase", &parts, &guide(&d, true, false));
    pages.push(("/staircase".into(), stair.clone()));
    pages.push(("/".into(), stair));

    let d = read_doc(cdir, "hanging-calculator");
    let parts = tools::hang();
    pages.push(("/hanging-calculator".into(), app_page("/hanging-calculator", &d.title, &d.desc, "Hanging calculator", &parts, &guide(&d, true, false))));

    let d = read_doc(cdir, "templates");
    let parts = tools::templates(&d.printnote);
    pages.push(("/templates".into(), app_page("/templates", &d.title, &d.desc, "Templates", &parts, &guide(&d, true, false))));

    let d = read_doc(cdir, "ideas");
    let ideas = reading_page("/ideas", &d.title, &d.desc, "Ideas", toc_list(&d), &guide(&d, false, true), "<div class=\"guide\"><p class=\"note\">Every idea here ends in the planner: enter the wall, add the frames, press Auto fit.</p><div class=\"btn-col\"><a class=\"btn primary wide\" href=\"/layout-planner\">Open the planner</a><a class=\"btn wide\" href=\"/templates\">Browse templates</a></div></div>");
    pages.push(("/ideas".into(), ideas));

    // every internal link gets a page, so nothing leads to a dead end
    let have: BTreeSet<String> = pages.iter().map(|(p, _)| p.clone()).collect();
    let mut wanted = BTreeSet::new();
    for (_, html) in &pages {
        for part in html.split("href=\"/").skip(1) {
            let target = part.split(['"', '#', '?']).next().unwrap_or("");
            let target = format!("/{}", target.trim_end_matches('/'));
            if target.len() > 1 && !target.contains('.') && !have.contains(&target) {
                wanted.insert(target);
            }
        }
    }
    for (_, links) in FOOT {
        for (_, h) in links {
            if !have.contains(*h) {
                wanted.insert(h.to_string());
            }
        }
    }
    for p in &wanted {
        pages.push((p.clone(), placeholder(p)));
    }
    for (p, html) in &pages {
        write(out, p, html);
    }
    fs::write(out.join("404.html"), placeholder("/page-not-found")).unwrap();
    println!("wrote {} pages to {}", pages.len(), out.display());
}
