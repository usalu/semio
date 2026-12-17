# Slice Pool Regrow Livelock Fix (2026-12-14)

## What the log really shows
`🗑️generated/dev-raster-react-2026-12-14.txt` does not hold 200 regrant cycles. It holds 5 real "worker outgrew its reservation" events (lines 268, 316, 430, 27053, 27101; 3 distinct workers started alone). The 107 / 105 repeats of "requested a larger reservation (attempt 1 of 6)" are one decision shown again on every progress line: `NOTICE_KEYS_V1` in the service keeps the last notice (`readmitted`) in every progress line for 300 s, and the `alone` decision that follows it was not a notice key, so it never replaced it. "Attempt 1" is therefore true (one regrant per execute); it never advances because no second regrant happens: after the first the load goes alone.
The `slice-pool-unfundable-fix` change (refused/unfundable/peak-0 keep-queueing) did not cause it. The `restarts--`/`continue` paths are bounded (`regrants > maximumReadmissions`, `cutDeeper` to the last level, `goAlone`, else `refused`).

## Cause of the hours
Each plan execute starts from nothing: `regrants`, `peakSeen`, `alone` live per execute, and the learned-peak store is bounded by the broker ceiling (`recordHostSlicePeakV1`/`learnedPeak`), so a need above what the broker gives (6025 vs 5875 MB, then 6629 vs 4979 MB) is never remembered. Every new plan of the resident service booked under the too-small grant, ran the whole slice (second plan: ~5400 s of owner reading at 2.8 to 3.4 GB), was ended at the end for passing its grant, and only then ran alone, rescanning (0 restored owner checkpoints at that point).

## Fix
`🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs`:
- New pool-level map `exceeded` (scope + kind -> measured peak). `goAlone()` records the measured peak when a load has been judged to need running alone.
- At the top of every attempt (`restarts` loop), a load whose scope is in `exceeded`, already at the last cut level, takes the same `goAlone()` decision up front with the remembered peak: it starts alone with the largest grant the broker gives instead of running under an undersized grant and being ended at the end. It is not applied below the last cut level (cutting deeper stays the cheaper first answer).
- A non-alone load that completes clears the entry, so a fix that lowers the peak is booked normally again.
`🏛️service/🌐️host/🟨️.mjs`: `alone` is a notice key, so the stale "requested a larger reservation (attempt 1 of 6)" line is replaced by the run-alone decision instead of repeating for 300 s.

## Not changed
- Owner checkpoint restoration on a restarted worker belongs to the slice worker/graph store, not the pool; with remembered alone mode the number of restarts per plan drops to one, so the rescan happens once instead of after the whole undersized run.
- The learned-peak store contract (bounded by the ceiling) is unchanged.
- No service restart (the coordinator does that).

## Tests
`🧪️tests/🏃️slice-run-alone/🟦️.ts`, new: "a measured need the broker cannot give is remembered: the next load of the same scope starts alone and is not ended for passing its grant". Second run of the same scope must start exactly one worker and not increase `overGrant`; without the fix it starts a second worker under the small grant and is ended (3 vs 4 workers observed with the fix temporarily disabled).
Run with `repo tools exec bun -- test ./<file>`: slice-run-alone 10, grant-growth 24, cut-load 9, booking 8, reservation 8, all passing.
A test of the literal never-advancing attempt counter was tried (broker that cannot fund a larger readmission) and could not be reproduced: the readmission's minimum equals the measured floor, so an unfundable readmission ends in `plan-grant-unfundable`, then alone; I dropped that unproven change.

## Files changed
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🏛️service/🌐️host/🟨️.mjs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🏃️slice-run-alone/🟦️.ts`

## Restart
Not done. `repo service host stop` after the running launch ends loads the fix.
