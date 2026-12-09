# Lane GI: graph refresh incident (g1-server, 19:35 UTC)

## Finding (the cargo-lock hypothesis is not what happened)
Graph inference does not run cargo. `cargoTargets` is static; the only `cargo metadata --offline --no-deps` in the tree is `ensureCargoLockV1` (build side, not graph). "cargo inferences" in the activity are projects tagged `language:cargo`. No read log contains a file-lock line.

Evidence in `.cache/f/runs/20261208T172722665Z-72428-xcrp5a/output.log`: every parked project says "waiting for a farm child to infer the owner ... (the host capacity governor holds a child while the machine lacks free memory) [children busy 1-2, queued jobs 5-9]". Farm accounting: 951 jobs, 11 024 s worked, cpuShare 0.127, queued 192 832 s, 47 lost, 212 failed, load 52-74. So the farm was starved (width 1-2 under a loaded machine), and the parent waited without any bound:
- `observe()` in `project-farm/🟨️.mjs` looped forever on `no child within 180 s` (only `failure:`/`lost:` were counted).
- `waitForChild()` looped forever.
- A job in the pool queue had no deadline (job timeout only armed after dispatch).
- The refresh maximum was 4 h and the stall rule (25 min) never fired because the 5 s progress heartbeat lines counted as progress.

## Fixes
1. Per-project deadline (schema `Policy.projectDeadlineMilliseconds` = 1 200 000 in `project-farm/🏊️pool/🧬️schema/🔣️.json`):
   - pool: a queued job not dispatched in time leaves the queue, answered `{lost:"queue deadline"}` (`QUEUE_DEADLINE_LOST_V1`, exported + d.mts);
   - project-farm: `dispatch`, `observe`, `waitForChild` throw the typed `graph.farm-job-failed` (new `jobDeadlineV1`, names the project) so the read sets the owner aside and goes on;
   - warm: `queue deadline` is terminal (no 3 retries).
2. Grant size (`🪪️graph-state/🙋️wanted/🛠️server/🟦️.ts`): the sizing peak was overwritten by the peak of every failed read, so one pathological read (stalled/too-long/overrun, tree peak ~9.5 GB) pinned the next grant at 10 496 MB. Now only finished reads and host memory kills (`memory-kill`, `killed`) update it; persisted peak is 5324 MB, so the next read asks 6144 MB. Ledger rule untouched. Schema description of `ServeState.peakMegabytes` updated.
3. Refresh deadline: schema `Server.refreshMaximumMilliseconds` = 3 600 000; `graphReadPolicyV1(policy, reason)` in `sidecar/🕸️graph/🔭️read/🟦️.ts` applies it to a refresh (watch verdict `too-long`, text, and `SEMIO_GRAPH_READ_MAXIMUM_MILLISECONDS` for the runner's hard stop). Requests keep 4 h.

## Tests added
- `project-farm/🧪️tests/⏱️deadline/🟦️.ts` (queue deadline answers and leaves queue; started job unaffected)
- `sidecar/🧪️tests/🕸️graph/🔭️read/⏳️refresh-deadline/🟦️.ts`
- `🪪️graph-state/🙋️wanted/🧪️tests/⏱️backoff/🟦️.ts`: new test, pathological read keeps the sizing peak.

## Not done / follow-ups
- Root throughput: farm width 1-2 and cpuShare 0.127 under load 67 means a cold full read is slow; a 20 min deadline will set aside starved projects instead of finishing them. Tune after observing.
- Language-agnostic oracle (py) not added for the new deadline tests.

## Verification
`repo test-file` (macOS g1-server and fleet workers):
- PASSED `sidecar/🧪️tests/🕸️graph/🔭️read/⏳️refresh-deadline` (2 pass)
- PASSED `🪪️graph-state/🙋️wanted/🧪️tests/⏱️backoff` (9 pass, includes the new pathology-sizing test)
- PASSED `project-farm/🧪️tests/⏱️deadline` (3 pass; first run failed because my fixture path was wrong, fixed to `🛑️hold/🧫️fixtures`)
- PASSED regression `project-farm/🧪️tests/🛑️hold` (10) and `🚧️no-inline` (8)
- `project-farm/🧪️tests/🏘️hub` and `🌊️wave-tally`: failed before my change too (A/B below), now PASSED after the fixture fix.
- `repo show projects` was NOT timed (a full read behind the loaded fleet was not attempted); the deadline behaviour is only proven at unit level.

## Follow-up: the two farm failures (A/B against HEAD)
- A/B: copied `project-farm` to a sibling `project-farm-head` (same depth, so the relative imports hold; a copy under `🗑️generated` would break them and the 256-char path rule), overwrote the four files I changed with `git show HEAD:`, ran hub + wave-tally there: the same 3 failures. Not caused by my change; the sibling copy is deleted.
- Real cause: the shared fixture `project-farm/🧪️tests/🧫️fixtures/🎟️grant/🟨️.mjs` writes a capacity grant row without `startMs`. The gate (`readLiveHostCapacityReservationV1` -> `isCurrentHostGrantV1`, `alive(pid, startMs)`) no longer accepts such a row as live, so `graphMemoryAllocationV1` answered `qualified:false`, `ownGrantPoolV1` returned undefined, no pool started and `prepare` returned `false` (hub: waits 30 s). Confirmed by printing the allocation in the test.
- Fix: the fixture writes `startMs: readProcessStartV1(process.pid)` (identity module). Also added the deterministic capacity options (`availableMegabytes`, `liveMegabytes`, `hostMegabytes`, `maximumWorkers:1`) to the farm open helpers of hub `open()` and wave-tally, the same pattern a peer staged in `🪆️captured`, so the suites no longer depend on the load of the host.
- Result: `repo test-file` hub + wave-tally: 2 passed, 0 failed. Other suites using the fixture (farm-close, retirement, release, ...) were not rerun.

## Final: every suite that uses the grant fixture (`repo test-file`, nine files)
- Helper options (`availableMegabytes`, `liveMegabytes`, `hostMegabytes`, `maximumWorkers`) in hub `open()` and wave-tally: DROPPED. Both pass without them (the `startMs` fixture fix alone was the cause), so the diff to those two tests is empty.
- Pass counts: wave-tally 2, hub 3, farm-close 2, warm-jobs 5, relieve 6, accounting 3, registry 3 (counts per file as reported), declined 1, captured 8 after the fix below. Nine of nine files PASSED; the final run of captured + hub + wave-tally: 3 passed, 0 failed.
- One more defect found: `captured` failed 2 tests (120 s timeouts) because a peer's staged edit made `project-farm/👷️worker/🟨️.mjs` import `📖️texts/🟦️.ts` statically; the captured loader refuses it (`captured-source-import-refusal`, declaringImage true, declared false, targetImage false: texts is not in the captured image). Fix: the typed refusal is now imported lazily on the init-missing error path only (`import(...).then(...)` in the worker), keeping the peer's typed refusal key. The peer who owns the typed-refusal migration should decide whether texts belongs in the image closure instead (`📥️source/🛗️zero-touch/🗂️closures`).
- Not run: farm suites outside the grant-fixture users (hold 10 and no-inline 8 passed earlier, before the fixture change).
