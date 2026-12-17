# Process3d Core Verification (2026-12-16)

The fleet status reports the scheduler answered HTTP 401. The sealed project graph has no published serving copy, so `repo show projects` failed. A local `repo cargo check --tests --keep-going` for the process3d model, slot-boundaries, and inferences packages was submitted through the Cargo ingress. It waited for host memory admission; a second attempt requests one worker.

The earlier tree evaluation report records eight independent manifold3d comparisons and passing Rust inference tests before the subsequent pending-nesting change. That last change still needs Rust verification. The prior catalog migration report also records three example DSL fixtures awaiting regeneration once the model text snapshot tests compile.

## Changes and independent checks

- The mounted Flow projection now emits producer-to-consumer piece edges instead of sequence edges. The root unit test checks a producer edge, its indexed output port, and an independent stock input.
- Mutation fixtures under `✳️any/🧪️tests/🧫️fixtures/🧬️mutations` now include required step inputs. Their Flow child and target IDs were recalculated for the new inputs and topology. This includes the existing change-step-input snapshots, whose hashes had used the unmounted encoder's parameter order.
- `flow-fixture-oracle.mjs` independently reconstructs the cut/drill/attach Flow JSON and hashes it through Node's SHA-256 implementation. It reproduced every previous content ID before changing it, and an audit of all 90 JSON files found no missing step inputs or stale Flow IDs. The reorder vector now swaps two sibling consumers of distinct outputs from one producer; it tests structural mutation and does not establish that the fixture cut physically produces both outputs.
- The Rust check did not start: the local Cargo request remained queued behind host capacity and the MCP call timed out after 300 seconds. No Rust test pass is claimed.

## Authoring identity

Step creation now delegates identity to the command admission's authoring seed and a local key; pasted batches use distinct ordinal keys. The language-neutral step-identity JSON vector was independently calculated with Node's SHA-256 and covers separate actors and keys. Tests assert replay stability, distinct ids, and refusal of an empty seed. A separate mutation test checks that distinct IDs do not waive the single-consumer conflict for the same piece. A checkout-cache local model check was admitted after 494 seconds, then stopped with exit 130 at the coordinator's request because a broader native test had reached the Process crates. It had not reached Process or emitted a Process diagnostic.

Changed Process paths relative to `✳️any`: `🧬️schema/🦀️.rs`, `🧬️schema/🧪️tests/🧫️step-identities/🔣️.json`, `🧬️schema/🧬️mutations/🪜️steps/🦀️.rs`, `✏️editor/🎮️commands/🌍️world/🦀️.rs`, `✏️editor/🎮️commands/🧲️placement/➕️add-step/🦀️.rs`, `✏️editor/🎮️commands/🧲️placement/🛠️tool-steps/🦀️.rs`, `✏️editor/🎮️commands/🪜️step/🦀️.rs`, `✏️editor/🕹️play/🧵️retained-commands/🦀️.rs`, and `✏️editor/🧪️tests/🔬️unit/📋️clipboard/🦀️.rs`. The editor agent updated the two editor clipboard entry points.

## Secondary references in Flow

Flow's port names and edge kinds are unconstrained strings. The Process snapshot schema now documents `lower` and `backing` ports. The projection emits `read` for weld and rivet references, and `piece` for enabled nail backing (`read` when disabled), following the existing mutation and evaluator semantics. A language-neutral fixture records four expected edges; an independent Node check reproduced them, and Rust tests cover weld, rivet and disabled nail. Rust execution remains pending.

## Fixture files

Paths below are relative to `✳️any/🧪️tests/🧫️fixtures/🧬️mutations/`.

- `🌱create-step/🪚️accepts/📸️snapshot/➡️after/🔣️.json`
- `🌱create-step/🪚️accepts/🔺️diff/🔣️.json`
- `🌱create-step/🪚️accepts/🦠️mutation/🔣️.json`
- `🏷️rename-step/🔤️accepts/📸️snapshot/➡️after/🔣️.json`
- `🏷️rename-step/🔤️accepts/📸️snapshot/⬅️before/🔣️.json`
- `📏resize-stock/🟰️keeps-width/📸️snapshot/➡️after/🔣️.json`
- `📏resize-stock/🟰️keeps-width/📸️snapshot/⬅️before/🔣️.json`
- `📐replace-step-measure/🕳️accepts/📸️snapshot/➡️after/🔣️.json`
- `📐replace-step-measure/🕳️accepts/📸️snapshot/⬅️before/🔣️.json`
- `🔀reorder-steps/🔀️accepts/📸️snapshot/➡️after/🔣️.json`
- `🔀reorder-steps/🔀️accepts/📸️snapshot/⬅️before/🔣️.json`
- `🔘change-step-enabled/⏸️accepts/📸️snapshot/➡️after/🔣️.json`
- `🔘change-step-enabled/⏸️accepts/📸️snapshot/⬅️before/🔣️.json`
- `🗑️delete-step/🚫️accepts/📸️snapshot/⬅️before/🔣️.json`
- `🧷change-step-origin/🏭️accepts/📸️snapshot/➡️after/🔣️.json`
- `🧷change-step-origin/🏭️accepts/📸️snapshot/⬅️before/🔣️.json`
- `🔌change-step-input/🔌️accepts/📸️snapshot/➡️after/🔣️.json`
- `🔌change-step-input/🔌️accepts/📸️snapshot/⬅️before/🔣️.json`
