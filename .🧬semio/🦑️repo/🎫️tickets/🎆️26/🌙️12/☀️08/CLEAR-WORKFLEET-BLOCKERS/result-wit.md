# WIT result (15 Dec, ~01:30)

## Root cause
The half-done change (g1-m17, ~20:32) shipped only the consumer side (`📃️mounted/🦀️.rs`, `📥️emission/🦀️.rs`, one literal in the inline-interaction file). The producer side did not exist anywhere in the tree. Missing:
- `PublicationWitnessOutcome`, the witness page intents and sources, in the result-page crate.
- Lane `CommitWitness` and a re-export of the witness types in `semio-plugin-publication-mounted` (`provisional_witness` was an unmounted file).
- The fields `admission_generation` and `committed_witness` on `MountedTypedCommandFullOperation`.
- `acknowledge_result_page_inner`.
- `original_read_wake*` and `retain_composed_result`, which are defined nowhere in the repo and read by nothing.

## Done
- Actor: `TypedOperationResultLane::CommitWitness` = renderer tag 16. TS constants (`TYPED_OPERATION_LANE_COMMIT_WITNESS`, `..._LANE_MAX` 16), fixture lanes list and its schema (17 lanes, invalid tags 17 and 255) updated together.
- Result-page wire: `📃️wire/🧾️witness` mounted as `witness`. `PublicationWire::{WitnessFragment,WitnessTerminal}` delegate to it. Fixed `contiguous_at` to go through `retained_bytes()`.
- Pending: `PublicationWitnessOutcome{Complete,Cancelled,Fault}` with `text()`. Intents `WitnessFragment` and `WitnessTerminal`. Sources of the same names. Lane mapping to `CommitWitness`. `wire()` binds each intent to its source and refuses a mismatched outcome text.
- publication-mounted: depends on `semio-plugin-commit-witness`. Mounts `provisional_witness`. Re-exports `WitnessNextPage`, `WitnessPageToken` and `WitnessTerminalOutcome`. A `[[test]] provisional-witness` for the existing witness tests.
- Operation struct: fields `admission_generation` (immutable birth generation; `operation.generation` is rewritten on artifact publish) and `committed_witness`.
- ACK: `acknowledge_result_page` is split into the public one and `pub(crate) acknowledge_result_page_inner`. The public one refuses a CommitWitness page unless it is the unavailable terminal; only a settled delivery receipt may ack a committed witness page. The ack of the unavailable terminal clears the demand and promotes `deferred_terminal` to the plan.
- Retirement: `committed_witness` is wired into `terminal_is_empty`, `retirement_blocker`, `retirement_demands` and `retirement_step`.
- Dropped as dead and undefined: `original_read_wake`, `original_read_wake_retirement` and `retain_composed_result` (emission, inline-interaction literal).
- Struct literals updated (`admission_generation` and `committed_witness: None`): emission x2, instance typed-command, inline-interaction, frontier, and 5 test files under `🧪️tests`.
- Tests added: the wire test `committed_witness_pages_match_the_browser_receiver_contract_and_an_independent_json_parser` (exact browser-contract strings plus a serde_json oracle), and two mounted tests (`unavailable_witness_is_owed...` truth table, witness demand at birth).

## Verified by
- `repo cargo ... check -p semio-plugin-retained-command-operation --tests`: 70 errors at the start, 1 after the first fix round (contiguous_at), 0 at the end (rc 0).
- `check --keep-going --tests` for semio-plugin-actor-host, -operation, -window-config-replace and -publication-mounted: rc 0.
- `semio-framework-actor` `check --tests`: rc 0. The earlier "95 errors" were not missing dev-dependencies: its Cargo.toml already has them. The crate is not a member of the root workspace (`-p` together with other crates in the root workspace fails), so no Cargo.toml change was needed.
- Tests (root workspace, `test --no-fail-fast`): actor-host 38/0, operation 11/0, retained-command-operation 11/0 + mounted-ui-copy 2/0, publication-mounted provisional-witness 2/0, window-config-replace 0 tests.

## Not done
- publication-mounted lib: 2 failures, `mounted_group_receipt_command_pages_keep_live_prefixes_and_exact_original_inverse_owners` (bytes encoded as base64 text instead of a number array) and `mounted_member_receipt_refuses_missing_original_metadata_before_acknowledgment` (allocation 64 vs 0). They are in the receipt code, not in the witness path I touched. I did not check them against a baseline.
- `semio-framework-actor` tests (own workspace, `--manifest-path`): 4 runtime failures, `operation_diagnostics_original_pages_preserve_ack_custody_and_physical_receipts` and 3 in `original-owned-async-turn` (native decode source / loan cancellation). Not from the lane change; owner (diagnostics, job) please.
- `semio-plugin-result-page` test target `pending-original-page` does not compile (24 errors): `admit_original_construction` in the job crate now takes 6 arguments (admission, work), the test calls it with 4. This is job-API drift by another lane. Witness intents are therefore not covered by a pending-page test.
- The wire test for witness pages was started in the result-page workspace; its result is not confirmed here (see the coordination line). The TS lane-fixture test (`typed-operation-page/🟦️.ts`) was not run (bun does not collect it directly; needs `repo test-file`).
- Nothing yet populates `committed_witness` from the group commit: no producer exists in the group crates. The field and its retirement are in place; the hand-over is the group lane's.
- No git operation was run. If g1-m17's real versions of these files arrive later they will overwrite parts of this (last writer wins); compare against `mounted/🦀️.rs` before accepting.

## Round 2

### Done
- Wire: `borrowed-publication-wire` target 4/4 pass, including the new `committed_witness_pages_match_the_browser_receiver_contract_and_an_independent_json_parser` (exact browser strings plus a serde_json oracle).
- `pending-original-page` test rewritten for the 6-argument `admit_original_construction` (helpers `stock`, `construct`, `receive`) and gained the witness pending-intent test. Written, not yet compiled.
- Group-commit producer: `MountedPrivateChildGroup` owns `witness` and `witness_cursor`. The child-group phase machine captures one (document, actor, mutation id) row per final mutation, prepares the witness with `admission_generation`, refuses commit until it is ready, runs `commit_step` after `group.commit`, and hands the box to `mounted.committed_witness`. Retirement, close and `terminal_is_empty` cover it. `MountedGroupMemberReceipts` gained `final_mutation_count` and `final_mutation_id`. A commit with no mutations carries no witness. Written, not yet compiled.
- New test `group_commit_records_every_mutation_in_order_and_publishes_only_after_commit` with fixture rows and an independent sha256. Written, not yet compiled.
- Triage of the 2 receipt reds and 4 actor reds posted in `coordination.md` (owners CRT/RTC and the job-API lane).

### Verified-by
- `borrowed-publication-wire` 4/4.

### Not-done
- Compile and run of the producer, `provisional-witness` and `pending-original-page`: queued in `wit-after-landed.sh` until FLY83 posts LANDED (quiet window). Results will go to `🗑️generated/wit/check7.txt`, `test8.txt` and `test9.txt`.
- The 6 reds above are not fixed by WIT.
