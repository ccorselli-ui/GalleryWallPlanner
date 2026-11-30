# Testing

## What to run

| Change | Run |
| --- | --- |
| Anything in `crates/geom` | `cargo test -p geom`, then `sh build.sh` |
| Content or generator | `sh build.sh`, then look at the page in a browser |
| `static/app.js` or `style.css` | `sh build.sh`, then try the tool in a browser at 1440, 768 and 390 px wide |
| `desktop/` | `sh desktop/build-mac.sh`, then open the app |

## How to write tests

- Drive the engine the way the page does: `geom::handle(tool, "cmd=...\n...")`, then check the update for an element id (`Out::get`). See `crates/geom/tests/autofit.rs`.
- Check behaviour and relations, not exact pixel values. For example: frames do not overlap, the gaps are equal, the group stays inside the wall, and pressing Auto fit again gives a different layout.
- A bug fix comes with a test that failed before the fix, where that is practical.
- `tests/autofit_print.rs` prints layouts as ASCII so they can be looked at. Use it to look, not as the only check.

## Never

- Never delete, weaken or `#[ignore]` a test to make a build pass.
- Never say a check passed when it did not run.
