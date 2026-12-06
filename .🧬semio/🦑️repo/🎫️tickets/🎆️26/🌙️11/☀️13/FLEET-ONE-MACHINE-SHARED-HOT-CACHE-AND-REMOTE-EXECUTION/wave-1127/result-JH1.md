ready to land: /Users/ueli/semio-wave-sp/1204/JH1/stage

# JH1 - durable job handle and one timeline per run (wave 13, rank 5)

Stage: 20 files (8 new, 12 modified), 12 bases, no deletes. Queued as `JH1` (no `after`: D1 files are not touched). Precheck prints OK for JH1.

## Landed in this stage (items 1, 2, 5)
- Job id = run id (`.cache/f/runs/<id>/`). Per-run files, one writer each: `job.json`, `launch.json`, `beat.json`, `executor.json`, `cancel.json`, `cause.json`, `receipt.json` (first writer wins via temp file + linkSync).
- `repo job start|status|attach|cancel|list` (door light command, kernel runtime). `start` spawns a detached supervisor that owns the child; the starter may die at any time. `attach` relays output and exits with the job's exit code.
- Join: identical key (inputs + goal) under a mkdir lock joins the running job instead of starting a duplicate.
- Cancel from any agent or session; an orphan whose supervisor died is adopted and settled.
- Typed causes: drift, preemption, warden, compile, test, lease-loss, cancel (plus succeeded/failed/unknown) with first actionable diagnostic in en and de. Distinct typed diagnostics for `heartbeat-lost` and `stale-readiness`.
- Owner and agent tag in the job record and status (agent from `currentAgentSessionV1`).
- Door: `startJobHeartbeatV1` in the main entry; restart path notes cause `drift`.
- Profile: new `profileRunningPhaseV1` (open-phase stack); `profileCurrentPhaseV1` wording unchanged for its ~10 consumers.
- Ripple: catalog `job` op, `OperationName` enum, requires fixture (also fixes pre-existing missing `stage`), regenerated en/de help fixture.

## Tests
- `🎫️job/🧪️tests/🟦️.ts` 12 tests + Python oracle `🐍️.py` + shared fixture; `🛰️cross-process/🟦️.ts` 5 tests: start in one process, observe from another; kill the first, second still recovers the true terminal result with no duplicate run; heartbeat loss and stale readiness each typed; CLI verbs.
- Profile tests +2. All green in the overlay (direct bun, nice 15). Stage-restricted tsc: no errors in JH1 files.
- Real run (`job start -- limits --all`): status polled while running showed phase prepare then run `tool.limits`, heartbeat age under 7 s, finished state with receipt; `limits --help` attach exit 0.

## Measurements
- Before: no job verb; a run dies with its starting process; phase = last started.
- After: job command closure 21 modules / 110,527 bytes, no heavy groups (leases entry, same tracer: 50 modules / 530,755 bytes). Cross-process suite ~7.7 s.

## Not run / known limits
- Pre-existing live reds, not touched: door test "build CLI derives its dependency provisioning" (needs `buildOperationRequiresV1` text), startup law "help reached heavy groups" (routing/workspace) and the Cargo execution contract test.
- No startup-law row in this stage (20-file budget); row drafted at `/Users/ueli/semio-wave-sp/1204/JH1/work/startup-with-job-row.json`.
- No MCP surface yet.
- A signal to the supervisor without a cancel marker leaves the job as `lost` (honest, typed), not `cancel`.
- The detached child's output log is not capped at the 256 MB bound.

## Plan for the rest
Stage 2 (after JH1, and after D1):
- D1 integration: compile/test causes via `noteJobCauseV1` from D1's `FirstDiagnosticReceiptV1`.
- Hint writers for warden, preemption, lease-loss; signal typing in the interruption module.
- Startup-law row (measured about 21 modules / 110 KB; propose budget 40 modules / 300000 bytes).
- MCP build-surface tools job_status, job_attach, job_cancel (one-to-one with the verbs).

Stage 3:
- Capacity status owner/agent tags (Rust `📋️status/🦀️.rs`, grant record schema).
- Scheduler ticket to job link: queue and admission phases, reservation, `nextAdmission` condition in the record.
- Accepted-generation comparison on join.
- Native child phases relayed to the parent's structured progress (item 6).
