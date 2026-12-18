# Play release jobs as a distributed graph

Project `@semio-tech/semio-tech-play` (`🏢️semio-tech/🎡️play/`). The 14 release jobs of the `build` target are now graph tasks of their owning projects with declared outputs; `build` depends on them and on the three prerequisites, and the driver no longer runs any job. Status: implemented and tested at the unit and plan level; NOT run through `repo run` (blocked, section 7).

## 1. How the pieces fit (what already existed and what I reused)

- A task with a declared `{projectRoot}/.🧾️store/<target>.json` output is a "store receipt" task (`🏗️build/🧾️store-receipt/🟨️.mjs`). The script records the content it published into the products store (any `withRepositoryArtifactDestinationV1` staging does this automatically), the receipt is the cached output, and on a cache hit the coordinator verifies the receipt against its own store, restores the missing content from the fleet content store (`☁️fleet-content`, published by the machine that produced it), and re-executes the task only when that fails. So "the coordinator restores their outputs from the remote cache" works for store-resident products without any new restore code. Plain trees (map tiles, the Stdio `.bin`) are ordinary restorable outputs.
- `🏗️build/🕸️graph/📥️inference/🧩️component-targets/🟨️.mjs` (`withReleasePipelinePreparation`) keeps authored `dependsOn` and adds the prerequisites and generators, so authored task dependencies on `build` survive.
- `cache:true` is only replayed for class `deterministic`; a cached target must declare outputs (`cachedOutputsAdmittedV1`), so every cached task below declares them.

## 2. The 14 jobs as graph tasks

`cache` is the flag of the task target. "receipt" = `{projectRoot}/.🧾️store/<target>.json`. Inputs marked "inferred" are derived by the graph (Cargo closure of the owner, script import closure, `SEMIO_BUILD_MODE`, platform class); authored inputs are listed. `requires` = authored `dependsOn` of the task (wasm tasks additionally get `workspace:deps-wasm` from `withWasmTooling`).

| # | job id | task | cache | authored inputs | outputs | requires |
|---|---|---|---|---|---|---|
| 1 | stdio-catalog-definition | `@semio-tech/stdio-preparation:prepare-catalog-definition` | false (side-effecting, mutates-workspace) | inferred | `{workspaceRoot}/🌎️hub/🧩️compositions/🗄️stdio/🤖️generated/📜️catalog/🗜️.bin` | none |
| 2 | describe-tool | `@semio-tech/os-plugin-describe-rs:release-tool` (new) | true | production, ^production, cargoToolchain | receipt `release-tool.json` (also per host in `hostPlatformOutputsV1`) | none |
| 3 | native-transpile | `@semio-tech/os-plugin-native-transpile-rs:release-tool` (new) | true | production, ^production, cargoToolchain | receipt `release-tool.json` (also per host) | none |
| 4 | font-assets | `semio-framework-canvas-font-assets:build` | true | production, ^production | receipt `build.json` | none |
| 5 | fonts | `semio-os-infinite:fonts` | true | sharedGlobals, script, fonts module, dependentTasksOutputFiles, fonts publication module | receipt `fonts.json` | `semio-framework-canvas-font-assets:build` |
| 6 | support | `@semio-tech/framework-plugin-web:support` | true | sharedGlobals, browserBundleSources, preview2-shim | receipt `support.json` | none |
| 7 | canvas-runtime-assets | `semio-framework-canvas:stage-runtime-assets` | true | sharedGlobals, script, runtime-assets and staging modules, world fonts, MapLabelSans.ttf, shortcodes | receipt `stage-runtime-assets.json` | `@semio-tech/assets:build` |
| 8 | flow-wasm | `semio-framework-os-flow-browser-package:wasm` | true | flowBrowserProduction (+ inferred Cargo closure) | receipt `wasm.json` | deps-wasm (inferred) |
| 9 | surface-wasm | `@semio-tech/framework-surface-rs:wasm` | true | inferred Cargo closure | receipt `wasm.json` | deps-wasm (inferred) |
| 10 | editor-wasm | `@semio-tech/framework-editor-rs:wasm` | true | inferred | receipt `wasm.json` | deps-wasm (inferred) |
| 11 | graph-wasm | `@semio-tech/framework-os-node-graph-rs:wasm` | true | inferred | receipt `wasm.json` | deps-wasm (inferred) |
| 12 | puzzle-wasm | `@semio-tech/puzzle-plugin:wasm` | true | inferred | receipt `wasm.json` | deps-wasm (inferred) |
| 13 | map-tiles | `@semio-tech/semio-tech-play:map-tiles` (new) | true | sharedGlobals (+ inferred script closure, which holds the bounds and zoom constants) | `{workspaceRoot}/.🧬semio/🗺️map/osm-tiles/0..10` and `openfreemap-vt/0..10` (22 directories, exactly the zooms `PLAY_STATIC_MAP_TILE_Z_MAX` ships) | none |
| 14 | bundle | `@semio-tech/semio-tech-play:bundle` (new) | true | activationSources (production, ^production without dist and test results), dependentTasksOutputFiles transitive, externalDependencies vite, @vitejs/plugin-react, @tailwindcss/vite | receipt `bundle.json` (Vite output in the products store, staged through `withRepositoryArtifactDestinationV1`) | the 5 wasm tasks, `map-tiles`, `@semio-tech/s-dev-composition:generate`, `@semio-tech/assets:build` |

`build` (cache false, orchestrator, snapshot source) now has `dependsOn` = these 14 tasks + `workspace:deps-wasm`, `@semio-tech/s-dev-composition:generate`, `@semio-tech/assets:build` (17 entries). `accept-release-norms` depends on the same 14, because it calls `runBuildScript` too.

## 3. Decisions you should know about

1. `describe-tool` and `native-transpile` got a dedicated target `release-tool` instead of changing `build`. Reason: `build` of both is a dependency of every `component` target, is `driver-owned` and records no receipt; flipping it to cached would put every component build on a new code path. `release-tool` of native-transpile runs the same script route (it always stages the binary, so the receipt is always recorded). `release-tool` of describe runs a new route `release-tool` (`DescriptorReleaseToolScript` in `🧰️framework/.../🖨️describe/🏗️component-build/🟦️.ts`): it calls the existing `DescriptorBuildScript` and then records the emitter directory into the receipt, because `ensureFreshDescriptorEmitterV1` publishes nothing when the emitter is already fresh and would otherwise leave the declared receipt unwritten (the engine then refuses the task). Both are platform-bound (`hostPlatformOutputsV1` with the receipt for darwin, linux, win32; the command carries `--host-platform={hostPlatform}`), so a Linux worker's emitter never satisfies a macOS coordinator.
2. `stdio-catalog-definition` stays `cache:false`: it regenerates the git-ignored Stdio composition (12 files, declared by `prepare-owner-stdio-cad`, which the graph already adds as a generator prerequisite of the job root) next to the `.bin`, so it mutates the workspace outside its own declared outputs. It is a graph task (declared output, ordering) but not placeable on a worker: nothing would be restored to the coordinator.
3. `map-tiles` is cacheable (a hit restores ~800 tiles instead of downloading them, the same intent as the script's `skipExisting`) but needs network; workers are `network: denied`, so it runs on the coordinator or on a network-capable worker and travels through the remote cache. Declared `work.class: script` (no compiler).
4. Legacy ordering `support` after `fonts` is not carried into the graph: `support` stages the preview2 shims and the shard worker and reads no font output (`SupportScript.support`), `support` is authored `dependsOn: []`, and adding the edge would make every `component` target build fonts. The exception is recorded as `droppedOrdering` in the corpus and the test asserts it. All other `after` edges (`fonts`→`font-assets`, `bundle`→5 wasm + `map-tiles`) are graph edges.
5. The 14 jobs stay declared in `metadata.semio.release.jobs` (catalogue, commands, order, policies); each gained `task`. `describe-tool.command` changed to the `release-tool` route so the job command and the task command stay one fact (the test compares them after resolving the script path).
6. NOT thin yet: the driver still compiles the component passes (28 Cargo passes of the play closure, describe, transpile, `wasm-opt`, module probe) inside `build`, because those are not among the 14 jobs. Per-component graph tasks (`component` targets, `componentBuildTargets`) exist but the file `component-targets/🟨️.mjs` says a release graph deliberately never contains them. This is the largest remaining unit of work to saturate the fleet: next step is to make the passes graph tasks too, then `build` is only assembly.
7. Lost by moving jobs out of the driver: they no longer share one jobserver/lane with the component passes (scheduler capacity admission of each task replaces the `exclusive`/`wasm-release` worker protocol), they no longer overlap the passes in time (all 14 finish before `build` starts), and `SEMIO_NATIVE_BUILD_GENERATION=fresh` only selects a cold generation for the driver, not for the jobs.

## 4. Schema and code (schema-first)

- Schema: `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧬️schema/🔣️.json`, `PipelineJobV1.task` (optional, `project:target`, pattern as the prerequisites). The authored declaration is validated at admission by `admitNativeBuildPipelineV1` and by Ajv in the tests; I did not add a cross-file `$ref` to the project schema, because a broken ref there would stop every project load and I could not run the graph.
- Pure function `graphRealisedPipelineV1` (`📋️contract/🟦️.ts`, re-exported by the typescript package): removes every job that names a `task`, every `job:` completion that names it (in `after` and `stageAfter`), keeps all other completions, admits the result. `buildReleasePipelineV1` (`🧩️driver-stages/🟦️.ts`) applies it first, so a pipeline with tasks can never run a job twice.
- `🏢️semio-tech/🎡️play/🔨️modules/📦️site/📦️release-jobs/🟦️.ts`: `playReleaseJobTasksV1` (resolves each task against the owning project: name, target, command, cwd, outputs, cache, dependsOn), `missingPlayReleaseJobOutputsV1`, `orchestratePlayReleaseV1` (admit pipeline, refuse with a clear error when a declared task output is absent, run the driver on the realised pipeline, publish). `runBuildScript` in `🔨️modules/📦️site/🟦️.ts` is now this orchestration with the real driver and `publishPlayPageCohortV1` as its two ports; `runAcceptReleaseNormsScript` inherits it.

## 5. Tests

| test | what it proves | result |
|---|---|---|
| `🏢️semio-tech/🎡️play/🧪️tests/🕸️release-job-graph/🟦️.ts` (bun, corpus `🔣️.json`, model `🐍️.py`) | (1) each of the 14 jobs maps to the corpus task, cache flag, declared outputs, authored dependsOn and the same script and arguments as the job command; (2) `build.dependsOn` is exactly 14 tasks + 3 prerequisites, `accept-release-norms` includes them, every legacy `after` is reachable through task edges except the recorded `support`/`fonts`; (3) Ajv: authored and realised pipelines match the closed schema, realised has no job and no `stageAfter`; (4) the real `nativeBuildPipelinePlanV1` plans the identical 28 passes with 14 jobs and with 0 jobs (no `stageAfter` left); (5) dist: the same file list (28 files in 4 CDN pages, via the real `publishPlayPages`) when all 14 jobs run in the driver and when they run as graph tasks in dependency order and the driver gets 0 jobs, equal to the golden list; the bundle runs after its 6 inputs; (6) a release whose tasks have not run is refused before the driver and before any page is written | 6 pass, 107 expects (about 55 s, test 4 plans the real 28-pass closure twice) |
| `🐍️.py` in the same folder | the same corpus checked by a second implementation: stdlib reading of the project files, jsonschema (third party) as schema authority, own page assignment (families `map`, `media`, `modules`, default `play`, `CNAME`, `.nojekyll`, `_headers` per page) for the dist list | agrees |
| `🧰️framework/.../🧩️component-pass/📋️contract/🧪️tests/🕸️graph-realised/🟦️.ts` + `🔣️.json` + `🐍️.py` | `graphRealisedPipelineV1` on 6 cases (no task, all realised, partly realised, foreign completions kept, bad task refused, duplicate id refused): Ajv over the schema, independent Python model with jsonschema | 1 pass, 6 of 6 agree |
| existing `📋️contract/🧪️tests/🟦️.ts`, `🧩️release-job-order/🟦️.ts`, `🧩️driver-stages/🧪️tests/🟦️.ts` | no regression from the schema and driver edit | 1, 2, 17 pass |

Stale tests I touched: `🧪️playfreshbuild` fixture (prerequisite `@semio-tech/plugin-registry:generate` was already stale against the project, now `@semio-tech/s-dev-composition:generate`; the stdio job row gained `task`; the test strips it before comparing to the plan job), and `⚡️caching/🧪️tests/⚡️cache-contracts/🟦️.ts` (the orchestrator may now depend on its job tasks, and must depend on each). The `playfreshbuild` file is vitest-registered and was not run here.

## 6. Verification with the graph

- `repo run @semio-tech/semio-tech-play:build --dry-run` twice (02:22, 02:24): refused by the Cargo manifest gate before the graph is read (first a missing workspace member `…/🏭️reserved/📦️packages/🦀️rust/Cargo.toml`, then `Crate root begins with an unconditional use super::` for the same crate). Another agent's area; nothing of mine is involved. Scripts cannot be started directly either (`Original parent Script process invocation required`), so no job was executed.
- Instead I read all 1775 authored `project.json`: the closure of `build` over authored `dependsOn` is 22 targets, every reference resolves, no cycle (the new edges only point upstream: `release-tool`, the existing job targets, `prepare-catalog-definition`, the three prerequisites).

## 7. Not verified, to check once `repo run` works

1. `repo run @semio-tech/semio-tech-play:build --dry-run` shows the 14 tasks as cache-eligible (class `deterministic`) with the declared outputs, and the graph accepts `hostPlatformOutputsV1` on both `release-tool` targets (they copy the already admitted shape of `describe:build`).
2. A first `repo run` of `os-plugin-describe-rs:release-tool` writes `.🧾️store/release-tool.json` (the recording in `DescriptorReleaseToolScript`); if the receipt were missing the engine would refuse the task, which only affects the new target.
3. `bundle`: precision of the authored inputs (production + transitive dependent outputs); the `externalDependencies` names must exist as dependencies of the play project (they are in its `package.json`).
4. Tile outputs under `.🧬semio/🗺️map` are restored by the cache layer without special handling (the directory is git-ignored).
5. Second run: the 13 cacheable tasks are cache hits (receipt tasks after fleet-content restore), `repo run --on=any` places `bundle` and the wasm tasks via the new `run` operation; `map-tiles` and `stdio-catalog-definition` stay on the coordinator.

## 8. Files

Created: `🏢️semio-tech/🎡️play/🔨️modules/📦️site/📦️release-jobs/🟦️.ts`; `🏢️semio-tech/🎡️play/🧪️tests/🕸️release-job-graph/{🟦️.ts,🔣️.json,🐍️.py}`; `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/📋️contract/🧪️tests/🕸️graph-realised/{🟦️.ts,🔣️.json,🐍️.py}`; this report.

Edited: `🏢️semio-tech/🎡️play/📋️project.json` (14 `task` fields, `build` and `accept-release-norms` `dependsOn`, new targets `map-tiles` and `bundle`); `🏢️semio-tech/🎡️play/🔨️modules/📦️site/{🟦️.ts,📜️script.ts}`; `…/🔌️plugin/🖨️describe/📦️packages/🦀️rust/{📋️project.json,📜️script.ts}`; `…/🔌️plugin/🖨️describe/🏗️component-build/🟦️.ts`; `…/🔌️plugin/🌐️browser-bundle/🏗️materialization/🦀️native-transpile/📋️project.json`; `…/🧩️component-pass/🧬️schema/🔣️.json`; `…/🧩️component-pass/📋️contract/🟦️.ts`; `🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🧩️component-pass/📋️contract/🟦️.ts`; `…/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts`; `🏢️semio-tech/🎡️play/🧪️tests/🧪️playfreshbuild/{🟦️.ts,🧫️fixtures/🔣️.json}`; `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🧪️tests/⚡️cache-contracts/🟦️.ts`.

Incident: one of my heredocs briefly overwrote the repo-root `🐍️.py` after a failed `cd`; restored byte for byte from `HEAD` (`git show`), `git status` shows it clean.

Not touched: fleet dispatch (`📤️distribute/`, the `run` operation), physical locks, storage code, the Cargo manifest gate.
