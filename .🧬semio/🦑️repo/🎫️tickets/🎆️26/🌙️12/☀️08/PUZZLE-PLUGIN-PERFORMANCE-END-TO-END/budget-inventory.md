# Puzzle Performance Budget Inventory (2026-12-08)

`P` = `✏️s/🔌️plugins/🧩️puzzle`

- **No Puzzle objective in `repo bench`:**
  - Its SLO file (`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📏️incremental/🏎️bench/🎯️slo/🔣️.json`) covers build metrics only.
  - Puzzle has no SLO, p95 or cost-model file.
- **Framework ceiling:** `INTERACTIVE_STEP_CEILING_US = 8000` (`🧰️framework/🔨️modules/⏱️trace/📏️ceilings-and-diagnostics/🦀️.rs:9`).
  - The Puzzle precompute budget is a 2 ms step (3D collision engine: 500 µs).
- **Budgeted and tested:**
  - 2D: fill run (2 ms step), history replay (225 turns per op), export bytes, proximity connect.
  - 3D:
    - mutation latency (`🔬️mutation-latency`, `LADDER_TURN_CEILING=8`);
    - session and step budgets;
    - outliner, camera and snapshot exchange ceilings;
    - collision engine;
    - fill planner work ceilings;
    - brush suggestions;
    - clipboard byte ceilings.
  - 5D: fill run under the interactive ceiling on the largest examples, target-volume turn budget, snapshot import.
- **No budget:**
  - 2D viewer and board rendering;
  - 5D viewer, 5D paste and React 5D render;
  - time-travel replay latency;
  - import timing beyond byte limits.
  - 3D viewer render times (9 ms world at 96 placements, 33 ms main window) appear only in comments.
- **Fast loops:**
  - Rust law and unit tests per artifact crate;
  - Vitest via `P/📦️packages/🟦️typescript`;
  - Node lifecycle tests `P/🧪️tests/🧊️3d-lifecycle`, `🖐️5d-lifecycle` and `⏪️time-travel/*`.
