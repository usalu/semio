# Puzzle JS and browser side (2026-12-12)

## Task 1: why the runs did not finish

| Run | Cause | Fix |
| --- | --- | --- |
| `pjs-wasm-1` (`@semio-tech/puzzle-plugin:wasm`, exit 75) | Graph admission: the target reaches 1255 projects, default budget 1000. No budget row existed. | Added a measured row `{"project":"@semio-tech/puzzle-plugin","target":"wasm","owners":1450,"observedAtRefusal":1255}` to the admission budget schema (same ceiling as the other observed rows). |
| `pjs-run-4` (`puzzle-js:test`) | Not a test failure. After admission it ran the prerequisite builds of the target (generate/typegen/graph-generate of many Rust owners) under host memory pressure ("memory pressure is critical", capacity waits of 1000 s and more). The run's own children were cancelled (`SIGTERM from owned execution repository:command ... cancelled`) after about 1800 s and then the run itself got SIGTERM. The cancel sender is the run's own warden/an outside signal, not a Puzzle error. | None found in code. A fresh run (`js12-run-test.log`) with the budget rows passes admission and is working through the same prerequisite builds (waits on capacity). Re-run when the host is idle. |
| Fallback | Native pinned bun/vitest | Done, see below. |

## Task 2: results

- `repo tools exec --light bun -- x vitest run --config ✏️s/🔌️plugins/🧩️puzzle/🧪️tests/🎚️config/🟦️.ts`: 14 files, 57 tests passed, exit 0 (this is the `puzzle-js:test` file set, 1 test moved to the dev composition earlier).
- Wider ad-hoc run of every TS file under the three Puzzle trees (`js12-vitest-all.config.ts`): 15 files, 58 tests passed, 0 assertion failures. The other 55 files do not register vitest suites: they are bun-run lifecycle drivers (time-travel, 3d/5d lifecycle, interactivity), Playwright specs (`storybook-2d`, `storybook-spatial`) or Rust package command wrappers; they are owned by other runners and were not run by vitest. No weakening of tests.
- `repo run @semio-tech/puzzle-js:test`: still running when this was written (log `🗑️generated/js12-run-test.log`).
- Type check (`repo typecheck --local --no-importers --all-errors` for dev/puzzle, hub/puzzle, plugins/puzzle): still running when this was written (log `🗑️generated/js12-typecheck.log`, first it waits for lane cloning of 186k entries). Result not known.

## Task 3: browser

Host: Chromium 1248 (headless shell too) in `~/.cache/ms-playwright`, matching `playwright` 1.64.1 of the repo `node_modules`. Launch verified.

Where the editors are served:
- Viewers: Storybook stories `🧩️puzzle🩻️2d` (Overview Select, Brush Placement...), `🧩️puzzle🧊️3d` and `🧩️puzzle🕐️5d` (Concrete Forest, Nakagin, Capsule Dream), `repo run repo-storybook:dev-storybook-puzzle` (port 6010) or the built static Storybook. Existing Playwright specs: `🧪️tests/◻️storybook-2d`, `🧊️storybook-spatial`.
- Editors: the dev serves `serve puzzleNd react dev` on 6012 (2d), 6013 (3d), 6014 (5d), wgpu 6112 to 6114, driven by the repo time-travel harness (`@semio-tech/framework-os-dev:time-travel --scenario <module>`). The 2D scenario does drag, Undo/Redo chords (step 6), 3D/5D lifecycle scenarios create/move objects with history traversal. The Storybook stories have no undo/redo; that lives only in the dev serves.

Scripts in the ticket folder:
- `js12-browser-surfaces.mjs`: opens the 3 viewer stories and 3 editor serves, waits for the ready marker, checks that the canvas paints (more than 2 distinct colours in a screenshot), no pageerror and no console error, writes png and `results.json` to `🗑️generated/js12-browser`. An unreachable URL is reported BLOCKED (exit 1). Verified here only against a local stub page (PASSED) and against nothing running (all BLOCKED).
- `js12-browser-edit.sh`: runs the project targets `@semio-tech/puzzle-2d-rs:test-browser-time-travel` (steps 1 to 6: drag, edit, undo, redo), `@semio-tech/puzzle-3d-rs:test-browser-lifecycle` and `@semio-tech/puzzle-5d-react:verify-lifecycle`; each depends on `framework-os-dev:activate-puzzleNd-react-prototype` and starts and stops its own dev serve.

How to run once a core exists:
1. Core: coordinator runs `brw-browser-chain.sh`.
2. Start Storybook (`repo run repo-storybook:dev-storybook-puzzle`) and the dev serves (the time-travel run starts and stops its own; for the surfaces script start them with `repo run @semio-tech/framework-os-dev:dev-puzzle2d-react-prototype`, `...3d...`, `...5d...`).
3. `repo tools exec --light bun -- js12-browser-surfaces.mjs --storybook http://127.0.0.1:6010/` from this folder.
4. `bash js12-browser-edit.sh` (needs `repo` on PATH).

## Not verified
Painting, console and edit/undo/redo in a real browser (no core); `repo run puzzle-js:test` completion; the type check; the wasm target itself (only its admission row added, not run).

## Touched files
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🚪️admission/💰️budget/🧬️schema/🔣️.json` (row added)
- Ticket: `js12-browser-surfaces.mjs`, `js12-browser-edit.sh`, `js12-vitest-all.config.ts`, this report; logs `🗑️generated/js12-*`.

## Update (coordinator follow-up): bounded type check and core delivery

The `puzzle-js:test` run and the typecheck loop were stopped by the coordinator (tsc child 4.6 GB, swap full). My waiters are stopped. Nothing here was run.

### 1. Type check with bounded memory

Why `repo typecheck` is heavy: the three Puzzle trees are not in any narrow project of the typecheck policy, so they fall back to the `workspace` project, whose tsconfig is the root `tsconfig.json` (`include **/*.ts`). The tool narrows `files` to the named ones, but tsc still follows every import. The 143 `@semio-tech/framework/...` imports (plus `process`, `framework-renderer-react`, `framework-os`, `ui-react`, `repo-lib`, `schema-ts`) resolve through workspace symlinks in `node_modules/@semio-tech` to TypeScript sources (package `exports` point at `.ts`, there is no declaration output), so every reachable source file of the framework is parsed and checked. The heap policy of the tool is 4096 to 12000 MB (`hostShare` 0.6), which is why one call grows to several GB. File counts: plugin 281, dev 10, hub 8.

Narrow configs (written, not run) in this folder: `js12-tsconfig-dev.json`, `js12-tsconfig-hub.json`, `js12-tsconfig-plugin.json`. Each extends the root config, sets `noEmit`, `skipLibCheck`, `incremental false`, `types` limited to node, react, react-dom, three, and includes only its tree (fixtures, generated and target folders excluded).

Command (one tree at a time, hard heap cap, order smallest first):

```
cd /home/deck/semio
for t in dev hub plugin; do
  repo tools exec --light node -- --max-old-space-size=2800 node_modules/typescript/lib/tsc.js -p ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END/js12-tsconfig-$t.json" --pretty false > ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END/🗑️generated/js12-tsc-$t.log" 2>&1; echo "$t exit $?"
done
```

Limits: with the cap, tsc aborts (out of memory) rather than swapping when the framework import closure exceeds 2800 MB; then the closure size is the finding. Measure it first with `--listFilesOnly` (parse only) in place of `--pretty false`. Mitigations if it aborts: raise the cap in steps of 500 MB up to 3500, check `dev` and `hub` only, or split the plugin tree by artifact (2d, 3d, 5d, modules, tests) with narrower `include` lists. Errors in framework files (outside the three trees) will also be reported; filter the log by the three tree prefixes. `types: ["node",...]` may need `bun` if a file uses Bun globals.

### 2. Which wasm core the serves, Storybook and time-travel read

Static findings:

- The three dev serves (puzzle2d 6012, puzzle3d 6013, puzzle5d 6014) share one crate path in the generated playground catalog: `cratePath 🌎️hub/🧩️compositions/🧩️puzzle/🧩️component/📦️packages/🦀️rust` (`semio-hub-puzzle-component`, cdylib, lib `🌎️hub/🧩️compositions/🧩️puzzle/🦀️.rs`). The same crate is what `brw-check-browser-core.py` compiles (`semio_hub_puzzle_component.wasm`, prototype profile, wasm32-unknown-unknown) and what `stage-managed-bindgen.py` binds with `--target web --out-name semio_puzzle`.
- The browser engine package that the serve (Vite `lazyEngine` for react), Storybook (`.storybook/main.ts`, `managedWasmPackagesVitePluginV1`) and therefore the time-travel scenarios load is `@semio-tech/puzzle-wasm`, files `semio_puzzle_bg.wasm`, `semio_puzzle.js`, `semio_puzzle.d.ts`, `semio_puzzle_bg.wasm.d.ts`. All three consumers resolve it with `frameworkOsEngineDeliveriesV1` from `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/📇️catalog.json` (id `puzzle`, sourceOwner `🌎️hub/🧩️compositions/🧩️puzzle/📦️packages/🦀️rust`, wasmBaseName `semio_puzzle`). So one package serves all three.
- Output path (the single slot): `/home/deck/semio/.cache/b/p/m/browser/prototype/wasm-packages/d30e56a055ea2d5bde08382c/` (`<products>/browser/<mode>/wasm-packages/<first 24 hex of sha256(sourceOwner)>`). It currently holds an old package from 2026-11-27 (299 MB `semio_puzzle_bg.wasm`); a 2026-11-19 copy is in the git-ignored crate folder `📦️packages/🦀️rust/pkg`. Both predate the December source edits.
- Producer: `repo run @semio-tech/puzzle-plugin:wasm` (project `🌎️hub/🧩️compositions/🧩️puzzle/📦️packages/🦀️rust`, script `wasm`: `buildRepositoryWasmWebV1`, producer `browser-module`, `componentDir` = the component crate above). It publishes into the slot through the repository artifact store (digest inventory, single-link manifest check on read), so copying files into the slot by hand would be refused or ignored by the reader. Cost: the 1316-unit cargo graph (the same compile as `brw-browser-chain.sh`, about 2 h, grants of 2 to 4.5 GB, wasm cargo jobs capped at 2 on this host), plus wasm-bindgen and optional wasm-opt. With the new admission row the target is admitted. This is the target the earlier `pjs-wasm-1` run refused.
- Therefore `brw-browser-chain.sh` produces the same crate and equivalent bindings but writes them into the ticket (`🗑️generated/browser-linked-*/package`), not into the slot. Storybook, the serves and time-travel would not see it.
- Besides the package, the serves need prepared plugin modules from `activate-puzzleNd-react-prototype` (`builtPluginModulesRootIn`, host `semio-hub-puzzle-component:component` and its stdio and other components, rows of 1450 owners in the budget). The time-travel project targets depend on these activations. The brw chain does not produce them.

Proposal for one core build: do not run the chain and `puzzle-plugin:wasm` both. Run `repo run @semio-tech/puzzle-plugin:wasm` once (it is the managed twin of the chain: same crate, same flags family) and take its slot as the single core for Storybook, the three serves and time-travel; verify it with the existing ticket scripts by pointing `verify-current-browser-core.py` at the slot files (read only). The chain's value is then its retry and live-tree audit wrapper. If the chain must be the producer, the clean option is a small publisher that feeds its linked package through the artifact producer (`verifyProducedWasmPackageV1` and the publication store) rather than a file copy; that needs a source change in `buildRepositoryWasmWebV1` (an `existingCore` input), not done. Dev-only alternative without the store: none exists, because the Vite engine plugin reads only the slot.

## Update 2: type checks run, fixes, dry runs

### Type checks (all under `repo capacity run --memory=2800 --` and `--max-old-space-size=2800`, one at a time, script `js12-tsc-split.sh <name>`, logs `🗑️generated/js12-tsc-<name>.log`, summary lines in `js12-tsc-summary*.log`)

- Measure: `js12-tsconfig-dev.json` with `--listFilesOnly` parsed 6375 files (about 4500 framework sources, 1871 under `node_modules`) for 10 Puzzle files. The full `dev` check then ran out of heap at 2800 MB (V8 "Ineffective mark-compacts", exit 134). So the dev tree was split.
- First `hub` run showed that the config lacked Bun types (`Bun`, `bun:test`, `import.meta.dir` errors). Fixed by `"types": ["bun","node","react","react-dom","three"]`.

| Check (config) | Exit | Errors |
| --- | --- | --- |
| hub (8 files) first run | 2 | 76 (54 from missing Bun types) |
| hub, types fixed | 2 | 22 (1 in Puzzle, 21 in the repo library) |
| hub, after the fixes below | 0 | 0 |
| dev-light (script, diff-parsers, typescript-package-commands, selection) | 0 | 0 |
| dev-contribution, dev-boot | 0 | 0 |
| dev-story2dboard, 2dfix, 3d, 5d | 2 | 13 each, all in one framework file (below) |
| plugin-2d, plugin-3d, plugin-5d | 0 | 0 |
| plugin-tests, plugin-rest (modules, packages, targets, bridge, commands) | 0 | 0 (after adding `vitest/importMeta.d.ts` to `include`, a config need: `import.meta.vitest` is used by in-source tests) |

The stories needed a `paths` entry for `@semio-tech/puzzle-wasm` (generated package, absent from `node_modules`); it points at the declaration in the slot (`.../wasm-packages/d30e56a055ea2d5bde08382c/semio_puzzle.d.ts`), so the type check depends on the old 2026-11-27 declaration (same size as the 2026-11-19 one).

Configs: `js12-tsconfig-{dev-light,dev-contribution,dev-boot,dev-story2dboard,dev-story2dfix,dev-story3d,dev-story5d,hub,plugin-2d,plugin-3d,plugin-5d,plugin-tests,plugin-rest}.json` (the earlier `dev` and `plugin` configs are kept as the unsplit versions; both exceed the cap).

### Fixes (each file re-read before editing)

Puzzle:
- `🌎️hub/🧩️compositions/🧩️puzzle/📦️packages/🦀️rust/📜️script.ts` line 22: `GenerateScript.run([])` to `.run()` (the method takes no argument). This is the script of the `puzzle-plugin:wasm` producer, so it was a real defect on the core build path.

Repo library (`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/`):
- `⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🟦️.ts` lines 167 and 231: `write:options.report` to `write:options.report?.write` (an `IncrementalReportV1` object was passed where a `(line)=>void` is expected; the old call would have thrown when a report was given).
- `⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/📤️retention/🟦️.ts` `retirementChangesV1`: the `as const` tuple filtered then `.concat(["sha256"])` could not type; now a `string[]` result, same output.
- `🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🔌️client/🟦️.ts`: `execution` is typed `OffloadExecutionV1|undefined` (imported type). Real bug found by it: when the placement bounced and the run was cancelled in the same moment, `execution` stayed undefined and `execution.kind` threw; now returns `local("cancelled")`.
- `🏗️build/🧺️fleet-collect/🚀️implementation/🟦️.ts`: `Object.freeze<ImplementationPortsV1>({...})` so the parameters of `start` are typed from the port interface (no `any`).
- New `🏗️build/📥️inputs/🔏️revision/📦️metadata/🟨️.d.mts` (hand-written declarations of `encodeCapturedMetadataV1` and `decodeCapturedMetadataV1`) which resolves the two `TS7016` errors in `⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/📦️snapshot/🟦️.ts` and `🏗️build/📥️source/🔏️closure/🟦️.ts`.

Shell renderer (found by the story checks, `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/`):
- `📐️Canvas2dHost/👆️pointer-lane/🟦️.ts`: removed the stale `overflow: "newest"` port option (the gesture lane now merges samples and never drops them; the port type has no such option).
- `🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts`: `undeclared.message` (no longer on the fault) to the localised `notice.text`.
- `🏛️ShellHost/📋️panel-hosting/🟦️.tsx`: `useModeWindows` was passed the stale props `utilityRegisterCell` and `toolRegisterRef`, which the hook no longer reads.

Tests of the touched library files, run directly with the pinned bun (`repo test-file` timed out in lane cloning): retention-model 5 pass, checkout-test 46 pass, fleet-collect implementation 5 pass, metadata 1 pass, unit-cache gc 21 pass, 0 fail. No test was changed. The shell renderer edits have no test run.

### Left: 13 errors in one generated-type mismatch (not fixed)

`🛠️ShellHelpers/🎛️command-registry/🟦️.tsx` (every story check; lines 238 to 360): `iconId` values typed with the `ui-react` `IconName` are not assignable to the `IconName` of the generated `CommandDefinition` (`🧰️framework/🔨️modules/🛂️manifest/🤖️generated/🪪️manifest/🟦️.ts`, line 636), which lacks icon names that exist in the icon catalog (for example `anchor`). This is stale generated output (the manifest typegen runs from the Rust registry, `framework-actor-rs:typegen`); regenerating needs a Rust task, so I did not touch it.

### Storybook dry run against the old package (2026-12-12)

- Dry run of the target graph (`repo run --dry-run repo-storybook:dev-storybook-puzzle`): exit 0, `tasks: 2 stale` (`prepare-storybook` and the serve script). No Rust compile and no wasm build in the plan; the puzzle wasm package is only read from the slot.
- Real start 1 (`js12-sb.log`): stopped by me at swap 7702 MB (limit 7500) during `prepare-storybook`; its generate tasks (`ui-styling-tokens`, `ui-contract-rs`, `assets`, `ui-rs`, `framework-actor-rs:typegen`) had finished.
- Real start 2 (`js12-sb2.log`): lane clone about 31 min, graph read about 13 min, then `prepare-storybook` tasks finished again, but the dev server on 6010 did not answer by the 19:56 deadline. I stopped the run by PID (942131) at 19:56, kept the lane clone, and no Storybook process is left. So the harness script `js12-browser-surfaces.mjs` was NOT run against Storybook, and no story mount or console result exists. Nothing is known about story config, imports or assets beyond the type check above.
- Why the grant is 4759 MB for a 2523 MB request: the run asks per job and Nx runs `prepare-storybook` with several parallel jobs. The log shows `reservation grown from 512 MB to 4898 MB with 7 of 8 job(s)`; the run class is sized "at 30% of the default" per job (about 700 MB per job), then multiplied by the 7 jobs the host allowed; `capacity status` shows `run: 7 job(s), 4759 MB reserved, 990 MB observed`. The earlier dry run of the same target asked 2304 MB for 1 job. A cheaper honest estimate: the measured peak of this run class is about 1 GB for the whole run (990 MB observed, 1047 MB for the parent), so reserving per job overstates it by about 4.8 times; sizing the class from the observed total (or running with `--parallel=1`, where the reservation would be about 700 MB) would match reality. I did not change the estimator.
- Not started: the dev serves 6012, 6013, 6014 (as instructed).

### Answers to the coordinator's report questions

- Hub type errors left: 0 (the hub check exits 0 with 0 errors; of the 22 that remained after the Bun types, 1 was Puzzle and 21 in the repo library, all fixed above).
- Story check errors: 13 per story config, all in `🛠️ShellHelpers/🎛️command-registry/🟦️.tsx` (generated `IconName` of the manifest lacks icon names of the catalog). Dev tree: dev-light, dev-contribution, dev-boot clean. Plugin tree: all five parts clean. The unsplit `dev` check exceeds the 2800 MB heap (exit 134).

## Update 3: shell edit tests, puzzle-js:test, reservation defect, port 6010

### 1. Tests of the three shell renderer edits (pinned bun and vitest, `repo capacity run --memory=1200..1500`)

Runner: `repo capacity run --memory=1200 -- repo tools exec --light bun -- test "./<path>"` for the bun suites. Three suites import `vi` and `import.meta.glob`, so they only run under the renderer vitest config (`🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts`) with `SEMIO_TEST_LEVEL=long`, an explicit `SEMIO_VITEST_POLICY` (cwd, toolPath node_modules/vitest/vitest.mjs, runtime node, cacheRoot and coverageDirectory inside this ticket) and name filters.

| Module changed | Suite | Result before | Action | Result after |
|---|---|---|---|---|
| Canvas2dHost pointer lane (removed stale `overflow: "newest"`) | `🧱️elements/📐️Canvas2dHost/🧪️tests/🖱️gesture-sample-lane/🟦️.ts` | 9 pass, 1 fail ("keeps only the newest samples of a stalled batch": owed 300, expected 256) | The suite encoded the removed drop-oldest policy. The lane contract in `🎯️input-ledger/🟦️.ts` says "samples are never dropped, only merged; a batch holds at most `maxBatch`, the next item follows behind it". Test replaced by "never drops a sample of a stalled batch" (owed 300, first send 256 samples 1..256, second send 44 samples 257..300, order and x/y of the last sample asserted); stale "latest wins" sentence in the pointer-lane docstring corrected | 10 pass, 0 fail |
| program-dispatch (`faultRefusalDetailV1(notice.code, notice.text)`) | `🧪️tests/🏁️operation-fault-settle/🟦️.ts` | 11 pass, 14 fail: every "declared fault" and "direct guest fault" row expected `detail: "sample.frame.invalid"`, while `faultRefusalDetailV1` (own suite, 5 pass) keeps the message next to the code | Expectations corrected to `sample.frame.invalid: invalid frame` (stricter, not weaker). New test per notice origin: an undeclared `setSelectionMode` domain is refused before the guest is called, one notice is shown, and the detail is exactly `interaction.domain-undeclared: <notice text>` (this fails with the old `undeclared.message`, which does not exist) | 32 pass, 0 fail |
| `🎯️input-ledger` detail helper | `🎯️input-ledger/🧪️tests/🧾️fault-refusal-detail/🟦️.test.ts` | 5 pass | none | 5 pass, 0 fail |
| ShellHost panel hosting (removed unused `utilityRegisterCell`/`toolRegisterRef` props of `useModeWindows`) | vitest: `🪟️mounted-window-fetch`, `🩺️window-fault`, `🪟️spawned-program-session`, `🎛️app-navbar` (all render the panel-hosting hooks) | bun run: 0 pass (vi missing), so not valid | run under the vitest config | Test Files 4 passed (4), Tests 94 passed (94) |

No test reads the two removed props, so no new panel-hosting test is needed: the narrow type check of the dev tree is the guard for an unused prop, and it exits 0 (js12-tsc-dev-*).

### 2. What `puzzle-js:test` executes

`✏️s/🔌️plugins/🧩️puzzle/📦️packages/🟦️typescript/📋️project.json` runs `repo ./📜️script.ts` (default command `test`). `TestScript` calls `runTestScript` in `✏️s/🔌️plugins/🧩️puzzle/🧪️tests/🔬️typescript-package-commands/🟦️.ts`, which is only `runVitest(root, rest, "../../🧪️tests/🎚️config/🟦️.ts")`. So the target is the vitest config of the puzzle tests (14 files, no wasm and no Rust: mutation-schemas, storybook-index, transform-gesture, the example tests under `🗿️artifacts`, the diff-parsers test of the dev composition). Everything else the 30 minute runs did was prerequisite generation (`framework-rs:generate:prototype`), not tests.

Direct run, no lane clone: `cd ✏️s/🔌️plugins/🧩️puzzle && repo capacity run --memory=1500 -- repo tools exec --light bun -- x vitest run --config 🧪️tests/🎚️config/🟦️.ts`
Result now: `Test Files 14 passed (14)`, `Tests 57 passed (57)`, exit 0. Nothing skipped, no test needs a fresh wasm build. The separate `publication-authority-audit` command is not part of `puzzle-js:test`; run directly it needs the script invocation envelope (`receiveScriptProcessInvocation` throws without it), so it was not run.

### 3. Reservation defect: 4759 MB reserved against 990 MB observed (proposal, NOT applied)

Where the share is multiplied: `scaleHostRequestV1` in `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📐️estimates/🟦️.ts` (called through `sizeHostNeedV1` from `host-capacity/🟦️.ts` of the repo library, line about 464). It does `perJob = round(perJobMegabytes * ratio)`, `fixed = round(fixedMegabytes * ratio)`, and the request then holds `fixed + preferredJobs * perJob`. The growth sizing (`growth = bound(sized(estimate.growRatioBasisPoints))`) uses the same function, which is what produced `reservation grown from 512 MB to 4898 MB with 7 of 8 job(s)` (about 700 MB per job).

Why that is wrong: the ratio of a sample is `peak / (fixed + jobsOfThatRun * perJob)` (`recordHostPhasesV1`, `defaultMegabytes` computed in `learn`), so it is a share of the default of the job count that run had, but it is applied to the default of whatever job count the next run asks for. The orchestrating `repo run` process does not grow with its jobs: the jobs run as nested grants of their own. Samples of the live store `~/.cache/semio/host-capacity/estimates.json`, class `run`: peaks 697 to 2480 MB over ratios 592 to 1453 basis points (defaults of 5 to 8 jobs), i.e. the absolute peak is flat while the default grows with the jobs. Every reservation at 7 jobs is therefore about 7 times too high. The class `run` also shows `sized at 30%`, the quantile of those ratios taken at a smaller default.

Smallest correct change: when the class bound is `measured` (`hostClassBoundV1` returns `source: "measured"`, the absolute peak the class itself measured, `keepPeak` samples), the scaled request must not hold more in total than that measured peak plus the policy margin at its preferred jobs. In `sizeHostNeedV1`, after `scaleHostRequestV1`, compute `bound = hostClassBoundV1(...)`; if `bound.source === "measured"` and `fixed + preferredJobs * perJob > bound.megabytes * (10000 + policy.estimates.marginBasisPoints) / 10000`, reduce `perJobMegabytes` to `floor((limit - fixed) / preferredJobs)` (never below 0, never below the minimum already enforced by `scaleHostRequestV1`). The minimum (`minimumJobs`) reservation and the `ceiling` shrink stay as they are. Classes that are not measured keep the cold default, so the first runs of a class are unchanged.

Test for `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🚉️gate-need/🟦️.test.ts` (same imports and helpers as that file; uses `learn`-style recording with a job count different from the later request):

```ts
test("a measured run class never reserves more for many jobs than its own measured peak plus margin, whatever job count its samples had",()=>{
 const declared=requireHostCapacityV1<HostRequestV1>("Request",{...base,operation:"run",minimumJobs:1,preferredJobs:7,fixedMegabytes:1536,perJobMegabytes:2047,cpuPerJob:1});
 const sampleJobs=1,defaultAtSample=declared.fixedMegabytes+sampleJobs*declared.perJobMegabytes;
 const taught=Array.from({length:6}).reduce<HostEstimateStoreV1>((held,_,index)=>recordHostOutcomeV1(policy,held,["run","run:build"],{operation:"run",jobs:sampleJobs,peakMegabytes:990,defaultMegabytes:defaultAtSample,activeMilliseconds:1000,peakAtMilliseconds:500,endedAtMs:now-index*1000,keepPeak:true}),empty);
 const sized=sizeHostNeedV1(policy,taught,declared,["run","run:build"],capacity,now);
 const limit=Math.ceil(990*(10000+policy.estimates.marginBasisPoints)/10000);
 expect(hostClassBoundV1(policy,taught,["run","run:build"],now).source).toBe("measured");
 expect(sized.fixedMegabytes+sized.preferredJobs*sized.perJobMegabytes).toBeLessThanOrEqual(limit);
 expect(sized.fixedMegabytes+sized.minimumJobs*sized.perJobMegabytes).toBeLessThanOrEqual(limit);
 expect(sizeHostNeedV1(policy,empty,declared,["run","run:build"],capacity,now).perJobMegabytes).toBe(declared.perJobMegabytes);
});
```

(Needs `requireHostCapacityV1` and `type HostRequestV1` imported from the same modules the file already uses; `measuredHostPeakV1` needs `minimumSamples` many recent samples, 6 is enough in the shipped policy; adjust the count if the policy constant differs.) Before the fix this test fails: the 7 job request reserves about 0.3 * (1536 + 7 * 2047) = 4759 MB, which is the value in the log. Nothing in this proposal was applied or run; `capacity status` showed the same pair (`4759 MB reserved, 990 MB observed`).

Operational workaround until then: `repo run ... --parallel=1` (one job, 512 MB reserved with the grown request capped at one job).

### 4. Why port 6010 had not answered at 19:56

Log `🗑️generated/js12-sb2.log` (run `20261212T175450405Z-942131-dkckfc`): lane clone 31 min (source snapshot enumeration timed out, so the run used the live tree), graph slice about 13 min, then Nx printed `Running target dev-storybook-puzzle ... and 7 tasks it depends on` and finished 5 prerequisites (`assets:build`, `ui-rs:generate`, `framework-actor-rs:typegen`, `ui-styling-tokens:generate`, `ui-contract-rs:generate`, all `:prototype`). Port 6010 is only opened by the very last step. Code path of that last step:

1. `repo-storybook:dev-storybook-puzzle` runs `📜️script.ts dev storybook puzzle`, which reaches `serveRepositoryStorybookV1` (`🏗️build/📖️storybook/🏃️execution/🟦️.ts`).
2. It first runs `prepareStorybookAssets` (styling and asset catalogs, cheap) and then `prepareStorybookEnginesV1` (`🧰️preparation/🕸️engines/🟦️.ts`): for every package in `wasmPackages` of the scope `puzzle` (`.storybook/📖️stories/🧭️coordination/🟦️.ts` line 94 to 95: all renderer engine packages of `frameworkOsEngineSourceOwnersV1("renderer")` plus `@semio-tech/puzzle-wasm`) it runs one child `repo run <project>:wasm`, serially, before any compiler or the server starts. The catalog `🕸️engines/📇️catalog.json` lists framework-surface-rs, framework-editor-rs, framework-os-node-graph-rs, framework-actor-rs, framework-os-rs and puzzle-wasm among others.
3. Only after all of those succeed does it start `storybook dev -c .storybook -p 6010` (vite prebundle, then the port listens).

So at 19:56 the run was still in step 2 (the bun children of age 13 min and the repository:command ticks `still running after 480 s` are those engine builds): the dry run showing "2 stale tasks, no Rust or wasm" is true for the Nx graph but misses these nested `:wasm` runs, which are cache checks when current and full cargo builds when stale. The old puzzle wasm package in the slot (2026-11-27) is stale against the current sources, so `puzzle-plugin:wasm` (about 2 h, 1316 units) is part of this path, and port 6010 can not answer before it has finished. The warden cancels (`SIGTERM ... killing process 943121`) in the log at the end are my stop of the run by PID.

Command for next time (not started): first check which engines are stale without compiling, one at a time, `repo run @semio-tech/puzzle-plugin:wasm --dry-run` and the same for the five framework engine projects named in the catalog; then

`repo run repo-storybook:dev-storybook-puzzle --parallel=1`

from the same checkout as before (the sealed lane `main` and the kept lane clone are reused automatically by the same lane; the clone is only redone when it seeds from a different sealed lane). It reserves 512 MB for one job instead of 4898 MB. Do not use `puzzle-2d` or other scopes to dodge it: every puzzle scope lists `puzzle-wasm`. A cheaper first dry check that needs no wasm at all is the viewer harness against the static `repo-storybook:dev-storybook-ui` scope, which has no puzzle engine.

## Run order (prepared, nothing started)

Precondition for all steps: the `@semio-tech/puzzle-plugin:wasm` package is published in the slot `/home/deck/semio/.cache/b/p/m/browser/prototype/wasm-packages/d30e56a055ea2d5bde08382c/` (fresh, newer than 2026-11-27) and the renderer engine `:wasm` targets are current. Check with swap below 7500 MB and `repo capacity status` showing no Rust compile holding the memory. Run one step at a time, stop each server by its own PID afterwards.

| # | Step | Command | Expected memory | Pass | Blockers |
|---|---|---|---|---|---|
| 0 | Story type check, once | `repo capacity run --memory=1900 -- repo tools exec --light node -- --max-old-space-size=1900 node_modules/typescript/lib/tsc.js -p js12-tsconfig-dev-story2dboard.json --pretty false` (and story2dfix, story3d, story5d) | under 1900 MB heap, one config at a time | exit 0, 0 errors (before: 13 errors in `🛠️ShellHelpers/🎛️command-registry/🟦️.tsx`, `IconName` of the generated manifest lacks the catalog icon names) | memory queue |
| 1 | Storybook Puzzle, port 6010 | `repo run repo-storybook:dev-storybook-puzzle --parallel=1` | about 1 GB observed; request must stay at or below 1500 MB (the default sizing reserves 4.8 GB, see item 3 of Update 3) | `curl -sf http://127.0.0.1:6010/` answers, the three puzzle viewer stories mount, no page errors | port 6010; the engines step runs the `:wasm` children first, so only start after the package is built; lane clone reused; lease on the storybook compiler state |
| 2 | Viewer harness, against step 1 | `bun js12-browser-surfaces.mjs --storybook --out 🗑️generated/js12-browser` (under `repo capacity run --memory=1200 -- repo tools exec --light bun --`) | Chromium about 600 MB | `results.json` has PASSED for the three viewer stories: canvas has more than 2 distinct colours, zero console and page errors | step 1 running; unreachable URL is reported BLOCKED, not a pass. Stop Storybook by PID afterwards |
| 3 | Time-travel serves 6012/6013/6014 | `repo run @semio-tech/framework-os-dev:activate-puzzleNd-react-prototype` once, then the serves it activates | each serve about 1 to 1.5 GB (vite plus wasm, 299 MB wasm in memory) | ports answer | ports 6012, 6013, 6014 (wgpu 6112 to 6114); one serve at a time under the memory limit; each needs prepared plugin modules |
| 4 | Editor harness | `bun js12-browser-surfaces.mjs --serve2d` (then `--serve3d`, `--serve5d`) | Chromium about 600 MB beside the serve | editor canvas paints, zero errors | the matching serve running |
| 5 | Edit, undo, redo | `bash js12-browser-edit.sh` (runs `puzzle-2d-rs:test-browser-time-travel --only 1,2,3,4,5,6`, `puzzle-3d-rs:test-browser-lifecycle`, `puzzle-5d-react:verify-lifecycle`; each depends on the activate target and brings its own serve) | one target at a time, about 2 GB with browser | each log ends with its scenario steps passed (2D steps 1 to 6 include undo and redo chords); exit 0 | its own serve ports: stop the serves of step 3 first, or the port is taken |

Order of dependencies: 0, then 1 then 2 (stop Storybook), then 3 then 4 (stop serves), then 5. Steps 1 and 3 must not run together: both are heavy and 16 GB with the Rust queue running leaves about 2 GB.

## Update 4: the 13 story-config errors (IconName)

Not typegen of the actor and not `graduation-cap`: that name only starts the array expression at line 238. The error text: `Type '"anchor"' is not assignable to type 'IconName'` for `iconId` of `CommandDefinition`.

Two `IconName` types exist. (a) `@semio-tech/assets` `IconName = keyof typeof ICONS`, generated into `🧰️framework/🔨️modules/🖼️assets/🔣️icons/🤖️generated/🖼️icons/🟦️.ts` from the icon svg folders: 291 names, includes graduation-cap and anchor. (b) the manifest `IconName` (type of `CommandDefinition.iconId`), a hand-written TypeScript literal inside the Rust source `🧰️framework/🔨️modules/🧬️schema/📽️projection/🎟️rows-h-t/🦀️.rs` line 53 (SchemaMetadata "IconName"), emitted by typegen to the git-ignored `🛂️manifest/🤖️generated/🪪️manifest/🟦️.ts` (rewritten at 22:15 by the finished typegen, so output landed in the right place but from a stale input). That literal had 250 names; 41 catalog names were missing (activity, anchor, archive, battery, bim-plan, bim-world, binary, box-select, cable, check-circle, circle-dashed, clipboard-check, cloud-sun, cube, drawing, file-diff, flag, frame, generation2d, git-commit-horizontal, and 21 more). graduation-cap was in both.

Fix at the source (no casts): line 53 of the Rust file now lists all 291 catalog names in the same sorted form. The ignored generated file got the identical line so the check could be verified; the next typegen of `@semio-tech/framework-actor-rs:typegen` (or whatever target projects `rows-h-t`) writes the same bytes. Needed after the browser build, not in parallel with it: that target plus its Rust dependents rebuild, because the schema crate source changed.

Check (`repo capacity run --memory=1900`, `--max-old-space-size=1700`, js12-tsconfig-dev-story2dboard.json): before 13 errors (exit 2), after 0 errors (exit 0). The other three story configs share the same file and were not rerun (memory).

## Update 5: icon catalogue law, remaining story configs

Decision (one sentence): the projection cannot derive the union from the catalogue because `@semio-tech/assets` already depends on the schema module (its validator), so deriving would tie the two modules together in the wrong direction; the literal stays and a read-only law compares both sets.

Law (can land now, only reads files): `🧰️framework/🔨️modules/🧬️schema/📽️projection/🧪️tests/🎨️icon-catalogue/🟦️.ts`. It parses the `IconName` literal of `🎟️rows-h-t/🦀️.rs` and compares it with `readCatalogSources` of the assets icon builder (the icon folders, not the ignored generated list), reporting `{missing, surplus}`. Run: `repo capacity run --memory=1000 -- repo tools exec --light bun -- test "./<path>"` gives 2 pass, 0 fail against the live file (which already has the 291 names). Red proof in a copy (`scratchpad/icon-law`, rows file without "anchor"): 1 pass, 1 fail with `missing: ["anchor"]`. The second test of the file checks the law names one missing and one surplus name.

The Rust file is not changed again by me; the earlier line 53 edit is already in place and needs the typegen rerun after the browser build.

Remaining story configs: `bash js12-tsc-1900.sh story2dfix story3d story5d` (one after the other, 1900 MB request, heap 1700, summary in `🗑️generated/js12-tsc-summary-1900.log`). Not run: `repo capacity status` showed 1261 MB spare, then 220 to 1440 MB over 3 minutes, below the 2500 MB condition, swap 6.6 GB.

## Update 6: can Storybook and the serves read a package outside the official slot?

Answer by reading: no existing variable or option does that.

- Storybook (`.storybook/main.ts` lines 149 to 151) and the dev serves resolve `@semio-tech/puzzle-wasm` through `frameworkOsEngineDeliveriesV1(repositoryCachePartitionRootDataV1(repoRootPath, "products"), {mode, facet})` (`🕸️engines/🟦️.ts`). The delivery `root` is derived from the workspace path alone (`repositoryWasmPackageRequestV1`, slot `<products>/browser/<mode>/wasm-packages/<24 hex of sha256(sourceOwner)>`); `repositoryCachePartitionRootDataV1` reads no environment variable. `managedWasmPackagesVitePluginV1` then resolves the package name to files below that root, and the Vite fs allow-list is built from the same root. The same function feeds `♻️mit-bestand/🧺️demonstrator` and `🏢️semio-tech/🎡️play`.
- The only other wasm variables (`SEMIO_WASM_BUILD_POLICY`, `SEMIO_WASM_OPT_BIN`, `SEMIO_TOOL_WASM_BINDGEN`) steer the producer and its tools, not the consumer.
- A second checkout as workspace root would change the root, but a second worktree is forbidden, and a lane checkout would still have to be seeded with the slot.

So the bindgen package of the link chain cannot be used without touching the slot or the code. Smallest code change if wanted (not applied): an optional `SEMIO_WASM_PACKAGE_ROOT_<PACKAGENAME>` read in `frameworkOsEngineDeliveriesV1` that replaces `root` (and checks the declared files exist), with a test in `🕸️engines` tests that a row with the variable resolves under the given directory and one without it is unchanged. Without that, Storybook and the serves wait for the official publish of `@semio-tech/puzzle-plugin:wasm`, which is the final build the coordinator already plans.

Step 3 (Storybook Puzzle and the viewer harness) is therefore not started.

## Update 7: memory of the official wasm step (code reading only)

My own `repo run @semio-tech/puzzle-plugin:wasm --dry-run` was cancelled by pid before it produced a result (its graph plan reserves memory); no stale list from it. Nothing was started beyond that.

- Producer: `buildWasmWebV1` in `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🕸️wasm-build/🟦️.ts`. Non-threaded path (lines 251 to 256): `wasm-pack build --mode no-install --profile <mode> --target web --no-pack`, plus `--no-opt` in prototype mode (line 184, `wasmPackBuildArgumentsV1`). wasm-pack runs `wasm-bindgen` from PATH through the memory-admitting `scheduler` shim (`🛠️post-link/🟦️.ts` line 37). Threaded path (lines 239 to 250) calls `wasm-bindgen` directly with `policy.bindgen.args`.
- wasm-opt does not run for this crate at all: `🌎️hub/🧩️compositions/🧩️puzzle/🧩️component/📦️packages/🦀️rust/Cargo.toml` lines 23 to 28 set `wasm-opt = false` for the wasm-pack profiles dev, release and custom, and prototype passes `--no-opt`. So no wasm-opt grant (cold forecast for it would be 768 + 32 MB per input MB, about 6.4 GB for 175 MB, which is not incurred).
- wasm-bindgen: cold forecast `512 + 24 MB per input MB` (`🛠️post-link/🧬️schema/🔣️.json` line 12). The core is 174 996 228 bytes (167 MiB): 512 + 24 * 167 = about 4.5 GB cold; the cold forecast is capped by `postLinkMegabytes: 2048` for the 16g worker class (`🏔️ceiling/🧬️schema/🔣️.json` line 19), so the first grant is clamped and the real need (observed 6239 MB by the guard) is only learned from a recorded peak. That matches the cancellation (6239 used, 5700 granted).
- Stripping before bindgen: nothing strips. `bindgen.args` is `[]` (`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🕸️wasm/🔣️policy/🟦️.ts` line 87); no `--remove-name-section`, no `strip` in `.cargo/config.toml` (only `[profile.dev] debug = "line-tables-only"` line 75 and `debug = false` for dependencies line 78) and none in the component's Cargo.toml. wasm-bindgen drops DWARF unless `--keep-debug` is given (tool default, not verified in this repo), but keeps the 22.6 MB name section, which it parses into its in-memory module: that is the part of the 6.2 GB I would attack.

Verdict: the official bindgen step needs about 6.2 GB on this host (floor 3169 MB, 15.8 GB total), so it fits only when nothing else heavy runs; it does not need more than 6.4 GB because wasm-opt is off. Options, none applied (all are shared build code or the component profile):
1. `bindgen.args: ["--remove-name-section"]` at `🕸️wasm/🔣️policy/🟦️.ts` line 87 (and for the threaded path the same list): removes the 22.6 MB names, smaller walrus tree; costs readable wasm stack traces in the browser, changes the package digest.
2. Linker side: `strip = "debuginfo"` or `"symbols"` for the component package in `.cargo/config.toml` (a `[profile.dev.package.<component>]` block next to line 78); the compile graph of the crate then rebuilds that one unit.
3. Keep as is and run it alone with a 6200 MB grant (what the coordinator restarted), with the capacity clamp rule of 7000 MB respected.

## Update 8: painted board (Node, not a browser)

`claude-painted-board.sh <package>` with `browser-linked-t3tzf96j/package` (core of 01:35, 162 232 245 byte `semio_puzzle_bg.wasm`): exit 0. This is a Node check, not a browser check: `current-board-examples.mjs` loads the package in Node, parses each 2D example DSL with `puzzle2dParseDslJson`, projects it with a ticket-built Cargo probe of the Rust board projection, validates the result against the board snapshot JSON schema with Ajv and loads it in a wasm `BoardSession`; node and edge ids are compared. Results: concrete-forest 1 node, 0 edges; nakagin-capsule-tower 180 nodes, 179 edges. The script needed `semio-framework-value` as a dependency of the probe (the board projection source now uses `semio_framework_value`); added to `claude-painted-board.sh`.

## Update 9: rest of the link chain and the real-browser question

Run from the repository root (`js12-chain-rest.sh`, 2350 MB each, one after the other, package `🗑️generated/browser-linked-t3tzf96j/package`):
- `ui-wasm-smoke.mjs package board`: exit 0. Parsed 2D, 3D and 5D examples (3D nakagin 180 objects; 5D nakagin 180 parts and 179 fasteners; 5D capsule-dream 2880 parts and 2864 fasteners) with the staged package in Node.
- `probe-puzzle-wasm-delivery.ts package bundle --stories`: exit 0. Vite bundled board, puzzle-2d, puzzle-3d and puzzle-5d with the generated wasm (`semio_puzzle_bg-*.wasm` in `bundle/assets`).
- `probe-puzzle-board-factories.ts bundle board`: exit 0. Four production Board factories loaded the bundled wasm once, delivered 7 runtime assets, opened distinct sessions.
All three are Node checks; none runs in a browser. A first attempt failed only because the scripts were started outside the repository root (relative `✏️s/…` paths).

Real Chromium on the bundle: not possible as it is. The bundle has no HTML page (no `*.html` in `bundle/`) and its entries are story modules, not apps: `bundle/puzzle-2d.mjs` line 218 is `export { ConcreteForest, NakaginCapsuleTower, meta as default }`, a Storybook CSF module whose Vite inputs are declared at `probe-puzzle-wasm-delivery.ts` lines 23 to 27 (`🧪️.story.tsx` files), so mounting them needs Storybook's renderer, decorators and the renderer wasm engines, which is the Storybook run this worker was told to leave until the official package is published. A hand-made mount page would be the detour the coordinator excluded, so `js13-real-browser.mjs` was not written and no browser, server or screenshot exists for this core.

Draft for the coordinator on the bindgen memory: `bindgen-memory-dec13.md`.
