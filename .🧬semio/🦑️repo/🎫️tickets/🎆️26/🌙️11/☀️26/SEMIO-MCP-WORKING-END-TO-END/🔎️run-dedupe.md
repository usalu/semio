# Run dedupe: join identical runs, serialize changed ones

## Finding
`repo run` (and the MCP `run` tool, which uses the same invocation) already single-flights through the host scheduler: key = command line without presentation flags + SHA-256 fingerprint of the plan's task keys. Identical requests join (shared log, progress, exit code). The gap: when inputs change between two requests (agents edit constantly) the key differs, so the scheduler ran both builds concurrently (up to maxConcurrent) -- the observed three `framework-os-mcp-rs:build` and two `repo-mcp:install` (the latter is already keyed by identity alone).

## Contract (schema: scheduler `Policy.serialLanePrefix`, `...scheduler/🧬️schema/🔣️.json`)
- Identity = command line without presentation flags and without plan fingerprint (project:target:configuration and args; machine-wide targets by operation+target).
- Identical identity AND identical inputs: joins the in-flight (or queued) run. Joiners stream progress and take its exit code.
- Same identity, inputs changed since the in-flight run began: new key, queues in the serial lane `serial:<sha256(identity)>` (capacity 1) behind the in-flight run, then runs on its own newer snapshot. Edits landed after the first snapshot are never lost; two runs of one identity never overlap. Identical requests among the queued ones join that queued job.
- Cancelling a joiner cancels only its own ticket; the run is cancelled only when no live participant remains (existing scheduler `settle` semantics, now tested).
- Excluded: `privateOutput` runs and merged-group jobs (own keys/semantics); `watch` and plan-only bypass the scheduler.
- No process is killed by this; nothing is preempted.

## Implementation
- `scheduledSerialLaneV1` (invocation/schedule) sets `lane` on every scheduled invocation; `schedulerLaneLimitV1` (scheduler core, TS), `lane_fits` (Rust tick) and the Python oracle give a `serialLanePrefix` lane capacity one without listing it in `sharedCompilerLanes`.
- Tests: scheduler fixture scenario `serial-lane-same-identity-queues-behind` (TS vs independent Python oracle); single-flight fixture `laneGroups` + oracle `lanes`; two bun concurrency tests (identical join = 1 execution, changed inputs serialized with max overlap 1; joiner cancel keeps run). 22 + 43 tests pass via `repo test-file`.
- Rust tick change is not compiled here: `repo cargo` refused to start (tool registry untrusted on this host).

## Not done / follow-ups
- Each client still requests its own plan from the graph service before the join; joining before planning (key by identity + cheap input digest) would save that read but needs a pre-plan digest. Queued superseded runs (B queued, C newer arrives) both run in order; coalescing them to the newest is a possible refinement.
