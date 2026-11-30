# Component model on demand: why `artifact_create s.stdio.txt` stayed `PLUGIN_UNAVAILABLE`

## Reproduction
Fresh server via `🐍️probe-flow.py 🧪️flow-stdio-txt.jsonl` (`artifact_create {kind:"s.stdio.txt"}`, 80 attempts, 30 s apart). The stderr (`🗑️generated/probe-stderr2.txt`) shows the wiring is right: `[semio-os-mcp] building the component model of plugin stdio` appears on the first refusal, so the missing-model reply shape matches `readMissingMcpModelV1` and `fromServer` calls `noteMissingModel` (the `answered()` early return only concerns discovery ids, never `tools/call`). The build then failed:

```
[semio-os-mcp] Error: Cargo artifact build failed: ...mcp/📦️packages/🦀️rust/Cargo.toml
[semio-os-mcp] refresh failed: staging exited with status 1
[semio-os-mcp] component model failed for plugin stdio: Original process admission closed - first failure: Cargo artifact build failed: ...
```
and every later refusal repeated the same `Original process admission closed` failure.

## Root causes
1. **A failed in-process build closes the launcher for good.** The launcher runs the owned native build (`buildMcpArtifactV1`) and the model build (`buildMcpComponentModelV1`) inside the one process invocation. A failure thrown through a tracked operation becomes the first failure of the whole process birth (`track`, pinned by `☣️retry-after-tracked-failure`), so every later admission (the retry, the model build, `withMcpComponentEnvironmentV1` for the swap) is refused with `Original process admission closed`. After one transient failure (memory warden cancelling units on this 16 GB host, a concurrent edit) the launcher could never build anything again, and the cause was hidden behind the generic outer message.
2. **Gateway dedup state outlived the build.** `models` (the set that dedups builds) was only cleared when a build threw. A build that finished (`changed` or `unchanged`) left the plugin in the set forever: no later refusal ever started a build again, and nothing recorded why, so the reply kept promising "the launcher is preparing it" with no build running (this is the live symptom: no build process, 30+ minutes). A published model that the swapped-in server still reported missing had the same dead end.
3. Failure reasons carried only the first line of the outer error, not its cause chain.

## Fixes
- `🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts`: `withContainedScriptInvocationV1` (exported by the package `🧭️routing/🟦️.ts`): an attempt in its own contained scope answers a thrown failure as a value (`ScriptContainedResultV1`) and seals failure propagation at its boundary, so the process stays open for the next attempt. Cancellation and joining are unchanged.
- `🌉️mcp/🟦️.ts` (`servePublishedMcpStdioV1`) runs each model build contained; `🎛️commands/🛠️dev/🟦️.ts` runs the native stage build contained. A failure is rethrown outside the scope, so the gateway reports it and the next refusal retries.
- `📡️stdio/🚪️gateway/🟦️.ts`: a missing model always triggers a real build (the dedup entry lives only while that build runs, whatever its outcome). A build that publishes nothing loadable, or a published model the swapped-in server still reports missing, is remembered with a truthful reason (`unchangedReason`, `invisibleReason` in `🧬️schema/🔣️.json`); refusals relayed by a server older than the last publication are passed on untouched (no rebuild storm). Failure reasons and stage errors log the whole cause chain (`describeMcpFailureV1`). Progress and cancellation: builds still receive the session signal and log through the launcher log.

## Tests
- `📡️stdio/🚪️gateway/🧪️tests/🔣️.json` + `🟦️.ts`: two new model journeys (nothing-loadable build reported and rebuilt; published model still missing in the swapped server is rebuilt, older servers ignored). All gateway tests pass (`repo test-file`).
- `🏃️process/🧪️tests/☣️retry-after-tracked-failure/🟦️.ts`: a contained attempt carries the failure back and the process stays open for attempts 2 and 3.

## Second gap: launcher builds ran without a capacity grant
With containment the retries ran, and the next failures were the host memory warden cancelling the preparation children (`cargo:selected-dependencies`, `repo dependencies ensure`) with SIGTERM, reason `unadmitted` (`~/Library/Caches/semio/host-capacity/warden/alarms.jsonl`: "it runs without a capacity grant and the host cannot carry it"). `unadmittedWardenRootsV1` treats a heavy tree as admitted when a process among its ancestors holds a live grant (by pid); a foreground `repo run` holds one through `withHostCapacityV1`, the long-lived launcher held none.

Fix: `🌉️mcp/📡️stdio/🎟️capacity/🟦️.ts` (`withMcpBuildCapacityV1`): every launcher build (dependencies ensure, native publication, catalog stage, each model build) runs under a retained `command` grant requested through the same gate as `repo run` / `test-file` (`withHostCapacityV1`, queueing and `[capacity] waiting ...` lines go to the launcher progress), held by the launcher pid, carried in the process environment so nested admissions inherit it instead of booking twice, restored afterwards, one build at a time, wait cancelled by the session signal. Wired in `🌉️mcp/🟦️.ts` (model builds) and `🎛️commands/🛠️dev/🟦️.ts` (all stages). Test `🎟️capacity/🧪️tests/🟦️.ts`: the build requests a retained `command` grant with the session signal, the grant is in the environment during the build and gone after, the warden law reads a cargo child of the launcher as unadmitted without the grant and admitted with it, a cancelled wait never runs the build, builds are serialized (passes).

Live check: `[capacity] waiting ... for command` / `[capacity] admitted command ...` now appear in the launcher stderr and no `unadmitted` cancel follows.

## Final live result (probe-stderr9)
With containment and grants in place the stdio model build now runs under a grant (`[capacity] admitted command`), is no longer cancelled by the warden, and fails truthfully with its real cause instead of repeating `admission closed`:

`[semio-os-mcp] component model failed for plugin stdio: Rust crate Source boundary exceeded before compiler: semio-framework-3d-brep-boolean (active lines 4081/4000)`

This is a deterministic source-size refusal in a crate of the stdio closure that another workstream is editing (the 3d brep boolean crate is 81 active lines over the 4000 limit); it is outside this ticket and was not touched. Earlier attempts failed on transient churn of other agents (`crateKey is not defined` in the unit-cache lane code, preparation status 75). `artifact_create s.stdio.txt` therefore still answers `PLUGIN_UNAVAILABLE`, now with the failure reason as its summary (cause `model-build-failed`, retryable) instead of a false "preparing". `s.note.note` not attempted.

Next step: bring `semio-framework-3d-brep-boolean` under 4000 active lines (split a module), then rerun `🐍️probe-flow.py 🧪️flow-stdio-txt.jsonl`.
