# BLB2: stranded folded heads (m08, m14, m17)

## Done

1. **Re-judge (both twins, one shared fixture).**
   - Verdict `rejudge_verdict` / `rejudgeVerdictV1` in `shared-worktree/🎣️tiers` (schema `rejudgeVerdicts`, 11 vectors, Rust + TS + Python oracle).
     Keep if the head blob is present; wait until 10 min have passed; adopt the newest candidate that has a blob and is newer than the head; otherwise lost.
   - Rust: `replica/⚙️engine/🩹️rejudge/🦀️.rs` (`Strand`, `rejudge_step`). The candidates come from the newest snapshot rows (the 08:17 compaction retired the journal segments, so the newer entry lives only in the snapshot) plus the journals from the snapshot cursors on.
     The adopted entry enters through the normal fold: `Replica::fold` is split into verdict stages and `admit`, which re-judge calls.
   - TS: `rejudgeStrandedV1` in `replica/🟦️.ts`, `strand`/`abandonBlob` in `🛬️materialise`.
   - MDG's `manifestJudged` ledger needs no write. It records the newest dropped event per path and stops counting once a newer entry is the head, so adoption corrects it.
2. **Wants (Rust parity).** `tend_blobs` announces (`write_wants`) and answers other replicas' wants (`holders_of` + `repair_blob`). It is called from `follow_within`. Corrupt blobs are wanted too.
3. **Reclaim keeps attested queued blobs.** Attestation `queue.blobs` (optional, at most 4096 sha256) is written by the Rust and TS attesters (daemon snapshot `queue_blobs`). Compaction reclaim (`attested_blobs` / `attestedBlobsV1`, Rust and TS, also `fleetCompactV1`) keeps the blobs named by every fresh attestation (staleness limit from the compaction settings).

## Which verdict kept the older head

Not proven path by path: the workers' manifests are not readable from here. The likely verdict is the retired-origin refusal (`retired_put_verdict`).
- The server folded the newer m11 put before the retirement record was known and made it head.
- Workers fold it later, with the record known, and drop the later put of a retired origin on a path that already has a head. They keep the older m02 put.
- The server's reclaim judges by its own fold, so it freed the m02 blob that the workers still named.

The verdict is intended behaviour and I did not change it. The defects were the missing re-judge, the missing Rust wants, and reclaim ignoring what workers still hold.

## Verified by

- Engine scenarios `--test scenarios`: 128 passed, 0 failed, including `a_head_whose_blob_nobody_supplies_is_wanted_and_judged_again_against_the_newest_entry_with_a_blob` and `a_holder_of_the_applied_file_answers_the_wants_of_another_replica_with_the_blob` (shared fixture `🩹️rejudge.json`).
- TS `🧪️tests/🩹️rejudge.ts` (same fixture): 5/0. `🫗️tend-blobs.ts` 1/0, `🚷️retired-puts.ts` 3/0.
- Tiers TS 273/0; attest TS 179/0 (new closed `queue.blobs` test).
- Rust: attest 17/0 (new queue-blobs test); compaction new test `a_blob_that_a_fresh_attestation_still_names_as_queued_survives_the_reclaim` ok (shared fixture `🧺️attested-blobs.json`, also in TS, 18 of 19 TS tests pass); tiers Rust 24/0 (incl. the shared re-judge vectors); daemon `--lib` 42/0; check of engine and daemon `--tests` clean.

## Not done / open

- Compaction Rust test `a_live_holder_that_is_far_behind_is_ignored_as_behind_...` fails (retirement planning, capability-dependent) and TS compaction test "closed shapes ... committed topology carries the defaults" fails (`automatic` true in the committed topology). Both are outside this change; I did not touch the retirement plan or the topology.
- The TS product code was written before its first test run (not red-first).
- m08, m14, m17 need the new daemon installed plus `restart-replica` before any of this reaches them.
- `typecheck` over the touched TS files showed only the errors in the fleet-status test (not mine) and one tiers test cast, which I fixed; not re-run since.
