# Result BKR (12/11 20:38-20:55): replica engine compile blocker, durable checkpoint fallback

## Done
- Re-checked first: PRF's checkpoint durability had already landed (TS `💾️state/🟦️.ts` keep option, `🔁️replica/🟦️.ts` replayPrevious/loadLocal/recovered, `💾️state/📸️checkpoint/🦀️.rs` write_checkpoint_kept, `⚙️engine/💽️persist/🦀️.rs` load_state with a real `Loaded.recovered`, engine checkpoint_good/refresh_previous/published_by_others). Kept as is.
- The only missing piece: `semio_framework_replica_book::load::replay_previous` (the compile blocker). Added in `📇️book/📥️load/🦀️.rs`, twin of TS `replayPrevious` (state.wal.prev at generation G, then state.wal at G or G+1; other generation ignored; nothing after a torn log; corrupt log is an error).

## Verified by running
- `repo cargo check -p semio-framework-repo-cli -p ...-replica-engine -p ...-replica-daemon -p ...-replica-tiers`: Finished, exit 0 (install closure compiles).
- Engine lib: `a_corrupt_newest_checkpoint_resumes_from_the_previous_one_and_never_loses_the_state` and `puts_after_the_retirement_of_their_origin_...` pass.
- Book 7/7, daemon 30/30. Engine full lib 57/58 at that run.
- TS state suite 11/12: the 4 checkpoint tests pass; the remaining failure is the timing assertion "checkpoint of 272 000 entries loads in well under a second" (1549 ms vs 900 ms) under host load 10 with 11 running jobs, not a logic failure.

## Not done / open
- Engine failure `a_kept_local_pack_absorbs_the_queued_loose_objects...` (absorb_queued_loose returned 0, expected 4; `🌿️stage` loose witness) is not checkpoint related (coordinator: older-copy/loose lane).
- Rust state-crate keep test and the load-timing test rerun were still in flight at write time.

INSTALL REQUEST (BKR): native replica engine/daemon install; the closure compiles now.
