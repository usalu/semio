# 🧹️ The sweep of broken crates: what is known before the proposal

Order of the main session, 31 December, about 03:00. No sweep starts before it has seen the proposal.

- **Why nothing sweeps:** `unfitLoadPerCore` is 0 since 28 December, 01:26 (`compile-health-pause-stage`), set on purpose; every worker with enough disk whose record is current reports "health compiles start below 0.0". The cause of g1-m06's memory jump was called open at 01:28.
- **`compile-health-memory-stage` is ours** (word of lean-builds, 31 December). Never tested, no type check known, unwritten parts not noted.

Its traps, as lean-builds read them:

1. `💪️fitness/🟦️.ts` and `🧪️tests/🙅️refusal/🟦️.ts` start from an old text. As it is, the stage removes the rule that the hub takes no health jobs (`HEALTH_COORDINATOR_UNFIT_V1`). Rebase by hand; that rule must stay, with a test of its own.
2. `minimumFreeMegabytes` 3,072 -> 2,048: not to be taken over without a reason.
3. `origins` g1-m16 and g1-m20 are the choice of 28 December; choose anew. g1-m20 holds unsent work.
4. New fields and codes in the published record (`running`, `memoryStops`, memory, behind): does a machine with the old schema refuse it? Not checked.
5. The brake goes last, in a landing of its own: its way back is one number.

## After the sweep (main session, 31 December, about 03:10)

`cargo carried --action=test` runs test programs with the rights of the worker's account, without the sandbox that remote actions have. Use that sandbox for it as well. Until then tests run only on the word of the main session and only for crates whose tests have been read.
