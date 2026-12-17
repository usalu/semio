# durable lane report

Package: `os-store-durable-group-tests` (`semio-os-store-durable-group-tests`).
Start: 24 passed, 22 failed. End: 30 passed, 16 failed (see "Remaining failures").

## Root causes (all 22 original failures)

| # | Cause | Tests | Status |
|---|-------|-------|--------|
| A | Missing fixture: the binding fixture moved to `📦️prepared/🔗️binding/🧪️tests/🧫️fixtures/🔣️.json`; 6 `fixture_text!` sites still used the old path | 6 (`durable_pack_planning_*`, `durable_canonical_planning_*`, `durable_edit_wire_projection_*`, `durable_boxed_terminal_retirement_*`, the `binding_plans...` fixture read, `durable_map_three_store_assembly_cancellation_*`) | fixed |
| B | Stale harness: no original Work loan (`receive`, or a bare `NativeEncodeControl::new`) and no per-turn `admit_turn_capacity` | about 10 (`bound_three` users) plus the assembly drives | harness fixed, see C |
| C | Product binding ladder needs more than the fixture could give (see below) | 14 | open |
| D | Codec shape: `verify_fixed_three_edits::<DemoSnapshot, DemoMutation..>` on a `String`-forward decision (`forwards.0 expected an object, found String("parent:forward")`) | 1 | harness fixed; the test now reaches C (needs `bound_three`) |
| E | `observe_close_journal` used `receive` and swallowed the refusal with `.ok().flatten()`; `FakeJournalCommit` lacked `native_header_release` | 1 | fixed, passes |
| F | `assemblyDiagnosticTransfer` key read from the durable-group fixture but only present in the publication/group fixture (`left: Null, right: false`) | 2 | fixed |
| G | `receipt.fits(grant)` in `deferred_reprojection_tests` | 1 | product defect, not fixed |

## Fixes (single place each)

- Fixture path: `🔬️unit/🗺️map-assembly-and-decision-laws/🦀️.rs` (5 sites) and `🔬️unit/🧰️group-outcome-and-store-fixtures/🦀️.rs` (`close_demo_artifact_store`, now removed from the fixture because it delegates to `store.close_owned_unscheduled()`).
- Work loan and turn capacity, one helper each in `🔬️unit/🧰️group-outcome-and-store-fixtures/🦀️.rs`:
  - `receive_work_turn` (`receive_with_work` + `admit_turn_capacity`).
  - `advance_assembly` (replaces 4 inline `receive_with_work(... assembly.advance ...)` sites).
  - `bound_three` now drives `advance_binding_received` on one persistent `FixtureStoreReceiving`.
  - macros `advance_binding!` / `advance_binding_in!` in `🔬️unit/🦀️.rs` route through the receiver (no bare `NativeEncodeControl`).
- Shared prelude fixture `🧪️testing/🧭️prelude/🦀️.rs`:
  - `FixtureStoreReceiving` now owns one original Source dispatch and passes it to `decode` and to `FixtureStoreWork::source_turn` (before: `None`, which made any Work that stays pending across turns fail with `unresolved Work outside its resident receiving frame and Source`).
  - New `with_fixture_encode_work` to lend the fixture Work recipient to a standalone `NativeEncodeControl` (used by `durable_pack_planning_*`).
  - The `receive_with_work` panic now prints the call failure.
- Product (small, test-facing, no behaviour change): `durable-group/🛠️map-assembly-recovery-completion/🦀️.rs` gets `#[doc(hidden)] advance_binding_received` (authority pre-step at binding step 14 + `encoding_turn_once`), `durable-group/🦀️.rs` gets `pub(crate) encoding_turn_once` (preserves the typed operation error such as `InvalidFrontier`/`RecoveryPackTooLarge` that `encoding_turn` collapses into `Retirement`).
- Codec shape (D): `durable_group_journal_record_projects_edits...` now builds its record from the Store-bound decision (`bound_three(..).decision()`, typed `DemoMutation` forwards) instead of the frozen `String`-forward fixture decision. The language-agnostic fixture hashes stay untouched (they are still checked by `durable_owned_group_decision_matches_neutral_canonical_hash_and_bounds` on the `String` decision).
- `FakeJournalCommit` (`🔬️unit/📔️fake-journal-and-map-assembly-fixtures/🦀️.rs`): `native_header_release` added (framework now requires an explicit header lifecycle for terminal tickets); `observe_close_journal` uses `receive_with_work`.
- Fixture `assemblyDiagnosticTransfer` moved from `📬️publication/🤝️group/🧪️tests/🧫️fixtures/🔣️.json` (no reader) to `🗄️durable-group/🧪️tests/🧫️fixtures/🔣️.json` (its only reader).
- `🧪️tests/🧪️deferred-reprojection/🦀️.rs`: `settle` assertion now prints receipt and grant; the duplicated loop in the ring test is unchanged apart from that message.

## Remaining failures

C. (14 of the 16 remaining, includes D's test) `Store binds exactly three candidate owners: ... "binding authority retains its original receiving refusal"` (14 tests: all `bound_three` users, plus `..._uses_exact_gis_factories_...` and `..._uncertain_journal_...` which drive the real assembly and fail identically at `fake-journal...🦀️.rs:211`).
  - It is the product ladder, not the harness: the failure is raised inside `BindingAuthorityTurn::advance` (engine-stage `🧵️binding`) at binding step 14 (residue close); the first refusal is stored in the private `failure` field and only the sticky `refused` error surfaces. The same error appears through the production assembly path, so the fixture is not at fault. Next step for the owner of the binding/receiving refactor: expose the stored `failure` (or log it) and check the `selected_previous_authority` receive_effect quote against the fixture grant `copy_grant(EVENT_MAX)`.
  - Steps 0 to 13 now pass under the fixture (previous blockers: missing work loan, `unresolved Work outside its resident receiving frame and Source`, and `native retirement requires its original producer invocation` for step 14 without its authority pre-step).
- `durable_map_three_store_assembly_late_member_rejection_closes_prior_publications_before_owner_handoff`: product gap. A stale member admission now returns a sticky `Err("assembly Store admission retains its original receiving refusal")` from `advance`; nothing in the product constructs `DurableOwnedThreeStoreMapAssemblyFailureV1::Admission` any more (also true at HEAD), while the test expects a terminal assembly with `failure == Admission{role}`. Fix belongs in `admit_member_store!` (`🧱️map-assembly-open-and-recovery-steps`): on `Err(failure)` call `self.fail(Admission{role, reason})` and return progress instead of the sticky `Err`. Not done: that file is mid-refactor by another session.
- `durable_binding_plans_before_consumption_and_transfers_one_original_member_per_turn`: now passes steps 0 to 11, then fails in `retire_originals_step` with `prepared retirement requires its borrowed producer` (product: retirement of the prepared owners needs a borrowed producer the fixture receiving does not lend). Needs the same owner as C.
- `deferred_reprojection_tests::long_local_history_steps_...`: product defect, not a test defect. `maintenance_retirements_step_cold(grant)` with `physical_test_close_grant()` (copy 4096) returns a receipt of `copied_bytes: 4112` although the Store's own quote `maintenance_retirements_demands(4096)` is `copy_bytes: 4096`. The 16 extra bytes (a `Box<dyn ..>` header) are spent without being quoted or admitted by the grant. Not fixed: the quote/receipt accounting lives in the displaced-retirement queue (`ArtifactStoreDisplacedRetirements`) and a correct fix has to change either the quote or the receipt; the choice is for the owner of that queue.

## Verification
Logs: `🗑️generated/durable/run*.log` (delete when the ticket closes). Command: `LANE=durable bash native-tests.sh <log> 4000 --manifest-path <durable-group tests Cargo.toml>`.
