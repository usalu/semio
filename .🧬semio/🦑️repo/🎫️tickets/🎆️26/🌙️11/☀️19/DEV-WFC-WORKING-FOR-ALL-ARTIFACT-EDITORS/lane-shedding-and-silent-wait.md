# Lane p65f7af shed during the headroom wait, and the "silent" wait

Date: 2026-12-21. Image `/Users/ueli/.l/3f08/x/p-16c1dec9/m` (12 GiB).

## Verified: what removed the lane, and why it was removable

Evidence, in order:

1. `holdUntilMs` of lane p65f7af is 1797886282187, which is 21:51:22 CET. The hold is `restartHoldMilliseconds` (1 800 000 ms, unit-cache policy) after the component lane of run 1 died unfinished (`holdLaneV1` in `withAgentLaneV1`'s `finally`), so it was set at about 21:21:22.
2. Run 2 entered the headroom wait at about 21:31 with about 20 min of hold left. The wait lasted 1162+ s (`bitmap-2.log`, last "waiting 1162 s" line 6333).
3. Image free bytes (`u/fill.jsonl`): 3.98 GiB at 21:45:39, then **+3.89 GiB at 21:51:37**, 15 s after the hold lapsed. `bitmap-2.log` line 6445 then shows the compile admitted with "7.9 GiB free". 3.89 GiB is the size of lane p65f7af (3.9 GiB). `u/l` now holds only p748604 and q7263aa.
4. Nothing renewed the hold. Code path of the wait: `admitCompilerHeadroomV1` calls `relieve` on every loop pass, which is `relieveUnitCacheHeadroomV1` (workspace owner) or `relieveUnitCacheRootV1` (producer) in `capacity/recovery`. That runs the single-flight collector with `demandBytes` (`planGcV1`, `collectIdleLanesV1`) and then `shedIdleLanesForHeadroomV1` (`planSpaceEvictionV1`). All of them skip a lane only while it is claimed, live, requested or `held` (hold not yet lapsed). The shedding is not given the starting build's `requested` lanes at all, and no code knew that the waiting run was the replacement the hold was for.

So the only protection was a fixed 30 minute timer, and the wait outlived it. Once it lapsed, the very next relief tick treated the lane as an ordinary idle lane (oldest use first) and removed it.

Control for the claim: the new test `a run that waits for headroom keeps its held lane ...` runs the same relief ticks without `wanted` and the lane is shed on the first tick after the hold lapsed; with `wanted` it survives.

## Not established

- Which of the two removers took the lane: the collector (`collectIdleLanesV1`, silent: the relief passes it no `write`) or the shedding (which prints `laneShedForHeadroom`). `bitmap-2.log` has no "removed the idle lane p65f7af" line (its only shed line is p8fea84 at the start, line 4008), which points to the collector, but both honour the hold identically, so the fix covers both.
- The exact minute: the timeline above fits "hold lapsed at 21:51:22, lane gone at 21:51:37", while the report said "resumed about 21:50"; the 1 minute difference is the estimate, not a second cause (the free-byte jump is dated by `fill.jsonl`).

## The "silent" wait: not reproduced in the log

`bitmap-2.log` contains the declared waiting text, 74 times, from "waiting 1 s" (line 4038) to "waiting 1162 s" (line 6333), at the declared 15 s pace, with free and required bytes, for example:

`[repo cargo] waiting 690 s for compiler image space: 3.12 GiB free of the 4.00 GiB this operation needs; another collector holds the unit cache and frees idle lanes once it finishes`

The German twin is part of the declared text. So the log of this launch is not silent, and I found no code path in `admitCompilerHeadroomV1` that skips the text. I therefore did not change the wait. What was observed ("only `playground:run-source remains active`") must come from a view that shows the `[script]` progress frames and not the child's stderr (for example a launcher terminal that filters, or a tail taken before 21:24 + 7 min); I could not identify which. That is unverified.

Gaps I did find, left unchanged: a failing relief is swallowed without a line (`catch(error){control.signal.throwIfAborted();}` in `admitCompilerHeadroomV1` and `withCompilerSharedHeadroomV1`), and a writer queued behind a custody lease prints no bytes (only the `[script] ... remains active on repo:compiler-writer:...` frame).

Regression guard added: `a headroom wait writes its free and its required bytes on its first pass`.

## Changes

- `lane/🟦️.ts`: `renewLaneHoldV1(root,id,nowMs)`, extends the hold of an unclaimed lane like `holdLaneV1` but leaves its recorded builds alone.
- `lane/🏊️pool/🟦️.ts`: pure `planWaitingRunHoldsV1(lanes,run)` (never claimed or product lanes; only lanes of the run's own owner; the lanes of its crate set when it declares one, else its held lanes; a declared workspace excludes other workspaces) and `holdLanesForWaitingRunV1(root,run,nowMs)` (applies it, answers which lane holds are new).
- `unit-cache/🧬️schema/🔣️.json`: message `laneHeldForWaitingRun` (en, de).
- `capacity/recovery/🟦️.ts`: `relieveUnitCacheRootV1` takes `wanted` (plus injectable `hold`, `now`), renews the holds before the collector runs, says it once per newly held lane. The collector, the trim and the shedding already honour holds, so every remover is covered.
- `compiler/🟦️.ts`: both relief closures (producer image admission and workspace lifetime) pass `wanted:{owner}` of the current agent session.

Limit of the wiring: the compiler writer does not know the crate set of the run at the moment it waits (the component lane is acquired later), so the wiring declares only the owner. Production therefore protects the session's own held lanes, not its idle warm lanes, which keeps them available for relief. `crates` and `workspace` are supported by the primitive and tested, but no caller passes them yet.

## Tests

- New corpus `lane/pool/tests/⏳️waiting-run/` (`🔣️.json`, `🔣️.schema.json` validated with Ajv, `🐍️.py` Python oracle) plus a real-lane test of renewal: 2 pass, run with the pinned Bun directly.
- `capacity/tests/⏳️declared-wait/🟦️.ts`: three new tests (wait text with bytes, hold survives the lapse with the shed control, message parity). 16 pass, run with the pinned Bun directly.
- `pool/tests/⏳️restart-hold/🟦️.ts`: 8 pass (unchanged behaviour of holds).
- `capacity/tests/🟦️.ts` (via `SEMIO_OFFLOAD=never repo test-file`, 306 s): 2 tests fail, "compact recovery is refused while a live Cargo store reader holds the store" and "... while the physical compiler lock is held" (isolated child tests that did not end with their declared rejection, no import or syntax error in the log; run `20261221T212234561Z-39051-7c3dwp`). Both exercise `recoverCompactCompilerHeadroomV1`, which I did not touch, and ran while the large build held live compiler locks, but I did not prove them failing before my change.

"Fails before the change": the lane-survival test fails without `wanted` by construction (control run removes the lane); I did not revert the live tree to show the red run because builds load it.

Not run: the other lane, gc and compiler suites, the platform matrix (Linux, Windows), a real wait against a real image.
