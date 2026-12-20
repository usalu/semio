# Handover: Saturate Work Fleet / Distributed Play Build (2026-12-20 ~15:10 CET)

Paste the prompt below into a new session.

---

## Prompt

You are continuing ticket `2026/12/17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE` (folder `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/`, abbreviated T below) in `/Users/ueli/Documents/semio`. Follow `CLAUDE.md` strictly: no git commands that modify the tree, no worktrees, never edit `AGENTS.md`, re-read files before editing (live-replicated shared worktree, last-writer-wins), schema-first with JSON vectors + an independent oracle, write reports as markdown in T, close the ticket with `ticket_close` only when done. You are the only agent session on the coordinator g1-server (192.168.178.70, 10 cores, 32 GB); dozens of other agents edit the live tree concurrently.

**Goal (user's /goal):** monitor all workers (power, CPU, memory) and build `@semio-tech/semio-tech-play` (`🏢️semio-tech/🎡️play/dist`) as a distributed, coordinated build across all free workers over remote execution with the remote cache; never idle, stay saturated, act autonomously, fix fundamental issues found on the way. Coordinate with Opus; use Sonnet agents for medium/high tasks and Haiku agents for read-only audits.

**Always** prefix `repo` CLI calls with `env -u SEMIO_SEALED_PARTITION_PIN -u SEMIO_SEALED_PARTITION_DIGEST -u SEMIO_SEALED_PARTITION_ROOT -u SEMIO_SEALED_WORKSPACE_ROOT` (spelled out; zsh does not word-split a variable). Promote: `SEMIO_REPO_SEAL=promote env -u … repo doctor --only=tools --language=en` (retry on lock contention). Roll TS code to workers: `repo fleet collect --all --what=implementation`, then `--what=implementation-refresh` only for idle workers (check `repo remote-execution status`). Native (Rust) changes need `repo run repo-mcp:install`; workers then adopt green receipts. Never write `pgrep -f` wait loops on strings your own shell contains (they self-match).

### State now
- **Engines:** graph, editor, surface, flow are built and published to `.cache/b/p/m/browser/release/<engine>`. Puzzle engine wasm is still missing.
- **Play passes:** 0 of 28 component passes finished. Still to do: the transpiler, `modules.ts`, `vite.sh` (scripts in `T/🗑️generated/play-native/`), and the second cached run.
- **Local builds on the coordinator** (build agent, script `play-job2.sh`, `--offline`, no `--locked`, retries transient peer-rewrite errors):
  - `hub-subset-8` (41 independent hub components, wasm32-wasip2)
  - `puzzle-wasm-4`
  - Results go to `T/🗑️generated/play-jobs/summary.txt`, logs next to it. Earlier attempts failed only on lock drift and peers' in-flight edits.
- **Remote builds:** the remote `cargo build` verb exists (`play-remote-cargo.md`), returning `.wasm` via CAS into `T/🗑️generated/play-native/<pass>/t/…`.
  - Driver: `play-remote-cargo-forever.sh`, kept alive by `play-remote-supervisor.sh` (started 13:57Z, 72 h).
  - Passes covered: `w-puzzle`, p-10..p-27, hub1/hub2.
  - Watcher: `T/🗑️generated/remote-cargo/first-wasm.out` gets written on the first returned `.wasm`. None so far.
- **Fleet:** few workers are Ready (3–9 of 22). Many run older native code, their replicas lag (queues 27k–50k paths), and their own readiness stages keep compiling the native repo. Peak fleet use today was 17 builds in flight on 12 workers.

### Main blockers (in order)
1. **`semio-framework-repo-cli` doesn't compile**, due to peers' unfinished refactors (capacity decision/run-admission fixed; broker growth feature half-written). Without it there is no native install, so these fixes don't reach the workers:
   - replica backlog `gate_sets` fix
   - drift audit
   - fsmonitor reaper
   - LiveCut / per-lane shards / custody retry
   - Agent `ab02d54cceb781a18` loops on it (`capacity-decision-compile.md`, loop script `/private/tmp/claude-501/s/960216297274/scratchpad/loop.sh`).
   - Agent `ae610530c66e3b54b` has an auto-install script that runs `repo run repo-mcp:install` once repo-cli is green, then verifies replica queues with `replica-queue-watch.py` (`replica-backlog.md`).
2. **Worker readiness and room:** demand-driven yield, stage-scoped retries, green compatible selection and silence tolerance are promoted (`scheduler-driven-yield.md`, `worker-ready-round5.md`). They take effect only once the replicas catch up, which needs blocker 1.
3. **Live-tree churn:** peers' in-flight edits and lock drift repeatedly break builds. The rule is to complete an abandoned peer edit consistently with its intent once it has been untouched for 15–45 minutes.
4. **Coordinator overload:** load 30–110, swap near full, `fseventsd` at 4 GB after a git fsmonitor daemon leak (cleaned up manually; root fix in `fsmonitor-daemon-leak.md`). Disk is about 80+ GiB free; the cas reserve was lowered to ~28 GiB (`coordinator-disk-durable.md`).

### Running background agents (resume via SendMessage if still alive)
- `ac5ed01984c37643d`: local play build (engines, hub, assembly, dist, second run), `play-build-final.md`.
- `acb7e43a8c45482e0`: remote cargo build driver/supervisor, `play-remote-cargo.md`.
- `ab02d54cceb781a18`: getting repo-cli to compile.
- `ae610530c66e3b54b`: native install after repo-cli is green, then replica queue verification.

### Next steps
1. Get repo-cli green, run the native install, have workers adopt it, and verify the replica queues drain and ≥14 workers are Ready (`repo fleet why-not-ready`).
2. Get the first remote pass to return a `.wasm`, then all passes: hub1/hub2, p-10..p-27, the 9 flow-extension passes, the puzzle engine. Then publish the puzzle engine (`engines.ts`), the transpiler, `modules.ts`, `vite.sh` → `🏢️semio-tech/🎡️play/dist`.
3. Measure: second cached run, timings, offload ratio, per-worker counts, cache hits (`play-build-final.md`). Sample fleet power/CPU/memory (`T/🗑️generated/fleet-monitor.jsonl`, monitor `fleet-monitor.sh`, every 180 s).
4. Then `repo run @semio-tech/semio-tech-play:build` once the graph service starts fast enough (`graph-cold-start-lease-fold.md`, `graph-source-served-stall.md`).
5. When done: delete `T/🗑️generated` (keep md reports and input scripts), stop the monitor, supervisor and driver, and `ticket_close` with the summary and the full list of changed files (see each report's file list).

### Key reports in T (read first)
- Status: `status-2026-12-19.md`, `status-2026-12-19-evening.md`
- Play build: `play-build-final.md`, `play-remote-cargo.md`, `play-fanout-workers.md`
- Native build blocker: `capacity-decision-compile.md`, `replica-backlog.md`
- Workers: `worker-ready-round5.md`, `scheduler-driven-yield.md`, `remote-operation-lost.md`, `closure-digest-pin.md`
- Replica: `replica-divergence.md`, `replica-divergence-2.md`, `worker-stale-disk-writer.md`
- Remote cache: `cache-503-fleet-load.md`, `cache-multicore.md`, `cache-client-keepalive.md`, `cas-holds-over-cap.md`
- Coordinator: `coordinator-disk-durable.md`, `fsmonitor-daemon-leak.md`
- Fan-out and offload: `nested-offload-and-native-rollout.md`, `offload-saturation.md`, `cargo-grant-offload.md`, `local-unit-admission.md`
