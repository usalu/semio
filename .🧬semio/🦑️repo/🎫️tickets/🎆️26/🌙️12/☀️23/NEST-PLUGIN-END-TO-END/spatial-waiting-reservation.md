# Spatial persistent waiting reservations

`Nest3dSnapshot.waiting_reservations` stores sorted, unique raw `(partId, copy)` keys. Validation rejects duplicates, out-of-range keys, unsorted keys, and keys already placed. `admits` remains inventory-only; `is_waiting_reserved` reads the canonical sorted collection.

`ChangeCopyStates` is a bounded, atomic compare-and-swap over waiting, reserved and an exact placement. Every key must be unique, in range and match its expected state. Optional part and container source lists guard the sorted inventory rows referenced by the operation; inverses capture those row digests, so restoration cannot attach old state to a recreated inventory kind. Existing placement entry points refuse reserved additions. Part quantity reductions and part deletion prune reservations along with placements; their single-event inverses restore them atomically, and guarded reverse reductions/deletions reject intervening reservation edits.

The state and event have JSON, TypeScript, GraphQL, protobuf, text, binary-value, keyed diff and SQLite representations. The shared `waiting-reservations.json` drives independent SQLite and extracted-Rust checks. Native unit coverage was added for state transition, stale placement refusal, duplicate batch, quantity undo and deletion undo.

Verification: extracted actual `ChangeCopyStates::successor` passed 11 shared state cases; extracted actual `SetPartQuantity::plan` passed 3 quantity cases; actual create/delete plans passed restore and stale reverse-delete guards. Independent SQLite passed the same 11 state and 3 quantity cases. The existing independent Python oracle passed 30 aggregate cases and 34 leaf vectors. All 22 Rust/TypeScript/text mutation kinds and leaf binary tags match, JSON files parse, the SQLite schema round-tripped a Unicode/separator key, and 13 affected Rust files parsed.

These isolated checks do not type-check the full crates or exercise Store, a mounted editor, or an active solver. The coordinator owns solver/session, editor and constructor integration; no full native build was started due to the shared disk admission limit.

## Cross-contract audit

The current snapshot, diff, quantity, owner, event and editor constructor literals were searched for the new required Rust fields; no missing literal was found in the 3D subset. The tagged unit and record variants are handled by both the canonical JSON and native receive derive implementations, and the inventory mutation crate declares its leaf dependencies. The editor derives its sorted part and container source identities using the same ID ordering and row hash helper as the mutation. This is a source audit, not a Rust type check.

The canonical `repo schema check` completed a repository-wide scan without a native build, but has no scope argument and reported 16,924 catalogue findings, including sealed units and a stale generated catalogue. It therefore is not a clean scoped verdict for this change. A local parity check established the 22 Rust, TypeScript and text operation names and binary tags, the new protobuf operation tag, JSON parseability and the SQLite reservation table; it is not a replacement for the catalogue gate.
