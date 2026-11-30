//! Page copy lives in plain text files under `content/`; this reads them.
//!
//! Syntax: `key = value` lines for the hero, then `@block` sections.

use geom::esc;

#[derive(Default)]
pub struct Section {
    pub title: String,
    pub id: String,
    pub blocks: Vec<Block>,
    /// shown after the article and left out of "On this page"
    pub standalone: bool,
}

pub enum Block {
    P(String),
    Ul(Vec<String>),
    Group { title: String, desc: String, items: Vec<(String, String)> },
}

#[derive(Default)]
pub struct Doc {
    pub title: String,
    pub desc: String,
    pub eyebrow: String,
    pub h1: String,
    pub lede: String,
    pub btns: Vec<(String, String, bool)>,
    pub reviewed: String,
    pub toc: bool,
    pub cards: Vec<(String, String)>,
    pub sections: Vec<Section>,
    pub table_title: String,
    pub table: Vec<Vec<String>>,
    pub note: String,
    pub faq_title: String,
    pub faq: Vec<(String, String)>,
    pub cta: Option<(String, String, String, String)>,
    pub keep: Vec<(String, String)>,
    pub band: Vec<String>,
    pub band_links: Vec<(String, String)>,
    pub printnote: String,
}

pub fn slug(s: &str) -> String {
    let mut o = String::new();
    let mut dash = false;
    for c in s.chars() {
        if c.is_ascii_alphanumeric() {
            o.push(c.to_ascii_lowercase());
            dash = false;
        } else if !dash && !o.is_empty() {
            o.push('-');
            dash = true;
        }
    }
    o.trim_end_matches('-').to_string()
}

fn pair(s: &str) -> (String, String) {
    match s.split_once('|') {
        Some((a, b)) => (a.trim().to_string(), b.trim().to_string()),
        None => (s.trim().to_string(), String::new()),
    }
}

pub fn parse(src: &str) -> Doc {
    let mut d = Doc { faq_title: "Frequently asked questions".into(), ..Default::default() };
    let mut mode = String::new();
    let mut para = String::new();
    let mut faq_q: Option<String> = None;

    fn flush(d: &mut Doc, mode: &str, para: &mut String, faq_q: &mut Option<String>) {
        let t = para.trim().to_string();
        para.clear();
        if t.is_empty() {
            return;
        }
        if mode == "faq" {
            if let Some(q) = faq_q.take() {
                d.faq.push((q, t));
            }
        } else if mode == "section" {
            if let Some(s) = d.sections.last_mut() {
                s.blocks.push(Block::P(t));
            }
        } else if mode == "band" {
            d.band.push(t);
        } else if mode == "printnote" {
            d.printnote = t;
        }
    }

    for raw in src.lines() {
        let line = raw.trim_end();
        if let Some(rest) = line.strip_prefix('@') {
            flush(&mut d, &mode, &mut para, &mut faq_q);
            let (name, arg) = rest.split_once(' ').unwrap_or((rest, ""));
            mode = if name == "aside-section" { "section".to_string() } else { name.to_string() };
            match name {
                "section" | "aside-section" => d.sections.push(Section {
                    title: arg.trim().into(),
                    id: slug(arg),
                    blocks: vec![],
                    standalone: name == "aside-section",
                }),
                "table" => d.table_title = arg.trim().into(),
                "note" => d.note = arg.trim().into(),
                "faq" => {
                    if !arg.trim().is_empty() {
                        d.faq_title = arg.trim().into();
                    }
                }
                "cta" => {
                    let p: Vec<String> = arg.split('|').map(|s| s.trim().to_string()).collect();
                    if p.len() == 4 {
                        d.cta = Some((p[0].clone(), p[1].clone(), p[2].clone(), p[3].clone()));
                    }
                }
                _ => {}
            }
            continue;
        }
        if mode.is_empty() {
            if let Some((k, v)) = line.split_once('=') {
                let v = v.trim().to_string();
                match k.trim() {
                    "title" => d.title = v,
                    "desc" => d.desc = v,
                    "eyebrow" => d.eyebrow = v,
                    "h1" => d.h1 = v,
                    "lede" => d.lede = v,
                    "reviewed" => d.reviewed = v,
                    "toc" => d.toc = v == "yes",
                    "btn" => {
                        let p: Vec<&str> = v.split('|').map(|s| s.trim()).collect();
                        d.btns.push((p[0].into(), p.get(1).unwrap_or(&"#").to_string(), p.get(2) == Some(&"dark")));
                    }
                    _ => {}
                }
            }
            continue;
        }
        match mode.as_str() {
            "cards" if !line.trim().is_empty() => d.cards.push(pair(line)),
            "keep" if !line.trim().is_empty() => d.keep.push(pair(line)),
            "bandlinks" if !line.trim().is_empty() => d.band_links.push(pair(line)),
            "table" if !line.trim().is_empty() => d.table.push(line.split('|').map(|s| s.trim().to_string()).collect()),
            "faq" => {
                if let Some(q) = line.strip_prefix("? ") {
                    flush(&mut d, &mode, &mut para, &mut faq_q);
                    faq_q = Some(q.trim().to_string());
                } else if line.trim().is_empty() {
                    flush(&mut d, &mode, &mut para, &mut faq_q);
                } else {
                    para.push_str(line.trim());
                    para.push(' ');
                }
            }
            "section" => {
                let t = line.trim();
                if let Some(item) = t.strip_prefix("- ") {
                    flush(&mut d, &mode, &mut para, &mut faq_q);
                    let s = d.sections.last_mut().unwrap();
                    match s.blocks.last_mut() {
                        Some(Block::Ul(v)) => v.push(item.to_string()),
                        _ => s.blocks.push(Block::Ul(vec![item.to_string()])),
                    }
                } else if let Some(g) = t.strip_prefix("### ") {
                    flush(&mut d, &mode, &mut para, &mut faq_q);
                    let (title, desc) = pair(g);
                    d.sections.last_mut().unwrap().blocks.push(Block::Group { title, desc, items: vec![] });
                } else if let Some(item) = t.strip_prefix("+ ") {
                    if let Some(Block::Group { items, .. }) = d.sections.last_mut().unwrap().blocks.last_mut() {
                        items.push(pair(item));
                    }
                } else if t.is_empty() {
                    flush(&mut d, &mode, &mut para, &mut faq_q);
                } else {
                    para.push_str(t);
                    para.push(' ');
                }
            }
            "band" | "printnote" => {
                if line.trim().is_empty() {
                    flush(&mut d, &mode, &mut para, &mut faq_q);
                } else {
                    para.push_str(line.trim());
                    para.push(' ');
                }
            }
            _ => {}
        }
    }
    flush(&mut d, &mode, &mut para, &mut faq_q);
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
