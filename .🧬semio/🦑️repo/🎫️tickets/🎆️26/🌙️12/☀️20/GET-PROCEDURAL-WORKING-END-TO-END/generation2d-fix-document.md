# generation2d document model: correctness fixes

Base: `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/`.

## Audit verdicts
| Item | Verdict | Change |
|------|---------|--------|
| delete-widget leaves dangling synapses | true on the raw mutation (the host gesture `host_remove_widget` already disconnected first) | diff removes incident synapses; inverse recreates widget, then reconnects at base indices (rows stored reversed); leaf schema declares `x-semio-inverse-rows` bounded 1025; over 1024 wires refuses `mutation.target-referenced` |
| evaluation errors swallowed | true, and deeper: `FlowHost::evaluate` itself discards the error | `evaluate_generation` returns typed `Generation2dEvaluationError` (en/de `label()`); inference returns `Err`; preview string carries an `error` envelope |
| connect accepts self-loop/cycle, bad inverse | true (also: inverse of a duplicate-id refusal disconnected the existing wire) | self-loop Fatal `mutation.invariant`, cycle Error `mutation.target-mismatch`, refused connect has no inverse; replace-synapse got the same endpoint guard |
| edgeCount counts dangling | true (a dangling source also falsely reported a cycle) | topology uses `live_synapses` |
| 20 English-only diagnostics | dropped: by contract `MutationMessage.message` is English prose and UIs localize by `code` (`FRAMEWORK_FAULT_NOTICE_LABELS`, en/de, covers every code used) | none |
| evaluation inference registration unverified | dropped: registered in the artifact `🦀️.rs` | none |

## Lists and node faults in previews (coordinator follow-up)
- Lists (`$schema: list`) and nested lists were already walked, but in lexical key order (`0, 10, 2`); now index order, so `generation_output_layers` and export handles keep list order. The preview windows still stack in handle order (unchanged design).
- Node faults reached only the node graph status; previews showed nothing. `evaluated_faults` reports each fault once at its origin (`errorSource` skipped) and both preview windows draw it as a text layer `node: message`.
- Test: `🚪️io/📝️text/📸️snapshot/🧪️tests/🔬️unit/🧺️evaluation-lists.test.ts` (lodash) and the Rust twin in that folder's `🦀️.rs`, over `🧫️fixtures/🧺️evaluation-lists/🔣️.json`.

## Layer projection (preview path), all verified by reading kernel and painters
- Clip was dropped; now `clipPaths` in canvas coordinates (painters clip before the node transform; the kernel stores node coordinates), rule nonzero.
- `fillRule` was absent (painters default evenodd); now nonzero like the kernel's SVG export.
- Black fill injected for text without fill (scene path and Text reply); removed.
- A Text reply with a stroke other than butt/miter dropped the whole text; cap and join now pass through.
- Opacity already survived; covered by the new fixture.
- Fixture `🧫️fixtures/🖼️scene-layers/🔣️.json`, tests `🔬️unit/🖼️scene-layers.test.ts` (Three.js + shared painter) and Rust `scene_layers_match_the_shared_fixture`.

### Defects seen outside owned paths
- Kernel `portable_stroke` (`🖍️drawing/🔐️scene-read/🔣️wire/🦀️.rs`) still refuses text with round/square cap, round/bevel join or dash, so no Text reply reaches the preview for it.
- Native canvas2d (`🖌️canvas2d/🖼️scene-nodes-and-image-upload/🦀️.rs`): text without fill is painted filled with the stroke colour, and text strokes are never drawn.

## Merge after g1-m22 moved the preview projection (2026-12-22 ~20:50)
- g1-m22 moved the drawing projection into `semio-os-flow-preview` (`🧰️framework/…/🌊️flow/🖼️preview/✏️drawing`). Theirs is the base; list order, fault layers, clip, fill rule, no injected fill and stroke caps/joins were re-applied there, with their fixtures and tests moved to that crate's `🧪️tests`.
- `📸️snapshot/🦀️.rs`: restored `Generation2dEvaluationError`, `evaluate_generation` and the error envelope; `semio-ui-locale` back in the io-text manifest; `refresh-locks.sh 10`: 0 stale. The replaced unit `🦀️.rs` matches the merged source (my two tests live in the preview crate now).
- Crate to add for a Rust verdict: `semio-os-flow-preview`.

## Publication check (publication-1222.md §5.1), compared with the journaled heads by reading
All deliberate, nothing to restore: connect diff keeps every refusal inside `refusal()` and adds self-loop/cycle; connect inverse disconnects only an admitted wire; delete-widget diff/inverse (Rust and TS) keep the absent-id behaviour and widget restore and add the synapse cascade; the evaluation inference calls the typed `evaluate_generation`, and the preview string envelope lives on in `evaluate_generation_preview`.

## Verification
- `🕸️graph-laws/🟦️.test.ts` (graphlib): 16 pass (run 20261222T133151377Z-72814-kx6pbs).
- After the move to the preview crate: `🧺️evaluation-lists.test.ts` 5 pass, `🖼️scene-layers.test.ts` 6 pass (run 20261222T200912989Z-87191-4nqo0h).
- TypeScript typecheck of the changed twins: NOT run (waited in the shared local queue; cancelled).
- Python second implementation, run directly with a stubbed adapter over the delete/connect/replace/disconnect vectors: all ok. Not run through the feature runner.
- Rust: nothing compiled or run (one fleet `cargo check` attempt ended at its deadline without a worker; no further submissions, per coordinator).

## Rust awaiting a verdict
Crates: `semio-s-artifact-procedural-2d-{model,mut-synapses,mut-widgets,mutations,io-text}` and the crate mounting `💡️inferences/👁️evaluation`; editor and viewer crates rebuild against the changed preview layers.
Test files (under the base path):
- `🧬️schema/🧬️mutations/🧪️tests/🕸️graph-laws/🦀️.rs` (in `mutation-laws`)
- `🧬️schema/🧬️mutations/🗑️delete-widget/🧪️tests/{🚫️removes,📍️removes-a-middle-row}/🦀️.rs` (in `widget-kinds`)
- `🧬️schema/🧬️mutations/🔗️connect-synapse/🧪️tests/🔗️joins/🦀️.rs` and the replace tests (in `synapse-kinds`)
- `🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs`, `🧬️schema/💡️inferences/🧪️tests/🔬️unit/🦀️.rs`
- `🚪️io/📝️text/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs` (includes `scene_layers_match_the_shared_fixture`, `evaluation_lists_and_faults_match_the_shared_fixture`)
`Cargo.lock` files gained two edges by hand (widgets → mut-synapses, io-text → semio-ui-locale).

## Open, outside owned paths
- `✏️editor/🧵️retained-commands/🦀️.rs` replaces a faulted operator's answer with the fixed English "flow evaluation reported a fault"; the operator's message does not reach the user. `👁️viewer/🌐️flow-eval/👷️work.rs` drops it.
- Draw extension fault prose (`✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw/🦀️.rs`) is English-only.
- Duplicate leaf directories `✂️disconnect`/`✂️disconnect-synapse` and `🔄️replace`/`🔄️replace-synapse` (tests and oracle manifest point at the unmounted-looking names).
- generation3d's `delete-widget` was not examined.
- A document that already holds a cycle (import) refuses the undo of disconnecting one of its cycle wires.
