ready to land: /Users/ueli/semio-wave-sp/1203/N2/stage (land after U1,U3; touches only files no queued stage edits: status, asks, scheduler core/store/queue/command)

# N2: liveness owner for every reservation (worker-feedback-wave-11 theme 2)

## Live inventory (12/03 14:10, before the fix; script SP/N2/audit.py)
- `repo capacity status`: 3 grants. Two `exec` grants of pid 41490 (graph-farm, 3738 + 7476 MB reserved, 0 MB observed for 1050 s, process RSS 2.7 GB). One `show` grant pid 41371 (3072 reserved, 5577 observed).
- `repo leases status`: 5 held, all owner pid 41490 alive; no dead owner.
- `host-capacity/asks`: 24 of 25 rows belong to DEAD pids, the oldest 15 days. Accounting ignored them, nothing ever deleted them.
- `host-capacity/grants`: 250 files for 4 rows. 16 `.attached` files of dead pids with no row, 25 `.rebuild.*` dirs, 131 `.upgrade`, 60 `.phases`, stray `.wait.<pid>` and a bare `29384` file: sidecars outlive their rows (only `.stats`/`.format` were removed with the row).
- Scheduler state: one running ticket 6.5 h silent with no recorded process (a tick only runs on the next transaction).
- Root cause of the 3.5 GB row: `readGrants` kept a foreign (old-format) row as long as its pid lived, whatever its heartbeat, and the stand-in carried `observedMegabytes: null`, which the decision charges in full after the ramp (`committedOf`). Current-format rows were already charged by observed use after the ramp (idle clocks in the gate).
- Root cause of removed live tickets: the scheduler lock is already a first-come queue (no fixed timeout), but a client waiting in that queue cannot heartbeat, so `decideTickV1` declared its live ticket lost after `heartbeatTimeoutMs`. The one remaining fixed lock timeout was the 30 s top-marks writer lock (`topMarksLockWaitMilliseconds`).
- Land slots (`land-slot/run.sh`): pid-only liveness, 20 s sleep poll, not FIFO (shell, outside the product; not converted). Cargo locks are cargo's own flock / the cargo-grant rows (covered by the grant rules).

## What changed
New modules (schema first, Python oracle):
- `host-capacity/🫀️liveness`: `decideOwnerV1` (stale boot / owner gone / pid reused release at once whatever the heartbeat says; silent owner released unless waiting in a queue that has its own liveness; unrecorded start time stands only while it speaks), `ownerIdentityV1`, `shrinkToObservedV1` (observed + 25 % headroom, floor 64 MB, never above the reservation), `treeFootprintMegabytesV1` / `readTreeFootprintMegabytesV1` (one shared `ps` table per 3 s), `orphanSidecarsV1`, en/de texts.
- `host-capacity/🪢️fifo-wait`: `planFifoV1`, `waitInFifoV1` (no deadline, dead waiters dropped, only the head tries, typed bilingual `FifoProgressV1`, cancellation, entry leaves on every exit).
Wired into the real stores:
- `gate/📖️status` `readGrants`: foreign rows go through `decideOwnerV1` (silent live pid is reclaimed) and are charged at `shrinkToObservedV1` of their measured process-tree footprint; every `sweepIntervalMilliseconds` (10 s) the sweep removes orphan sidecars (older than 120 s) and dead asks. Top-marks lock: the 30 s deadline is replaced by `waitInFifoV1` over `top-marks.lock.queue/` (pid + start per entry), progress through the new optional `onWait`, cancellation through the existing signal.
- `🙋️asks`: `hostAskLiveV1` uses `decideOwnerV1`; new `reapHostAsksV1`.
- scheduler `decideTickV1`: new host port `ownerOf`; a gone owner loses its ticket after 5 s (not 90 s), an owner waiting in the lock line never loses it, silent live owners as before (warden pause shield kept). Store default host provides `schedulerOwnerStateV1` (kill 0, start token compare, lock-line pids). `planLockQueueV1` now delegates to `planFifoV1`. `repo scheduler prioritize` prints the queue progress in the user's language.

## Proof (stage overlay of symlinks plus staged files, `nice -n 10`, one process, load 60-80)
- `bun test` of the 2 new module suites: 18 pass (3263 expects, owner/shrink/footprint/orphan/plan/pause each vs Python model on 300-600 generated cases).
- Wiring suites: liveness-wiring 5, asks 6+1 new, scheduler owner-liveness 3: all pass. Regression: lock-queue, heartbeat, shared-priority, lock-contention, roster, pid-reuse, idle-grant, idle-reservation, foreign-row: 27+11 pass. foreign-row "format identity fingerprint" test fails on LIVE too (Grant definition drifted, not this stage).
- `tsc --strict --noUncheckedIndexedAccess --noUnusedLocals` over the 13 staged .ts files: no diagnostics in them.
- Never ran: land gates, the train, Windows/Linux (footprint returns null on win32 so rows keep the reservation there), the Rust twin of the tick.
- The `repo land` overlay build starved behind other lanes for 25 min and was stopped.

## Not done / follow-ups
1. Schema field `topMarksLockWaitMilliseconds` in the host-capacity schema is now unused; not removed because H445A0c and L5 edit that file. Remove after they land.
2. `⏱️tick/🦀️.rs` (Rust twin of `decideTickV1`) has no `ownerOf` yet; with no port it behaves as before.
3. Gate-side idle shrink of current-format grants is unchanged (they are already charged by observed use after the ramp); `reconcileReservationsV1` (H459c) is still not wired: pid 41490 legitimately holds two graph-farm grants, so one-reservation-per-tree needs a decision from the coordinator.
4. Land slots (`land-slot/run.sh`) stay pid-only and poll-based.
