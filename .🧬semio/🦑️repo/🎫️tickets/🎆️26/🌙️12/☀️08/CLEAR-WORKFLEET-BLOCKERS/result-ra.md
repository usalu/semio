# Lane RA: replica apply on the workers (06:05-06:40, 12/10)

## Measurement (store `/Users/Shared/semio-store/v1/origins/<id>/attest.json`, `phase.json`, `retired.json`)
No worker is "slow": the queues are frozen or fed faster than a turn drains.

| worker | queue 06:05 -> 06:28 | cause |
| --- | --- | --- |
| m12 196602, m08 69208, m11 47032 | unchanged, cursors unchanged for 90 s and 20 min, `sync:true`, `latency.samples.apply` 0, no `phase.json` | daemon on old code (no phase record, no `snapshot-resume`, no restart directive): follow does not advance. Worktree code is half applied (m12 pending: `Export named 'echoHeld' not found`), it runs the snapshot fallback. Cannot be restarted from here: old code ignores `restart.json`. |
| m15 65183, m02 352k->356k, m18 | frozen, `sync:false` | retired by `g1-server` (PL lane, "stale-republish ... paused until the cause is fixed"), so apply is off by design; m18 also carries the store-guard latch. Un-retire is a coordinator decision (old code would write stale content again). |
| m16 130k->158k | grows | ingests to head, applies once per publish turn; turn is in `publish:outbound` waiting on the store (10 s deadline, "Store call refused"). |
| m10 3.5k -> 704k | grows | restarted by RB onto new code, jumped to the snapshot (704k paths to apply), only 3 turns in 20 min (each turn 5-7 min in publish phases under load 76); apply runs ONCE at the start of a turn (4000 paths, 15 s budget). |

Root cause on live code: apply and ingest are one bounded round per publish turn (`followOnceV1`: ingest <= 500 ms, one `applyQueue` of at most `APPLY_TAKE_V1` = 4000 paths). When a turn takes minutes (store latch, host load) the drain rate is ~4000 per turn against an inflow of 120-180k loose-object events per hour. The queue is already per path (superseded writes coalesce), so coalescing is not the lever; rounds per turn are.

## Done
1. Drain loop (TS `🔁️replica/🟦️.ts`, `followOnceV1`): ingest+apply repeat within one follow turn while the last round progressed, events are unread or the last apply took its full take (`saturated`), no local work waits (`holdInboundForPublishV1`), and `Drain.budgetMilliseconds` (45 s, schema `🧬️schema/🔣️.json`) is not spent. Pure rule `followDrainDueV1`. 4000 paths/round at ~270/s means 150k paths in ~10 min of turns instead of hours. Blocked/cooling paths never spin (not saturated => one round per follow, which keeps `🏁️race.ts` retry cohorts exact).
2. Rust twin rule `follow_drain_due` + `FOLLOW_DRAIN_BUDGET_MILLISECONDS` (`⚙️engine/🔏️rules/🦀️.rs`); the Rust `follow_once` already drains its whole queue per call.
3. Typed fault (TS only, readiness loop has no Rust twin): `readyReplicaStallV1` in `🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts`; a replica with a backlog whose queue and cursors did not change for `replicaStallMilliseconds` (15 min) turns the wait into refusal code `replica-stalled` (en/de text, schema enum, Policy) and the worker record `fault`, so `repo fleet status` shows "first error: Replica stalled: N fleet events are queued and none was applied for M min ...". Parked/retired replicas (`sync:false`) still do not wait (unchanged).
4. Tests: shared fixture `🧪️tests/🧫️fixtures/🌊️drain.json` (8 cases) used by TS `🧪️tests/🌊️drain.ts` and Rust `the_follow_drain_rule_decides_every_shared_case_like_the_typescript_replica`; integration: one follow turn applies 4500 paths (> take), a pending local hold ends it after one round. Ready: two new tests in `🧪️tests/🟦️.ts` (decision/fault, watchdog clock).

## Verified by running
- `🌊️drain.ts` 3/3; `🏁️race.ts` 52/52 (coordinator's retry-cohort failure was my first drain version running a second round; fixed by the `saturated` gate, not by loosening the test).
- Rust engine rule test 1/1 (first run); ready tests and full engine lib: see addendum below.

## Not done / needs others
- Live drain of m12/m08/m11: they run old daemons that cannot adopt anything by themselves. Needs the SV supervisor directive (NOT applied in the tree yet: only `🛟️supervisor/🧪️tests/🛰️directed.ts` exists) or one manual restart per machine; after restart onto this code the 45 s drain applies. m10/m16 (new code) pick this up at their next code adoption (attester waits at most 5 min for `busy`).
- m02/m15/m18 stay parked until the coordinator un-retires them after they run new code.
- A worktree edit of `🔁️replica/🟦️.ts` was reverted once by a concurrent writer (re-applied, verified).

## Addendum
- Ready tests (`🚦️ready/🧪️tests/🟦️.ts`) 71/71 after adding `replica-stalled` to the schema enum (first run failed on the enum/text parity test, fixed).
- Rust engine lib run (full, in progress at write time) showed `module_hold::tests::*` (2) and `a_file_that_does_not_parse_is_held...` FAILED: module-hold (peer area), not touched by RA; my drain rule test passes.

## Addendum 2 (07:30): state that claims content the disk does not hold (coordinator request after SW)
**Where it advances ahead of the disk.** Not the snapshot jump: `adoptSnapshot` only writes the `manifest` register and enqueues, never `files`. All `files` writes in `🛬️materialise/🟦️.ts` come after a verified write (`copyVerified` + rename, `same` hash check) except `keepNewer` (TS) / `keep_local` (Rust): when the disk differs from the record (`differs`), the disk is taken for a *local edit*, the inbound entry is recorded as held (`setFile(entry, mtime 0)`) and the disk bytes are republished on top of it. With a half-applied tree (clone content, earlier replica apply, 180k-430k queued paths) the disk is an older copy, not an edit: the record then claims the newest content while the disk holds the old one, and the next publish emits the old bytes with `base` = newest. That is exactly SW's 189 puts (the existing stale and echo-revert rules exempt `base == predecessor`). `replayOwnTail`, `settle` and the publisher write `files` for own/stage events and only with mtime 0 (rehash), so they are not the leak.

**Fix (write-then-record).** The record is no longer moved to the inbound entry over an older copy: `olderCopyV1(entry, here, now)` (TS, `🛬️materialise/🟦️.ts`) / `is_older_copy` (Rust, `⚙️engine/🛬️follow/🦀️.rs`) = disk file whose mtime lies more than `StaleBasePolicy.slackSeconds` before the inbound entry's HLC time (same rule and policy as SW's publisher guard, 30-day horizon against synthetic times). Then the stale bytes go to `lost/` (`keepLost`), `lose` is cleared and the entry is written through the normal verified path (`copyVerified`, hash-checked) and recorded only after that. Applied to puts and deletes (TS), puts (Rust). Fresh local edits are unchanged.

**Tests.** Shared fixture `🧪️tests/🧫️fixtures/🧓️older-copy.json` (older copy replaced and never published back; fresh edit kept and published). TS `🧪️tests/🧓️older-copy.ts` 2/2 (asserts no `kept/local-edit` event for the older copy, one for the fresh edit). Regression: race 52/52, echo-revert 2/2, replica `🟦️.ts` 81/81, drain 3/3.

**Rust: written, NOT compiled/run.** `cargo test -p semio-framework-replica-engine` does not compile at 07:2x because `⚙️engine/🧪️tests/🦀️.rs:613` (SW's stale-base test) uses `Report.stale` and the engine `🦀️.rs` no longer holds SW's publisher edit (`grep stale_base_is_stale ⚙️engine/🦀️.rs` = 0; a concurrent writer reverted that file at 07:18, the same stale-writer effect). My Rust test `an_older_copy_on_disk_is_replaced_by_the_newest_entry_and_a_fresh_edit_is_kept_like_the_typescript_replica` runs as soon as SW's engine edit is back.

INSTALL REQUEST (RA): the Rust daemon needs `⚙️engine/🛬️follow/🦀️.rs` (`is_older_copy`, put guard) plus rule `⚙️engine/🔏️rules/🦀️.rs` (`follow_drain_due`); TS-only workers load the TS closure from the replica snapshot, no install needed.
