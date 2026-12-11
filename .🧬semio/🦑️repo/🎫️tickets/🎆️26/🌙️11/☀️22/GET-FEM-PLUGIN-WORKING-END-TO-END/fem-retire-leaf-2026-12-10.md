# FEM retire leaf: `#[retire_owned(leaf)]` (2026-12-10)

Native only (private lane `C:\t\rl`, `-j 4`, no wasm). Scripts: `rl-fw.sh`, `rl-ed.sh`, `rl-final.sh`.

## What landed (framework, general)
- `#[retire_owned(leaf)]` on the `RetireOwned` derive (`value/✨️derive/🧬️retained-clone`, `retire_leaf`): the retirement analogue of `#[retained_clone(bitwise)]`. A plain-data type (no drop glue, enforced by an associated const assert at seed time) retires through the one-step `Leaf<Self>` cursor, declares its padded width (`retirement_element_copy_bytes`), is always ready and, through the default quote, cold (`Some(0)`). So as a field of any record it is one paid step, as an element of a `Vec` it retires in pages, and a root of it is one step with no allocation.
- `retirement::Leaf<T>`/`leaf()`/`leaf_birth_bytes` generalised from `Copy` to `Send + 'static` plain data (`needs_drop` const assert in `leaf()`); `value()` stays `Copy`-only.
- Effect: opt-in per type; it fixes exactly the case "plain fields whose component types declare no plain width (so the default cold quote is `None`) walk one cursor per field".

## Law (retirement crate, `controlled-retirement` test binary)
`a_leaf_owner_retires_in_one_paid_step_with_exact_heap_accounting_while_a_chained_owner_walks_its_fields` (fixture `♻️retirement/🍃️leaf/🧪️tests/🧫️fixtures/🔣️.json`, `chainedMinimumSteps`):
- leaf owner of four width-less fields: exactly 1 step, ledger `(born, released) = (0, 0)`, cold quote `Some(0)`, observed heap equals the progress receipt per step;
- same fields without the attribute: `retirement_cold_bytes() == None`, at least 4 steps, born equals released;
- the same pair as a field of a record: leaf field strictly fewer steps than the chained field.
Leaf-owner steps: 1 (chained: 4 or more).

## Measurement: where the 133 steps actually are (ingress close of one 3D command, instrumented, then reverted)
Steps per admitted frame (trace probe, removed): `ArtifactOwnedContextHandle<EditorApp<Fem3dPlayApp>>` 96, `ArtifactRetainedCommandCustody<Fem3dCommand>` 18, `ArtifactInstanceOperationOwnerHandle` 11, `ArtifactOutputChunks` 9, each snapshot root (`SnapshotRead`, 4 leases, `AppOperationContext`) 3, `WindowConfigSnapshot` and each of three `String`s 3. `Emit` and the wire work page did not appear in this trace (the peer's inline/batching path no longer routes them through the job close). A second probe (types that have no drop glue yet quote no cold release inside any `Deferred` field) printed nothing: none of the owners on this path is a plain-data type missing the leaf form, so no type in the FEM tree was switched to `leaf` (nothing to gain, and a blind attribute would be an unmeasured change). The 96-step context is real heap state (issuers, snapshot reads, `Vec<DslValue>`), not plain data; its remaining cost needs a record-level cold-run coalescing in `RetirementFieldsPair` (next step, not done).

## Baselines on the current tree (a peer's batching landed: addNode 19 -> 7 settle turns)
3D `command_cost::` 6 passed, 2D 6 passed, ceilings unchanged and green: addNode/patchNode/removeSelection 7 settle turns, 72 host turns, 542 items, about 686 KB; setCamera 17 settle turns, 112 host turns, about 1,123 items, 974 KB; select (cold) 82 turns, select other 10. These are far under the old ceilings; I did not re-tighten them because the drop is the peer's batching and the same files are being edited by that peer.

## Suites
- `semio-framework-value-retirement`: all binaries green (controlled-retirement 2 passed incl. the new law of 16 total in the file set run; lib-laws 6; others green).
- `semio-framework-value-persistent --lib`: 25 passed, 0 failed.

## Cleanup
All debug probes (`RLPROBE`, `RLPLAIN`, `RLSTEP`, `RLADMIT`, `RLTRACE`) removed and grep-verified absent from `value/` and `retained-command`. `C:\t\rl` deleted.

## Changed files (under `C:/semio/🧰️framework/🔨️modules/🌱️value`)
- `✨️derive/🧬️retained-clone/🦀️.rs` (leaf attribute, `retire_leaf`)
- `♻️retirement/🦀️.rs` (`Leaf` bounds, `leaf` assert)
- `♻️retirement/🎮️controlled/🧪️tests/🦀️.rs` (law), `♻️retirement/🍃️leaf/🧪️tests/🧫️fixtures/🔣️.json` (`chainedMinimumSteps`)

Not a wasm-visible behaviour change: nothing in the FEM tree uses the attribute yet, so the browser latency effect of this item is nil until a plain type is annotated.

READY FOR WASM
