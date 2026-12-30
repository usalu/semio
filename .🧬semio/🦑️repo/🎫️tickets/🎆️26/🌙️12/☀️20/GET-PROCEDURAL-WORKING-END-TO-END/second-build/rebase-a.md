# Rebase list (a): flow engine, 2D, playbook and shared shell

Base: the sealed channel 27 capture in `base27.txt` (sorted by dry run against `next27`, from which it is sealed). Patch paths are relative to the ticket folder.
States: **applies** = `patch -p1 -F0` applies in this order (text only, nothing compiled); **after** = applies alone but not after its predecessors, or only once an earlier rejected patch is in; **rebase** = rejects. Nothing was found already in the base.
Priority: P1 the editor is visibly wrong or missing without it, P2 files, data panels and formats, P3 speed and parity, P4 kernel behaviour. Keep the order: a later patch is written on the earlier ones; priority says what to save if time runs out, not what to apply first.

| # | patch | what | prio | state | rejects (first files) | needs from list (b) first |
|---|---|---|---|---|---|---|
| 1 | `generation2d-next/99-remove-readtext.patch` | remove readText commands | P2 | applies |  |  |
| 8 | `generation2d-next/18-dxf-import.patch` | DXF import fidelity | P2 | rebase | …/🚪️io/📥️import/🖊️drawing/🦀️.rs; …/🚪️io/📝️text/📸️snapshot/🦀️.rs; …/🖊️drawing/🚪️io/📥️import/🦀️.rs (+1) |  |
| 9 | `generation2d-next/b4-length-unit.patch` | document length unit | P2 | rebase | …/✏️editor/📤️svg-file/👣️steps/🦀️.rs; …/📤️svg-file/👣️steps/🧪️tests/🦀️.rs; …/🌀️generation2d/✏️editor/📥️drawing-import/🦀️.rs (+8) |  |
| 10 | `generation2d-next/c4a-binary-lane.patch` | binary lane | P3 | applies |  |  |
| 11 | `generation2d-next/b3-scene-cache-receipt.patch` | scene cache receipt | P2 | applies |  |  |
| 12 | `generation2d-next/b5-vector-faults.patch` | import/export fault texts | P2 | rebase | …/🚪️io/📥️import/🖊️drawing/🦀️.rs; …/🚪️io/📤️export/🧪️tests/🦀️.rs; …/🖊️drawing/🚪️io/📥️import/🦀️.rs (+2) |  |
| 13 | `generation2d-next/b6-file-transfer.patch` | 2D file transfer | P2 | rebase | …/✏️editor/📤️svg-file/👣️steps/🦀️.rs; …/📤️svg-file/👣️steps/🧪️tests/🦀️.rs; …/🌀️generation2d/✏️editor/📤️svg-file/🦀️.rs (+6) |  |
| 25 | `generation2d-next/b7-graph-authoring.patch` | graph authoring, clipboard | P2 | rebase | …/✏️node-graph-edit/🧪️tests/🔬️unit/🦀️.rs; …/🗿️artifacts/🌀️generation2d/✏️editor/🦀️.rs; …/🧪️tests/🔬️unit/🎛️command-surface-laws/🦀️.rs (+5) | 306-graph-authoring-and-clipboard |
| 37 | `flow-extensions-next/05-list-input-rule.patch` | list input rule | P3 | applies |  | 189b-publication-gaps |
| 38 | `flow-extensions-next/06-clock-stride-declared-work.patch` | clock stride | P3 | applies |  |  |
| 39 | `flow-extensions-next/07-extension-reply-size.patch` | extension reply size | P3 | applies |  |  |
| 40 | `flow-extensions-next/08-evaluate-second-caller-waits.patch` | second evaluate waits | P3 | applies |  |  |
| 41 | `generation2d-next/c-1-refresh-scope.patch` | speed: refresh scope | P3 | rebase | …/✏️node-graph-edit/🧪️tests/🔬️unit/🦀️.rs; …/🌀️generation2d/✏️editor/📤️svg-file/🦀️.rs; …/🌀️generation2d/✏️editor/📥️drawing-import/🦀️.rs (+3) | 308b-editor-instance-split |
| 42 | `generation2d-next/c-3-scene-pages.patch` | speed: scene pages | P3 | rebase | …/🌀️generation2d/✏️editor/📤️svg-file/🦀️.rs; 🌊️flow/🧩️extensions/🖍️draw/🦀️.rs; …/🖍️draw/🧪️tests/🔬️unit/🦀️.rs (+4) | 308b-editor-instance-split |
| 43 | `generation2d-next/c-4-path-reuse.patch` | speed: path reuse | P3 | applies |  |  |
| 44 | `generation2d-next/b2-direct-wire-journey.patch` | journey (73% of its lines are already in the base: check for duplicates) | P3 | applies |  |  |
| 45 | `generation2d-next/c-2-keep-by-revision.patch` | speed: keep by revision | P3 | rebase | …/✏️edit/🪟️windows/👁️preview/🦀️.rs; …/🧬️generate/🪟️windows/👁️preview/🦀️.rs; …/🌊️flow/🖼️preview/✏️drawing/🦀️.rs |  |
| 46 | `generation2d-next/c-5-no-full-clone.patch` | speed: no full clone | P3 | rebase | …/✏️edit/🪟️windows/🕸️flow/🦀️.rs; …/✏️node-graph-edit/🧪️tests/🔬️unit/🦀️.rs; …/🌀️generation2d/✏️editor/🧵️retained-commands/🦀️.rs |  |
| 55 | `generation2d-next/c-6-shown-record.patch` | speed: shown record | P3 | rebase | …/🕸️flow/🧪️tests/🔬️unit/🦀️.rs; …/🌀️generation2d/✏️editor/🛰️owner-and-io/🦀️.rs; …/🌀️generation2d/✏️editor/🧵️retained-commands/🦀️.rs |  |
| 60 | `generation2d-next/c-7-retained-delete-wires.patch` | parity: retained delete wires | P3 | applies |  |  |
| 61 | `generation2d-next/c-8-retained-wire-refusals.patch` | parity: retained wire refusals | P3 | applies |  |  |
| 62 | `generation2d-next/c-9-retained-indexed-generation.patch` | parity: retained indexed generation | P3 | applies |  |  |
| 63 | `generation2d-next/c-10-retained-number-type.patch` | parity: retained number type | P3 | applies |  |  |
| 64 | `generation2d-next/c-11-retained-table-refusals.patch` | parity: retained table refusals | P3 | applies |  |  |
| 65 | `generation2d-next/c-12-authoring-slider-range.patch` | parity: authoring slider range | P3 | rebase |  |  |
| 66 | `generation2d-next/c-13-authoring-param-refusals.patch` | parity: authoring param refusals | P3 | rebase |  |  |
| 67 | `generation2d-next/c-14-authoring-variable-ports.patch` | parity: authoring variable ports | P3 | rebase |  |  |
| 68 | `generation2d-next/c-15-retained-flow-presence.patch` | parity: retained flow presence | P3 | applies |  |  |
| 69 | `flow-extensions-next/09-cycle-fails-only-its-nodes.patch` | cycle fails only its nodes | P3 | applies |  |  |
| 70 | `flow-extensions-next/10-node-bypass-and-disable.patch` | bypass/disable model (no UI) | P3 | applies |  |  |
| 71 | `generation2d-next/d2-3d-replay-rules.patch` | 3D replay rules | P3 | applies |  | 309-stepped-file-io, 415-one-format-list, 410-replay-refusals |
| 83 | `generation2d-next/e1-preview-shown.patch` | paint only output-wired drawings, unstyled visible, auto-framing | P1 | rebase | …/🌀️generation2d/✏️editor/🎁️contributions-route/🦀️.rs; …/✏️edit/🪟️windows/👁️preview/🦀️.rs; …/✏️edit/🪟️windows/🕸️flow/🦀️.rs (+13) |  |
| 84 | `generation2d-next/e3-export-and-run.patch` | evaluation progress/cancel, import wiring, slider name | P1 | rebase | …/✏️edit/🪟️windows/🕸️flow/🦀️.rs; …/✏️editor/🎮️commands/⏱️flow-eval-tick/🦀️.rs; …/🌀️generation2d/✏️editor/🎮️dispatch/🦀️.rs (+6) | 308b-editor-instance-split |
| 85 | `flow-extensions-next/20-playbook-export-and-texts.patch` | playbook export, localized texts | P2 | rebase | …/🧩️extensions/🌀️procedural/👁️preview-and-params-body/🦀️.rs; 📖️playbook/🧩️extensions/🌀️procedural/🦀️.rs; …/🧩️extensions/🌀️procedural/🧱️learning-program-and-geometry/🦀️.rs |  |
| 86 | `second-build/e2-operator-inputs.rebased.patch` | text/toggle/colour/point inputs on nodes | P1 | rebase | …/🖍️draw/🧪️tests/🔬️unit/🦀️.rs; …/🧩️extensions/🖍️draw/🧰️values/🦀️.rs |  |
| 87 | `second-build/fix-2d-editor-commands-dependencies.patch` | dependencies of e3 | P1 | applies |  |  |
| 88 | `generation2d-next/examples.patch` | six 2D examples | P1 | applies |  |  |
| 89 | `second-build/fix-2d-viewer-examples.patch` | viewer offers examples | P1 | applies |  |  |
| 90 | `speed-next/02-census-one-projection.patch` | status census linear | P3 | applies |  |  |
| 91 | `generation2d-next/e4.patch` | selection sync and picking (STILL BEING REVISED: re-read before rebasing) | P1 | rebase | …/✏️edit/🪟️windows/👁️preview/🦀️.rs; …/✏️edit/🪟️windows/🕸️flow/🦀️.rs; …/🕸️flow/🧪️tests/🔬️unit/🦀️.rs (+4) |  |
| 92 | `generation2d-next/e5.patch` | 2D inspector inputs | P2 | rebase | …/✏️editor/🎮️commands/✏️node-graph-edit/🦀️.rs; …/🌀️generation2d/✏️editor/🖱️graph-interaction-and-render/🦀️.rs |  |
| 93 | `generation2d-next/f1.patch` | fit buttons 2D and 3D (replaces 424) | P1 | rebase | …/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🟦️.tsx |  |
| 94 | `speed-next/03-packed-manifest-offline.patch` | packed manifest loads offline | P3 | applies |  |  |

43 patches: 23 applies, 0 applies-after, 20 rebase.

## Shared files between the lists

Whoever rebases second must apply on the other's result for these:

- `…/🌀️generation2d/✏️editor/📤️svg-file/🦀️.rs`: 308b-editor-instance-split, b6-file-transfer, c-1-refresh-scope, c-3-scene-pages, e3-export-and-run
- `…/🎮️commands/✏️node-graph-edit/📋️clipboard/🦀️.rs`: 306-graph-authoring-and-clipboard, b7-graph-authoring
- `…/✏️editor/🎮️commands/✏️node-graph-edit/🦀️.rs`: 306-graph-authoring-and-clipboard, 310-cluster-paste, 406-ui-touch, 411-gone-targets, b7-graph-authoring
- `…/🎮️commands/✏️node-graph-edit/🧩️authoring/🦀️.rs`: 306-graph-authoring-and-clipboard, b7-graph-authoring
- `…/✏️node-graph-edit/🧪️tests/🔬️oracle/📋️clipboard.test.ts`: 306-graph-authoring-and-clipboard, b7-graph-authoring
- `…/✏️node-graph-edit/🧪️tests/🔬️oracle/🟦️.test.ts`: 306-graph-authoring-and-clipboard, b7-graph-authoring
- `…/✏️node-graph-edit/🧪️tests/🔬️unit/🦀️.rs`: 306-graph-authoring-and-clipboard, 310-cluster-paste, 406-ui-touch, 411-gone-targets, 412-command-replay-parity, b7-graph-authoring
- `…/✏️node-graph-edit/🧪️tests/🧫️clipboard/🔣️.json`: 306-graph-authoring-and-clipboard, b7-graph-authoring
- `…/✏️node-graph-edit/🧪️tests/🧫️graph-authoring/🔣️.json`: 306-graph-authoring-and-clipboard, b7-graph-authoring
- `…/🧊️generation3d/✏️editor/🪟️artifact-editor-impl/🦀️.rs`: 306-graph-authoring-and-clipboard, 308-shared-file-io, 309-stepped-file-io, 310-cluster-paste, 406-ui-touch, 408-one-refresh, 420-preview-off, b7-graph-authoring
- `…/🗿️artifacts/🧊️generation3d/🧬️schema/🦀️.rs`: 309-stepped-file-io, 415-one-format-list, 426-3mf-export-import, d2-3d-replay-rules
- `…/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs`: 423-3d-retained-wires, d2-3d-replay-rules
- `…/🗿️artifacts/🧊️generation3d/🏠️host/🦀️.rs`: 410-replay-refusals, 423-3d-retained-wires, d2-3d-replay-rules
- `…/🏠️host/🧪️tests/🔬️oracle/🟦️.test.ts`: 410-replay-refusals, d2-3d-replay-rules
- `…/🏠️host/🧪️tests/🧫️replay-parity/🔣️.json`: 410-replay-refusals, d2-3d-replay-rules
- `…/🌊️flow-source/✏️host-scratch/🕸️wires/🦀️.rs`: 423-3d-retained-wires, c-7-retained-delete-wires, c-8-retained-wire-refusals
- `…/🫀️foundation/🌊️flow-source/✏️host-scratch/🦀️.rs`: 423-3d-retained-wires, c-7-retained-delete-wires, c-8-retained-wire-refusals
- `…/📜️declaration/📨️emission/🎯️ui-touch/🦀️.rs`: 406-ui-touch, 408-one-refresh, c-1-refresh-scope
- `fw/os/🔌️plugin/🦀️.rs`: 408-one-refresh, b6-file-transfer, c-1-refresh-scope
- `…/⚙️engine/🧱️model/⚙️operator-record/🦀️.rs`: 05-list-input-rule, 189b-publication-gaps

The global `#` is the common apply order over both lists. Lock files and manifests are left out of the shared list: resolve locks once at the end (`cargo update --workspace` per workspace, as `second-build/base27.py` does).
Not in either list (dropped): 3d 205 (crates over 4000 lines), 424 (replaced by f1), 430-444 (content references unfinished), 450 (bypass UI), flow 11-19 (unfinished), b5g and 432-436 (held by their authors), speed-next/01 (held). speed-next/03 is in list (a): base27 has the packed loader.
