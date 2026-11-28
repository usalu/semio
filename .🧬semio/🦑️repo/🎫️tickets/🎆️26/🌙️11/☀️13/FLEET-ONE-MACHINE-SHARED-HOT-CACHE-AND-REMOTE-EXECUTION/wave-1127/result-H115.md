# Result H115: one repo daemon per machine, stuck-operation watchdog, cancel-first law (STAGED, not landed)

Stage for the landing train (H101): `/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H115/stage-H115` (15 new files, no live base, nothing existing edited). Kept scripts, sources and measurement tool: `T/🧰️scripts/H115/` (`measure.py`, `runw.sh`, `src/`). Land: `repo land check <stage>` then `repo land --wave "Wave 1127" --lane H115 --title "Machine daemon core and stuck-operation watchdog" <stage>`.

## 1. Measurements (this Mac, 2026-11-28 02:00-02:25, `ps`, read only)

The host has 32 GB (`hw.memsize`), not 16 GB; the worker Macs have 16 GB, so the same tooling takes twice the share there. Two snapshots 15 min apart (`T/🧰️scripts/H115/measure.py`):

| Role (processes) | Snapshot 1 | Snapshot 2 | Per process |
|---|---|---|---|
| `repo mcp` native launcher (3-4) | 18 MB | 30 MB | 5-11 MB (thin: it only spawns the CLI per tool call, `🔌️mcp/🖼️assets/🏗️build-surface.json` `limits.concurrent` 8) |
| per-call CLI front, `bun script.ts repo <verb>` (10-15) | 564 MB | 798 MB | 26-260 MB, 50-90 MB typical |
| graph worker, `bun --eval` immutable loader (4-5, one per graph read) | **3 615 MB** | 1 267 MB | 314 MB, 742 MB, 823 MB, **2 740 MB** (one `repo show projects`, 41 min, still running) |
| resident service host (`repo service host`) | 190 MB (3 hosts) | 85 MB (2 hosts) | 44-76 MB |
| service slice-pool worker (child of a host) | 1 184 MB | 747 MB | 450-1 184 MB |
| journal, graph runner/read | 46 MB | 157 MB | |
| **Tooling a client owns (sum of the above)** | **5.6 GB** | **3.1 GB** | = the "~4 GB of the host" |
| not counted: sidecar roles (24 processes: agent x10, scheduler, cache 837 MB, spool, graph, ready, pool), replica supervisor 400-541 MB, unit-cache | ~1.8 GB | ~1.9 GB | |

Findings behind the numbers:
- **Three service hosts at once.** The resident service identity is (implementation digest, checkout root, state root) (`📨️protocol/📍️endpoint/🏠️host`). Every landing changes the digest, so a new host (plus a warm slice-pool worker) starts and the old one idles 30 min (`idleSeconds 1800` in `host-*.json`): **40 `host-*.log` files in three days** (11-25 to 11-28), 2-3 alive at any time, each with its own warm graph.
- **CLI calls that cannot reach a host do the work themselves**: `forwardCommandV1` falls back in process (`handled:false`), and every in-process read loads the graph into its own `bun --eval` worker: that is where 2.7 GB comes from. N clients = N x (CLI front + graph worker).
- A graph read (`repo show projects`, pid 65281) has been running for over 40 min with a 2 GB worker and the checkpoint file shows no end: no one names it (see watchdog).

## 2. Design: one daemon per machine and user

Principle: reuse what exists (frames, capabilities, governor, cancel, progress in `🏡️resident`), change only the identity and add the memory plan.

| Aspect | Today | Design (staged core in `🏡️resident/🏠️machine-daemon`) |
|---|---|---|
| Identity | digest + checkout root + state root | `daemonTagV1(snapshot, user, state)`: **sealed tool snapshot id (H94)**, user, machine state root. Checkouts are per request (`hello.client`/`request.cwd`), not part of the identity. Socket path rules unchanged (<= 96 bytes, `XDG_RUNTIME_DIR` or `TMPDIR`, short fallback, Windows pipe). |
| Code | live tree: every landing = new digest = new host | H94 snapshot is the daemon's code: a landing changes nothing until promotion; `planDaemonHandoverV1(wanted, daemons)`: the daemon of the promoted snapshot is retained, a new one started if none, busy older ones **drain** (finish in-flight, accept nothing new, at most `drain.milliseconds` 5 min), idle ones stop. Warm state is rebuilt from the published graph generation (H102), not copied. |
| Clients | `repo mcp` (native) spawns `repo <verb>` per call; CLI forwards to a host or falls back in process | Thin clients over the local socket with the existing protocol (`hello`, `request`, `cancel`, `progress`, `result`). CLI: the fallback becomes "start the daemon, retry", never "load the graph here" unless `--no-daemon`. MCP: the Rust launcher connects to the socket itself and maps tool call -> `request`, MCP `notifications/cancelled` -> `cancel` frame, `progress` frames -> MCP progress (H96 rate/ETA) : no bun process per call. |
| Attribution | agent in the token/hello | `createDaemonClientsV1`: `open(connection, {agent,pid,worktree})` refuses anonymous names (`""`, `anonymous`, `unknown`, `default`, bad pattern) in both languages; every request is an operation `<connection>:<id>` with its own signal; `summary()` per agent (clients, operations); the existing lane-fair governor keys on the agent. |
| Cancellation | `cancel` frame | unchanged, plus: **closing a connection cancels all of its operations**, `cancelAgent(agent)` for the operator, queued requests cancel while queued (governor). |
| Memory | unbounded per process | `planDaemonMemoryV1`: budget 1 GiB = daemon base 96 MiB + 12 MiB per thin client (measured 5-11 MB) + warm worktree state + declared graph reads. Idle worktrees are released after 10 min; under pressure the least recently used idle worktree goes first, **never one with a request in flight**; reads are admitted while they fit the 256 MiB read reserve, one oversize read runs alone, otherwise it **waits** (deferred), and a read that cannot fit even alone is **refused with numbers** (EN/DE). The daemon applies the plan after every request and each second; `fits:false` is reported as an alarm, never hidden. |
| Watchdog | none | every daemon request is registered as `daemon-request` operation (stages `admit`, `execute`, `reply`) in the watchdog registry; the daemon runs `scanWatchDirectoryV1` every 15 s. |

Budget arithmetic (test `one gibibyte holds for 1 to 64 clients`): 64 thin clients = 96 + 768 = 864 MiB, leaving one 64 MiB worktree floor, so 64 is the supported maximum (`budget.maximumClients`); 12 clients with one 200 MiB warm worktree = 440 MiB against a measured per-process model of 12 x (60 MB CLI + 314 MB smallest graph worker) = 4.5 GB. **Target <= 1 GB for N clients holds as an enforced policy; it is reachable in practice only when graph reads are narrow** (H102 incremental publication, H38/H56 narrow reads): a full-graph `show projects` read of 2.7 GB would be refused or run alone by the plan instead of silently taking the host.

### Migration order (each step independently landable)
1. (staged) identity + plan + clients table + hand-over.
2. `hostEndpointsV1` -> `daemonEndpointsV1` in `📨️protocol/📍️endpoint/🏠️host` and `checkoutRootOfV1` moves to the request (`🏛️service`: `createResidentServiceV1` holds one `createWorkspaceStateV1` per worktree, keyed by the canonical root, in a `Map` governed by the plan).
3. Service code from the H94 snapshot (`resolve` returns the run folder; the launcher `repo service host` runs from it); hand-over on promotion.
4. CLI fallback "start + retry" instead of in-process graph load; MCP launcher speaks the frames natively (Rust; needs a cargo gate: **not staged**).
5. Remove the per-digest hosts and the 30 min idle linger.

## 3. Stuck-operation watchdog (staged: `🩺️watchdog`)

- Every long operation calls `beginWatchedOperationV1({directory,kind,agent,stages?,signal?})`, `stage(id)` per stage, `beat(progress?)`, `end(outcome)`; the record is one JSON file replaced atomically (`🗄️store`, at most one write per second on beats). Default stage budgets per kind live in `🔣️.json`: `land` (gates 30 min, slot-wait 70 min, ...), `run`, `test-file`, `graph-read` (load 5 min, resolve 10 min, publish 2 min), `ready-stage`, `daemon-request`. A stage without a budget uses the fallback (10 min) and the message says "undeclared".
- `scanWatchV1` (pure): **orphaned** = process gone and silent for 15 s; **stuck** = over the stage budget and no beat for 30 s; **slow** = over budget but still beating. English and German sentence per finding, e.g. `show-projects-1 (graph-read, agent H12) is stuck at stage load: 37 min 00 s in the stage, budget 5 min 00 s, no sign of life for 37 min 00 s.` / `... steckt fest in Stufe load: 37 Min. 00 s in der Stufe, Budget 5 Min. 00 s, seit 37 Min. 00 s kein Lebenszeichen.`
- Fleet status: `🚢️fleet/readFleetWatchV1` answers from the registry alone (no process asked, milliseconds) in the row shape of `🚢️fleet-status` `Finding` (`operation-stuck`/`operation-orphaned` alert, `operation-slow` warn) plus source row `watchdog`.
- **Hooks not yet staged (closed/hot files, land after this stage):** (a) `🚢️fleet-status`: source id `watchdog` + two messages in its schema, concat these findings in `aggregate` before sorting (3 closed files: schema, `🟦️.ts`, `📥️readers`); (b) instrument the first operations: `repo land` (`timed()` in `🚉️land/🔬️gates` becomes `runWatchedStepV1`), graph reads (`graph-server/read-record.json` already has `beatMs`), ready stages, daemon requests; until then nothing registers, so the watchdog names nothing.

## 4. Cancel-first law (staged: `🩺️watchdog/🧪️tests/⚖️cancel-first`)

Law: for a job that is a table of steps, a cancellation placed before step k means step k and every later step does **no work** and the job reports cancelled (never failed/passed), leaving no locks. `runWatchedStepV1` makes it structural (`stage()` checks the signal before the stage is entered). Tables checked: the watchdog's own runner (6 steps, k = 0..5) and the **real gates of `repo land`** driven through `landRunV1` with counting ports (typecheck, bench): **both hold today** (`timed()` and `guard()` in the land flow already check first), including the pre-aborted case and no left-over lock. A negative control proves a rogue step is observed. Not yet in the law (add one table each): scheduler jobs, units/preparation, ready stages, H94 tool gates, offload.

## 5. Verification

- `T/🧰️scripts/H115/runw.sh watchdog|daemon` (bun in a scratch tree with symlinked live modules): watchdog 11/11 + cancel-first 3/3, daemon 11/11 (also `./⚖️cancel-first/🟦️.ts`).
- Language-agnostic oracles (Python, `🐍️oracle.py`): scan on 12 boundary + 300 random cases including the EN/DE text and durations; daemon tag (also `shasum -a 256`), endpoint path rule, memory plan on 400 random moments, hand-over. Third parties: Ajv beside the repository validator with the same mutations, `shasum`, Python hashlib.
- Registry atomicity: three real writer processes (one dies without ending) replace their records 1 500 times while a reader parses continuously: 0 invalid reads, the dead one is named `orphaned` by the real `kill(pid,0)` liveness.
- `repo land check` (final run): debug-lines, dangling-imports, typecheck (18.7 s) and tests (7.5 s) passed; rust and suite-law skipped (nothing touched); "All gates passed for 15 file(s) in area(s) resident, watchdog; nothing was applied". An earlier run failed on one type error in a test file, fixed.

## Unverified / not done
- **No server code**: the daemon process (accept loop, per-worktree state map, apply-plan timer), CLI "start + retry", the Rust MCP launcher talking frames, H94 `resolve` for the service run folder, and the fleet-status wiring are designed above, not staged. What is staged is the testable core (identity, plan, clients table, hand-over, watchdog, law).
- The 1 GiB target is a policy with a proof of its arithmetic; the real resident size of graph state (what `warmBytes` and read `declaredBytes` will be) was not measured per worktree: `measure.py` shows only process RSS.
- Windows pipe naming and path limits are covered by tests of the pure function, not run on Windows. Windows liveness uses `kill(pid,0)` (works in Node/bun on Windows).
- No operation is registered by existing code yet; `taxonomy emoji` to check at landing: `🩺️watchdog`, `🗄️store`, `🚢️fleet`, `⚖️cancel-first`, `🏠️machine-daemon`.

## Land check

Final `repo land check`: all gates passed for 15 files (areas resident, watchdog); rust and suite-law skipped (no Rust source, no suite table). Queued to H101.
