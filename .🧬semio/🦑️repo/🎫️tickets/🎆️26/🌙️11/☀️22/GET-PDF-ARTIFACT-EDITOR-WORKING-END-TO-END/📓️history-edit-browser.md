# hedit-en / hedit-de browser failure (r75): harness drift, not a product defect

## Symptom
After the four passing verdicts, `waitForFunction` timed out at 20 s. The step failed in the "Save during Finalize is unavailable" wait, not in the history list (the history UI and its labels are unchanged; the screenshot shows the new alternative and the `Set page 1 content` mutation).

## Cause
The step waited for `[data-semio-time-travel="finalizing"]` after clicking the dialog submit. With the livelock and retirement fixes the finalize is fast: a 250 ms band trace (diag run) shows `replaying`, `reviewing`, `choosing`, then the band is gone within one sample. `finalizing` is never visible long enough to observe. Save stays unavailable with the localized reason (`Finish the history edit before saving the file.`) in every stage while the band exists. The `noteShellCommand` stall warning is the known 5 s lane warning and is unrelated to the timeout (r75 console shows later commands proceeding).

## Change
`sweep-views-history.ts` `historyEdit`: the unavailability check now waits for any `[data-semio-time-travel]` band (the dialog is open, before submit), presses Save there, then submits. Download tracking and the finalize/saved/reopened assertions are unchanged.

## Evidence
One dev host on port 6271 (staged output, `repo capacity run`), `sweep-views-history.ts hedit-en hedit-de`: 14/14 PASS (7 per language, including Save-unavailable, finalize, save and reopen, console). Before the change the same step reproduced the failure. Host stopped and state removed.
