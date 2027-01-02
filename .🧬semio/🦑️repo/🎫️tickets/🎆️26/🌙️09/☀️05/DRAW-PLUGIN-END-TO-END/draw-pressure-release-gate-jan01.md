# Draw pen-pressure release gate

The full pinned browser acceptance now requires the existing pen-pressure journey. It compares two rendered brush strokes under simulated pen input, verifies the saved layers after reload, and checks the exact manifest and executable entry on both boot and reload. The same pinned reload route serves the adjacent mobile journey. No physical stylus coverage is claimed.

The acceptance plan test failed with the pressure journey missing in `20270101T061633154Z-6294-0yj9is`, then all six acceptance plan cases passed in `20270101T061713286Z-53274-otgsno`. Eight pressure/profile, persistence and handover Node tests passed in `20270101T061726226Z-67548-4rmh1k`. The adjacent Bun touch persistence suite passed all five cases in `20270101T061747925Z-91889-5nshvt`. The two promotion tests passed in `20270101T061813293Z-22765-nx5t6y`.

Only the superseded acceptance and promotion waits were retired before either received a candidate. The existing native and Vite producers and staging watch remain live. Acceptance `20270101T061747913Z-91880-mhxpou` and promotion `20270101T061756889Z-4386-i8zt8y` use the expanded suite. All five live PIDs, the previous preview manifest, and both retired receipts were verified in `20270101T061813323Z-22764-kh62km`. No signed browser run has completed.

The [SVG inheritance follow-up](draw-svg-gradient-inheritance-jan01.md) confirms the expected source ancestry through gradient href chains, reduces repeated ancestor scans, and adds a Sharp comparison for cubic path gradient bounds. The full Bun SVG suite passed 109 cases. The native test remains queued.

The [retirement audit](waiting-queue-retirement-audit.md) identified no obsolete release producer or exact native verification job that could be retired safely to reclaim memory.

The [pattern picker](pattern-picker-repeated-preview-work.md) now shares encoded thumbnail data URLs between Fill and Stroke during each properties projection. Retention is capped at 32 entries and 128 KiB, and misses are retried. The SQLite model confirmed all fixture generation counts in `20270101T062024108Z-77256-uwkje3`. Both native regressions are queued under `20270101T061956845Z-44250-ebvgx5`. The updated Rust syntax check and scoped diff check passed. Repository limits reported zero over. The final live run and Pages manifest check in `20270101T062034748Z-90091-a76e8j` confirmed the build and verification chain is still active and the checkout still contains the previous preview.
