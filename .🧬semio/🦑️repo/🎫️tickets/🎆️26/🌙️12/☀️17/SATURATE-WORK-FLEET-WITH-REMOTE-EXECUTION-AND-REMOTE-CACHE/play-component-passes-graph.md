# Play component passes as a distributed graph

Project `@semio-tech/semio-tech-play` (`🏢️semio-tech/🎡️play/`). Successor of `play-release-jobs-graph.md`. The 28 component Cargo passes of the `build` driver are now graph tasks with declared inputs, a store receipt output, `cache:true` and the job tasks they consume; `build` depends on them and only assembles and publishes. Status: implemented, tested at unit and plan level (against the real planner), NOT run through `repo run` (still refused by the Cargo manifest gate, section 6).

## 1. What a pass is

`nativeBuildPipelinePlanV1` of the play release (73 runtime components) makes 28 passes: one Cargo invocation per component workspace. The `🌎️hub/Cargo.toml` workspace holds 46 components (one pass), 26 extension workspaces under `✏️s/🔌️plugins/…` and `🌎️hub/🧩️compositions/🪵️sourcing` hold one each. Each pass streams its components through describe, transpile, `wasm-opt`, probe and module publication into the products store (the stages of `componentDriverStagesV1`). That is what `buildComponentClosureV1` (the engine of the generated per-crate `component` target) does for a set of plugin ids, so a pass task is that call with the ids of one workspace, plus the generation `SEMIO_NATIVE_BUILD_GENERATION` selects.

## 2. The 28 pass tasks

All are targets of the play project (`@semio-tech/semio-tech-play:<target>`), `repo:script`, `cache:true`, class `deterministic`, `cwd` `.`, `forwardAllArgs:false`, command `repo "🧰️framework/…/🏗️build/🧩️driver-stages/📜️script.ts" pass --workspace "<Cargo.toml>" --component <id> …`. Output of each: `{projectRoot}/.🧾️store/<target>.json` (store receipt: the model and module publication stages record what they publish into it, like the release jobs).

| # | target | workspace | components |
|---|---|---|---|
| 1 | `component-pass-hub` | `🌎️hub/Cargo.toml` | 46 components (animate ... writer) |
| 2 | `component-pass-flow-extension-bim` | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🏗️bim/Cargo.toml` | flow-extension-bim |
| 3 | `component-pass-flow-extension-list` | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📃️list/Cargo.toml` | flow-extension-list |
| 4 | `component-pass-flow-extension-brep` | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/Cargo.toml` | flow-extension-brep |
| 5 | `component-pass-flow-extension-dictionary` | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📖️dictionary/Cargo.toml` | flow-extension-dictionary |
| 6 | `component-pass-flow-extension-text` | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📝️text/Cargo.toml` | flow-extension-text |
| 7 | `component-pass-flow-extension-primitive` | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🔤️primitive/Cargo.toml` | flow-extension-primitive |
| 8 | `component-pass-flow-extension-draw` | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw/Cargo.toml` | flow-extension-draw |
| 9 | `component-pass-flow-extension-logic` | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🧠️logic/Cargo.toml` | flow-extension-logic |
| 10 | `component-pass-flow-extension-math` | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🧮️math/Cargo.toml` | flow-extension-math |
| 11 | `component-pass-process-extension-metal` | `✏️s/🔌️plugins/🏭️process/🧩️extensions/🔩️metal/Cargo.toml` | process-extension-metal |
| 12 | `component-pass-process-extension-robotic` | `✏️s/🔌️plugins/🏭️process/🧩️extensions/🤖️robotic/Cargo.toml` | process-extension-robotic |
| 13 | `component-pass-process-extension-concrete` | `✏️s/🔌️plugins/🏭️process/🧩️extensions/🧱️concrete/Cargo.toml` | process-extension-concrete |
| 14 | `component-pass-process-extension-wood` | `✏️s/🔌️plugins/🏭️process/🧩️extensions/🪵️wood/Cargo.toml` | process-extension-wood |
| 15 | `component-pass-cad-extension-aec-building-structure` | `✏️s/🔌️plugins/📐️cad/🧩️extensions/🏛️aec-building-structure/Cargo.toml` | cad-extension-aec-building-structure |
| 16 | `component-pass-cad-extension-aec-building` | `✏️s/🔌️plugins/📐️cad/🧩️extensions/🏢️aec-building/Cargo.toml` | cad-extension-aec-building |
| 17 | `component-pass-cad-extension-spatial-shape` | `✏️s/🔌️plugins/📐️cad/🧩️extensions/📐️spatial-shape/Cargo.toml` | cad-extension-spatial-shape |
| 18 | `component-pass-cad-extension-aec-building-energy` | `✏️s/🔌️plugins/📐️cad/🧩️extensions/🔥️aec-building-energy/Cargo.toml` | cad-extension-aec-building-energy |
| 19 | `component-pass-playbook-module-procedural` | `✏️s/🔌️plugins/📖️playbook/🧩️extensions/🌀️procedural/Cargo.toml` | playbook-module-procedural |
| 20 | `component-pass-imperative-extension-control` | `✏️s/🔌️plugins/📜️imperative/🧩️extensions/🎮️control/Cargo.toml` | imperative-extension-control |
| 21 | `component-pass-imperative-extension-text` | `✏️s/🔌️plugins/📜️imperative/🧩️extensions/📝️text/Cargo.toml` | imperative-extension-text |
| 22 | `component-pass-imperative-extension-effect` | `✏️s/🔌️plugins/📜️imperative/🧩️extensions/📣️effect/Cargo.toml` | imperative-extension-effect |
| 23 | `component-pass-imperative-extension-logic` | `✏️s/🔌️plugins/📜️imperative/🧩️extensions/🧠️logic/Cargo.toml` | imperative-extension-logic |
| 24 | `component-pass-imperative-extension-math` | `✏️s/🔌️plugins/📜️imperative/🧩️extensions/🧮️math/Cargo.toml` | imperative-extension-math |
| 25 | `component-pass-sourcing-module-slabs` | `✏️s/🔌️plugins/🪵️sourcing/🧩️extensions/🧱️slabs/Cargo.toml` | sourcing-module-slabs |
| 26 | `component-pass-sourcing-module-windows` | `✏️s/🔌️plugins/🪵️sourcing/🧩️extensions/🪟️windows/Cargo.toml` | sourcing-module-windows |
| 27 | `component-pass-sourcing-module-beams` | `✏️s/🔌️plugins/🪵️sourcing/🧩️extensions/🪵️beams/Cargo.toml` | sourcing-module-beams |
| 28 | `component-pass-sourcing` | `🌎️hub/🧩️compositions/🪵️sourcing/Cargo.toml` | sourcing |

Common to every pass:

- inputs: `componentPassSources` (new named input of the play project) and `{dependentTasksOutputFiles: "**/*"}` (the receipts of the job tasks below, so a changed tool invalidates). `componentPassSources` = `sharedGlobals`, `cargoToolchain`, the toolchain files (`Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `.cargo/config.toml`, the pinned Binaryen manifest), all files of `🧰️framework`, `✏️s` and `🌎️hub` minus `🧪️tests`, `node_modules`, `dist`, `.🧾️store`, `target`, `.cache`, `.🧬semio`, every environment variable and runtime command of the cargo toolchain policy (`⚡️caching/🔣️policy.json`) plus `SEMIO_NATIVE_BUILD_GENERATION` (a `fresh` request is its own cache key and runs cold), and the externals `@bytecodealliance/jco` and `@bytecodealliance/preview2-shim`. The script import closure of the driver is inferred by the graph, as for every cached script task.
- dependsOn (the pre-graph ordering of the single run): `@semio-tech/os-plugin-describe-rs:release-tool` (stage `describe`), `@semio-tech/os-plugin-native-transpile-rs:release-tool` (`transpile`), `semio-framework-canvas-font-assets:build`, `semio-os-infinite:fonts`, `@semio-tech/framework-plugin-web:support` (`browser`), the three prerequisites `workspace:deps-wasm`, `@semio-tech/s-dev-composition:generate`, `@semio-tech/assets:build`, and `workspace:deps-wasm-opt`. The native generators of the component crates below the pass workspace are added by the graph (section 4).
- `build.dependsOn` is now 45 entries: 28 passes + 14 jobs + 3 prerequisites; `accept-release-norms` contains the same.

## 3. Decisions you should know about

1. Owner is the play project, not the crate. Of the 28 workspaces only one (`🌎️hub/🧩️compositions`) sits under an authored `📋️project.json`; the 26 extension crates have generated projects and no project file, and the 46-crate hub pass has no single crate owner. The pass set is also the play closure (`playRuntimeComponentIds`), so the release project owns it. When crate projects get authored files, `componentPassSources` can be narrowed to `production, ^production`.
2. Inputs are a deliberate superset (all of `🧰️framework`, `✏️s`, `🌎️hub`): without a graph run I cannot rely on cross-project closure syntax, and a subset would give stale cache hits (a wrong release). Cost: any change in these roots misses every pass task, but each pass then re-runs through the Cargo unit cache and the remote cache, so a miss is cheap. Tighten once `repo run --dry-run` works.
3. Platform: the pass hashes carry the platform (toolchain runtime and environment inputs), so a Linux worker's pass does not satisfy a macOS coordinator; placement on same-platform workers is the normal case of this fleet.
4. Kept from the single run: stage ordering `describe` / `transpile` / `browser` (as task edges), the prerequisites before any compile, the generator prerequisites of the component crates, the generation `SEMIO_NATIVE_BUILD_GENERATION` selects (read by `buildComponentPassV1`, part of the cache key), `describeMode` `verify` in release, the browser facet, the driver's own admission (`scriptCompilerAdmissionControlV1`, per-task capacity grant), storage and Cargo-lane retries (they live in `buildComponentClosureV1`).
5. Lost by moving work into tasks: one shared jobserver and one `release` Cargo lane for all passes (each pass task takes its own tokens from capacity admission; passes on one machine contend on Cargo's build-directory lock, passes on different workers do not), the release-wide `provenance:seal` before any publish (each pass seals its own provenance; receipts bind per component), overlap of jobs and passes in time (all jobs finish before any pass starts, as the stages required anyway), and a dashboard `fresh` generation reaches a worker through the typed `run` operation only if the environment travels with it.

## 4. Schema and code (schema-first)

- Schema `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧬️schema/🔣️.json`: new `PipelinePassV1` (`workspace`, `components` >= 1 unique plugin ids, `task`) and `PipelineV1.passes`.
- Contract `📋️contract/🟦️.ts` (re-exported by the typescript package): type `NativeBuildPipelinePassV1`; `admitNativeBuildPipelineV1` refuses a duplicate pass task, a duplicate pass workspace and a component named by two passes; `graphRealisedPipelineV1` also drops `passes`; new `graphRealisedWorkV1(declared, components)` returns the realised pipeline, the components no pass compiles and `idle` (nothing left for the driver); passes without an explicit component selection, or naming components outside it, are refused.
- Driver `🏗️build/🧩️driver-stages`: `buildReleasePipelineV1` runs `graphRealisedWorkV1` (refuses an idle release instead of starting a driver with no pass); `buildComponentPassV1` (one workspace's components through `buildComponentClosureV1`, generation from the environment, refuses a pass that links fewer components than it names); script route `pass` (`ComponentPassScript`); `componentPassInvocationArgumentsV1` in `📋️contract/🟦️.ts`.
- Graph inference `🏗️build/🕸️graph/📥️inference/🧩️component-targets/🟨️.mjs`: a target with `metadata.semio.componentPassV1 = {version:1, workspace}` gets the native generator prerequisites of exactly the component crates below its workspace directory (the generators the old `build` carried); the two call sites that prepare orchestrator targets (`📦️project-nodes`, `🔎️owner-discovery`) now also prepare these targets.
- Play `🔨️modules/📦️site/📦️release-jobs/🟦️.ts`: `playReleasePassTasksV1`, `missingPlayReleasePassOutputsV1`, `orchestratePlayReleaseV1(repoRoot, projectRoot, declared, components, ports)` (refuses when a job or pass output is absent, runs the driver only on `graphRealisedWorkV1` work, skips it when idle, then publishes); `runBuildScript` passes the play component ids and the remaining components to the driver.
- Play `📋️project.json`: 28 targets, `componentPassSources`, `release.passes`, `build` and `accept-release-norms` dependsOn. Written by `play-component-passes-generate.py` from the real planner (`play-component-passes-plan.ts` writes `🗑️generated/play-component-passes-plan.json`, deleted after use); both scripts stay in this folder.

## 5. Tests

| test | what it proves | result |
|---|---|---|
| `🏢️semio-tech/🎡️play/🧪️tests/🕸️release-job-graph/🟦️.ts` (bun; corpus `🔣️.json`, model `🐍️.py`), extended from 6 to 9 tests | the 28 declared passes equal the passes of the real planner (workspace and plugin ids); each task is cached with the receipt output, the exact dependsOn, the command parsed back to workspace and ids, inputs and marker; every stage job and prerequisite is a dependency of every pass; `build` and `accept-release-norms` depend on 14 + 28 + 3; the realised pipeline has no jobs, passes or stages; the driver keeps nothing when all passes are tasks and exactly the components of a pass that is not; dist: the same 28-file list in 4 pages (real `publishPlayPages`) when 14 jobs and 73 components are compiled inside the driver and when 14 + 28 tasks run in dependency order with the driver at 0 (every pass after the five stage jobs); a release whose job or pass receipts are absent is refused before the driver | 9 pass (the two planner tests 279 s at load 60, the rest 10 s) |
| `🐍️.py` same folder | stdlib reading of the project files and Cargo manifests, jsonschema as schema authority: pass declaration and targets, 28 distinct tasks, 73 components each in exactly one pass, each component's `[package] workspace` is the pass workspace, toolchain coverage of the named input, dist list | agrees |
| `…/🧩️component-pass/📋️contract/🧪️tests/🕸️graph-realised/` (12 cases) and new `🕸️graph-realised-work/` (7 cases) | `graphRealisedPipelineV1` and `graphRealisedWorkV1`, schema by Ajv, independent Python models with jsonschema | 1 + 1 pass; models 12 of 12 and 7 of 7 agree |
| `…/🏗️build/🧩️driver-stages/🧪️tests/🟦️.ts` (+ `🔣️pass-args.json`, `📐️pass-args.json`) | 11 argument vectors of the `pass` route against node `parseArgs` as independent oracle; the route is registered; `buildComponentPassV1` builds the one closure | 18 pass |
| `…/🏗️build/🧪️tests/🕸️graph/🧩️release-pass-generators/` (corpus, model) | pass targets get the generators of the crates below their workspace only (prefix, root, sibling directory, merge, refusal) | 1 pass; model 7 of 7 |
| `⚡️caching/🧪️tests/⚡️cache-contracts` | orchestrator may depend on its pass tasks and must depend on each (edited, transpiles; heavy harness not run) | not run |

The 4 failures in the other `driver-stages/🧪️tests/*.test.ts` files (`prepareComponentSchedulerV1` is missing, `captureComponentRunSourceV1` extraction) are in functions this change does not touch (`git diff` shows only my hunks in `🟦️.ts`).

## 6. Verification with the graph

- `repo run @semio-tech/semio-tech-play:build --dry-run` (04:07): still refused by the Cargo manifest gate (`…/📜️declaration/👷️job/🎟️request/🏭️reserved/…/Cargo.toml: Crate root begins with an unconditional use super:: import`) before the graph is read. `repo show project` is refused too (partition image `graph` missing on this machine).
- Instead: the play `📋️project.json` validates against the project schema (only the pre-existing `test-matrix-forms/runtimeSourceEntries/1` finding remains); every dependsOn of a pass resolves to a target the earlier tasks verified, plus `workspace:deps-wasm-opt`, which the generated `component` target already uses.

## 7. To check once `repo run` works

1. `repo run @semio-tech/semio-tech-play:build --dry-run` lists 14 job tasks + 28 pass tasks + the generators + `build` (45 direct dependencies), the pass tasks as cache-eligible with the receipt outputs.
2. The generator prerequisites appear on the pass targets (hub pass: every component crate below `🌎️hub`).
3. A first run of one pass (`repo run @semio-tech/semio-tech-play:component-pass-flow-extension-bim`) writes `.🧾️store/component-pass-flow-extension-bim.json`; a missing receipt makes the engine refuse the task.
4. Fan-out: `play-distribute.ts` / `repo fleet run --on=any run --exclude-dependencies @semio-tech/semio-tech-play:component-pass-<id>` needs no change (passes are ordinary remotable `run` tasks); second run: 28 cache hits, Cargo units hit the remote cache.
5. Measure the cache precision (3.2) and the Linux/macOS split (3.3).

## 8. Files

Created: `…/🧩️component-pass/📋️contract/🧪️tests/🕸️graph-realised-work/{🟦️.ts,🔣️.json,🐍️.py}`; `…/🏗️build/🧪️tests/🕸️graph/🧩️release-pass-generators/{🟦️.ts,🔣️.json,🐍️.py}`; `…/🧩️driver-stages/🧪️tests/{🔣️pass-args.json,📐️pass-args.json}`; ticket `play-component-passes-plan.ts`, `play-component-passes-generate.py`, this report.

Edited: `🏢️semio-tech/🎡️play/📋️project.json`; `…/🔨️modules/📦️site/{🟦️.ts,📜️script.ts,📦️release-jobs/🟦️.ts}`; `…/🧪️tests/🕸️release-job-graph/{🟦️.ts,🔣️.json,🐍️.py}`; `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/{🧬️schema/🔣️.json,📋️contract/🟦️.ts,📋️contract/🧪️tests/🕸️graph-realised/{🟦️.ts,🔣️.json,🐍️.py}}`; `🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🧩️component-pass/📋️contract/🟦️.ts`; `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/{🟦️.ts,📜️script.ts,📋️contract/🟦️.ts,🧪️tests/🟦️.ts}`; `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/{🧩️component-targets/🟨️.mjs,📦️project-nodes/🟨️.mjs,🔎️owner-discovery/🟨️.mjs}`; `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🧪️tests/⚡️cache-contracts/🟦️.ts`.

Not touched: fleet dispatch (`📤️distribute/`), the Cargo manifest gate, storage and partition code.
