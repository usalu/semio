# retained2d-3 report

## Result: partial. The generic list plan is built and cross-checked; the funded executor, the target-region fragment and the kind-compatibility lift are NOT built.

The coordinator redirected the lane mid-run to a generic keyed-list apply in the framework. Reading the framework contract (`RetainedDiffApply`, `Flight`/`retained_routed!`, `RetainedFieldPreparation`, `RetainedCloneClose`, `PagedListEditCursor`) showed the executor is a multi-turn state machine (about 15 phases, three reply-routed child protocols, funded row clone, funded retirement of displaced rows, cancellation recovery at every phase). It was not finished, and no half-funded version was left behind. What was built is the part that decides correctness and is independent of the funding protocol.

## Built

1. Framework module `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🗺️list-plan/🦀️.rs`, exported from `🧳️retained/🦀️.rs` (`RetainedListEdits`, `RetainedListPlan`, `RetainedListTake`, `RetainedListPlace`, `RetainedListRefusal`).
   - Allocation-free: borrows the delta coordinates through the `RetainedListEdits` trait; the plan struct is two words.
   - `validate()` rejects exactly what the cold `Parts::commit_onto` rejects (index missing, removed or moved twice, removed and moved, insert past end, doubly taken slot).
   - `final_index(base)` is the index of a surviving base row after the whole delta, so modifications need no second keyed scan.
   - `next_take` (highest base index first, removed and relocated rows) and `next_place` (lowest final index first, inserted and carried rows) give the exact in-place schedule: take phase, then place phase. Shifting never invalidates a pending coordinate.
   - Key-type independent: covers `Vec<R>` and `PagedList<R, MAX>` and single or pair keys.
2. Framework tests, separate `[[test]] list-plan` of the retained crate (`🗺️list-plan/🧪️tests/🦀️.rs`, frozen `🧫️fixtures/🔣️.json`): 3 pass.
   - Plan equals an independent slot oracle over every delta with base length 0..3 (over 100k deltas: removals, relocations, insertions, refusals), replayed on a `Vec` and on a `PagedList` row, with `final_index` checked per row.
   - 11 frozen cases, no-allocation scan check.
   - Note: the existing `--lib` test target of the retained crate does not compile (12 errors in other files: `RetainedFieldPreparation`, `NativeDecodeConstructionRecipient`, `Severity` imports). Not touched, not mine.
3. 2D glue in `S2/🧬️schema/🔺️diff/🧳️retained/🦀️.rs`: `RetainedListEdits` implemented for all five generated deltas (Handles, Nodes, Edges, TargetRegions, KindCompatibility).
4. 2D cross-check in the existing test crate `S2/🧬️schema/🔺️diff/🧪️tests/🧬️retained/`: new test `the_list_plan_over_the_generated_deltas_equals_the_cold_apply_and_the_json_oracle_for_regions_and_kind_compatibility`, frozen cases `🧫️fixtures/📋️lists.json`; each case is checked against cold `apply_diff_cold` (TargetRegions and KindCompatibility with its pair key) and the serde_json oracle. `Cargo.toml` and `◻️2d/Cargo.lock` gained the `replication` dev-dependency.

## Results
- Framework `list-plan` test: 3 passed.
- 2D test crate `retained-diff`: 6 passed (5 earlier plus the new one).
- 2D unit lib, `apply_sharing` 2D and 5D: see the end of this file.

## Not done (and why it is not faked)
- No `RetainedDiffFragment` for `Puzzle2dTargetRegionsDelta` or `Puzzle2dKindCompatibilityDelta`; the `kind_compatibility` refusal in `Puzzle2dMetaApply` is still in place.
- No exact-grant-per-turn or cancel-at-every-turn tests for lists (they need the executor).
- Nothing mounted; cold path intact.

## Exact next step (nodes and edges)
Node A: generic executor `RetainedKeyedListApply<L,R,Q,K>` in `🧳️retained/🔑️keyed-list/` driving `RetainedListPlan`.
- A1 key compare turn: compare a delta id with `rows[at]` through a `KeyCompare` trait (impl for `String`; in 2D for `PagedUtf8` via `Puzzle2dIdentifierComparison`, and for the pair key as two compares). Edges: plan.validate -> A1 per removed/moved entry; modified ids resolved by one funded scan of the base list, then `plan.final_index` (no second scan). A modification of a row inserted in the same delta is the one case the cold path handles that the executor should refuse.
- A2 list edit trait `RetainedEditableList<R>`: `PagedList` over `PagedListEditCursor::{insert,remove}` with `step_demand`/`step`, `Vec` as a single quoted memmove step (quote `capacity_bytes` through `reserve_exact(1)`).
- A3 row custody: inserted row cloned from the diff with `RetainedFieldPreparation<R>` (route per `set-field`), carried rows held in a funded capacity-quoted `Vec` indexed by the relocation index, removed rows retired in `close_reply` with `RetainedCloneClose::begin_granted` (pattern: drawing `🔺️diff/🧳️retained`).
- A4 modifications: per modification a child `RetainedDiffApply<R, Patch>` (use `retained_row_patch!` as the meta fragment does) over refs projected to the row, committed on `get_mut_source_step`.
- Edges: validate -> take phase (A1, A2, A3 take) -> place phase (A3 clone, A2 insert) -> modify phase (A4) -> close ladder (A3 retire). Preflight covers validate, A1 and staging; commit covers the take, place and modify phases.
Node B: instantiate for TargetRegions (patch `retained_row_patch!` over the label) and KindCompatibility (scalar patch only), then lift the refusal in `Puzzle2dMetaApply` by running the KindCompatibility child on `meta.kind_compatibility` projections.
Node C: framework tests of A on a `Vec` row and a `PagedList` row (exact grants per turn, denied grants, cancel at each phase), then the 2D cases. Node D (after B): mount as design step 5.

Generated logs: `T/🗑️generated/retained2d-3/` (delete at ticket close).

## Gate results (end of run)
- Framework `list-plan`: 3 passed. 2D test crate `retained-diff`: 6 passed.
- 2D unit lib (`-p semio-s-artifact-puzzle-2d-unit-tests --lib`): 119 passed, 1 failed, the known `original_node_emission_publishes_and_undoes_with_exact_receipts` only.
- `-p semio-s-artifact-puzzle-2d-v1 --lib apply_sharing`: 2 passed (`share2d-b.log`; the first run hit the transient clonecost break).
- `-p semio-s-artifact-puzzle-5d-v1 --lib apply_sharing`: first run failed on the stale `schema::diff` import (fixed by the coordinator); the rerun `share5d-b.log` was SIGTERMed once (exit 143) and retried by the script; see the lead for the final count if it was not in the log when this lane ended.
