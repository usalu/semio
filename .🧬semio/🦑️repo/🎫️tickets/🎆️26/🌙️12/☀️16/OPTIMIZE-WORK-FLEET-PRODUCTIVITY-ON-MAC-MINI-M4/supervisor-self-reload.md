# Supervisor self-reload

## How the supervisor is run and respawned

- `runReadyV1` is only called by `runReady` (`🛰️sidecar/🚦️ready/🟦️.ts`), which the sidecar dispatcher `runRemoteExecutionSidecarV1("ready")` (`🛰️sidecar/🟦️.ts`) loads.
- The replica daemon supervises one small launcher per role (`runRemoteExecutionSidecarLauncherV1`). The launcher runs the role as a child (`SEMIO_SIDECAR_CHILD=1`) and starts it again by itself, 500 ms later and from the worktree code, when the child ends with exit status 75. Any other status goes through the crash ladder (15 s, 30 s, 1 min, 5 min). The launcher code is platform neutral (macOS, Linux, Windows).
- A restart for new code already existed at the sidecar layer: `createSidecarRestartV1` watches the import closure of the role (`createSidecarClosureWatchV1`). The ready role counts everything below `/🌐️remote-execution/` as its own code, including `READY_STAGES_V1` (it is the ready schema). A change is debounced (quiet 120 s, at most 600 s), then the child drains, ends and sets `changed`, so `process.exit(75)`.
- What it cannot do: it waits for quiet or 10 minutes, it needs a live event loop, and a restart can land on a tree that has already changed again.
  The store evidence shows that. On g1-m03, g1-m10, g1-m12 and g1-m14 the running ready child reports `current:false` in `sidecar-code.json` about 50 s after it started, so the tree is edited continuously and a child is always behind. g1-m14 also stopped publishing (`ready.json` and `sidecar-code.json` unchanged for 10 minutes, `stageCount: 5`), a wedged process that cannot reload itself; the launcher silence watch (`readyRestartDecisionV1`) is its only way out.
- Separately, the same record shows crashes on half-written trees (`undefined is not an object (evaluating 'schema.definitions.SourceRootInputs.const')`), so reloading must wait for a settled tree.

## Change

Schema first, `🚦️ready/🧬️schema/🔣️.json`:
- `Policy.supervisorReload`: `quietMilliseconds` 60000, `maximumDeferralMilliseconds` 300000, `minimumIntervalMilliseconds` 300000.
- New refusal code and bilingual text `supervisor-code-stale` (EN and DE) in `Texts` and in the `Refusal` enum.

Code:
- `🚦️ready/🟦️.ts`
  - `readyModuleCodeNowV1()` (uncached digest of the source and schema below the ready module directory, tests excluded); `readyModuleCodeV1()` is now the cached first reading.
  - `readySupervisorReloadV1()` is the pure rule. Verdicts are `same`, `waiting` (younger than the minimum interval since the start), `settling`, `reload`. A difference reloads after it stayed unchanged for the quiet time, or after it lasted the maximum deferral. A digest that goes back to the start digest cancels the wait. Since a process compares against its own start digest and cannot reload before the interval, a restart happens at most once per digest and never faster than the interval.
  - `runReadyLoopV1` looks at the top of each turn, which is the boundary between stages and never inside a running stage. On `reload` it writes the refusal `supervisor-code-stale` into `ready.json`, flushes the record (new `status.flush`), says it in both languages, sets `work.reload` through the new port `ports.supervisor` and returns.
  - `ReadyCodeV1` gets `supervisor-code-stale`.
- `🛰️sidecar/🧰️shared/🟦️.ts`: `SidecarWorkV1.reload`.
- `🛰️sidecar/🟦️.ts`: the child exits with 75 when `changed || work.reload`, so the existing launcher respawn path (no second process manager) starts it from the tree.

Test: `🚦️ready/🧪️tests/🔄️supervisor-reload/` has `🔣️.json` (vectors), `🐍️.py` (independent oracle that reads the schema policy) and `🟦️.ts` (the vectors against TS and Python, and a loop test).
