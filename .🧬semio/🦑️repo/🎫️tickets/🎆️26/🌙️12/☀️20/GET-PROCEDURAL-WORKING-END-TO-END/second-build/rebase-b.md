# Rebase list (b): 3D, brep kernel and io

Base: the sealed channel 27 capture in `base27.txt` (sorted by dry run against `next27`, from which it is sealed). Patch paths are relative to the ticket folder.
States: **applies** = `patch -p1 -F0` applies in this order (text only, nothing compiled); **after** = applies alone but not after its predecessors, or only once an earlier rejected patch is in; **rebase** = rejects. Nothing was found already in the base.
Priority: P1 the editor is visibly wrong or missing without it, P2 files, data panels and formats, P3 speed and parity, P4 kernel behaviour. Keep the order: a later patch is written on the earlier ones; priority says what to save if time runs out, not what to apply first.

| # | patch | what | prio | state | rejects (first files) | needs from list (a) first |
|---|---|---|---|---|---|---|
| 2 | `generation3d-next/185-boolean-machine.patch` | stepped booleans | P4 | applies |  |  |
| 3 | `generation3d-next/186-stepped-sweeps.patch` | stepped sweeps | P4 | applies |  |  |
| 4 | `generation3d-next/187-stepped-utilities.patch` | stepped mesh utilities | P4 | rebase | …/📐️brep/🛠️operators/🛟️direct-route/🦀️.rs; …/📐️brep/🧪️tests/🔬️unit/🛟️direct-route.rs; …/🧊️3d/📐️brep/⚙️engine/🦀️.rs |  |
| 5 | `generation3d-next/188-stepped-queries.patch` | stepped queries | P4 | rebase | …/🛠️operators/🛟️direct-route/📏️measures/🦀️.rs; …/📐️brep/🧪️tests/🔬️unit/🛟️direct-route.rs; …/🧊️3d/📐️brep/⚙️engine/🦀️.rs |  |
| 6 | `generation3d-next/189-atomic-publication.patch` | atomic publication | P4 | rebase | …/🧊️3d/📐️brep/⚙️engine/🦀️.rs; …/🛠️operations/🔀️boolean/⏳️resumable-boolean-job/🦀️.rs |  |
| 7 | `generation3d-next/189b-publication-gaps.patch` | publication gaps | P4 | rebase | …/📐️brep/〰️analytic-curves/🧮️kernel-adapter/🦀️.rs |  |
| 14 | `generation3d-next/302-lengths.patch` | lengths | P2 | applies |  |  |
| 15 | `generation3d-next/301-3d-import.patch` | 3D import | P2 | rebase | …/📥️import-document/🧪️tests/🔬️unit/🦀️.rs |  |
| 16 | `generation3d-next/300-3d-export.patch` | 3D export | P2 | rebase | 🌀️procedural/🗿️artifacts/🧊️generation3d/🦀️.rs; …/🗿️artifacts/🧊️generation3d/🧬️schema/🔣️.json |  |
| 17 | `generation3d-next/303-io-journeys.patch` | io journeys | P2 | applies |  |  |
| 18 | `generation3d-next/190b-stepped-modelling.patch` | 190b-stepped-modelling | P4 | rebase | …/🛠️operators/🛟️direct-route/🧲️features/🦀️.rs; …/🛠️operators/🛟️direct-route/🧹️sweeps/🦀️.rs; …/📐️brep/🧪️tests/🔬️unit/🔣️route-features.json (+2) |  |
| 19 | `generation3d-next/191-stepped-union.patch` | 191-stepped-union | P4 | rebase | …/📐️brep/🧪️tests/🔬️unit/🛟️direct-route.rs; …/📐️brep/⚙️engine/🔀️boolean-transform-and-copy/🦀️.rs |  |
| 20 | `generation3d-next/192-stepped-sections.patch` | 192-stepped-sections | P4 | rebase | …/📐️brep/🧭️modelling/🍰️slicing/🦀️.rs; …/📐️brep/🧪️tests/🔬️unit/🛟️direct-route.rs |  |
| 21 | `generation3d-next/193-stepped-measures.patch` | 193-stepped-measures | P4 | rebase | …/📐️brep/🛠️operators/📏️measure-utilities-and-io/🦀️.rs; …/🛠️operators/🛟️direct-route/📏️measures/🦀️.rs; …/📐️brep/🧪️tests/🔬️unit/🔣️route-measures.json (+4) |  |
| 22 | `generation3d-next/304-generation-capacity.patch` | generation capacity | P2 | applies |  |  |
| 23 | `generation3d-next/305-command-arguments.patch` | command arguments | P2 | rebase | 🌀️procedural/🗿️artifacts/🧊️generation3d/🦀️.rs |  |
| 24 | `generation3d-next/306-graph-authoring-and-clipboard.patch` | 3D graph authoring, clipboard | P2 | applies |  |  |
| 26 | `generation3d-next/307-document-picker.patch` | document picker | P2 | rebase | …/✏️editor/🎮️commands/📂️import-document-request/🦀️.rs; …/🗿️artifacts/🧊️generation3d/🚪️io/🦀️.rs; …/🧪️tests/🧫️fixtures/🚪️io/🗿️artifact-surface.json (+1) |  |
| 27 | `generation3d-next/308-shared-file-io.patch` | shared file io | P2 | rebase | …/🧊️generation3d/✏️editor/🌊️flow-eval-and-document-io-routes/🦀️.rs; …/✏️editor/🎮️commands/📂️import-document-request/🦀️.rs; …/🧊️generation3d/✏️editor/🖼️play-app-and-retained-command-contracts/🦀️.rs (+2) | b7-graph-authoring |
| 28 | `generation3d-next/194-stepped-placements.patch` | 194-stepped-placements | P4 | rebase | …/📐️brep/🧪️tests/🔬️unit/🛟️direct-route.rs; …/📐️brep/⚙️engine/🔀️boolean-transform-and-copy/🦀️.rs |  |
| 29 | `generation3d-next/195-stepped-hull.patch` | 195-stepped-hull | P4 | rebase | …/🛠️operators/🛟️direct-route/➰️curves/🦀️.rs; …/📐️brep/🧪️tests/🔬️unit/🔣️route-curves.json; …/📐️brep/🧪️tests/🔬️unit/🛟️direct-route.rs |  |
| 30 | `generation3d-next/196-stepped-reach.patch` | 196-stepped-reach | P4 | rebase | …/🛠️operators/🛟️direct-route/📏️measures/🦀️.rs; …/📐️brep/🧪️tests/🔬️unit/🔣️route-measures.json; …/📐️brep/🧪️tests/🔬️unit/🛟️direct-route.rs (+4) |  |
| 31 | `generation3d-next/197-stepped-fits.patch` | 197-stepped-fits | P4 | rebase | …/🛠️operators/🛟️direct-route/➰️curves/🦀️.rs; …/📐️brep/🧪️tests/🔬️unit/🔣️route-curves.json; …/📐️brep/🧪️tests/🔬️unit/🛟️direct-route.rs |  |
| 32 | `generation3d-next/308b-editor-instance-split.patch` | crate split of the editor instance | P2 | rebase | …/🌀️generation2d/✏️editor/📤️svg-file/🦀️.rs | b6-file-transfer |
| 33 | `generation3d-next/309-stepped-file-io.patch` | stepped file io, progress and cancel | P2 | rebase | …/🧊️generation3d/✏️editor/🌊️flow-eval-and-document-io-routes/🦀️.rs; …/✏️editor/🎮️commands/📤️export-document/🦀️.rs; …/✏️editor/🎮️commands/📥️import-document/🦀️.rs (+17) | b7-graph-authoring |
| 34 | `generation3d-next/310-cluster-paste.patch` | cluster paste | P2 | rebase | …/✏️editor/🎮️commands/✏️node-graph-edit/🦀️.rs; …/✏️node-graph-edit/🧪️tests/🔬️unit/🦀️.rs; …/🧊️generation3d/✏️editor/🎮️dispatch/🦀️.rs (+4) | b7-graph-authoring |
| 35 | `generation3d-next/414-show-mode-descriptions.patch` | show mode texts | P2 | rebase | 🌀️procedural/🗿️artifacts/🧊️generation3d/🦀️.rs |  |
| 36 | `generation3d-next/415-one-format-list.patch` | one format list | P2 | rebase | …/🗿️artifacts/🧊️generation3d/🚪️io/🦀️.rs; …/🗿️artifacts/🧊️generation3d/🧬️schema/🦀️.rs; …/✏️editor/🎮️commands/📤️export-document/🦀️.rs (+9) |  |
| 47 | `generation3d-next/401-preview-early.patch` | early preview | P3 | applies |  |  |
| 48 | `generation3d-next/402-resume-without-resend.patch` | resume without resend | P3 | rebase | …/📐️brep/🧭️modelling/🍰️slicing/🦀️.rs; …/📐️brep/🧪️tests/🔬️unit/🛟️direct-route.rs; …/⚙️engine/📔️registry/🛟️direct/🦀️.rs |  |
| 49 | `generation3d-next/404a-binary-mesh.patch` | binary mesh | P3 | applies |  |  |
| 50 | `generation3d-next/404b-binary-mesh.patch` | binary mesh | P3 | applies |  |  |
| 51 | `generation3d-next/405-level-command.patch` | level command | P3 | applies |  |  |
| 52 | `generation3d-next/406-ui-touch.patch` | UI refresh scope | P3 | rebase | …/🧊️generation3d/✏️editor/🌊️flow-eval-and-document-io-routes/🦀️.rs; …/✏️editor/🎮️commands/✏️node-graph-edit/🦀️.rs; …/✏️node-graph-edit/🧪️tests/🔬️unit/🦀️.rs (+9) | b7-graph-authoring, c-1-refresh-scope |
| 53 | `generation3d-next/407-chain-no-stall.patch` | no stall in chain | P3 | applies |  |  |
| 54 | `generation3d-next/408-one-refresh.patch` | one refresh | P3 | rebase | …/✏️editor/🎮️commands/⏱️flow-eval-tick/🦀️.rs; …/🧊️generation3d/✏️editor/🛠️preview-and-flow-eval-window-command-work/🦀️.rs; …/🧊️generation3d/✏️editor/🪟️artifact-editor-impl/🦀️.rs (+6) | b6-file-transfer, b7-graph-authoring, c-1-refresh-scope |
| 56 | `generation3d-next/409-settle-cause.patch` | settle cause | P3 | applies |  |  |
| 57 | `generation3d-next/410-replay-refusals.patch` | replay refusals | P3 | applies |  |  |
| 58 | `generation3d-next/411-gone-targets.patch` | gone targets | P3 | rebase | …/✏️editor/🎮️commands/✏️node-graph-edit/🦀️.rs; …/✏️node-graph-edit/🧪️tests/🔬️unit/🦀️.rs | b7-graph-authoring |
| 59 | `generation3d-next/412-command-replay-parity.patch` | command replay parity | P3 | rebase | …/✏️node-graph-edit/🧪️tests/🔬️unit/🦀️.rs; …/🧩️composition/🧪️tests/🧫️fixtures/🔣️.json | b7-graph-authoring |
| 72 | `generation3d-next/200-variable-fillet-notice.patch` | variable fillet notice | P4 | rebase | …/🛠️operators/🛟️direct-route/🧲️features/🦀️.rs; …/📐️brep/🧪️tests/🔬️unit/📣️retained-notices.rs |  |
| 73 | `generation3d-next/201-full-round-blends.patch` | full-round blend clamp | P4 | rebase | …/📐️brep/🛠️operations/🎨️blend/🦀️.rs |  |
| 74 | `generation3d-next/202-point-loop-repairs.patch` | point loop repairs | P4 | rebase | …/⚙️engine/🗃️session/🧱️primitive-and-curve-constructors/🦀️.rs |  |
| 75 | `generation3d-next/203-tessellation-notices.patch` | tessellation notices | P4 | rebase | …/✏️editor/🎮️commands/📤️export-document/🦀️.rs; …/🧊️generation3d/✏️editor/🎮️dispatch/🦀️.rs; …/👁️viewer/🎮️commands/📤️export-document/🦀️.rs (+4) |  |
| 76 | `generation3d-next/204-coincident-supports.patch` | coincident supports | P4 | applies |  |  |
| 77 | `generation3d-next/421-step-import-law.patch` | STEP in dialogs | P2 | rebase | …/📥️import-document/🧪️tests/🔬️unit/🦀️.rs |  |
| 78 | `generation3d-next/420-preview-off.patch` | per-node preview toggle (3D, flow presence) | P1 | rebase | …/🧊️generation3d/✏️editor/🌊️flow-eval-and-document-io-routes/🦀️.rs; …/✏️editor/🎚️config/🔮️oracles/🔣️.json; …/🧊️generation3d/✏️editor/🎚️config/🦀️.rs (+53) | b7-graph-authoring |
| 79 | `generation3d-next/422-inspection-outputs.patch` | node outputs in inspector | P2 | rebase | …/🧩️composition/🧪️tests/🧫️fixtures/🔣️.json |  |
| 80 | `generation3d-next/423-3d-retained-wires.patch` | 3D retained wire guard | P3 | applies |  | c-7-retained-delete-wires, c-8-retained-wire-refusals, d2-3d-replay-rules |
| 81 | `generation3d-next/425-3mf-codec.patch` | 3MF codec | P2 | rebase | …/📤️export/📦️packages/🦀️rust/Cargo.toml; …/🔺️mesh/🚪️io/📤️export/🦀️.rs |  |
| 82 | `generation3d-next/426-3mf-export-import.patch` | 3MF export/import | P2 | rebase | …/🗿️artifacts/🧊️generation3d/🚪️io/🦀️.rs; …/🚪️io/🧪️tests/🗿️artifact-surface/🦀️.rs; …/🧪️tests/🧫️fixtures/🚪️io/🗿️artifact-surface.json (+1) | d2-3d-replay-rules |

51 patches: 15 applies, 0 applies-after, 36 rebase.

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
