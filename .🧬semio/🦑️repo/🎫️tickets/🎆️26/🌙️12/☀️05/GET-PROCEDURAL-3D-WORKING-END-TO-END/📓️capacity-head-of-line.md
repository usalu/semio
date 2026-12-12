# Capacity gate head-of-line blocking

## Where the queue lives

`🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/` holds the admission decision twice, in lockstep: `🟦️.ts` (`decideHostCapacityV1`) and `🎫️queue/🦀️.rs` (`decide`). The status text comes from the `queue-order` reason (`🏡️resident/🧪️tests/📐️booking` only renders it). The policy is `wait` in `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json`, schema `host-capacity/🧬️schema/🔣️.json`.

## Live evidence (`repo capacity status --json`, 2026-12-05 20:3x)

- Head: `_8iba…` 4096 MB, waiting 1629 s, reason `memory`. Others (768 MB, 512 MB x2) all `queue-order`.
- `headroomMegabytes` 864, `reachableMegabytes` (everything of ours ended) 10240, so the head `drains` and becomes a strict barrier (`blocked`).
- Running grants are long (7560 s, 2545 s, 2290 s), so nothing frees soon.

## Root cause (confirmed)

Backfill already exists (soft barrier, bound `hostBackfillBoundMillisecondsV1`, post-`starvedMilliseconds` yield). The gap is the window between them: from the backfill bound (at most `agingMilliseconds`, 300 s) until `starvedMilliseconds` (1800 s) the head holds a strict reservation and refuses every request, including ones that fit the spare memory and fit beside the head once everything has ended. A head that has 864 MB free for a 4096 MB need cannot start before long-running grants end, so the strict reservation protects nothing and idles the host for up to 30 min.

A second defect hid in the soft barrier: `extra` (room left beside the holder after a full drain) used the holder's full need (6104 MB for a plan that starts at its floor of 2048 MB) while the line check used the least need. A relaxed head therefore blocked backfill although the room beside its least need was ample (the untracked `🚧️head-of-line` fixture case "after an hour the same").

## Fix

EASY-style backfilling with a bounded aging cap, data-driven:

- New optional policy keys `wait.farHeadBasisPoints` (7500) and `wait.farHeadMilliseconds` (300000), schema-documented. A head is far when `min(observed room, budget room) * 10000 < farHeadBasisPoints * least need`.
- `hostReservationEndMillisecondsV1(policy, farHead)` ends the strict reservation of a far head after `min(starvedMilliseconds, farHeadMilliseconds)`; a near head keeps it until `starvedMilliseconds`; a young head (under the cap) holds as before.
- After the cap a request runs ahead only if it still fits the room now (`fits`, floor and budget untouched) and fits beside the head's least need once everything running ended, newer grants and same-round admissions counted. The head therefore still starts no later than the end of the grants that ran when it arrived.
- A later request that is refused holds its own barrier; its soft flag uses the larger of its need and the head's need, so the end of a far head's reservation ends it for all of them together.
- The soft barrier uses the holder's least need (`minimum`, else need) for `extra`, same as the line check.
- Implemented in TS and Rust (`reserve_end_of`, `least.min(need)`).

## Tests

`host-capacity/🧪️tests/🚧️head-of-line/` (fixture `🔣️.json`, driver `🟦️.ts`): young head holds (60 s), still holds at 299 s, far heads yield at 1232 s and 3600 s with only the 768 MB request admitted, near head keeps the room, impossible plan refused. Added: SQLite oracle on the exact rule, reservation end equals the authored bound, admitted reservations never exceed `headroomMegabytes`, requests above the floor-bound room are never admitted for any waited time.

Verified with `repo test-file` (TS): head-of-line (11), head-yield, backfill, starvation, hold-and-wait gate all pass. The Rust twin is edited line for line and still unverified (see Open items).

A near head (at least 75 % of its need free) keeps its strict reservation until `starvedMilliseconds` (unchanged); after that it yields as before. The untracked fixtures (head-of-line, head-yield) were aligned with this: the head-yield Python oracle reads `farHeadMilliseconds`/`farHeadBasisPoints` from the policy and its near case waits 1799 s.

## Open items (Rust twin, live check)

- `repo cargo --store=shared --configuration=prototype --parallelism=2 -- test -p semio-framework-repo-cli` was queued, admitted and refused before the compiler: "Rust crate semio-framework-repo-cli exceeds its source boundary before the compiler: 193 of 192 files". The crate (it includes `host-capacity/📏️decision/🦀️.rs` through `🎫️gate/📖️status/🦀️.rs`) went one file over its limit through concurrent work, not through this change (no file was added here). Raising the file limit or moving a file out of the crate is a decision for its owners; rerun the same command afterwards.
- There is no native evaluator executable in the tree: `SEMIO_NATIVE_CAPACITY_EVALUATOR` (read by `📏️decision/🧪️tests/🟦️.ts`) is only a hook. The parity test stays skipped until a stdin driver around `decision::evaluate` exists; that driver is still to be written.
- A standalone `cargo check` of the decision module was not possible (no default toolchain, `serde_json` not in the offline registry).
- Live check: `repo capacity status` now shows 0 waiting, so the far 4096 MB head is gone and admission beside it cannot be observed; the running `repo` binary also predates the Rust edit. The TS evaluator behaviour is covered by the head-of-line suite.

## Changed files

- `host-capacity/📏️decision/🟦️.ts`, `host-capacity/📏️decision/🎫️queue/🦀️.rs`
- `host-capacity/🧬️schema/🔣️.json`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json`
- `host-capacity/🧪️tests/🚧️head-of-line/🟦️.ts` and `🔣️.json` (untracked, completed)
- `host-capacity/🧪️tests/🪑️head-yield/🟦️.ts`, `🐍️.py`, `🧫️fixtures/🔣️.json` (untracked, aligned)

## Orphaned run-many grant, dead asks, stray files (2026-12-06)

Findings
- The ledger already charges an idle grant what it holds (`memory.idle`: low below `observedBasisPoints` for `afterMilliseconds`, 600 s). The incident grant held 771 MB of 5556 (1387 bp, just under 1500 bp) with a looping `bun --eval` child; a tree that breathes across the 1500 bp line restarts the window at every crossing, so the safety net never engaged for 1h45. Hysteresis fixes that.
- Aging of `batch` behind `interactive` exists in both layers: the gate promotes a batch waiter after `wait.agingMilliseconds` and the scheduler ranks a job up one band per `agingMs` (`effective` in `🗓️scheduler/🟦️.ts`). The position 7/8 bounce was the orphaned grant plus dead asks, not priority starvation; no new aging was added.
- Asks of dead processes were already ignored by the reader (`hostAskLiveV1`) but their files were never removed.
- Dead holders leave `.upgrade`, `.phases`, `.rebuild.*` files; only a clean holder exit removed them.

Changes
- `memory.idle.releaseBasisPoints` (3000, optional, schema documented): the idle clock starts below `observedBasisPoints` and survives up to `releaseBasisPoints`; decision TS (`idleHostMegabytesV1`), Rust (`charge::idle`), holder clock (`🎫️gate/🟦️.ts`), Python oracle and the language-agnostic fixture (`🧪️tests/💤️idle-grant/🔣️.json`, new case 900 MB of 5382 stays idle; the old 900 MB contrast case moved to 1900 MB).
- `wait.strayGrantMilliseconds` (3600000): `strayHostGrantFilesV1` / `sweepStrayHostGrantFilesV1` (TS, run when a holder starts) and `stray_names` / `LedgerTransaction::sweep_strays` (Rust), one shared vector `🧪️tests/🧹️stray-grant-files/🔣️.json`; Rust `retire` also removes `.need` and `.phases`.
- Ask GC: `readHostAsksV1` removes the file of a well-formed ask whose process is dead or whose heartbeat is older than `missedBeats` (new test in `🙋️asks/🧪️tests`). There is no Rust ask reader, so no twin exists.
- Not done: reclaiming (terminating) a holder whose launcher chain was reparented to pid 1. That needs a launcher-ancestry probe in the holder and a warden action, and the earlier design note says a reparented run (`nohup`) is legitimate; with hysteresis the grant is charged for what it holds, which frees the queue without killing anything.

Efficiency issue for the capacity estimator: `cargo check` of one small crate reserves the same 9651 MB as a full workspace test; the estimate should scale with the crate closure (number of units and their predicted peaks), otherwise a single serial compile slot is wasted on trivial checks. Rust verification is batched into one invocation (`test -p semio-framework-capacity-ledger -p semio-framework-host-capacity-tests`) queued after the composition test started.

## Typecheck outcome (2026-12-06)

- First scoped `repo typecheck`: 34 errors, nearly all from `startMs` becoming required on `HostGrantV1`/`HostWaiterV1`. Fixed at the root in every fixture, plus `WaitProgress` in `HostDefinitionV1`, the third `scheduledInvocationEstimateV1` parameter (sized megabytes), the warden ceilings test class, and `revoked`/`onGrowthRevoked` in the admission broker.
- Second run: no `error TS` lines, but the compiler did not run ("Original resource loan deadline exhausted", exit 2; 58 files changed on the live tree meanwhile). The result is inconclusive and needs one rerun once the gate admits it.
- The LTO test-argument errors were not located separately; they should disappear or surface in the rerun.

## Rust and parity (pending)

The batched run (`-p semio-framework-capacity-ledger -p semio-framework-host-capacity-tests`) was still queued at position 2 of the scheduler. The `host-capacity-evaluator` bin and `SEMIO_NATIVE_CAPACITY_EVALUATOR` parity run follow once it is admitted.

## Growth starved a patient head (2026-12-11)

### Root cause

A 3000 MB `command` (pid 3226) waited 3429 s first in the queue while pid 2653 (a cargo build) was granted fresh `cargo-growth` requests of 38 to 900 MB every few seconds. In `decideHostCapacityV1` growth (label `unit-growth:<live grant>`) was exempt from every rule that protects the head: it is sorted ahead of all waiters and the line check that holds newer requests behind a patient head carried `!isGrowth(waiter)`, so neither the reservation of a patient head nor the EASY rule (fits beside the head now, or fits beside it once everything running ended, newer grants counted) ever applied to growth. Every growth grant is also a new grant that must drain before the head can start, so a stream of them kept the spare memory at 0.8 to 1.7 GB for ever.

### Rule

Growth goes first only while no head is patient (`line` exists only once a head waited `wait.headOfLineMilliseconds`, or has priority `top`). From then on growth is a plain candidate of the line check: it runs only if it fits the room beside the head's need now (observed room; growth never needed the budget), or after the far-head reservation end if it fits beside the head's least need once everything running ended with the grants admitted since the head arrived counted (so a growth stream is bounded by the reservation: the cumulative growth plus the head must fit the drained room), or through the EASY shadow (`lineEasy`, ends before the head could start). The `!isGrowth(waiter)` exemption of the line check is removed; nothing else changes, so the sort order, the hold-and-wait preemption (`wait.deadlockMilliseconds`) and the barrier code stay as they were. Because a held growth never blocks a running grant from finishing, the head starts as soon as the grants drain.

### Files

- `📏️decision/🟦️.ts` (line check: removed `!isGrowth(waiter)`, the budget half of the beside-the-head test is skipped for growth as in `fits`)
- `📏️decision/🎫️queue/🦀️.rs` (same two edits: `!waiter.growth` removed, `waiter.growth||` in the budget half)
- New `🧪️tests/🌊️growth-starvation/🟦️.test.ts` and shared vector `🔣️.json` (shipped policy; 16 GB host; four cases: growth first before patience, growth held beside a patient head that it would starve, head plus growth admitted once the grants drained, head plus growth when everything fits; SQLite sum check of what is booked against the headroom; the 16 GB host reaches the 1.7 GB spare through `availableMegabytes` 4800 and three stream grants admitted after the head arrived)
- `📏️decision/🧪️tests/native-cases.json`: scenario "a patient head reserves its memory..." for the native parity test (skipped without `SEMIO_NATIVE_CAPACITY_EVALUATOR`)

### Notes

The fixture shows the bound: a 38 MB growth still passes while the drained room beside the head has 226 MB left; once the stream used that, even 300 MB growth is held. The native evaluator binary was not rebuilt; rebuild it and run the native parity test.
