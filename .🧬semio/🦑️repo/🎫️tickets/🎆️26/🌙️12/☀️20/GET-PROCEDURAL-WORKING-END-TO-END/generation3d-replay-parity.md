# generation3d: retained replay against the direct path

State read: live tree (stack A applied) + stack B + stack C, then patches 410–412. Line numbers refer to that state. viewer3d has no graph edit command.

## Names
- **H** `🌀️procedural/🗿️artifacts/🧊️generation3d/🔨️modules/🏠️host/🦀️.rs` (retained replay, `generation3d_apply_initialization_mutation`; only tests and testkit call it today)
- **D** `…/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/<leaf>/🔺️diff/🦀️.rs` (direct path)
- **N** `…/✳️any/✏️editor/🎮️commands/✏️node-graph-edit/🦀️.rs`
- **R** `…/✳️any/✏️editor/🔺️retained-reduce-gumball-and-bounded-job-factory/🦀️.rs` (retained command route)
- **I** `…/✳️any/✏️editor/🪟️artifact-editor-impl/🦀️.rs` (direct route, clipboard)
- **G** `🌀️procedural/🫀️foundation/🕸️graph-authoring/🦀️.rs` (shared crate, 2D's b7: reported, not patched)

## Edits
| Edit | Paths compared | Wires, order, selection, layout, groups, generations, undo | Verdict |
|---|---|---|---|
| delete (key) | R:62–63 / I:345–346, both `delete_selected` | same code | equal |
| delete (`removeWidget`, row, in cluster, cut) | selection/widget removal, `GraphEditor`, G:624, G:984 | same wires, places and nodes; one edit | equal for held ids |
| delete row naming a gone node | N:145 refused the whole batch; key, cut and cluster paths skip it | — | **different → 411** |
| disconnect / connect naming a gone wire / node | N:145 refused; G:498, G:548 adjust with a notice | — | **different → 411** |
| connect refused for cycle, direction or type, both ends held | N:145 refuses the batch; G:548 leaves the wire out with a notice | document unchanged on both | different in reporting only; left (documented refusal at N) |
| group | one path G:799; leaves replayed by H | `Create` by index, one edit | equal (law 412) |
| ungroup | one path G:830 | nested ids renamed once | equal (412) |
| duplicate | one path G:757 | copies appended, places +24, selection untouched | equal (412) |
| paste, small | I:397 → G:1013 → G:768 | — | equal |
| paste, stepped | R:279–287, G:341 + G:354 | same `place_copies` then `wire_copies`; ancestors rewritten by `splice`; one edit | equal (b7 law) |
| reorganise | retained `reorganize::apply` only; `handle` refuses | `move-widget` leaves | one path |
| rename cluster | G:527 → `update-widget` | replay arm H:249 copies tree, flow, params | equal (412) |
| reconnect | G:577 | wire keeps id and index | equal (412) |
| parameter change | N:145 `change-widget-input` / G:635 in cluster or mixed batch | see shared faults | **different: shared crate** |
| slider value | N:145 `change-slider-value` / G:511 | see shared faults | **different: shared crate** |
| drag nodes | `move-nodes` leaf / G:504 `move-widget` | same places | equal |
| insert, insert wired, insert port | G:681; `GraphEditor` for ports | leaves replayed by H | equal |
| undo (every row above) | inverses on D and on H | one `Emit` per command, a drag one transaction | equal by reading; law 412 |

## Leaf by leaf (H against D)
| Leaf | H | Verdict |
|---|---|---|
| create-widget | H:241 | equal |
| update-widget | H:249 | took an inverted or non-finite slider D refuses → **410** |
| delete-widget | H:260 | equal: neither path cuts wires here (the command leaves disconnect first). Stack D `d2-3d-replay-rules` cascades both |
| connect-synapse | H:264 | took a wire to a missing node → **410** |
| update-synapse, disconnect-synapse | H:275, H:279 | equal |
| move-widget | H:283 | placed a missing node → **410** |
| delete-widget-position | H:297 | accepted a missing node → **410** |
| update-camera | H:303 | equal |
| change-schema | H:309 | took an empty schema → **410** |
| create-generation | H:315 | clamped an index past the end D refuses → **410** |
| delete-, rename-generation, change-generation-value | H:333, H:351, H:355 | equal |
| change-slider-value | H:359 | rewrote the range of a slider already holding the value; D is a no-op → **410** |
| drag-, rotate-, scale-transforms, move-nodes | H:370–413 | equal |
| select-generation, change-generation-preview, change-widget-input | H:433–444 | equal |

## Patches (`generation3d-next/`, apply in this order at the end of stack C)
- `410-replay-refusals.patch`: H refuses what D refuses; fixture `🧫️replay-parity`, law in `retained-authority-laws`, oracle `🔬️oracle/🟦️.test.ts` (graphlib, immer).
- `411-gone-targets.patch`: a batch naming a gone node or wire goes through `author` (`names_gone`); fixture `🧫️gone-targets`, law, graphlib oracle.
- `412-command-replay-parity.patch`: the shared graph-authoring and clipboard laws now also replay every command's leaves and inverses through H.

No apply script was edited. Names to add: `3d:410-replay-refusals`, `3d:411-gone-targets`, `3d:412-command-replay-parity` at the end of list C.

## Faults to report, not patched
Shared crate (G), reached inside a cluster and in batches that mix authoring rows:
1. G:511 `SetSlider` writes the raw value; `change-slider-value` widens the range (`set_widget_slider_value`). A slider can end outside its own range.
2. G:635 `set_param` ignores what `change-widget-input` enforces (wired input, port type), and writes a slider's `value` without its range. At top level the same `setNodeParam` on a variable, slider or image is refused; in a cluster it succeeds.
3. G:649 renaming or retyping a variable inside a cluster leaves the cluster's wires on the old port id. At top level `update-widget` renames them; `write_level` (G:110) does not.

2D's `d2-3d-replay-rules.patch` (stack D): D refuses a cycle-closing `connect-synapse`, but the patch adds no such refusal to H:264. After stack D, H takes a wire D refuses. A dry run of d2 over C + 410–412 passes.

## Verification
- All three patches apply with `patch -p1 -F0 -E` on a scratch copy of C; the changed Rust parses with rustfmt.
- Both new TypeScript oracles pass, bundled with esbuild and run on node with a stand-in for `bun:test` (no `bun` here).
- **By reading only:** every verdict above, and all Rust (nothing type-checked, compiled or run). The `🦀️` laws have never run.
