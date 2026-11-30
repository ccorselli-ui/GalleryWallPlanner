# 0007: The site is the app, without guides or idea pages

- Status: Accepted
- Date: 2026-11-30

## Context

The site carried a long guide in each tool's right panel, an Ideas page, and about 45 generated "this guide is not part of this version yet" pages that existed only so that guide links did not lead nowhere. There was also a hanging calculator and an unused standalone staircase calculator. The person found these confusing and called them leftovers.

## Decision

The site is the application only: Layout planner, Staircase and Templates. No guide panel, no Ideas page, no placeholder pages, no calculator. The right panel holds only the Inspector; a page without one has no right panel. `content/*.txt` keeps only each page's title, description and (for templates) the print note. The generator stops the build when an internal link points at a page that does not exist, instead of making a placeholder.

## Consequences

- Fewer pages and less to keep in step; every link goes somewhere real.
- The guide text, the FAQ and the Ideas page are gone. They can be brought back from git history if a guide is ever wanted, as a new decision.
- Old links to guide pages, `/ideas` and `/hanging-calculator` now show the 404 page.
