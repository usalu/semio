# 🔎️ Review 1 of the atomic-gesture stage: replication, spr, store history core

Read from source only. No Cargo, no tsc, so nothing here is known to compile. `G` = `Z/atomic-gesture/tree`,
`OS` = `🧰️framework/🛍️products/💻️os/🔨️modules`, `S` = `OS/🏪️store`.

## Fixed

| File:line | Wrong | Fix |
|---|---|---|
| `OS/📡️spr/🧪️tests/⚖️protocol-laws-unit/🦀️.rs` (`merge_policies_converge_panics_when_unequal`) | `should_panic(expected = …)` still held the old text; the renamed law panics with "the merge policy must not change the document", so the test would fail | expected string updated |
| `S/🧪️tests/🧫️fixtures/🧫️replay-retirement/🔣️.json`, `ownedReplay` (newly staged) | the two three-operation rows still asserted partial application; `exclusive_owned_replay_preserves_refusal_…` (`S/🧪️tests/🧪️replay-retirement/🦀️.rs`) would fail under the whole-edit rule | `expected` 4→0, `ownedClones` 0→1 (the gesture mark), `terminalOwners` 3→2 (the restored base is the reader's alias); derived by reading `fold_effective_edit`, not run |

No compile error found by reading.

## Doubts (not changed)

| Doubt | What would decide it |
|---|---|
| `MutationDag::clone` now copies an unbounded applied log (100 000 strings, 13 tables). `holds_back` avoids it only for incomplete gestures | time one ingest into a 100 000-envelope document; check every place the bundle copies the DAG |
| `MutationDagKeyIndex` hashes with `DefaultHasher` (fixed keys), so a peer can craft colliding identities and make each probe linear | decide whether peer identities are trusted |
| `forget_applied` shifts every row behind the removed one (`applied-log` `remove`). Cheap near the tail; withdrawing 1 000 operations deep in 100 000 is about 10⁸ hash updates | a bench with that shape |
| `a_refused_apply_retires_everything_its_replay_built` (`cases`): the refusal kind of "an-error-the-merge-policy-rejects" and `projections == 1` under the new first-apply refusal | run `semio-os-store-sync-tests-2` |
| `waiting_gestures` also lists a gesture that is complete but blocked on a dependency (`arrived == expected`); the shells then word it as incomplete | a UI law for that case |
| Docstring link to the removed `stamp_primary_operation_identity` in `S/⚙️engine/🧱️store-components/📥️lifted/🧾️document/🦀️.rs:14` (not staged) | rustdoc; rename to `stamp_operation_identities` |

Open point 1 of `replica-convergence.md` (native initialization on a refused operation) is closed by reading: the derived
cursor retires messages and refusals in every mode but `History`, so the `HistoryPrefix` producer leaves no "unsettled
result fields". The new laws in `S/🏗️initialization/🔁️replay/🧪️tests/🔬️unit` cover it but have not run.

## Checked by reading

- Causal graph: key index, fixed slots, applied log, birth and release accounting against `causal-backing` laws, slot
  fixture turn bound, original seeds, DAG observation, gesture release and waiting queries, capacity.
- `TransactionRef` member identities and every synthesized-identity site (transition fold, spr history fold, digest, seed,
  commit metadata, preview).
- Ledger, replay (effective folds, owned-state operations, cancel, derived operation), report replay and history preview,
  config hydration (bounds, retirement, new Cargo edge), initialization replay/runtime/native, conflict crate, spr facade.
- Removed items (`ReplayMode`, `original_ingress`, `quarantined`, `ConflictResolution`, `fold_forward`, `excluded`): no user
  left in the stage; live users are all in staged files.

Run: `.venv/bin/python -I -B` on the ledger digest oracle and the causal capacity oracle, both ok. `rustfmt` could not start
from the stage (no default toolchain there); my one Rust edit is inside a string literal.

## Not read

Bundle, atomic ingest, live engine, store components, sync, db, io, plugins, hub, shells, TypeScript beyond the replication
outcome table, the bin-03/bin-04 and `🧪️atomic-gesture`/`replica-convergence` test bodies, and the registration of the new
test modules.

## Compile first

1. `semio-framework-replication-edit`, `-mutation`, `-conflict`, `-causal`, `-history` (transition), then the facade.
2. `semio-os-spr`, `semio-os-store-ledger`.
3. `semio-os-store-replay-operation`, `-replay`.
4. `semio-os-store-initialization-runtime`, `-config`, `-engine-derived`, `-initialization-replay`, `-document`.
5. Tests: causal unit, `semio-os-store-sync-tests-2`, `os-store-tests-05`, `os-store-tests-03`.

## Second round: built in stage `G` (laws first, nothing compiled, for the checking reviewer)

`C` = `🧰️framework/🔨️modules/📡️replication/🔗️causal`. This round replaces the first four rows of "Doubts" above and the
"`MutationDag::clone`" note.

| Task | Built | Law |
|---|---|---|
| Accepting costs the change | `MutationDagJournal`: `journal()`, `insert_journaled`, `rollback` (returns the inserted envelopes), `undrained_envelopes`. Both ingest paths insert in place; `refuse_insertion` rolls back, `commit_insertion` drains. No copy of the graph. The atomic path rolls back after preparing, so the store is untouched until commit; commit inserts again and refuses if the released set changed | `accepting_an_envelope_costs_the_change_whatever_the_history` (same requested bytes and one row written behind 65 and 100 001), `a_rolled_back_insertion_leaves_the_dag_as_it_was` |
| Keyed index | `std::hash::RandomState` once per process. Buckets are never persisted, compared or iterated | `a_peer_cannot_choose_identities_that_chain_the_key_index` |
| `forget_applied` | a removed row stays vacant, trailing vacancies are dropped; `len` counts rows. No row moves, order is kept. DAG observation steps one row per turn, vacant ones included | `forgetting_costs_the_forgotten_rows_whatever_lies_behind_them` |
| Waiting against blocked | `waiting_gestures()` lists only gestures with missing members; `blocked_gestures()` -> `BlockedGesture { gesture, actor, operations }` | `a_held_gesture_is_either_waiting_for_members_or_blocked_on_a_dependency` |
| `replay-retirement` `cases` | corpus corrected. It was already stale before this stage (`replay_mutations` answers `Rejected` and folds the remaining operations): refusals `mutation-apply` -> `rejected`; `applied` 0->2 (failing diff first), 1->2 (rejected error), and 2->0 for an encode failure at the last operation, because the stage's `admit_sync` encodes the whole gesture first | the law itself (docstring updated) |

Removed: `refuse_with_candidate_dag`, `replace_causal_dag_retained`, the then unused `ArtifactStoreMutationDagRetirement`
imports of the bundle and store-components crates (newly staged: that crate root, the replay-retirement test). Corpus
`causal-capacity` gained `accepted`, `forgotten`, `collisions`, `rolledBack`, `held`; its oracle models release, rollback
results and the waiting/blocked split.

Run: the oracle (ok); `rustfmt` parse on stdin of the 14 edited Rust files (all ok). Types and borrows are from reading.

### For part C / reviewer 4: the blocked state

`blocked_gestures()` is not wired to the store query or `HistoryPatch`; `waiting_gestures_revision()` already changes for
it. A blocked gesture must not say "incomplete" or count parts, and needs no 15 s escalation. Suggested notice after the
same 500 ms, one per gesture:

- en: "A change from {name} is waiting for an earlier change."
- de: "Eine Änderung von {name} wartet auf eine frühere Änderung."

Until it is wired, a blocked gesture shows nothing.

### Open

- `rollback` expects the pending set to be changed only through its journal (it asserts). Transition replay between insert
  and commit seeds only locally authored identities, which are never pending.
- A failed retirement reservation inside `insert_events` or the atomic prepare returns without rolling back.
- Vacant rows are reclaimed only at the end of the log or at close.
- On `wasm32-unknown-unknown`, `std` has, as far as I know, no entropy source for `RandomState`; not verified.
