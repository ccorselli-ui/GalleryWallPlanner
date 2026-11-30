//! Page shell and the shared long-form blocks.

use crate::content::{inline, Block, Doc};
use geom::esc;
use std::fmt::Write;

pub const BRAND: &str = "Picture Wall Planner";

pub const LOGO: &str = "<svg viewBox=\"0 0 30 30\" aria-hidden=\"true\"><rect x=\"0.75\" y=\"0.75\" width=\"28.5\" height=\"28.5\" rx=\"2\" fill=\"#f6c915\" stroke=\"#1b1b1b\" stroke-width=\"1.5\"/><path d=\"M5 1v4M9 1v6M13 1v4M17 1v6M21 1v4M25 1v6\" stroke=\"#1b1b1b\" stroke-width=\"1.3\"/><rect x=\"8.5\" y=\"11\" width=\"13\" height=\"13\" fill=\"#fff\" stroke=\"#1b1b1b\" stroke-width=\"1.5\"/><circle cx=\"15\" cy=\"14.6\" r=\"1.9\" fill=\"#c2261a\"/></svg>";

pub const FOOT: [(&str, &[(&str, &str)]); 6] = [
    (
        "Tools",
        &[
            ("Layout planner", "/layout-planner"),
            ("Hanging calculator", "/hanging-calculator"),
            ("Templates", "/templates"),
            ("Staircase", "/staircase"),
            ("Layouts by count", "/layouts"),
        ],
    ),
    (
        "Learn",
        &[
            ("How to hang", "/how-to-hang"),
            ("Hanging height", "/how-high-to-hang-pictures"),
            ("Hang without nails", "/hang-without-nails"),
            ("Heavy pictures & mirrors", "/how-to-hang-heavy-pictures"),
            ("Hang canvas art", "/how-to-hang-canvas"),
            ("Spacing guide", "/spacing-guide"),
            ("Frame sizes", "/picture-frame-sizes"),
            ("Poster sizes", "/poster-sizes"),
            ("Size guide", "/size-guide"),
            ("Arrangements", "/arrangements"),
            ("Frame sets", "/frame-sets"),
        ],
    ),
    (
        "Rooms",
        &[
            ("Gallery wall ideas", "/ideas"),
            ("Living room", "/living-room"),
            ("Bedroom", "/bedroom"),
            ("Hallway", "/hallway"),
            ("Dining room", "/dining-room"),
            ("Home office", "/home-office"),
            ("Bathroom", "/bathroom"),
        ],
    ),
    (
        "Walls",
        &[
            ("Above a couch", "/above-couch"),
            ("Above a bed", "/above-bed"),
            ("Around a TV", "/around-tv"),
            ("With a mirror", "/with-mirror"),
            ("Small walls", "/small-walls"),
            ("Grid layout", "/grid-layout"),
            ("Photo collage wall", "/photo-collage-wall"),
        ],
    ),
    (
        "Styles",
        &[
            ("Modern", "/styles/modern"),
            ("Minimalist", "/styles/minimalist"),
            ("Eclectic", "/styles/eclectic"),
            ("Black and white", "/styles/black-white"),
            ("Family photos", "/styles/family-photos"),
            ("Mixed frames", "/styles/mixed-frames"),
        ],
    ),
    (
        "Trust",
        &[
            ("About", "/about"),
            ("Methodology", "/methodology"),
            ("Privacy", "/privacy"),
            ("Terms", "/terms"),
            ("Corrections", "/contact"),
            ("Changelog", "/changelog"),
        ],
    ),
];

pub fn toc(d: &Doc) -> String {
    let mut o = String::from("<nav class=\"toc\" aria-label=\"On this page\"><p class=\"eyebrow\">On this page</p><ul>");
    for s in d.sections.iter().filter(|s| !s.standalone) {
        let _ = write!(o, "<li><a href=\"#{}\">{}</a></li>", s.id, esc(&s.title));
    }
    if !d.table.is_empty() {
        o.push_str("<li><a href=\"#measurements\">Measurement reference</a></li>");
    }
    if !d.faq.is_empty() {
        let _ = write!(o, "<li><a href=\"#faq\">{}</a></li>", esc(&d.faq_title));
    }
    o.push_str("</ul></nav>");
    o
}

pub fn article(d: &Doc) -> String {
    let mut o = String::from("<article class=\"article\">");
    let ordered: Vec<&crate::content::Section> =
        d.sections.iter().filter(|s| !s.standalone).chain(d.sections.iter().filter(|s| s.standalone)).collect();
    let n_in = d.sections.iter().filter(|s| !s.standalone).count();
    for (si, s) in ordered.into_iter().enumerate() {
        if si == n_in {
            o.push_str("</article>");
        }
        let _ = write!(o, "<section id=\"{}\"><h2>{}</h2>", s.id, esc(&s.title));
        let mut in_groups = false;
        for b in &s.blocks {
            match b {
                Block::P(t) => {
                    let _ = write!(o, "<p>{}</p>", inline(t));
                }
                Block::Ul(items) => {
                    o.push_str("<ul class=\"dash\">");
                    for i in items {
                        let _ = write!(o, "<li>{}</li>", inline(i));
                    }
                    o.push_str("</ul>");
                }
                Block::Group { title, desc, items } => {
                    if !in_groups {
                        o.push_str("<div class=\"groups\">");
                        in_groups = true;
                    }
                    let _ = write!(o, "<h3>{}</h3><p class=\"gd\">{}</p><ol class=\"numlist\">", esc(title), esc(desc));
                    for (n, (l, h)) in items.iter().enumerate() {
                        let _ = write!(o, "<li><a href=\"{h}\"><i>{}</i><span>{}</span></a></li>", n + 1, esc(l));
                    }
                    o.push_str("</ol>");
                }
            }
        }
        if in_groups {
            o.push_str("</div>");
        }
        o.push_str("</section>");
    }
    if d.sections.iter().all(|s| !s.standalone) {
        o.push_str("</article>");
    }
    if !d.table.is_empty() {
        let _ = write!(o, "<section id=\"measurements\" class=\"msec\"><div class=\"mtable\" role=\"region\" aria-label=\"{0}\" tabindex=\"0\"><h3>{0}</h3><table><thead><tr>", esc(&d.table_title));
        for h in &d.table[0] {
            let _ = write!(o, "<th>{}</th>", esc(h));
        }
        o.push_str("</tr></thead><tbody>");
        for row in &d.table[1..] {
            o.push_str("<tr>");
            for c in row {
                let _ = write!(o, "<td>{}</td>", esc(c));
            }
            o.push_str("</tr>");
        }
        let _ = write!(o, "</tbody></table></div><p class=\"mnote\">{}</p></section>", esc(&d.note));
    }
    o
}

/// Frequently asked questions as fold-out answers.
pub fn faq_html(d: &Doc) -> String {
    let mut o = String::new();
    if !d.faq.is_empty() {
        let _ = write!(o, "<section id=\"faq\" class=\"faq\"><h2>{}</h2>", esc(&d.faq_title));
        for (q, a) in &d.faq {
            let _ = write!(o, "<details><summary>{}</summary><p>{}</p></details>", esc(q), inline(a));
        }
        o.push_str("</section>");
    }
    o
}

pub fn cta_reviewed(d: &Doc) -> String {
    let mut o = String::new();
    if let Some((h, p, label, href)) = &d.cta {
        let _ = write!(
            o,
            "<div class=\"cta\">{}<div class=\"cta-body\"><h2>{}</h2><p>{}</p><a class=\"btn dark\" href=\"{href}\">{}</a></div></div>",
            ruler(),
            esc(h),
            esc(p),
            esc(label)
        );
    }
    if !d.reviewed.is_empty() {
        let _ = write!(o, "<p class=\"reviewed\">Last reviewed: {}</p>", esc(&d.reviewed));
    }
    o
}

pub fn keep_list(d: &Doc) -> String {
    let mut o = String::from("<ol class=\"numlist\">");
    for (n, (l, h)) in d.keep.iter().enumerate() {
        let _ = write!(o, "<li><a href=\"{h}\"><i>{}</i><span>{}</span></a></li>", n + 1, esc(l));
    }
    o.push_str("</ol>");
    o
}

/// A yellow tape-measure strip with real tick marks.
pub fn ruler() -> String {
    let mut o = String::from("<div class=\"ruler\" aria-hidden=\"true\">");
    for i in 0..180 {
        let _ = write!(o, "<span class=\"{}\" style=\"left:{}px\"></span>", if i % 4 == 0 { "tk l" } else { "tk" }, 6 + i * 8);
    }
    o.push_str("</div>");
    o
}
