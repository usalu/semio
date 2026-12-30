# Viewer wide matrix columns

Read-only Viewer previously rendered row chunks with only the first matrix column window, making later column labels inaccessible. The walkthrough twins now return typed control and column-list chunks. Matrices with more than 30 columns retain their existing row chunks and append compact independent column lists of at most 30 labels, so chunk counts add rather than multiply. Small matrices keep their existing appearance. Viewer headings identify the question and column range in English or German; each list is counted in the existing page node budget. The public answering renderer SHOWN_CHOICES is reused in Rust; the existing TypeScript twin retains the same limit.

The shared fixture covers 33 rows and 61 columns (three controls plus three column lists), the small-matrix threshold, and the unchanged other question chunks. A native renderer regression checks all 61 labels, both languages, absence of answer actions, and the 128-node budget.

- Red walkthrough run: 20261226T182704537Z-57846-spip6k.
- Green walkthrough suite: 20261226T182828006Z-77526-6x8udk (5 tests).
- Focused TypeScript check: 20261226T182828007Z-77527-8dr010 passed.
- Native walkthrough and renderer tests are written but unrun because native builds were excluded.
