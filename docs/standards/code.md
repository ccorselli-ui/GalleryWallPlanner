# Code

## Rust

- Edition 2021, formatted with `rustfmt` defaults.
- Every file starts with a `//!` comment that says what the module is for.
- The website crates use only the standard library (see [decision 0003](../decisions/0003-no-dependencies-in-the-website-crates.md)).
- Engine code never panics on user input. Read numbers with `Params::f(key, default)`, which ignores non-finite or unparsable values. Use `unwrap` only on data the program made itself.
- Lengths are in inches inside the engine. Convert at the edges with `fmt::to_in` and `fmt::CM`. Show lengths to the nearest 1/16 in (`fmt::frac16`) or to 0.1 cm.
- Escape every piece of user text that goes into HTML with `geom::esc`. Copy from content files goes through `content::inline`.

## JavaScript and CSS

- `static/app.js` is a single ES5 IIFE with no build step and no dependencies. It must not compute layout or geometry.
- Wrap every `localStorage` access in `try`/`catch`.
- `static/style.css` is hand-written. Keep the design values (colours, radii, spacing) as custom properties.

## Naming

- Tool ids: `plan`, `stair`, `hang`, `tpl`.
- Element ids for a tool start with a short tool prefix (for example `lp-` for the layout planner).
- Page paths are lowercase with hyphens (`/hanging-calculator`).

## Accessibility

- Every control can be used from the keyboard and has a visible focus state.
- Decorative SVG has `aria-hidden="true"`. Text has a contrast of at least 4.5:1, and controls at least 3:1.
- Do not present a feature as finished when it is not. Pages that are not written yet say so (see `placeholder` in `crates/site/src/main.rs`).
