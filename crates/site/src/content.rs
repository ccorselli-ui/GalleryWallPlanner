//! Page text lives in plain text files under `content/`; this reads them.
//!
//! Syntax: `title = ...` and `desc = ...` lines for the page's title and
//! description, then an optional `@printnote` block (one paragraph).

use geom::esc;

#[derive(Default)]
pub struct Doc {
    pub title: String,
    pub desc: String,
    pub printnote: String,
}

pub fn parse(src: &str) -> Doc {
    let mut d = Doc::default();
    let mut note = false;
    let mut para: Vec<&str> = vec![];
    for raw in src.lines() {
        let line = raw.trim();
        if let Some(name) = line.strip_prefix('@') {
            note = name.trim() == "printnote";
        } else if note {
            if !line.is_empty() {
                para.push(line);
            }
        } else if let Some((k, v)) = line.split_once('=') {
            match k.trim() {
                "title" => d.title = v.trim().to_string(),
                "desc" => d.desc = v.trim().to_string(),
                _ => {}
            }
        }
    }
    d.printnote = para.join(" ");
    d
}

/// Inline markup: `**bold**` only; everything else is escaped.
pub fn inline(s: &str) -> String {
    let e = esc(s);
    let mut o = String::new();
    let mut bold = false;
    for (i, part) in e.split("**").enumerate() {
        if i > 0 {
            o.push_str(if bold { "</b>" } else { "<b>" });
            bold = !bold;
        }
        o.push_str(part);
    }
    if bold {
        o.push_str("</b>");
    }
    o
}
