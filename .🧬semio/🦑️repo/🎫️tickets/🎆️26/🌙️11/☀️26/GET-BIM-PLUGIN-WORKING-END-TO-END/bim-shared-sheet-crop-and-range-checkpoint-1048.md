# BIM shared Sheet crop indexing and pane range checkpoint

## Sheet preview and release inputs

The [110-path corrected source review](🗑️generated/bim-release-review-r09-ifc-c872240f5205b245eb30.json) has SHA-256 `c872240f5205b245eb30470bbdff8ad0d0fd01b49640ca29f931fdc9dcb463ec`. Run `20270101T104735726Z-24486-6tfkks` verified every staged object and matched all added or replaced rows against provisional 1739. The original approved r09 selection remains bound to its unchanged review.

The [Sheet crop index stage](bim-stage-sheet-crop-index.ts) shares one existing framework spatial grid when multiple ordinary Sheet crops use the same prepared drawing. It computes straight and curved extents once, queries each crop and restores source draw order before cloning matched objects. A single ordinary crop keeps the one-pass path. The legend path and the per-frame gesture budgets remain unchanged. Red run `20270101T104514253Z-21503-fx0otr` reproduced the missing shared index, and focused run `20270101T104713497Z-24017-gfdkr4` passed four tests and 63 assertions, including independent SQLite comparisons of boundary-touching shapes, stable order and scale isolation. Rust compilation and browser performance measurements remain pending.

The [cropped Arrange witness](bim-sheet-arrange-witness.test.ts) establishes a strict independent mapping and validates exact viewport identity, crop, placement, scale change, unaffected adjacent viewports and reopened state. Its focused checks passed in `20270101T104438679Z-20728-50h26y`. This is a prerequisite for the mounted path. It does not show a real browser drag or prove the preview rendered.

The independent [two-flight stair audit](bim-ifc-two-flight-stair-audit-1045.md) found that the current ordinary IFC path flattens multiple flights into one straight stair. The separate stepped IFC witness validates six treads and a quarter-turn landing in IfcOpenShell run `20270101T104740843Z-24615-0400ce`. Deriving representable flight and landing geometry from ordinary IFC remains unresolved; the isolated rejection stage has not been selected for release.

## Pane ownership

The [hard-disabled pane range review](🗑️generated/bim-pane-disabled-boundary-source-range-turn-successor/review.json) has 268 paths and SHA-256 `b2397d72b86ae9ea5bc2d7dfe4409cc968b61ba93e24939c5436f853d3f8cbb1`. It threads the exact turn handle for already-owned byte-range work through the pre-read query, source revalidation, completed poll and reconciliation. The original hold remains required; unfinished, stale and foreign work cannot settle. The same source readback verified all pane input and output hashes. Native terminal handling and connected close remain open. See [pane range turn ownership](bim-pane-range-turn.md).

## Native build and Pages

The approved r09 run `20270101T045909792Z-88579-e77rvy` is live at Cargo workspace 12 of 254, waiting on host memory. The corrected watcher `20270101T104802918Z-25041-807bmz` awaits successful r09 completion and pins launcher SHA-256 `2a30f2f12aceb78c1f52a49ad5171e2f21df5de11a5ccb4711c242946a38dc56`. The available fleet host still reports unverified readiness. No candidate receipt has issued.

Aggregate run `20270101T104802940Z-25044-fk1kh6` passed 410 tests with 4,561 assertions across 93 files. Disposable Pages installation and recovery rehearsal `20270101T104802915Z-25042-2b1rq1` passed. Production browser checks, hardware timing and installation in the clean [GitHub Pages checkout](/Users/ueli/Documents/bim.semio-tech.com) remain pending.
