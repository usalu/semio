# 🕳️ TypeScript declares, Rust lacks

Compared by reading both producers on 22 Dec (TypeScript: `📥️inference/🧱️project-assembly/🟨️.mjs` `projectWithDefaults` and `📥️inputs/🟨️.mjs` `inferProjectInputs`; Rust: `🏭️native-producer`). Nothing was run: a name found in no Rust source counts as lacking. Tracked projects: 1694 (1369 with a Cargo crate, 79 TypeScript artifact packages, 246 other).

## Verdict

The Rust producer declares targets and their symbolic input lists, but **none of the project's named input groups**. `assembly.rs` sets `namedInputs` to the authored ones and adds only command closure groups (`infer.rs` `project_node`, `assembly.rs` 154-161). A target that says `default`, `production` or `nativeSources` therefore names a group its project does not define; only the workspace's generic groups are left. A native graph must not run or replay anything for any of the 1694 projects.

## Named input groups

| Group | What TypeScript puts in | Target kinds that use it | Rust |
| --- | --- | --- | --- |
| `default` | project folder, platform runtime, owner tree by tool (split by owner view), toolchain files, env and version commands, generated, opaque, runtime-state and output exclusions, authored additions | all | lacks |
| `production` | `default` without tests, examples, features, stories | build | lacks |
| `nativeSources`, `nativeInterface` | Cargo source set of the crate, or whole folders when unresolved | build, check, lint, verify of crates | lacks (names the group, never defines it) |
| `nativeTestSources` | the same with tests | test of crates | lacks |
| `cargoToolchain` | toolchain files and the crate's resolution marker | crates | lacks |
| `ownerPrivate` | the private subtrees of the owner view | targets that use an owner group | lacks |
| `artifactSources` | typed import closure of the artifact source and its registered suites | artifact build, check, test | lacks |
| `artifactCommandSources` | runtime closure of `📜️script.ts`, install scope file, `typescript` package, env, tool versions | artifact build, check, test | lacks |
| declared source contracts (`metadata.sourceInputs`) | contract file and its closure | declared | lacks |
| script provider groups (`metadata.semio.scriptProviders`) | provider closures (1 project) | declared | lacks |
| shared groups (`sharedSources…`) | interning of repeated lists | all | lacks (size only, no meaning) |

## Targets and target fields

| Declaration | Kinds | TypeScript | Rust |
| --- | --- | --- | --- |
| root command targets | workspace root | read from the root script | lacks |
| component build targets | component crates | from `Cargo.toml` metadata | not found |
| print document targets | projects with `printCatalog` | one target per document | lacks |
| Wasm tooling (`SEMIO_WASM_BUILD_REQUIRED`, `deps-wasm`) | `wasm` | added | lacks |
| Cargo build, check, test leaves | crates | added | has |
| artifact inputs replace the list | artifact build, check, test | `default`, `^default`, `artifactSources`, `artifactCommandSources` | lacks |
| store receipt output and cache class | artifact `build`; `wasm` package targets (12) | one restorable receipt | lacks |
| artifact `check`/`test` class `check-without-outputs`, `test` without outputs | artifact | set | lacks |
| generator contract inputs, `dependsOn`, output owners | owned generate, preview | added to the declared target | partly: `generator_inputs` for owned native targets; contract discovery not found |
| generator `checkTarget` augmentation | check | inputs, output roots, `dependsOn` | lacks |
| generator output coupling (`runtime` inputs) | `check*` | added | lacks |
| generated task dependencies | any command that needs generated files | `dependsOn` | not found |
| input precision rules (`preciseInputsV1`) | cached targets with a rule | narrows or adds files and groups, records `inputPrecision` | lacks |
| owner private addition | cached targets | appended | lacks |
| command closure of a non-native target | generic | recipe group | has as a recipe (`staged_generic`), only with a stage |
| command closure of a native target | native | recipe group | has as a recipe (`staged_sources`), only with a stage |
| class exclusions | by target class | subtracted from sources | has (`without_excluded`) |
| cache policy, build modes, serial targets, output admission | all | | has (shared policy vectors) |
| host platform outputs transform (3 targets) | declared | rewrites outputs | lacks (only reads the mark) |
| work class validation | all | refuses | lacks |

## Recipes

Without a stage the Rust producer emits no command closure and withdraws `cache` from command targets. With one it emits recipes that only the TypeScript expands; the direct route refuses what it cannot expand.

## Consequences

1. Mark the native graph "incomplete for execution"; `run` refuses to replay or execute from it; queries say so. To wire when 🧰️framework may be edited again.
2. Order of porting by how much stays stale without it: `default`/`production` (all projects) → `nativeSources`/`nativeTestSources`/`cargoToolchain`/`ownerPrivate` (1369 crates) → artifact groups and fields (79) → precision rules → generator, component, print, root, Wasm targets.
3. Parity proof: the same graph from both producers for every project, compared group by group, on an idle machine through a booked grant.
