# Puzzle graph cycle: dev-s-react-prototype

## Finding
The cycle `puzzle-plugin:wasm -> puzzle-2d-rs:graph-generate -> puzzle-plugin:wasm` is created by the repo's native-target input rule, not by the puzzle `project.json`.

Evidence (sealed Nx graph `.cache/b/n/m/nx/graphs/.../project-graph.json`, 11:03): the inferred `puzzle-2d-rs:graph-generate` has `dependsOn` including `@semio-tech/puzzle-plugin:wasm` and the inputs `nativeTestSources`, `^nativeTestSources`, `{input: default, projects: [..., puzzle-plugin, ...]}`, executor `owner-command`. No other puzzle-2d-rs target carries that edge.

Rule (`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧱️project-assembly/🟨️.mjs`):
1. `graph-generate`'s `📜️script.ts` closure reaches the Cargo test driver, so it is classed `nativePolicyTarget` and `nativeTargetRunsTestsV1` returns true.
2. `nativeTargetInputsV1` then replaces its declared inputs' broad groups with `nativeTestSources` + `^nativeTestSources`. The puzzle-2d `nativeSources` glob is `◻️2d/**/*.{ts,...}`, which contains `◻️2d/.../✏️editor/🌉️wasm/🟦️.ts`, importing `@semio-tech/puzzle-wasm`.
3. The source walk resolves that import to the managed compile output of `puzzle-plugin:wasm` (`wasmPackageSourceV1`), adding the producer edge to the generator.
4. The producer side is legitimate: `puzzle-plugin:wasm` depends on `graph-generate` through `withNativePreparation` (the contract's `nativeConsumers`).

A generator's output (`◻️2d/🤖️generated`, also an input glob of the same tree) feeds the compilation, so no broad crate-source group may be an input of the generator. gismap and gisterrain declare no `graph-generate` (no contract), so they are unaffected; the puzzle 2d/3d/5d, draw, jack, rewriting, wires and writer owners all share the same generator pattern and the same latent defect.

## Fix (rule level, all generator owners at once)
- `generatorContractTargetNamesV1(contracts, root, project)`: the generate, preview and check targets of the project's owned generator contracts.
- `generatorTargetInputsV1(generated, declared)`: those targets hash only command closure, lock and their own authored inputs (no `default`, `nativeSources`, `nativeTestSources`, `^...` groups).
- Wired in `project-assembly` where `nativeTargetInputsV1` was applied. `.d.mts` updated.
- puzzle `project.json` needed no edit: `graph-generate` already declares the precise inputs/outputs; the rule now honors them.

## Test
`🧱️project-assembly/🧪️tests/🟦️cyclic-overlap.ts` with fixture `🔣️cyclic-overlap.json` (cyclic-overlap fixture: producer depends on generator; broad groups reach the producer's output; the generator rule yields no cycle, the old rule does). 3 pass via `repo test-file`.

## Plan-only verification
Dry-run log: `🗑️generated/puzzle-cycle-dryrun.log` (see exit line at the end). See result appended below if finished.

Status at write time: the plan-only run was still queued for host capacity ("Reading the project graph slice", 590+ s, 0 MB above the floor), so exit code not yet captured. Verification here is the unit test above. The run keeps going; its final `exit=` line lands in `🗑️generated/puzzle-cycle-dryrun.log`. Delete that log when done.

## Existing inference tests (`repo test-file`, `env -u SEMIO_LEASE_OWNER`, 19 files)
17 passed, 2 failed (346.8 s). Passed: inference root, native-manifests (cargo-go, toml, source-inputs-memo, build-script, projection), script-inputs, project-assembly (incl. new cyclic-overlap), generator-outputs, shared-setup, covered-inputs, target-policy, component-cache, declared-inputs, cache, target-fanout.

Failed, both unrelated to the generator-input change (no generator target involved):
- `course-inputs`: esbuild "No loader is configured for .png" for `🎓️teaching/.../🖼️posters/*.png?url` (asset loader in the teaching course, environment/other lane).
- `demonstrator-targets`: expects activation lanes `[energy, fem3d, generator]` but the demonstrator now declares also `aussuchen, cad, gis2d, puzzle3d` (other lanes added rows; stale expectation).
No regression fix needed from this change. The earlier `🗑️generated` logs (including the dry-run log) were removed by another lane; the dry-run exit code may be lost.

## Follow-up: the two remaining failures
- `demonstrator-targets`: expected activation lanes updated to the declared set (`aussuchen, cad, energy, fem3d, generator, gis2d, puzzle3d`) plus a check that each lane is a declared prepared prototype variant. Passes (3/3).
- `course-inputs`: the esbuild oracle build in the test now maps `.png .jpg .jpeg .webp .gif .svg .avif` to the `empty` loader (`loader` option of `esbuildReads`). The assertion test passes ("every file the target reads is declared or inferred"). The file is then stopped by its memory ceiling: measured 3546, 3875, 4506 and 5101 MB at stop (it is stopped, so the true peak is higher). `file-budgets/🔣️.json` entry raised 2200 -> 3400 MB (reason kept under the schema's 240 characters); this is still not enough, so the test stays red on memory.
- A run with `SEMIO_TEST_FILE_CEILING=off` failed after 247 s with no test output (host content store answered 507 insufficient storage, heavy contention), inconclusive.
Open: the course bundle needs a bounded oracle (smaller entry slice) or a deliberate, measured budget; not guessed further.

## Decisions applied
### course-inputs under 2200 MB
- `file-budgets/🔣️.json` entry reverted to 2200 MB (original reason).
- Oracle is now a declared slice in `🎓️course-inputs/🔣️.json` (schema `🧬️schema/🔣️.json` gained optional `slice` on the `vitest` and `tsconfig` reads; the TypeScript test and the independent Python oracle both apply it): vitest slice = `deploy`, `release-tags`, `mode`; one energy file added to the `files` read; tsc slices = typecheck `{project}/📜️script.ts`, `🚀️deploy/`, `🧪️tests/🧪️deploy/`; build `🏗️builder/🌐️vite/🟦️.ts`. Closure equality against the oracle is unchanged in form (declared or inferred covers every read).
- Result: `repo test-file` passes (195.6 s), not stopped at the ceiling; the sensitivity and Python-agreement tests included. Image extensions use the `empty` loader.
- `demonstrator-targets` passes with the declared lane set.

### Host .70 store refusal (507)
Policy kept: cache-host `reservePercent` 8; other data on host .70 untouched. Client side now: new `🌐️remote-execution/🚀️offload/🈵️store-refusal/🟦️.ts` (classifier for 507 / free-space-reserve refusals, typed reason `fleet-store-full`, bilingual notice "fleet store full; running locally" / "Flottenspeicher voll; Lauf lokal", 60 s refusal memo shared through the offload memo directory). `repo test-file` offload (`🔬️test-file/🌐️remote/🟦️.ts`) maps an infrastructure refusal to that reason, remembers it and runs later files here without asking the store; notices use the new text `run.fleet-store-full` in `🏃️run` and `🌐️remote/🗂️suite`. Test: `🔬️test-file/🧪️tests/🈵️store-full/🟦️.ts` (507 stub: store asked once for four files; typed bilingual text). With the existing remote and suite-remote tests: 3 files pass. The compiler-unit offload path already memoises declines through its own `declined` memo and was not changed.
