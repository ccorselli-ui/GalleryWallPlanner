# Content format

Page text lives in `content/<page>.txt`, one file per page. The parser is [`crates/site/src/content.rs`](../crates/site/src/content.rs).

| File | Page |
| --- | --- |
| `layout-planner.txt` | `/layout-planner` |
| `staircase.txt` | `/staircase` and `/` |
| `templates.txt` | `/templates` |

The app has no guide or article text (see [decision 0007](decisions/0007-app-without-guides.md)). A file holds only what the page needs:

```text
title = The page title, shown in the browser tab
desc = The meta description

@printnote
Optional. The note on the template print sheet (templates only). The only inline markup is **bold**.
```

## Adding a page

1. Add `content/<name>.txt`.
2. Add a `read_doc` call and a `pages.push` in `crates/site/src/main.rs`.
3. If the page is a tool, add it to `RAIL` in `appshell.rs`.
4. Run `sh build.sh`. The build stops if any page links to an address that has no page.
