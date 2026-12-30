# Planar waiting reservation and keyboard part selection

Before this change an unplaced copy had no persisted state: placement rows require a stock and pose, and the solver session excluded set is in memory only. Reusing that set cannot satisfy shared persistence, undo, or restart. A complete reservation needs all of the following in one schema-first batch:

- Add a sorted unique waiting_reservations collection of Nest2dInstanceKey values to the snapshot and every declared JSON, TypeScript, GraphQL, protobuf, binary/text and SQLite/interchange representation. Validate existing part and in-range copy, and forbid simultaneous placement and reservation for one key. Keep keys raw in storage and encoded only for interaction.
- Introduce one bounded atomic per-key compare-and-swap over the combined state (waiting, reserved, or exact placement), with batch support for mixed selections. Guard the observed combined state and generate a one-operation exact inverse; reject stale peers and enforce the existing one-item footprint before admission. Pin of waiting maps waiting to reserved; unpin maps reserved to waiting; placement, unplace, and grouped gestures must use the same combined-state guard so they cannot clobber reservations.
- Include reserved keys in quantity shrink/restore and delete/restore atomic mutations and guarded inverses, and update ReplaceContent and all snapshot readers. Reduction or deletion must not silently lose reservations or partially restore them.
- On initial solver build, rebind, problem replacement, and restart, apply persistent reservations as excluded instances before publishing preview; release an exclusion when the reservation is removed. Reconcile held gestures with peer changes, suppress stale published preview results, and do not conflate durable reservations with existing run-local exclusions. Preserve selected encoded identity, show an accessible reserved state and actionable unpin in English and German, and cover multiuser conflict, undo/redo, quantities and active solve with shared fixtures.

The original design avoided a solver-only flag or transient UI control, which cannot satisfy shared-state and undo requirements.

## Keyboard part anchor

When a part kind was selected in the artifact tree, next/previous keyboard selection ignored it and restarted at the beginning/end of the entire cycle. Dispatch now anchors forward at that part first copy and backward at the previous copy or last stock, preserving existing cycle ordering. The language-neutral keyboard-selection fixture exercises both first and later parts. The focused planar-part-anchor-check.py extracted the actual Rust function into typed stand-ins and passed both fixture cases; SQLite independently checked cycle predecessors. The full editor, real Store and mounted UI were not run.

## Shared reference and implementation status

The shared waiting-reservations.json fixture now has an independent SQLite transaction oracle in planar-reservation-reference.py. It passed 11 state cases and 3 quantity cases and checks inverse/redo of accepted state batches. This is specification evidence only; it does not execute production mutations or the solver.

The agreed cross-dimensional ABI is ChangeCopyStates with key, expected and replacement, and CopyState encoded as {kind: "waiting"}, {kind: "reserved"}, or {kind: "placed", placement}; capture part/stock source guards for exact inverses and store-footprint bounds.

## Planar state integration

The planar snapshot, validation, sparse delta, guarded ChangeCopyStates mutation, aggregate vocabulary, JSON/TypeScript/GraphQL/protobuf declarations, text codec and SQLite rows have since been added. Older placement writers reject reserved keys. Atomic inventory restoration was added in the subsequent batch described below; solver/editor integration is being completed in parallel.

The shared fixture passed against the actual extracted admission and diff-building methods, with typed snapshot/delta stand-ins and stubbed geometry and footprint; the native unit test uses the real central diff applier but has not run. AJV validated the tagged state schema, TypeScript/GraphQL/protobuf parsers accepted the declarations, and SQLite executed the actual table schema and a Unicode-key row check. Rust syntax parsing passed for the changed files. A remote-only repository test request did not execute because the fleet reported no idle machine. No full Rust typecheck, actual Store round trip or live solver integration has yet been verified.

Direct sparse-diff application now checks the prospective canonical inventory, placements and reservations before any assignment. A native regression covers both directions of stale reservation/placement conflict and confirms that an unrelated rules edit is not partially applied. An isolated harness ran the actual pre-assignment fragment with typed delta stand-ins for those conflicts and for a quantity shrink below a reserved copy; actual list-delta commit and Store application were not exercised. Production Store replay evaluates each operation's guarded diff against the same current state immediately before applying it, as confirmed in replay/effective-operations-and-folds.

## Atomic stock restoration

Part quantity changes now carry reservation restoration and optional exact pruned-reservation guards beside placement restoration; delete/create carry reservations and guarded reverse-deletion rows. These events prune and restore both collections in one successor and one bounded inverse. The existing counterpart geometry digest remains in the create/delete path. The earlier temporary refusal on shrinking or deleting reserved copies has been removed. The mutation schema, TypeScript, GraphQL and protobuf declarations and affected leaf vectors were updated.

Eight affected Rust files passed parser checks; schema JSON and aggregate field membership passed, and the independent SQLite shared model passed 11 state and 3 quantity cases. A standalone rustc harness extracted the actual planar quantity successor and inverse and passed reservation prune, restore and stale peer-placement refusal using typed stand-ins; the harness bypassed budget admission. A native regression was added but full type checking, Store and runtime testing were not run.
