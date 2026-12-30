# Draw freehand captured-world wire inventory

## Current catalog and transport

The authored Rust command rows are editor/🦀️.rs app_commands! (canvasPointerDown, canvasPointerMove, canvasPointerUp); the actual command record fields are declared in editor/🎮️commands/↔️canvas-pointer-move/🦀️.rs and ⬆️canvas-pointer-up/🦀️.rs, with down in drawing/✏️editor/🪆️1-any/🎮️commands/🖱️canvas-pointer-down/🦀️.rs. The records derive DslRecord/FromValue; editor/🌉️args-bridge/🦀️.rs snake-cases top-level camel-case names, normalizes numbers, then invokes DrawingCommand::from_value. I found no independent authored .semio/.json/.wit command schema in the Draw tree; the current effective schema is these derived records and app_commands! catalog. The project's schema-first requirement needs an explicit authoritative shared command schema located or designed before treating Rust record edits as a complete schema change. Manifest editor/🛂️manifest/🦀️.rs:683–705 declares input action IDs and kinds, not these numeric field shapes.

React Canvas2dHost/👆️pointer-lane/🟦️.ts emits worldX/worldY on down, move and end; moves carry worldSamples corresponding one-for-one, in order, to samples and pressures. The sample records its world point under the host camera at the input event. WGPU Scenes/🎯️targets/🧊️wgpu/⌨️scene-input/🦀️.rs:24–29, 68–118 constructs screen and world coordinates from one viewport and emits those same fields (one worldSamples point per move); its input geometry originates in f32 and is widened to f64 on the wire. Cancel sends cancelled=true, which must continue to bypass geometry. Neither native nor web source inspection proves a particular shipped artifact is current.

## Actual freehand paths

- Down already declares optional world_x/world_y, but down handler lines 184–199 ignores them: it maps screen+dimensions with session.window_config.viewport, presses pencil/brush/eraser, and seeds brush/eraser paint with the mapped point and original pressure. The retained gesture owner falls through to this same handler for freehand. Its separate down branches for eyedropper, select and trace require preserving their existing semantics.
- Retained owner gesture-owners/🦀️.rs:246 refreshes window_config from each command context. For sketching/painting it falls through lines 482–486 to canvas_pointer_move::handle. That handler maps each screen sample using current guest camera; pencil calls sketch, brush/eraser call paint, pairing pressure by sample index and fallback pressure. Its pressing/dragging, lasso and hover branches are separate and must not accidentally change.
- Retained owner lines 447–466 handles noncancelled CanvasPointerUp itself and calls session.release; the regular canvas_pointer_up::handle has a second mapping and is unreachable on that retained route. Both would need the same narrowly selected freehand point resolver; cancel must stay first. Other tools, especially crop and shape, should keep their current route.

A possible schema contract is one complete finite captured world pair for a freehand down/up, and an ordered finite worldSamples array whose length exactly matches the corresponding samples for each freehand move. Pair/length mismatches must be rejected or handled as a whole according to an explicitly declared producer contract; never zip/truncate or silently combine host points with guest-remapped points. Existing native/React producers both provide complete pairs and move arrays, but no current contract proves every caller does; direct command and job callers must be inventoried before making fields mandatory. Do not change pressure fallback/index authority. Schema and record changes need tests that the bridge preserves numeric camel-case fields and all sample/pressure positions, including negatives and fractional values.

## Typed fixture inventory

Counts below are source occurrences of direct literals under Draw, excluding declarations. Some use Default and may require less manual editing; they are not generated or a substitute for the compiler.

- 🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️archive-load/🦀️.rs: move 1, up 0
- 🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️canvas-tool/🦀️.rs: move 1, up 0
- 🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️gesture-operation-owner/🦀️.rs: move 2, up 1
- 🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️snapping/🦀️.rs: move 1, up 0
- 🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/⌨️command-laws/🦀️.rs: move 1, up 1
- 🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/✋️gesture-laws/🦀️.rs: move 18, up 20
- 🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🎛️selection-laws/🦀️.rs: move 5, up 5
- 🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/👯️two-editor-laws/🦀️.rs: move 1, up 1
- 🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🔁️rerun-laws/🦀️.rs: move 2, up 2
- 🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🖼️canvas-laws/🦀️.rs: move 1, up 2
- 🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🚪️reach-laws/🦀️.rs: move 2, up 2
- 🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🧰️utility-laws/🦀️.rs: move 7, up 8
- 🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit-2/👆️pointer-laws/🦀️.rs: move 3, up 2
- 🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit-2/🔷️node-laws/🦀️.rs: move 2, up 5
- 🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🪟️window-laws/🦀️.rs: move 0, up 1

Down already has world fields; its direct literals occur in canvas-tool, command-laws, gesture-laws, selection-laws, two-editor-laws, rerun-laws, canvas-laws, reach-laws, utility-laws and node-laws, plus trace-pointer-job and its record declaration.

## Validation and release boundary

1. Extend 🧪️tests/🌉️args-bridge/🔣️host-actions.json and its Rust bridge test with down/move/up host payloads, complete captured pairs, distinct per-sample values and pressures, and malformed/incomplete array policy; test DSL/text/binary schema equivalence as applicable. Existing down fixture deliberately has one nullable world coordinate, so its semantics must be consciously resolved.
2. Add retained-owner Draw integration tests: capture under camera A, publish changed camera B, deliver queued samples and interrupted release; assert final world geometry for pencil, brush and eraser, with pressure and exact single release, and close/owner settlement. Compare ordinary release and a crop/select/shape case to ensure their authority stays unchanged. Test actual current camera state, not only a mocked dispatcher.
3. Exercise native WGPU wire with its f32 precision and browser React action payload with both dimensions and world samples; verify malformed or missing fields against the declared contract.
4. Rebuild and verify the actual Rust Draw component and React renderer after source edits, inspect matching component receipt/sourceTreeDigest and browser bundle identity, then run end-to-end on that exact release. The currently observed draw.semio-tech.com preview receipt has sourceTreeDigest 27a0122e40c04412e6fd06ba6be39dd5fec12ff166c025439504a69455a84a4d and release version 7ab3157cb4d5c4a35cec3f868c097baeac0799fe54b4ff452a0ce70caad09c20; no comparison against a freshly computed current source digest was performed, so neither freshness nor staleness is asserted.

Read-only inventory; no source edits, build or job cancellation.
