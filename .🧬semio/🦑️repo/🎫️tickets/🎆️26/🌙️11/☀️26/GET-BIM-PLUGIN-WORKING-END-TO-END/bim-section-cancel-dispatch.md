# Section cancelled payload dispatcher

The additive review `bim-section-cancel-dispatch-review.json` has SHA-256 `adfc2d3ca224de0744650851dcc59ae26c093037f0a4ea58b9fb1decc1a3c2ad` and follows custody review `92c28535748744ef135b4ab595537b5700263d69e56de8ae3dae66c06c102665`. One selector drives both the next demand and admission over 13 existing whole-payload pairs; denial leaves the first resident slot selected. Active header remains a separate scalar turn. Original cursor closure and cancellation checks run before selection.

The schema and SQLite fixture model passed refusal and ordered exhaustion for all 13 slots. Staged Rust regression covers first-slot denial, following-slot selection and cursor gate. Both Rust candidates parse with tree-sitter; no native compilation or execution was run. Existing limitations in `bim-section-cancel-custody.md` remain, including unpriced native collections, grid and completed pick, and absent owner integration.
