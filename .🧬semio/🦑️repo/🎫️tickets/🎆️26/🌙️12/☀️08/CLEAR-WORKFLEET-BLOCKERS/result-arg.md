# Result ARG: Validate Light-Command Arguments Before Snapshot Capture

## Done
- Root cause: the front door (`🚪️door/🟦️.ts`, `runBuildDoorV1`) called `ports.snapshot` for every executable light route before the light command's own parser ran. `repo typecheck` with no path therefore captured the 199k-file snapshot and only then hit `typecheckArgumentsV1`'s usage refusal. `repo test-file` had the same ordering.
- Generic fix: a light command can declare an optional `check` export in `🚪️door/🔣️.json` (`light` rows, schema `Light.check`, type `BuildDoorPolicyV1`). The door loads that module and calls the check with the operation arguments and the chosen language before the snapshot hook. A returned refusal goes to stderr with `refusedExitCode` (2), and no snapshot is captured.
- Wired for `typecheck` (`typecheckRefusalV1`, `🔬️typecheck/⌨️command/🟦️.ts`) and `test-file` (`testFileRefusalV1`, `🔬️test-file/⌨️command/🟦️.ts`). Both wrap the existing pure parsers, so the refusal text is unchanged.
- New test in `🚪️door/🧪️tests/🟦️.ts`: "a light command refuses a call its parser rejects before any source snapshot is captured". It covers `typecheck`, `typecheck --dry-run` and `test-file` with no paths (no snapshot, three exit-2 refusals, and the usage text). It also checks that `typecheck a.ts` still reaches the snapshot hook.

## Files changed
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/🟦️.ts` (type `light.check`, check call in `runBuildDoorV1` before `ports.snapshot`)
- `.../🏗️build/🚪️door/🔣️.json` (`check` on the `test-file` and `typecheck` light rows)
- `.../🏗️build/🚪️door/🧬️schema/🔣️.json` (`Light.check` property)
- `.../🏗️build/🚪️door/🧪️tests/🟦️.ts` (new test)
- `.../🏗️build/🔬️typecheck/⌨️command/🟦️.ts` (`typecheckRefusalV1`)
- `.../🏗️build/🔬️test-file/⌨️command/🟦️.ts` (`testFileRefusalV1`)

## Verified-by
- `SEMIO_LANGUAGE=en repo test-file 🧰️framework/.../🚪️door/🧪️tests/🟦️.ts`: 15 pass, 0 fail (run 20261211T121726772Z-56117-amcn9d, exit 0). This includes the new test.

## Not done
- The installed `repo` binary (generation f8b89ec0b6f3) still runs the old door. Running `repo typecheck` with no path on the live CLI still captures the snapshot (run 20261211T122401994Z-68667-4m0xya took 81 s and printed the usage error last). The fix takes effect after an INSTALL, which is requested in `coordination.md`.
- Full-route commands that capture a snapshot (`cargo`, `test`, `run`-style root modes) still validate their arguments inside the build script after capture. The door has no pure parser for them in the same form. Not covered by this change.
