# e2: typed operator inputs on draw nodes (gap row 3)

Patch `e2-operator-inputs.patch`. Applies with `patch -p1 -F0 -E` on the tree of 2026-12-23 `stack-tree.py tree <dir> 2d:e2-operator-inputs --before` (dry run, exit 0). While building that tree `3d:435-worker-byte-transfer` and `3d:436-worker-byte-transfer-laws` were rejected; they share no file with e2. `e1` did not exist yet; if it touches the same files, rebase e2.

## What it does

- Draw controls come from the operator table: boolean input = `toggle`, color = `color`, text without a choice list = `text` (not `draw.io.scene.scene`), point or vector list = the new kind `points`; word inputs with a fixed set stay `choice`.
- Control kind `points` in the extension manifest schema, the Rust `FlowControlKind` and the TS `AppCatalogueControlKind`.
- `color()` reads typed `#rrggbb[aa]`; an empty text counts as unset, so the channel numbers count again.
- `param_patch` passes a `list` dictionary through; the node-graph edit row schema allows it.
- Node editors: multi-line text (Enter applies, Shift+Enter breaks the line), hex field plus colour picker that keeps the alpha digits, point rows with add and remove. All labels in en and de.
- An unset input shows the operator's declared default (so `proportional` and `turn` show as on, and points start from the default shape). Reset writes that default.
- Canvas node facts: `points` draws no node control; the node control shows the typed value instead of an empty one.
- Freshness law for the descriptor: `packaged_descriptor_lists_the_registered_operators` (Rust) and `🧾️descriptor.test.ts`.

## NodeGraph and other shared hunks

NodeGraph:

- `🕸️NodeGraph/🟦️.tsx`: one line, four more labels in `operatorInputLabels`.
- `🎛️operator-inputs/🟦️.ts`: list values, defaults from `catalogue.operators`, points, colour helpers, reset value.
- `🎛️operator-inputs/🖱️editors/🟦️.tsx`: textarea, colour, points; toggles no longer append the value to their name.
- `🎛️operator-inputs/🧪️tests/🟦️.test.tsx` and `🧫️fixtures/🔣️.json`: added cases.

Shared, also used by generation3d:

- `🫀️foundation/🕸️graph-authoring/🦀️.rs` (`param_patch`).
- `🌊️flow/🖥️host/🧾️node-facts/🦀️.rs`.
- Flow extension schema (`🔣️.json`, `🦀️.rs`), UI scene type, i18n content hosts and label types, tool-machine row schema.

Defaults shown and reset-writes-default apply to every flow app, not only draw.

## Parent action

Package `@semio-tech/flow-extension-draw-rust` again **after** e2 is applied: the descriptor carries the controls, so a descriptor made before e2 has none of the new editors. Until then `packaged_descriptor_carries_the_registry_manifest` and both freshness laws fail.

## Run

vitest in a scratch copy of the patched files (not through `one-local-run.py`, the files are not in the live tree): operator inputs (jsdom), `🎛️controls.test.ts` (ajv, d3-color), `🧾️descriptor.test.ts` with `bun:test` mapped to vitest. 31 passed, 1 failed as expected: the descriptor lists 20 operators, the registry 72 (71 rows and the schema component `draw.draw.drawing`).

## Unverified

- No Rust was compiled or run.
- No type check, no `bun test`, no browser, no axe run.

## Not done

- The native (wgpu) canvas has no in-place operator editors at all, for no input kind; only its node control row shows the value. Web only.
- Number lists (`dash`, `layers`) still have no editor.
- An unset colour shows an empty field, not the colour of the channel numbers.
- A very long point list renders one row per point.
