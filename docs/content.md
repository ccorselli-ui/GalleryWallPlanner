# Content format

Page text lives in `content/<page>.txt`, one file per page. The parser is [`crates/site/src/content.rs`](../crates/site/src/content.rs).

| File | Page |
| --- | --- |
| `layout-planner.txt` | `/layout-planner` |
| `staircase.txt` | `/staircase` and `/` |
| `hanging-calculator.txt` | `/hanging-calculator` |
| `templates.txt` | `/templates` |
| `ideas.txt` | `/ideas` (a reading page) |

## Header

At the top of the file there are `key = value` lines: `title`, `desc` (meta description), `eyebrow`, `h1`, `lede` and `reviewed`. `toc = yes` turns on "On this page". `btn = Label | /link | dark` adds a hero button; `dark` is optional.

## Blocks

A line that starts with `@` begins a block. The text up to the next `@` belongs to that block. A blank line separates paragraphs.

| Block | Use |
| --- | --- |
| `@section Title` | A section in the article and in "On this page" |
| `@aside-section Title` | A section shown after the article and left out of "On this page" |
| `@cards` | Summary cards (`Title \| text`) |
| `@table Title` | A table. Cells are separated with `\|` |
| `@note Text` | A note under the table |
| `@keep` | Related links (`Label \| /link`) |
| `@faq Title` | Questions and answers. The app removes them (see `read_doc` in `main.rs`) |
| `@cta Eyebrow \| Heading \| Button \| /link` | A call to action |
| `@band` | The planner's "measured, not guessed" note. The first paragraph is `Eyebrow \| Heading` |
| `@bandlinks` | Links under the band note (`Label \| /link`) |
| `@printnote` | The text on the template print sheet |

Inside a section:

- `- item` starts a bullet list.
- `### Title | description` starts a group, and each `+ Label | text` line adds an item to it.
- Any other line is paragraph text.

In `@faq`, `? Question` starts a question, and the lines after it are the answer.

Values that hold two parts separate them with `|`. The only inline markup is `**bold**`. Everything else is escaped.

## Adding a page

1. Add `content/<name>.txt`.
2. Add a `read_doc` call and a `pages.push` in `crates/site/src/main.rs`.
3. If the page should appear in the navigation, add it to `FOOT` in `layout.rs`.
4. Run `sh build.sh`. The placeholder that was there before is replaced automatically.
