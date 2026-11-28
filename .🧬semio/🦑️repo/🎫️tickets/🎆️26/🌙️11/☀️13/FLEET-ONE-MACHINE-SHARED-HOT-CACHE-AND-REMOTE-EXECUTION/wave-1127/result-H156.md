ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H156/stage (supersedes SP/H150/stage; lands after SP/H133/stage-mcp; gate check pending (train))

# Result H156: H150 proven, operations run in a warm one-shot worker pool

## 1. Proof of H150 (worker overlay, `T/🧰️scripts/H156/make-proof.py` + `offload-proof.ts`, slot-guarded)
- New `⚙️operation` test: 5/6 first run; the one red was a test bug (forged-token string failed the schema pattern before the capability check). Fixed in the stage: 6/6.
- Neighbours on the overlay: `🛑️cancel` 37/37, `🔐️capability-token` 6/6, `🏊️delegate` 7/7 (with my pool edits). `🌐️host` 38/39: the red (`slice worker pool > an owned readiness client...`) is identical on an overlay of LIVE files without any stage, so it is an overlay artifact (live path passes 39/39). `🔖️revision` red only because the overlay checks `serviceRevisionFiles` against the live tree where the new modules do not exist yet (lands with them).
- Overlay tool bug found and fixed: the import rewriter changed text inside fixtures that tests write (looked like product failures in delegate and my tests).

## 2. Go end to end (no stubs)
- `gocheck.py` flattens the REAL `workspace` and `sandbox` modules (member dirs = files of one package, as the canonical build does) and the live mcp members; only `🗄️repository` and `🧩️component` (import cli/providers/tickets) are left out. So the stubs of H150 were not needed. 23 existing daemon tests pass with the real packages, `-race` clean.
- New `🧪️tests/🛰️daemon-client-e2e/🐹️.go` + harness `🧩️host.mjs`: the real Go `DaemonRunner` against the real TS resident host (started by `bun`, real unix socket/pipe, descriptor, key file, minted capability) with a fake operation port. 3 tests: progress/output/exit/authored env only; `mcp` refused with the true code in EN and DE; context cancel -> cancel frame -> operation cleans up (exit 130). No sleeps (cancel is triggered by a progress frame; I also removed the two `time.Sleep` of the H150 tests). `-count=3 -race` green. It needs the staged host: set `SEMIO_RESIDENT_DIR` or land after the host stage (default is the live resident dir); skips if `bun` is missing.

## 3. Warm operations (the saving)
- Design: not the resident executor (its `run` serves `run <id>` only and process-wide state is merely restored, never proven re-entrant). A warm pool of one-shot workers: a process that already holds the CLI module graph (`SEMIO_WARM_MODULES`: door main, restart, `📜️script.ts`) waits on fd 3 for one request `repo <argv>`, runs it and ends. Isolation = a fresh process per operation (test: env, globals, module state, cwd of one never reach the next; pid differs). New `🏡️resident/⚙️operation/🔥️warm` (`createWarmOperationPortV1`, `planWarmOperationsV1`, `operationFitsV1`), used through `ports.operations`; cold children of the H150 port when no worker is ready or the worker vanished before starting.
- Bound by the plan: idle size = min(policy size 2, floor((min(25 % of budget, budget - host - slice workers) - running) / 115 MiB)); an operation is refused with numbers (`memory`, retry later, EN/DE) when host + running + one more exceeds the budget (a single one always runs); recycle: idle worker older than 5 min, all idle after 64 operations, never more live bytes than 512 MiB (pool reports the rss each worker had when ready). Windows: no workers (cold). Pool starts lazily on the first operation.
- Progress (typed `[script]` lines), cancellation (SIGINT then SIGKILL after grace), typed bilingual faults `operation-memory` and `operation-worker-lost` (killed by a signal nobody sent after start: retry never). Also fixed in the shared pool: `run` resolves on `close`, not `exit` (last output chunk could be lost).
- Edited live files: `🏊️delegate/🟨️.mjs/.d.mts` (additive options, `setSize`, `memory`, ready line carries rss; old `ready` still accepted), host service (two refusals), schema (`operation.warm`, 2 messages, revision files), command host wiring (+close at stop).
- Tests (9, all green on a worker): warm run without process start, fresh worker per op, progress/exit, cancel and lost-worker fault, cold fallback, vanished worker/memory refusal, recycle by age/count/bytes, plan vs a Python model on 402 cases, and through the host over a real socket.

## 4. Measurement (worker g1-m01, deterministic bench `T/🧰️scripts/H156/bench.ts`, 5 runs each, same argv/env; stdout and exit code equal to cold in all)
| argv | cold `bun script repo` | warm, no modules | warm, modules |
|---|---|---|---|
| `--help` | 24 ms, peak 36 MiB | 13 ms | 7 ms |
| `tools list` | 173 ms, peak 108 MiB | 171 ms | 39 ms (4.4x) |
Idle warm worker: 20 MiB without modules, 101 MiB with the module graph (2 kept = about 200 MiB, inside the 25 % share of 1 GiB). Cold costs nothing while idle but 36-108 MiB per call; warm moves that cost to the pool and bounds it. Limit: graph-reading verbs were not measured.

## 5. Unverified / for the train
No `repo land check`, typecheck of the TS wiring (only `bun build --no-bundle` syntax). Stale window: modules preloaded up to 5 min old. `📥️source/🔏️closure/🧪️tests/🔥️warm/🏊️pool.ts` (other user of the pool) not run. H118's host memory plan should add `operations.memory()` rows after it lands. Windows untouched. Proof folders and generated output deleted.
