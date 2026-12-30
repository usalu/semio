# The failures of turn 2 (`turn2-sync.log`, 450 passed, 37 failed)

Sorted by cause from the log and the test sources. Nothing here was built or run.

| Group | Tests | Cause |
|---|---|---|
| A1 | 6 | `.git` is private (intended): the walk, boundary, apply order and deletion rules |
| A2 | 19 | `.git` is private (intended): tests of pack and loose-object handling |
| A3 | 5 | `.git` is private: the test uses a pack file to exercise something that may be generic (no room, chunked copy, verification in slices, a small file beside a big one) |
| B | 2 | Fault: a put over the own head without a recorded base is held by the unknown-base rule (`a_verified_row…`: 2 bases instead of 3; `a_kill_at_any…` "publish before 0 (blob)": edit v2 never goes out after the restart) |
| C | 1 | Test expects the old behaviour: patch `stale-base` keeps replaced content under `lost/` from one file on, also when a machine brings back its own earlier bytes over another machine's head |
| D | 1 | The record of an untracked kept file saved after the head says `stale-file`, expected `clash`. The bytes are kept and retrievable either way; the publish path now records before follow does (unknown base over another origin, `stale-base`) |
| E | 1 | New assertion of patch `history-one-rule` (its Rust side was never run): the round with only `importer.ts` published 1. The history set is asked with the replay budget (zero in the test) as waiting time and is read from `.cache/f/history-paths.txt` if the computation of the round before has written it: a race |
| F | 1 | Intended by patch `large-sets` (no release by age): the aged sets are committed like the others |
| G | 1 | Not counted among the 36: the canary probe test timed out after 60 s waiting for the seed to reach the peer |

## A1. `.git` is private (intended): the walk, boundary, apply order and deletion rules

Repair: Invert each to the new rule. `the_walk_publishes…` becomes the outgoing guard (the walk of a tree with `.git/HEAD`, `objects`, `refs` publishes only `a.txt`), the two boundary tests expect nothing below `.git`. `the_apply_class…`, `the_deletion_of_a_path…` and `a_vanished_register…`: drop the `.git` rows from the vectors, keep the rows about other paths. Incoming is already held by `events_of_another_machine_about_git_data_are_skipped_and_counted` (patch `git-private`). Retire nothing before both guards are red without the rule.

- `shared_combines_ignore_git_and_the_path_policy`
- `the_scanner_lists_shared_files_sorted_and_skips_ignored_trees_and_nested_repositories`
- `a_vanished_register_of_the_index_realm_is_never_deleted_and_the_heal_sweep_requeues_what_the_disk_lost`
- `the_apply_class_of_every_vector_and_a_bounded_follow_takes_source_before_refs_and_notes`
- `the_deletion_of_a_path_the_boundary_keeps_on_the_machine_is_never_published_even_when_the_manifest_holds_an_older_row_of_it`
- `the_walk_publishes_the_shared_git_paths_and_keeps_the_private_ones_and_never_publishes_an_object_delete`

## A2. `.git` is private (intended): tests of pack and loose-object handling

Repair: The mechanisms exist only for paths below `.git/objects` (packgate, loose, objectsum, engine-retire). They go with slice 2 (`slice-2-inventory.md`) together with their tests, after the two guards of A1 are in. Until then they stay red; do not rewrite them.

- `a_damaged_pack_of_the_right_length_is_replaced_without_a_merge_a_lost_copy_or_a_whole_file_read`
- `a_freshened_modification_time_without_a_content_change_publishes_nothing_and_reads_a_bounded_sample`
- `a_loose_git_object_the_register_already_holds_with_the_same_bytes_is_never_published_twice`
- `a_loose_object_that_a_kept_pack_holds_is_never_published_also_after_a_restart_took_its_live_head_and_a_new_object_goes_out`
- `a_loose_object_that_does_not_inflate_to_its_name_is_not_published_and_says_why`
- `a_loose_object_with_another_zlib_framing_of_its_head_is_never_published_as_an_edit`
- `a_loose_object_with_other_bytes_is_replaced_without_a_conflict_like_the_typescript_replica`
- `a_missing_pack_stays_in_front_of_the_loose_objects_across_turns_and_a_draining_replica_finishes_it_in_one_turn`
- `a_pack_that_does_not_end_with_the_checksum_of_its_index_is_not_published`
- `a_pack_the_fleet_does_not_hold_stays_on_its_machine_until_it_is_authorised`
- `a_pack_of_another_origin_is_never_retired_by_the_derived_rule`
- `a_replaced_own_pack_whose_objects_are_all_held_is_retired_after_a_restart_without_authorisation`
- `a_repaired_small_content_named_file_of_the_same_size_is_published_again`
- `a_replaced_own_pack_with_one_uncovered_object_is_not_retired_and_says_why`
- `a_replaced_own_pack_without_its_index_blob_is_not_retired_and_says_why`
- `a_replaced_pack_publishes_the_delete_of_all_its_files_even_after_a_restart`
- `a_zeroed_middle_of_a_large_pack_never_becomes_a_head_and_a_sealed_copy_of_the_same_size_is_published`
- `the_delete_of_a_replaced_pack_waits_until_the_replacing_pack_is_complete_here`
- `the_waiting_pack_order_vector_holds_for_the_rust_engine_only`

## A3. `.git` is private: the test uses a pack file to exercise something that may be generic (no room, chunked copy, verification in slices, a small file beside a big one)

Repair: Rewrite with a large plain file and run once. Still green: keep. Red: the mechanism is pack-only and joins A2. Reading did not settle which.

- `a_blob_without_room_is_skipped_with_no_room_and_every_other_path_goes_on`
- `a_pack_bigger_than_the_chunk_is_copied_in_bounded_chunks_and_resumes_after_a_restart`
- `a_present_file_of_the_right_length_is_verified_in_slices_that_count_as_progress`
- `a_small_file_goes_out_while_a_big_pack_is_still_being_checked_and_a_stop_publishes_nothing_until_the_next_start`
- `a_worker_without_room_reports_no_room_as_unappliable_and_is_not_in_sync`

## B. Fault: a put over the own head without a recorded base is held by the unknown-base rule (`a_verified_row…`: 2 bases instead of 3; `a_kill_at_any…` "publish before 0 (blob)": edit v2 never goes out after the restart)

Repair: One line in `🔄️engine-refresh/📮️publish/🦀️.rs`: `hold && (head origin == own || kept_row && base known)` publishes. In `a3eb3d/rework-to-rw.patch`. Certain for the verified row, likely for the kill test; not compiled.

- `a_kill_at_any_mutation_converges_to_the_same_tree_on_both_machines`
- `a_verified_row_publishes_its_base_and_an_unverified_row_publishes_the_head_as_its_base`

## C. Test expects the old behaviour: patch `stale-base` keeps replaced content under `lost/` from one file on, also when a machine brings back its own earlier bytes over another machine's head

Repair: `case_k_plain_burst_of_own_re_applies…`: expect three records under `lost/` and no finding, instead of nothing kept.

- `case_k_plain_burst_of_own_re_applies_goes_out_and_one_foreign_older_file_holds_the_whole_burst_end_to_end`

## D. The record of an untracked kept file saved after the head says `stale-file`, expected `clash`. The bytes are kept and retrievable either way; the publish path now records before follow does (unknown base over another origin, `stale-base`)

Repair: Keep `clash`: in the publish path record `clash` when there is no base and the file is newer than the head, `stale-file` otherwise. Read only, to be confirmed by a run.

- `case_i_an_untracked_kept_file_saved_after_the_head_is_held_with_exactly_one_retrievable_record_of_its_bytes`

## E. New assertion of patch `history-one-rule` (its Rust side was never run): the round with only `importer.ts` published 1. The history set is asked with the replay budget (zero in the test) as waiting time and is read from `.cache/f/history-paths.txt` if the computation of the round before has written it: a race

Repair: Likely a test fault: set `history_wait` to zero and remove `history-paths.txt` before that call, so the history is really missing. TypeScript waits a fixed time here and does not show it. Confirm by a run.

- `a_missing_history_holds_past_the_limit_and_an_overdue_file_is_found_once`

## F. Intended by patch `large-sets` (no release by age): the aged sets are committed like the others

Repair: In `⏱️set-backlog.json` set `committed: true` for `aged` and rewrite the sentence about release by age in the description (EN and DE); the TypeScript twin reads the same fixture.

- `a_backlog_of_change_sets_drains_in_bounded_turns_and_an_aged_set_is_released_without_a_commit`

## G. Not counted among the 36: the canary probe test timed out after 60 s waiting for the seed to reach the peer

Repair: Run it alone. The canary file itself is below `.git/objects` (`📡️tiers`, `CANARY`): check with slice 2 that the probe does not rely on it travelling.

- `the_canary_probe_decides_the_event_source_and_the_attestation_says_so_and_a_cold_edit_in_a_recent_directory_still_reaches_the_peer`

## Order

1. B (real fault, one line). 2. C, F, E, D (test or record). 3. A1, so that both guards of "no `.git` content goes out or comes in" exist and are red without the rule. 4. A3. 5. A2 with slice 2.

## Building a copy: the `engine-sets` compile error

Seen: `no method named export/restore found for struct Sets` although the copy's `🧳️engine-sets/🦀️.rs` has both.

Reading: the engine was compiled from the copy, `engine-sets` was not compiled at all. Its unit in the target folder came from an earlier build of another tree without the two methods (the same target folder had served several copies). Path crates have the same unit name in every copy, and the freshness check reads the files recorded at the earlier build, which had not changed. Removing `.fingerprint` did not help because the fingerprints are below the build folder (`$SEMIO_NATIVE_TARGET/b`).

Solution: one target folder per copy. After cloning the shared `native` folder, remove every `semio-framework-replica*` unit below `b/` of the clone before the first build (it was built from the live tree), then check that the log says `Compiling semio-framework-replica-engine-sets (<copy>…)`. Not yet proven by a build.

## Patches for the sorted groups (22 Dec, not compiled; parse check with rustfmt only)

Apply after the chain of `switch-on.md`, in this order. They were applied to a copy of today's tree on top of the chain.

| Patch | Content | Tests |
|---|---|---|
| `turn2-compile-fixes` | the compile errors found in turn 2 and the removal of the stage test of the daemon (`📮️.rs`, the stage is removed) | the build |
| `turn2-own-head` | B: a put over the own head publishes without a recorded base | 2 |
| `turn2-record-clash` | D: repair of the code, not of the test: a kept file saved after the head is recorded as `clash` | 1 |
| `turn2-history-race` | E: the test removes the history file and the waiting time before the round | 1 |
| `turn2-inverted` | A1: six cases turned to "nothing below `.git`" | 6 |
| `turn2-plain-file` | A3: four cases use a large plain file; the fifth is pack-only and moved to slice 2 | 4 |
| `turn2-outdated` | C and F: the two cases that expected the old behaviour | 2 |

Corrections to the sorting above: A3 holds four generic cases, not five. The TypeScript side does not read `⏱️set-backlog.json`; its second reader is the Python oracle. 16 tests get a patch, 20 wait for slice 2 (`slice-2-inventory.md`).
