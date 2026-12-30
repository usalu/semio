# 📏️ 13: generation2d editor limits (patch only)

Split into `13-editor-limits.patch` (generations past 30 widgets, host fix) and `13b-editor-limits.patch` (graph authoring). Apply with `patch -p1 -F0`, in this order, after the whole `apply-all.sh` list. `apply-all.sh` was not edited: add `2d:13-editor-limits` and `2d:13b-editor-limits` at the end of its list.

## 13: generations on documents of any size
- Cause (verified): `Generation2dGenerationCommandWork::extent` was `2×(widgets+2)` against a capacity of 64 rows, so 31+ widgets were refused. The other routes' extents are constant.
- The extent is constant now. The only work that grows with the document (reading inputs into the form for `addGeneration`/`updateGenerationValues`) runs 64 widgets per step (`GenerationFormBuild`), answers `Progress` (en+de preview) and honours yield and cancel between steps.
- Framework: `flow_widget_form_field` and `variable_input_targets` are public in `🌊️flow/🌿️vcs`.
- Host fix, shared with every flow graph: `collapse_selection` and `remove_widget` dropped widgets without retiring them (by reading, an operator with literal inputs would trip the `OrderedMap` drop assert).

## 13b: graph authoring
- duplicate, paste, group, ungroup, rename, reconnect, wire-drop insert, insert: `✏️node-graph-edit/🧩️authoring`. Applied to a working copy, landed as the difference in id-keyed leaves; undo replays their inverses. A batch is one edit.
- Found while checking: the editor dropped the `path` argument, so an edit made inside a cluster acted on the top level. Every row now acts inside the named cluster (nested too) and lands as one `replace-widget` of the top cluster.
- Refused only: text that is no graph fragment, a path naming no cluster, a cluster port outside a cluster, an output node inside one. Everything else is adjusted and reported as `Notice`s (en+de) through `Effect::Notify`.

## Shared with 3D
- Shared, unchanged: the row decoder `🛠️tool-machine/🕸️node-graph-edit`. Shared, changed: the flow host and forms-bridge files above.
- `✏️node-graph-edit` is a separate file per editor. 3D still refuses these rows and ignores `path`; its generation route was not checked.

## Tests (written, none run)
- `✏️node-graph-edit/🧪️tests/🧫️graph-authoring/🔣️.json` (13 cases), its Rust law (apply, expect, undo restores), `🔬️oracle/🟦️.test.ts` (independent model, `graphlib`; no third-party comparison for grouping).
- Rust laws: group then dissolve; 100+ inputs take a generation.

## To run after applying
- `repo` tests of the generation2d editor routes (node-graph-edit unit), flow host cluster laws, `bun test` of the oracle.
- Lock refresh: `semio-s-artifact-procedural-2d-node-graph-edit` gains `semio-framework-diagnostic`.

## State of the stack (not caused by 13)
At 2026-12-23 04:03 `apply-all.sh --check` rejects patch 50 (`2d:07-keyboard-connect`, two NodeGraph `.tsx` files) on the live tree; applying past it, `2d:08-localized-names` rejects too. 13/13b were verified by applying the whole list with rejects skipped, then 13 and 13b: neither rejects. Re-verify once 07 is repaired.

## Open
- No compile: `13b` is checked by reading only.
- `nodeGraphEdit` arguments keep the 8192-byte cap, so a paste of more than about 30 widgets is refused at admission.
- The generation2d editor has no copy command, so graph paste is only reachable with a hand- or agent-made fragment (`FlowHostSnapshot` JSON).
- A graph batch runs in one step (no progress/cancel inside it).

## Review (second reader, by reading only; nothing compiled or run)
- Fixed in `13b`: `node-graph-edit/Cargo.toml` asked for `semio-framework-diagnostic = { workspace = true }`, but its workspace (`🌀️generation2d/Cargo.toml`) declares no such dependency, so the manifest would not load. It is a path dependency now (no root manifest change).
- Checked, no change needed: signatures and imports of 13/13b against the patched sources, struct literals, `prepare_command` callers, enum coverage (no enum changed, 3D unaffected), retirement of the owned graph values, leaf order for undo.
- Apply state: `13b` depends on the Rust hunks of `2d:07-keyboard-connect` in `node-graph-edit`. With 07 left out as a whole, `13b` rejects; it applies on top of 07's applying hunks (only its `.tsx` hunks reject). 3D `112`-`150` likewise need the applying hunks of 07/08.
- Minor, left as is: at the top level `setNodeParam` on a slider or note is still refused (07 behaviour) while the same row inside a cluster is applied; `reconnect` onto ends another wire already joins does nothing and reports nothing.
