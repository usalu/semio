# APL: why g1-m06 applies 40 to 150 paths a minute (13 Dec 2026, 18:2x to 19:0x)

## Evidence (no pacing policy, no fsync, no warden)
- attest.json of g1-m06 sampled 18:26 to 18:29 every 40 s: queue.incoming 247388 -> 247261 (about 45 a minute now, 143 a minute 18:06 to 18:28), files 760005 -> 760001 (no growth: the queue drains by decisions, not by new files), 1 unappliable pack "verifying".
- activity.json (written by the duties thread every 5 s) of m06, 18:31 to 18:34: one loop turn is 1 s of `step` (follow slice 0.5 s + walk 0.25 s of a retired replica) plus, every second turn, `fleet` 6.5 to 7.3 s and every 140 s `persist` 7.3 s on the loop thread. `done` rose by 5 to 15 per 12 s. beat: 1858 turns in 2939 s.
- No deliberate pacing exists on the apply: followSliceMilliseconds 500 is the only bound, staging (16 workers, batched flush) already parallelises blob copies and fsync, warden levels are read only by build admission. The loose drain (1500/min) is a different path and is not involved.

## Root causes (measured, engine tests in debug build, ratio to release about 8)
1. The attestation round runs on the loop thread (`Fleet::tick`) every 5 s and calls `manifest_rows()`; its cache key is (folded events, manifest length), and a worker in a busy fleet folds events every turn, so it recomputed the table of 353k live rows each time. Per row `shared()` normalised the path to NFC twice (`refuse_path`, `local_only_path`); all paths here are emoji paths, so the table-driven NFC (decompose, sort, compose, HashMap lookups) ran for every part of every path: 158 microseconds a row in debug, 63 s for 350k rows (about 7 s in release: exactly the 6.5 to 7.3 s `fleet` lap). Reproduced: `apl_measure_manifest_rows_cost` 63.1 s, `local_only` 74 us, `refuse_path` 97 us, `ignores` 5 us per path.
2. The follow turn spends its slice before the apply: with a 250k queue the register repair counted the whole queue (`open_queue()`, 150 to 550 ms debug) every turn of a receive-only replica, and `absorb_queued_loose` ran for half the slice (250 ms) whatever it settled (m06: examined 18000, settled 0). The apply loop stops after the first path once `turn.elapsed() >= slice`, so m06 applied 1 to 5 paths a turn. Reproduced with 250k queued loose objects: 8 turns applied 1, 1, 1, 8, 1, 17, 49, 1.
3. Secondary: the attestation round had no duty bound, unlike persist/walk/tiers.

## Fixes (product, Rust; the TS twin has its own engine and was not touched)
- Boundary `normalize`: a bit set of code points that normalization may touch (`MOVABLE`, built from the checked-in tables); `nfc` returns a text without such a code point unchanged and new `is_nfc` answers without allocating. `policy`: `refuse_path`/`refuse_leaf` use `is_nfc`, `plain_name` borrows. Same output (vector test of 1000+ ICU cases, every scalar value, new test).
- Engine proof: `manifest_rows` remembers the shared verdict per path per ignore digest (`Replica.verdicts`; rows below `.git/objects/` and the index realm never reach `shared`), so a fold costs a pass over the table. Debug 120k rows: 3.8 s first, 0.35 s after a fold.
- Engine follow: `absorb_queued_loose` budget slice/8 (was slice/2); the apply of a turn always gets half the slice (`applying`), however much the steps before it spent; `has_open_queue()` (first open path) replaces counting the queue in `repair_register_gap` and `rebaseline_caught_up`.
- Daemon: `attest_gap_of(cost)`: the round of the loop thread waits at least `attestMilliseconds`, long enough to take at most `attestDutyPercent` (20) of the turns, never beyond `attestMaximumMilliseconds` (20 s, below the 30 s snapshot stale age); schema Pace gets both names.
- Debug turn table after the change (250k queue, 8 turns): repair-register 0 ms (was 150 to 550), absorb 62 ms (was 250), apply 436 ms and 37 to 65 paths a turn (was 1).

## Tests (all pin a throughput property)
- boundary: `a_text_is_nfc_exactly_when_normalizing_it_changes_nothing_and_judging_a_large_manifest_of_emoji_paths_stays_linear` (100k emoji paths through `shared` under 4 s; was 16 s); 17/0.
- engine scenarios: `the_rows_and_digest_of_a_large_manifest_after_a_fold_cost_a_pass_over_the_table_not_a_judgement_of_every_row` (second pass 4x faster than the first); `a_follow_turn_behind_a_queue_of_a_hundred_thousand_paths_applies_a_batch_and_not_one_path` (at least 24 applied in 4 turns, was 4); whole suite 131/0 (11 ignored, as before).
- daemon: `a_slow_attestation_round_waits_so_that_it_takes_a_fifth_of_the_turns_at_most_and_a_fast_one_keeps_the_pace`; whole `--lib` 41/43 in one long run: two load flakes (`a_mass_delete_pauses_until_the_operator_confirms`, `a_long_walk_of_a_retired_replica_leaves_follow_at_least_half_of_every_turn...` walk_turn 728 ms > 600 ms while other cargo runs competed), both green alone (64 s, 17 s).

## Expected effect on m06 (not measured, needs install and restart-replica)
The fleet lap drops from 7 s to about 0.1 s (and is duty-bounded to 20 %), the apply gets 250 ms a turn instead of about 50: from 3 to 5 paths to a few dozen to hundreds a turn (about 10 ms a path serial with NFS blobs; staging overlaps). Realistic: 10 to 30 times today's rate, hours instead of a day. If the NFS blob fetch per path then dominates, the next lever is `stageRows`/`stageWorkers` (already 1024/16).

## Not done
- Not installed, not measured on m06 (no release build timing; ratios are debug). TS replica twin (`🔁️replica/🟦️.ts`) not changed.
- The 7.3 s `save_state_in_background` snapshot copy on the loop thread every 140 s (5 % duty by design) is untouched.
- `queue_blobs`, `incoming`, `unappliable_report` still pass over the queue once per attestation round (about 0.1 s each in release), now at most every 25 s.
- Files: 🚧️boundary/🔤️normalize/🦀️.rs, 🛂️policy/🦀️.rs, 🧪️tests/🦀️.rs; 🔁️replica/⚙️engine/🦀️.rs, 🧾️proof/🦀️.rs, 🛬️follow/🦀️.rs, 🧪️tests/🦀️.rs; 🏃️daemon/🦀️.rs, 🧬️schema/🔣️.json, 🧪️tests/🦀️.rs.
