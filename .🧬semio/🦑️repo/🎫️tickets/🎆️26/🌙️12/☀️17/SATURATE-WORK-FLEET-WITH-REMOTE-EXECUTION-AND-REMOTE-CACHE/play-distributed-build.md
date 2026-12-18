# Play distributed build: status, blocker, dispatch analysis

Status (update 02:45): NOT built. The Cargo manifest gate now passes (the use-super crates were fixed by another agent), but the next preflight stops every `repo run` with `Closed physical compiler lock request required` (section 6). Original status: NOT built. Every `repo run` / `repo run --dry-run` of `@semio-tech/semio-tech-play:build` is refused before the graph is read by the Cargo manifest gate (section 1). No build output in `dist`, no fleet measurement exists yet. Commands, logs and scan scripts: `🗑️generated/play/` (`r.sh` wrapper with the unset pin env and `--language=en`, `dry-build*.txt`, `scan-roots.py`, `scan-roots-2.txt`).

## 1. Blocker: manifest gate refuses the whole repo

- Command: `repo run @semio-tech/semio-tech-play:build --dry-run` (also real runs, same preflight for `run`, `run-many`, `affected`).
- Result: `Cargo manifest refused: <crate>/Cargo.toml: Crate root begins with an unconditional use super:: import`, after the 10 s settle retry, exit 1, in about 55 s.
- Cause: the manifest gate `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🚧️manifest-gate/🟦️.ts` (uncommitted edit of another agent, mtime 01:48, promoted into sealed snapshots from 01:53) gained `crateRootEscapesV1`: for every workspace crate with `[lib] path`, the first statement of the root file must not be `use super::`. Those roots are child files of a monolith (`#[path]` modules) that were given their own `Cargo.toml` with `[lib] path = "../../🦀️.rs"`. Such a crate can never compile on its own (`super` at a crate root, plus `crate::` names of the parent). The packages are committed (checkpoint of 2026-12-17) and nothing depends on them, so this was latent until the gate.
- The gate stops at the first finding, so one run shows one crate. Full scan of all roots (`🗑️generated/play/scan-roots.py`): 12 crates, 11 remain:
  - `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/` : `📥️evaluation`, `⚠️errors`, `📐️widget-size`, `📥️preview`, `🌳️host-evaluation-history/🗜️clusters`, `🔌️ports`, `✏️host-authoring/🧭️domain-plans` (all `use super::*` of the flow-host root)
  - `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job/🎟️request/🏭️reserved` (`use super::{..}` and `crate::ArtifactApp`)
  - `✏️s/🔌️plugins/` : `🖨️raster/.../✏️editor/🔁️action-bridge`, `🖨️raster/.../📬️store-preparation`, `🏭️process/.../📬️store-preparation`, `🌀️procedural/.../📬️store-preparation`
- Fixed (the one my first dry run hit): `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/📦️packages/🦀️rust/` now has its own crate root `🦀️.rs` (new; re-exports `RasterImage`, `Orientation`, `apply_orientation`, `encoded_orientation` from the raster crate and `png_decoding` / `jpeg_decoding` from the png and jpeg crates, then `#[path="../../🦀️.rs"] mod image_decoding`), and `Cargo.toml` `[lib] path = "🦀️.rs"`. The decode module text is unchanged, so the pixels monolith keeps working. Not compiled yet: the jpeg and gif sibling crates have the same dual-root problem (`use crate::RasterImage` at their root; not flagged by the gate because it only matches `use super::`).
- Not fixed: the other 11. Each needs the parent's names provided by the package, or the crate removed from the workspace; that is the design decision of whoever split them (extraction in progress, `use super::*` of a parent that is not a dependency). I did not mass-edit crates of other agents in a live-replicated tree without knowing which items each needs. Owner of the gate or the splitter must either finish these 11 packages (same wrapper pattern as above, or give each crate a real root) or drop the gate until they are. Until then no agent can run any `repo run`.
- Run a promoted snapshot note: manifests are read from the live tree, so fixing the 11 roots takes effect at once; no promotion is needed.

## 2. How a `repo:script` target is distributed (code reading, no run yet)

- `build` (`🏢️semio-tech/🎡️play/📋️project.json`): `repo:script`, `cache:false`, `dependsOn: []`, `orchestrator: true`, `executionSource: snapshot`. It does not depend on `prepare-prototype` / `activate-prototype` (those serve `dev` / `serve`). The command is `repo ./🔨️modules/📦️site/📜️script.ts build` -> `runBuildScript` -> `buildReleasePipelineV1` (`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️packages/🦀️rust/🏗️build/🧩️driver-stages/🟦️.ts`) running the 14 declared release jobs (describe-tool, native-transpile, fonts, wasm engines, map-tiles, bundle, ...) as child processes under one jobserver on the requesting machine, then `publishPlayPageCohortV1`.
- Placement of whole tasks on workers does not exist for `repo:script`: the scheduler workers advertise operations `graph, tools, doctor, leases, cache, typecheck, test, cargo, clean` (`🚀️offload/🛰️remote-operation/🧬️schema/🔣️.json`, catalogue entries with `remote.mode: allowed` in `🏗️build/⚙️operations/🔣️catalog.json`); there is no `run` / script operation. Workers are `confinement: full`, `network: denied`.
- What does reach the fleet from a build is unit-level: every Cargo unit (rustc, wasm links) that the 14 jobs compile goes through the unit-cache wrapper and the offload gate (`🚀️offload/🚦️admission`, mode from `--offload=never|distribute|finals|pin:<origin>`, parsed in `🚀️offload/📐️policy/🟦️.ts`; `repo run` accepts the flag before `--`). `distribute` places every unit worth a round trip on any ready worker; `finals` only primary linked units. Results return through the worker API and are visible as `offloadedIn` per worker in `repo remote-execution status` (the scheduler's gRPC counters `queued/completed` stay 0 for these).
- Live fleet before any build (`🗑️generated/play/re-status-0.txt`): 12 workers, all `running: 0`, `offloadedIn`: m10 13956, Mini-6 19022, mac-mini-08 26693, lin-1 6, m13 5081, Mac-mini-7 24405, mac-mini-03 17510, mac-mini-01-wlan 14666, g1-server 4472, Mini-4 7069, Mac-mini 10, m6-01 22742. Remote cache `http://192.168.178.70:6094` answers; gRPC 8980 reachable (72 ms). Linux and Windows capable workers exist only as `linux-x64` (lin-1); no Windows worker was registered in this sample.

## 3. Design for task-level placement (not implemented)

Needed so that the 14 release jobs (not only their rustc units) run on free workers:
1. New catalogue operation `run-job` with `remote.mode: allowed`, capability `job`, arguments typed as (project target id, job id), never a shell string. Workers advertise `semio-operation=job` only when their toolchain closure for the job is ready.
2. Inputs: the pinned source snapshot digest of the orchestrator (`executionSource: snapshot` already pins one) plus the job's declared roots; the worker reads the replicated worktree at that digest. Jobs needing network (`map-tiles`, wasm dependency fetch, `workspace:deps-wasm`) stay local or run on a worker with `network: allowed`.
3. Outputs: each job declares output directories; the worker uploads them to the CAS (remote cache `:6094`) and answers with the tree digest; the requester restores them. Deterministic jobs get an action cache key (input digests + tool versions) so a second run is a cache hit; `build` itself stays `cache:false` as an orchestrator but its jobs become cacheable.
4. Schema first: `remote-operation/🧬️schema/🔣️.json` gains the `job` capability and request shape; tests with a python model plus a third-party check (compare worker output tree digest with a local run).
This is multi-day work and depends on section 1 being cleared first (it cannot be tested while `repo run` is refused).

## 4. Next steps once the gate passes

1. `repo run @semio-tech/semio-tech-play:build --offload=distribute` in the background, log in `🗑️generated/play/build-1.log`; watch `repo remote-execution status` (per worker `running`, `offloadedIn`) and `.cache/f/sidecars/build-scheduler.log`.
2. Fix compile / offload / cache faults at the root as they appear.
3. Measure wall time, units local vs remote vs cache hit, per-worker utilisation; second run must be mostly remote cache hits.
4. Verify `dist` output.

## 5. Files

- Created: `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/📦️packages/🦀️rust/🦀️.rs`
- Edited: `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/📦️packages/🦀️rust/Cargo.toml` (`[lib] path`)
- Ticket: this report, `🗑️generated/play/*` (tool outputs; delete when done).

## 6. Update: task-level dispatch implemented, build still blocked

Blocker now: after the manifest gate and the import check pass, `repo run @semio-tech/semio-tech-play:build --dry-run` (log `🗑️generated/play/dry-build9.txt`, also `--verbose`) ends with `Closed physical compiler lock request required` in the `door.script` phase, exit 1. That text is `PhysicalLockErrorV1("request")` of `🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts`: either `wait` of the `{version:1,wait}` request is not a boolean (`retireInactiveCargoStoreV1` in `⚡️caching/🧹️pruning/🏪️budget/⚙️execution/🟦️.ts` passes `options.wait`) or a `tryLock` mode is not `shared|exclusive` (`🚪️admission/🚦️physical-gate` reads the modes from its schema policy). Those files are being edited by the storage/capacity agents (`host-capacity/🎫️gate/🟦️.ts` changed at 02:34); this is the same family as the storage-backend graph refusal. I did not touch them.

### Findings that change the plan
- `repo run` does not take `--offload` (the native admission accepts it only for the `cargo` owner, `⌨️command/🛂️admission/🦀️.rs`). The mode comes from `SEMIO_OFFLOAD` (default `distribute`, `🚀️offload/🧬️schema/🔣️.json` `mode`), so a build already offloads cargo units by default.
- `@semio-tech/s-dev-composition:generate` is already `cache:true` with declared outputs; the prerequisites are cacheable. `build` itself is `cache:false` and its 14 jobs are not graph tasks: they are child processes of one orchestrator (jobserver protocol, outputs in per-machine caches), so they cannot be placed as tasks without first giving each job declared outputs.

### Implemented (schema first, tested)
1. Worker operation `run` (a whole graph task on a free worker):
   - `🚀️offload/🛰️remote-operation/🧬️schema/🔣️.json`: capability `run` added to `policy.capabilities` (advertised by every worker as platform property `semio-operation=run`; placement by headroom is the existing `any` target: `repo fleet run --on=any`).
   - `🏗️build/⚙️operations/🔣️catalog.json`: `run` has a `remote` record (capability `run`, 4096 MB, 3600 s) with typed arguments `configuration`, `excludeDependencies`, `source` (snapshot|live), `snapshot` (a full `sha256:<64 hex>` digest, so the worker runs on the pinned snapshot) and `task` (exactly one word). `--skip-cache` and `--skip-remote-cache` are not declarable, so the task always writes its outputs to the remote cache CAS and the requester restores them by running the same task (remote cache hit).
   - `📐️policy/🟦️.ts`: the positional word pattern accepts a leading `@` (task ids `@scope/project:target`).
   - Tests: 9 new rows in `🧪️tests/🔣️.json` (`resolve`), checked by `resolveRemoteOperationV1` and by the independent Python model `🧪️tests/🐍️.py` (updated word pattern): 26 of 26 rows agree in both (shell word, flag-as-task, two tasks, bad digest, undeclared source and `skipRemoteCache` are refused); `🧪️tests/🟦️.ts` lists `run` as allowed and `run-many` as refused.
   - Other failures of `bun test 🧪️tests/🟦️.ts` (14, e.g. `--on names a worker or any`, `/fallback/variable is required`) come from concurrent edits of `🧬️schema/🔣️.json` (`fallback.variable/off` required but absent in `policy`) and `⌨️command/🟦️.ts` by another agent; they are not caused by this change (the same file passed 25 tests including the catalogue test).
2. Coordinator-side fan-out `📤️distribute/🟦️.ts` (`taskWavesV1`, `distributeTaskGraphV1`): starts every task of a DryRunPlan as soon as its dependencies are done, at most N at once, offers remotable ones to the fleet, stops on the first failure, returns per task where and on which worker it ran. Tests `📤️distribute/🧪️tests/🟦️.ts` (3 pass, 68 expectations) with vectors `🔣️.json` and the independent Python model `🐍️.py`: waves of 6 graph shapes equal, a cycle is refused by both, a 44-prepare plan peaks at exactly the concurrency and records more than one worker.
3. Driver `play-distribute.ts` (ticket folder, `bun play-distribute.ts <project:target> [concurrency] [regexp]`): reads `repo run <target> --dry-run`, runs remotable tasks with `repo fleet run --on=any run --exclude-dependencies <task>` (local fallback), writes `🗑️generated/play/play-distribute-records.json` with per-worker counts. Not run yet (needs the preflight fixed and the new catalogue promoted to the workers; workers load the sealed implementation, so they need a promotion and an agent hand-over first).

### Still to do once `repo run` works
1. Promote; check `repo remote-execution status` workers advertise `semio-operation=run`.
2. `bun play-distribute.ts @semio-tech/semio-tech-play:build 10`, then `repo run @semio-tech/semio-tech-play:build` (cargo units offload by default); fix failures; produce `dist`.
3. Give the 14 release jobs declared outputs and an action key (snapshot digest, job id, tool versions) so they become cacheable tasks; only then can they be placed through `run`.
4. Measure per worker, second run for cache hits.

### Files (this update)
`🏗️build/⚙️operations/🔣️catalog.json`, `🌐️remote-execution/🚀️offload/🛰️remote-operation/🧬️schema/🔣️.json`, `📐️policy/🟦️.ts`, `🧪️tests/🔣️.json`, `🧪️tests/🐍️.py`, `🧪️tests/🟦️.ts`, new `📤️distribute/🟦️.ts`, `📤️distribute/🧪️tests/{🟦️.ts,🔣️.json,🐍️.py}`, ticket `play-distribute.ts`.
