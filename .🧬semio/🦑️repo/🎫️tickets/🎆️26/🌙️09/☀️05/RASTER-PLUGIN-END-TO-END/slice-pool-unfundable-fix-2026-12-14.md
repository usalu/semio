# Slice Pool Unfundable Fix (2026-12-14)

## Cause
`refused()` in the slice pool always rewrote the reason to "measured need above the N MB the host can give even alone", also for a load with peak 0 whose real cause was another refusal or an expired capacity wait (other cargo builds held memory on the 16 GB host). Additionally a never-measured load that timed out in its admission window was failed as unfundable instead of continuing to queue.

## Fix (the `.mjs` is hand-written; no TS source exists, only `.d.mts`)
- `unfundable()` now carries a structured `reason` on the error.
- `refused()` claims "measured need above" only when `sliceRunAloneV1` returns `above-ceiling` (measured peak really above the run-alone ceiling); otherwise it keeps the original `reason`/message.
- `smaller()` re-waits in a loop: an admission-window timeout of a load with no measured peak (`peakSeen` 0) keeps queueing as long as its minimum fits the run-alone ceiling (`aloneCeiling()`); only when the host could not fund it alone does it fail, with the real reason.

## Tests (`🏃️slice-run-alone/🟦️.ts`)
- unmeasured refusal keeps its real reason and never says "measured need above".
- unmeasured load waiting behind holders keeps queueing past the admission window and starts once memory frees.
- Passing: slice-run-alone (9), slice-admission (5), booking (8), slice-coalesce (8) via `repo test-file`. Note: the carried-without-peak timeout path is not reproducible in the fake harness; the wait test is a regression guard.

## Files changed
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🏃️slice-run-alone/🟦️.ts`

## Restart
Not done: other `repo run`/`repo cargo` commands are mid-plan. Run `repo service host stop` once they finish; the next command loads the fix.
