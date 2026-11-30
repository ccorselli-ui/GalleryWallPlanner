//! Shared geometry and rendering for the picture wall planner.
//!
//! Everything a visitor sees change on screen is computed here, in Rust:
//! the static site generator calls it to draw the first state of every tool,
//! and the WebAssembly module calls it again whenever an input changes.
//!
//! Protocol with the page: `handle(tool, input)` takes `key=value` lines and
//! returns a list of updates separated by `\x1e`. Each update is
//! `target\x1fpayload`; a target starting with `=` sets an input value,
//! `!` is an action for the browser (download, copy, store...), anything else
//! is an element id whose inner HTML is replaced.

pub mod autofit;
pub mod fmt;
pub mod hang;
pub mod json;
pub mod plan;
pub mod planstair;
pub mod planview;
pub mod stair;
pub mod svg;
pub mod tpl;

use std::collections::HashMap;

/// Parsed `key=value` input lines.
pub struct Params(pub HashMap<String, String>);

impl Params {
    pub fn parse(input: &str) -> Params {
        let mut m = HashMap::new();
        for line in input.split('\n') {
            if let Some((k, v)) = line.split_once('=') {
                m.insert(k.trim().to_string(), v.to_string());
            }
        }
        Params(m)
    }
    pub fn s(&self, k: &str) -> &str {
        self.0.get(k).map(|s| s.as_str()).unwrap_or("")
    }
    pub fn f(&self, k: &str, d: f64) -> f64 {
        match self.0.get(k).and_then(|s| s.trim().replace(',', ".").parse::<f64>().ok()) {
            Some(v) if v.is_finite() => v,
            _ => d,
        }
    }
    pub fn has(&self, k: &str) -> bool {
        self.0.contains_key(k)
    }
}

/// Collects updates for the page.
#[derive(Default)]
pub struct Out(pub String);

impl Out {
    pub fn html(&mut self, id: &str, html: &str) {
        self.push(id, html);
    }
    pub fn value(&mut self, id: &str, v: &str) {
        self.push(&format!("={id}"), v);
    }
    pub fn action(&mut self, name: &str, payload: &str) {
        self.push(&format!("!{name}"), payload);
    }
    fn push(&mut self, t: &str, p: &str) {
        self.0.push_str(t);
        self.0.push('\x1f');
        self.0.push_str(p);
        self.0.push('\x1e');
    }
    /// Look up the html written for an id (used by the site generator).
    pub fn get(&self, id: &str) -> String {
        for part in self.0.split('\x1e') {
            if let Some((t, p)) = part.split_once('\x1f') {
                if t == id {
                    return p.to_string();
                }
            }
        }
        String::new()
    }
}

/// Entry point shared by the site generator and the WebAssembly module.
pub fn handle(tool: &str, input: &str) -> String {
    let p = Params::parse(input);
    let mut out = Out::default();
    match tool {
        "stair" => stair::run(&p, &mut out),
        "hang" => hang::run(&p, &mut out),
        "tpl" => tpl::run(&p, &mut out),
        "plan" => plan::run(&p, &mut out),
        _ => {}
    }
    out.0
}

/// Escape text for HTML.
pub fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\'' => o.push_str("&#39;"),
            _ => o.push(c),
        }
    }
    o
}
