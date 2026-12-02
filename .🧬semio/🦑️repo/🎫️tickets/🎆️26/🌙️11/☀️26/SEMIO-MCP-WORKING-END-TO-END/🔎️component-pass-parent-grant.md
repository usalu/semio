# Component pass above the parent grant: refusal after the growth wait

## Symptom
`repo run semio-hub-note-component:component:prototype` ended with "Component build needs 6574 MiB for the local pass, but the parent granted 1638 MiB and no fleet placement is admissible" (report `.cache/b/r/m/components/runs/w1QqhzQ/r/report.md`); cargo's "could not compile" of the small crates was fallout.

## Root cause
The pass already asked for growth: `ParentComponentMemoryV1` (`component-pass/🧵️job-slots/🟦️.ts`, `attempt`) calls `acquire`, the supplementary `cargo-growth` reservation of the difference at the capacity gate. On a host under warn pressure (3-5 GB available, 2048 MB floor, other builds holding 3-6 GB) the gate could not grant it. The log shows "waiting ... for cargo-growth: not enough free memory ... short by 6662 MB" for the whole bounded wait (`Policy.growth.waitMilliseconds` = 900000 ms, about 15 min). When that wait ended without a grant, `attempt` did `throw parentMemory.required(required)`: the wait was bounded, but its only exit was a refusal, so the whole command failed (and the unit that needed the build was rebuilt from scratch). The same refusal also applied when the wait window of a non-exact grant expired and for an exact grant without a growth path. The compiler broker and the slice pool already have the better exit ("it runs alone now so that the build cannot stand still"); the component pass lacked it.

## Fix
`🧵️job-slots/🟦️.ts`:
- `ParentComponentMemoryV1.withinCeiling(megabytes)`: the need beside the controller is within the most this machine could ever give (physical memory less the capacity floor, `ceilingMegabytes`).
- `runPassesInJobSlotsV1`: a need above the grant first asks for growth and waits (bounded, with the gate's English and German progress lines). When no wider grant comes (reservation refused or timed out, exact grant without growth path, wait window over) and the need is within the ceiling, the pass is marked `alone`: it waits until nothing else runs and then starts alone, reserving the whole rest of the grant (`min(need, remaining)`), under the warden, reporting a new `alone` event. Cancellation still ends the wait. A need beyond the ceiling (or a grant with no growth object, whose ceiling is unknown) stays the typed `ParentComponentMemoryRequiredErrorV1`.
- `🧬️schema/🔣️.json`: reason `local-alone` and message `local.alone` in English and German (no numbers added; the 900000 ms wait stays `Policy.growth.waitMilliseconds`).
- `component-pass/🟦️.ts`: the local `report` passes the new `alone` kind and `required`.

## Tests
- `🎁️parent-grant/` (oracle `🐍️.py`, fixture `🔣️.json`, test `🟦️.ts`): oracle rewritten; new language-agnostic cases `incident-6574-grant-1638-grows` (grows by the supplementary reservation), `incident-6574-grant-1638-no-wider-grant-comes` and `incident-6574-grant-1638-exact-runs-alone` (peak 5974 + baseline 600 = 6574 MiB, grant 1638, 16 GB host, ceiling 14336: start, never refuse), `beyond-the-machine-stays-refused-when-acquire-refused`. The old refusal cases for exact/refused growth now expect a run alone.
- `🌱️growth/🟦️.ts`: the bounded wait now ends in a run alone, with the `alone` event and the German text checked.
- `🧪️tests/🎟️parent/🟦️.ts` (isolated, `repo test-file`): the two refusal tests became run-alone tests (cargo is issued once, twice with the failed fleet placement; the stub's own compiler broker then refuses the oversize unit, which is the separate unit-growth path). `repo test-file`: 1 passed.
- Unchanged and green: job-slots `🎟️parent`, `🎫️broker-growth`, `🧵️local`, `🌐️fleet`, `🏁️finals`, `🧵️plan`, `🟦️`.

## Caveat
Running alone with a grant smaller than the need can still be ended by the warden or fail with an out-of-memory compile if the host really lacks the memory; that is a real build failure after an honest attempt, not a premature refusal.
