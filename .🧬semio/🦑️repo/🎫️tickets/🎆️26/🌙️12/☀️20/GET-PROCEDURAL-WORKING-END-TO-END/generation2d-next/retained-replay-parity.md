# 2D: retained replay against the direct path

State read: live tree (stack A) + stack B + stack C. By reading only; nothing compiled or run.

**Is it live?** No. The direct diff is the only path the editor, the preview overlay (`✏️editor/🧵️retained-commands/🦀️.rs:450`) and undo use. The two 2D replays run only in tests:
- **H** retained host edit: `🫀️foundation/🌊️flow-source/✏️host-scratch/🦀️.rs`, mounted by `✏️editor/🧵️retained-provisional/✏️dispatch/🦀️.rs` (only `🔬️retained-source-laws` uses it); generation leaves go to `🧬️generation/🧵️fold`.
- **T** replay table: `🌀️generation2d/🌉️apply/🦀️.rs:55` (`generation2d_apply_initialization_mutation`, tests and testkit only).

So the delete fault does not affect the first served run.

## Leaves
| Leaf | H before | T before | Patch |
|---|---|---|---|
| delete-widget | wires stay (`host-scratch:150` row removal only), no 1024 bound | wires stay (`apply:70`) | c-7 |
| connect-synapse | self-loop and cycle taken | also missing ends, parallel wire | c-8 |
| replace-synapse | no end, self-loop or cycle guard | same | c-8 |
| create-generation with index | selects the new one | selects, clamps past the end | c-9 |
| change-generation-value `1` → `1.0` | "unchanged" | equal | c-10 |
| move-widget on a missing widget | equal | places it | c-11 |
| update-camera `-0.0` over `0.0` | equal | rewrote the bits | c-11 |
| create/replace-widget, disconnect, clear-layout, move-nodes, slider, schema, delete/rename/select-generation | equal | equal | |

`edge_count` (`💡️inferences/🧭topology/🦀️.rs:65`) counts live synapses in one place only; neither replay counts edges.

## Gestures
Group, ungroup, duplicate, paste, reorganise and parameter change are not leaf kinds: each emits `disconnect-synapse`, `delete-widget`, `create-/replace-widget`, `move-widget`, `connect-synapse` (`graph-authoring` `difference`). Wires are cut first, so no gesture hit the delete fault; order is kept by index; the document holds no node selection. Their replay parity is the leaf table.

## Shared graph authoring (`🫀️foundation/🕸️graph-authoring`, stack B), reported by 3D
| Fault | Patch |
|---|---|
| slider written past its range (`setSlider`, `setNodeParam value`) | c-12 |
| parameter written on a wired input, or with another type | c-13 |
| variable rename/retype leaves wires on the old port id | c-14 |

Not mirrored from `change-widget-input`: its refusal of variable, slider and image parameters. 2D edits those through this crate.

`d2-3d-replay-rules.patch` now also refuses a cycle-closing wire in the 3D replay, with a fixture case (`wire-closing-a-cycle`) and the graphlib oracle line.

## Open
**Stack B will not compile:** `graph-authoring` `Level::apply` has no arm for `NodeGraphAuthoringRow::MoveFrame` (`🛠️tool-machine/🕸️node-graph-edit/🦀️.rs:171`, live). b7 has to add it.
