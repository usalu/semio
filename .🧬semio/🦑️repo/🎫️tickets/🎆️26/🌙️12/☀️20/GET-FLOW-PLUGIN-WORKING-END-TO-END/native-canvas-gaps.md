# Native (wgpu) canvas of Flow: gaps against React

All gaps were confirmed in code before the work. No cargo run and no rustfmt installed: **every Rust change is unbuilt**.

## Changed
| Gap | Where |
| --- | --- |
| Shared levels | `🕸️NodeGraph/⏳️evaluation/🦀️.rs`, `✋️provisional/🦀️.rs`: twins of the React modules, tests read the same fixtures |
| Cancel pill | `graph_evaluation_overlays_for`, click `shell.graph.evaluation::`, `node_graph_chord_action` (Shift+Escape), screen reader status |
| Tidy | `node_graph_tidy_action`, shell action `framework.nodeGraph.tidySelection`, Shift+L, `node_graph_tidy_menu_item` |
| View shift | `node_graph_step_view`: eased with `DagViewShift::camera_at` (same 180 ms and cubic as React), instant under reduced motion, ended by any other camera change, published once as `nodeGraphViewport`; clears this frame's panels, pill, control and the minimap |
| pickSelect | `canvas_pick_select` and gesture `Pick` (click selects, 4 px travel pans) |
| Provisional | dashed frame near, dashed rule middle, dot far; one polite status per graph per hold, plus a silent (`live` off) status per node with its name |
| Fixtures | German texts in the evaluation cases; `🎯️local-select/🧪️tests/🧫️fixtures/👆️pick-select.json` |

## Rust tests written, not run
- Engine attach (`🕸️wgpu-node-graph`): ease, single publish, zoom interrupts, reduced motion, evaluation, provisional, tidy.
- Shell chrome parity (`🕸️node-graph-chrome`): pill and control in both languages, keys, menu item, tidy intercept.
- `shell-surfaces`: obscured rects; `shell-vocab`: evaluation texts; canvas2d: pick cases; node graph: levels.

## Limits
- The view shift does not see the window pane chips (Utilities, Actions); React sees anything hit-testable.
- Keys and tidy intercept are tested as functions and with a shell without a graph, not through a full session.
- Nothing was looked at on screen.

## Proven by a run
TypeScript only (`sh ts-tests.sh native-gaps …`): evaluation 4/4, pick-select 2/2, provisional 2/2.

## Read as a compiler
Imports, callers, struct literals, matches and declared dependencies of the changed files were checked by search; no new crate dependency. This is not a compile.
