# 🔍️ FEM Coverage and Performance Audit (2026-12-09)

This is a static audit of the matrix (`matrix-v3`), the feature inventories and the performance reports. No browser run or build was made. All `file:line` references point into `matrix-v3/`.

## Coverage gaps

| Feature | Status | Where |
|---|---|---|
| E3D-123 Set Camera | Always skipped, by design | `checks-core.mjs:347` |
| E3D-40 Focus Entity | Tested on nodes only; elements, solids, supports and loads are not | `checks-core.mjs:477-484` |
| 3D select menus capped at 24 options (inventory U6) | No check; the House example has 63 nodes | `feature-inventory-3d.md` section 14 |
| Demo Session missing from the picker (U7) | No check that it stays absent | `checks-core.mjs:216-220` |

`coverage.mjs` links all 320 inventory rows to a check, but that only proves each row id is referenced. The inventory still marks 87 rows NOT TESTED:

- 2D: 41 rows
- 3D: 38 rows
- Viewers: 4 rows each

## Weak checks

These checks pass without confirming the feature works.

| Check | Where | Why it is weak |
|---|---|---|
| Mesh overlay, 3D | `checks-viewer.mjs:32` | Always passes |
| Set example, 2D | `checks-model.mjs:290` | The post-check always returns true |
| Create alternative | `checks-core.mjs:584-587` | Checks no state |
| Copy | `checks-core.mjs:651` | The clipboard is never read |
| Window focus | `checks-core.mjs:106` | Passes when the tab is absent |
| Pan, zoom, orbit, hover, focus | `checks-core.mjs:322-345`, `:483`; `checks-viewer.mjs:36`, `:45-48` | Passes when any pixel changes |
| Edit fields | `lib.mjs:468-480` | Reads back the input box, not the document |
| Deformation scale | `checks-results.mjs:81` | Passes when the value can't be read (`doc === null`) |
| Step back | `checks-results.mjs:102` | The result is printed, never asserted |
| Phase | `checks-results.mjs:138` | Only asserts that the value changed |
| Commit checkpoint | `checks-core.mjs:581` | Passes on any text change |

## Timing and flakiness

- No check has a latency budget. Every timing assertion is `ms >= 0`, and timeouts reach 30 minutes (`checks-model.mjs:294`, `checks-results.mjs:162`), so a slow action still passes.
- The matrix files contain about 106 fixed sleeps.
- An action without a `verify` step waits a fixed 1.5 s, then passes if there is no fatal console error (`lib.mjs:592`).
- The 8 ms wall-clock bound in the native visual-job tests (2D and 3D) belongs to a known flake class.

## Open performance issues

| Area | Numbers | Status |
|---|---|---|
| Re-solve after an edit | A 24-iteration PCG solve takes about 16 s of orchestration; the field update takes 4.4 s and Commit waits about 4 s | Lane fix landed. Still open: `batch_units=1` overhead, and progress is never reported to the host |
| House example switch | 125.7 s → 56.1 s; closing a model 2.7 M → 199 turns | Fixed natively, not yet measured in the browser |
| Peak solve memory | 105 MB → 19 MB | Landed |
| 2D frame cost | About 220 KB per frame; the stock runs out near frame 1,200 | Round 2 blocked by a 975-byte quote overrun |
| Gesture preview cache | 545 pump turns per tick | 3 of 10 gumball laws fail under the browser's 64-item grant |
| Selection turn cost | About 130 crossings → 2 | Native only, not yet measured in the browser |
| Matrix throughput | Serial run takes about 2 h | Sharding not done |

## Notes

- The pass counts in `status-and-speed-2026-12-09.md` (2D 180 of 180, 3D 200 of 201) come from the 12-08 full run. `feature-matrix-v3.md` shows an older run.
- That full run's outputs were deleted with `🗑️generated`, so the two can't be reconciled. A fresh timed run will replace both.
