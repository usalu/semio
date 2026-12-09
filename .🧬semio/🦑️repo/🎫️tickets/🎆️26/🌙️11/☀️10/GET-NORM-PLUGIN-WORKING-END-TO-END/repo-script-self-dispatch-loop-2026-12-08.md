# Nested `repo run @semio-tech/ui-styling-tokens:generate` chain (2026-12-08)

## Finding
The premise (a `repo:script` target re-dispatching its own `repo ./📜️script.ts` command to `repo run <same target>`) is not what happens. Evidence:
- The script never ran in the failing runs. Level 1 reached `Failed: ... in the execution phase (1 stale of 1 planned tasks)` with `StaleImplementationErrorV1 ... fresh process admission (exit 76)`, then `Restarting with the current implementation (1 of 6)`. The script was invoked only in the final green run (exactly once, `wrote generated CSS/TS/...`).
- `repo ./📜️script.ts generate` without an envelope fails by design (script requires the parent invocation). The native `repo` and the door do not map a script path to its owner target (checked `script-runtime`, `entrypoint`, door, `native-script`).
- The nested "door -> loader -> reaper + door `repo run X`" tree is the stale-implementation restart of the sealed door (`runWithStaleReexecV1`).

## Root cause
1. Trigger: the sealed implementation (promoted 14:00) differs from the live Nx projection contract files (`library/🟨️.mjs`, `budget/🔣️policy.json`, edited 19:33 and 23:34). `projectionAdmissionActionV1` answers `restart`, so every `repo run` that reaches the Nx step exits 76 and asks to restart "with the current implementation".
2. Non-convergence (the bug): the replacement is spawned by `superviseReplacementsV1` with the failed worker's environment, which still holds the sealed door pin (`SEMIO_SEALED_PARTITION_PIN`, `_ROOT`, `_DIGEST`, `SEMIO_SEALED_DOOR_DIGEST`). The replacement door then takes `inheritedGroup` in `🏛️sealed/🚦️trampoline/🟦️.ts` and skips the promotion that a restarted start performs (`restarted` -> `sealedExplicitActionV1` urgent), so it runs the same stale snapshot and asks for the same restart again.
3. Nesting: the worker is the loader, whose parent is the door, not the supervisor. `supervisionOfV1` (parent pid check) is therefore false and each loader supervises its own replacement door: one door plus loader per attempt, one attempt per graph read (~90 s), up to `maximumReexecutions` (6).

## Fix
- `🧷️format-stamps/🔄️reexec/🧬️schema/🔣️.json`: declared `replacementUnset` (the four sealed pin variables) and the `ReplacementEnvironmentCase` definition.
- `🧷️format-stamps/🔄️reexec/🟨️.mjs` (+ `🟨️.d.mts`): `replacementEnvironmentV1` strips them; `superviseReplacementsV1` launches replacements with it. A restart is a fresh outermost start, so the sealed door promotes the current implementation and the restart converges after one attempt.
- Test: `🧪️tests/🛡️resilience/🟦️.ts` (new case) with fixture rows `replacementEnvironment` in `🧪️tests/🛡️resilience/🔣️.json`; the names are compared with the sealed constants, the output with an independent Python oracle, and the launched environment of a real `runWithStaleReexecV1` restart is checked. `repo test-file`: 8 pass, 0 fail.

## Live verification
- Promoted with `SEMIO_REPO_SEAL=promote` on the door script (native `repo --help` is answered natively and never reaches the door): sealed snapshot 49f610814598.
- Restarted doors now print `Promoting the live tree to a sealed snapshot` (before: never).
- `repo run @semio-tech/ui-styling-tokens:generate` in the styling rust package: rc 0, script ran once, 0 restarts, single door/loader tree. Wall time was about 4.5 min because of host capacity queueing and graph read under load, not nesting. Two earlier attempts ended with rc 75 because peers' half-edited modules (`sizeHostNeedV1` export, `stage-run/lock/owners`) made the door/graph unloadable; those settled by themselves.

## Not changed (follow-up)
The loader-as-worker/door-as-parent topology still lets a restart chain grow by one door and loader per attempt (now one attempt, not six). The clean fix is for the sealed door to be the supervisor (set the supervisor token and channel in `runSealedDoorV1` and relaunch on exit 75/76 with a request). No Rust change needed, no native rebuild.
