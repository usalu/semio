# Lists over single inputs (flow-core-design §1, proof §4)

## Behaviour

- A channel is mapped when `ChannelSpec::maps_lists()` holds (not `*`, not a collection, declares value types without `list`), it is not the variadic slot and it receives a `$schema: "list"` dictionary. Untyped channels and list channels receive the list whole.
- Mapped channels run in step: `broadcast_rows` / `broadcast_item` in the model crate (`🧱️model/⚙️operator-record`).
- Lists of lists map again, at most `MAXIMUM_MAPPED_DEPTH` (8). At most `MAXIMUM_MAPPED_ITEMS` (65536) operator runs per node, counted over all levels.
- Every output channel becomes a list of the item results; a failing item fails the node as `item N: …`, nested as `item N: item M: …`.
- Plain: `Registry::dispatch`. Step-wise: `SharedRegistry::dispatch_job` admits one `OperatorJob` (`📔️registry/🗺️mapping`) that drives the operator's own plan per item, builds the lists under physical grants, reports `units_done` / `units_total` in runs, phase `map-items`, and retires every partial value on cancel or failure. Constant inputs are shared, not copied.
- An operator that hands its work to someone else (`Operator::receives_lists_whole`, the host's pending extension stub) is never mapped on that side; the guest that runs it maps.
- A plain `Registry` (no shared owner) refuses a mapped step-wise run: the job needs its own registry reader.
- Wire: a list output into a single input is compatible in `Registry::channel_compatible` (item types checked), flow host, board engine and node-graph TypeScript (type strings only).
- Guest retained evaluation: an `Immediate` plan (every `immediate_operator!` operator) is now evaluated; before, it faulted with "original operator has no retained evaluation plan".

## Shared cases

`📔️registry/🗺️mapping/🧪️tests/🧫️fixtures/🔣️.json`: 21 cases, 7 wire pairs, broadcast rows. Run by `…/🧪️tests/🦀️.rs` (one call, tight grants, generous grants) and `…/🧪️tests/🟦️.ts` (independent interpreter).

## Verification

Nothing has been compiled or run (22 Dec): 0 Rust tests, 0 TypeScript tests. The registry Rust run and both `repo test-file` runs (the list-mapping twin and the renderer twins with the port-types fixture) waited in the build queue and were stopped on the build-queue rule. Signatures were checked by reading the called files. The combined core run covers `semio-os-kernel-neural-engine-registry`; the guest and host crates touched also need compiling.

## Open

- Host `⏱️evaluation` (`BudgetedEvalState` phase 15) still treats an `Immediate` admission as "original operator declares no retained normal plan"; it has to evaluate it at once, as the guest does now.
- A mapped node's output is still declared with its item type (e.g. `number`), so wiring it on into a list input is refused by the type-string wire check. Needs graph-aware effective types (declared ∪ `list`) in the host's port publication.
- Host, board and TypeScript wire checks cannot see item types.
- Preview of a list of geometries: host `📥️evaluation-source` read recognises a single geometry dictionary only.
- `neural_engine` root (`⚙️engine/🦀️.rs`) does not re-export `broadcast_rows` / `broadcast_item`; they are public in the model crate.
