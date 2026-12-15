# Warden kills a build driver within its grant (2026-12-15)

Incident: `repo run semio-hub-note-component:component:prototype` died after about 1 h; the host warden cancelled script pid 3985 (nx, 1583 of 3802 MB grant) at `swap-ceiling` with 2415 MB available (danger line 819 MB), swap-out 619 MB/s, critical pressure.

## Root causes

1. Kind `script` (and `cargo`, `stage`, `playground-stage`, `foreign-git-read`) is cancel-only (`canSuspend` false). Both victim loops treated a within-grant subject that cannot be paused as a normal victim once the host was merely under pressure:
   - memory safety law (`decideHostMemorySafetyV1`): `act` fell through to `take` when `pauses` was false; pausing of within-grant work only applied to pausable kinds.
   - ladder (`decideHostWardenV1`, danger and severe): tier-2 (within grant) subjects were paused if pausable, otherwise cancelled.
2. Law ranking put build-criticality before the grant tier, so a non-critical within-grant driver ranked before a critical subject beyond its grant (the 5.8 GB slice worker), which was then only paused.

## Fix (pure decisions, fixtures)

- Law ranking: within-grant subjects last, whatever their build-criticality.
- Law and ladder: a subject within its grant that cannot be paused is kept running and never cancelled unless the host is dire (available below the danger line, headroom below its danger line, or swap exhausted). Pausable ones are paused as before.
- Fixtures: three cases in `🧪️tests/🪓️memory-safety/🔣️.json` (written by the Python oracle `🐍️.py`, which carries the same rules); test in `🧪️tests/🪜️victim-order/🟦️.test.ts` with the incident numbers (ladder and law, not dire and dire).

## Graph slice memory

The slice worker is a process of its own: the pool `finish` terminates and reaps it as soon as the plan reply arrives (`👷️slice-pool/🟨️.mjs`), so the 5.8 GB slice does not stay resident there. The service settles (collect, `Bun.shrink`) after its last job (`settleAfterJobV1`, `settleGraphMemoryV1`), on hosts below 24000 MB (plan limit set). No code change; the remaining residency is the service heap (1.5 to 4 GB), not the slice.
