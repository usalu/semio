# Optional SDK probe job journey

`capability-census.mjs --journey=probe-job` creates a fresh `os.agent.probe/v1` artifact via the configured MCP SDK session. It requires the succeeded create result to expose different nonempty `jobId` and `jobHandle`, reads the owned handle using `job_get` and `semio://job/{jobHandle}`, compares both exact snapshots, rejects a raw ID with `NOT_FOUND`, rejects cancellation of the completed job with `PRECONDITION_FAILED`, and re-reads the unchanged snapshot. The final report records the checked facts, not the handle or internal ID.

The current Rust `artifact_create`, `JobAccess`, `job_get`, resource handler, and `JobRegistry::request_cancel` define these outcomes. The census writes its optional catalog record and success JSON only after all journeys succeed, under a newly created isolated folder; a failure may leave intermediate workspace data there but no accepted census artifact. The ordering test is a source-level guard, not a live gateway execution.

Seven Node fake-port and publication-order tests pass, and the independent SQLite oracle validates the six neutral fixture cases. No live MCP or model was run for this change. After the genuine native publication is ready, run from the repository root:

```sh
repo tools exec node -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/capability-census.mjs --journey=probe-job
```

This invokes the configured gateway and can build or start real services. The existing default census does not run this journey unless explicitly selected.
