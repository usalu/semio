# Sealed tooling promotion must not starve behind builds (2026-12-18)

Roots: `HC` = `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity`, `S` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed`.
Prior work read first: `publication-vs-lent.md`, `headroom-flapping.md` (`promotion-two-phase-reservation.md` and `sealed-promotion-latency.md` are not in the ticket folder).

## 1. What the failing run showed

`🗑️generated/promote-offload.log`: the publication asked 2336 then 2048 MB (already the right-sized segmented rung) and waited "behind cargo 913f11 (waiting ahead, 8637 MB), cargo 6f6d48 (1402 MB), tooling freshness check (1003 MB)" with 114..425 MB spare, 5957 MB admitted ahead, raised compressed/swap charge. After 300 s it ended `SEMIO_PUBLICATION_DEFERRED` and the whole attempt (and its queue place) was discarded.

Root causes in the decision/admission code:
1. The publication was a `batch` request: an aged 8637 MB cargo is the head of the line (oldest headable waiter), later arrivals of any class queue behind it (`queue-order`) unless they fit beside the head's need once drained; an aged batch also ranks as `interactive`, i.e. ahead of an equal-age publication.
2. No class existed between `top` (an operator mark) and `batch` for the one job that delivers every fix to the fleet.
3. The segmented size was a flat 2048 MB, never learned (a segmented run taught nothing).
4. The deferral was a fixed 300 s timer that withdrew the request regardless of queue progress.

On backfill (point 1 of the task): the production policy (`🔣️policy.json` `hostCapacity.wait`: `backfill`, `backfillMarginBasisPoints`, `farHead*`) already implements EASY/horizon backfill for small requests that fit and do not delay the head's earliest start (`hostBackfillV1`, `hostBackfillShadowV1`; suites `🪂️backfill`, `🪂️easy-backfill`, `🪂️allowance-backfill`). It cannot help a request that does not fit now (here spare < need), so the fix is the class below, not another backfill rule.

## 2. Changes

Schema first (`HC/🧬️schema/🔣️.json`, runtime subset `🗜️runtime/🔣️.json` regenerated):
- New class `tooling`: `holdsBack [speculative, lent]`, `raisesBarrier`, `headsLine`, new flag `outranksLine`; `priorityOrder.tooling = 0.5` (before an aged batch promoted to interactive, after `top`); `Request.priority` and `priorityClasses` accept it; grant row keeps `batch` for it (like `background`).
- Decision (`HC/📏️decision/🟦️.ts`): `HostClassRuleV1.outranksLine`; a waiter of such a class is never queued behind the head of the line or its reservation (its own wait still raises the barrier that drains everything else toward it). Rust twin `HC/📏️decision/🎫️queue/🦀️.rs` (`class_flag(...,"outranksLine")`) and `HC/🎫️gate/📜️receipt/🦀️.rs` (row priority). TS: `HC/🎫️gate/🟦️.ts` (grant row), `HC/📐️estimates/🟦️.ts` (class kept).
- Sealed (`S/🔣️.json`, `S/🧬️schema/🔣️.json`, `S/🟦️.ts`): rules `segmentFloorMegabytes 1024`, `progressWindowMilliseconds 120000`, `progressSpareMegabytes 256`, `deferMaximumMilliseconds 1800000`.
- `S/🔁️promoter/🎟️capacity/📐️size/🟦️.ts`: segmented size learned from stored segmented peaks (largest of newest 16 + margin, between floor 1024 and 2048); pure `publicationProgressedV1`, `publicationDeferralV1`, `publicationWatchV1`.
- `S/🔁️promoter/🎟️capacity/🟦️.ts`: a publication a command waits for asks as `tooling` (detached promotions stay `background`); segmented runs teach class `command:tooling-publication-segmented`; `degradingV1` no longer discards the attempt at 300 s while the queue progressed (a request ahead left, a grant ended, or spare grew by 256 MB within 120 s, read from the gate's `onWait` facts), bounded by 1800 s.

## 3. Tests

| Test | Proves | Result |
|---|---|---|
| `HC/🧪️tests/🛠️tooling-class/{🟦️.ts,🐍️.py,🔣️.json}` | class table; 134 KB of worlds (aged head 4096/8637/20000 MB of batch or interactive, grants, 2 hosts) equal the independent Python oracle; tooling never `queue-order`; an equal batch request still queues behind a younger head | 4 pass |
| `S/…/📐️size/🧪️tests/size.{test.ts,py,json}` | 1680 size worlds incl. segmented peaks, 64 deferral worlds, progress worlds vs Python; SQLite model of the size; watch | 11 pass |
| `S/…/🎟️capacity/🧪️tests/degrade.test.ts` | tooling class asked; a progressing queue is served after the old deferral time without a second request; still queue deferred; absolute bound; segment right-sizing | 13 pass (one load-induced timing flake once, green on rerun) |
| unchanged and green | `🫥️background-class` 5, `🧗️ladder` 9, `🧗️declare-ladder` 1, `phased` 5, capacity `🟦️` 7 | pass |

Not compiled: the two Rust one-line edits (`repo cargo` is refused by compiler custody, see `publication-vs-lent.md`); they only read the table that the TS vectors prove. No typecheck was run (13 to 15 minutes under this load).

## 4. Promotion

See the end of this file.

Five attempts of the promote command (`🗑️generated/promote-priority*.log`):
- 1 to 4: the publication was admitted on every attempt with the learned 1393 MB (no longer 2048 MB, no `queue-order` behind cargo 8637 MB); in attempt 3 it waited 343 s for genuinely missing memory (host memory critical, warden) and was not deferred at 300 s because the queue progressed. Attempts 1, 2, 3 and 4 then failed at a different barrier: "the promotion lock of an entry was not obtained within the lock wait (another promotion holds it)" (other lanes' background promoters, processes 1090, 12150, 22458, hold the entry lock; `lock.currentMaximumMilliseconds` is 90 s). Not changed here; a follower of an explicit promotion could wait while the leader lives (open).
- 5: `Sealed snapshot c60de78efa27 (promoted)`, 4323 files, exit 0 (run `20261218T140240207Z-45092-4eyumd`). Promoted digest: **c60de78efa27**.
