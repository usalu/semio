# Comparison targets: native Rust route against the TypeScript semio route

Read-only list, made by reading the manifests and the Rust decision code. Nothing was built, run or downloaded. Line numbers are from the tree as read on 23 Dec; re-check them if the files changed.

Scope of "root" below: the workspace manifest `📋️project.json` at the repository root. Other paths are relative to `/Users/ueli/Documents/semio`.

## Status of the native route in the tree as read

- Native admission: `early_task_plan` (`🔨️modules/⌨️cli/🧭️repo-cli/🏃️script-runtime/🦀️.rs:606`) calls `current_plan::request`, which calls `plan_words` (`B/🗂️queries/pinned_inputs.rs:184`). That admits only the words `run`, `run-many`, `affected`, and only when the tool is `semio`.
- The tool comes from `SEMIO_BUILD_TOOL`, else `--tool`, else the registry default. The registry default is `nx` (`B/🔌️backends/📋️registry/🔣️.json`, entry `nx` has `"default": true`). So `--tool=semio` or `SEMIO_BUILD_TOOL=semio` is required for `run-many`, `affected` and `exec` to be native.
- In the tree as read, `step()` (`B/🗂️queries/current_plan.rs:110`) refuses every target whose `cache` is not exactly `false` (line 124, reason `cached`). So cached targets go to TypeScript until patches 2 to 5 are live. Uncached targets can run natively.
- When the native route refuses, it prints `[repo-tool] semio steps aside: {reason}; the TypeScript route takes over` (`B/🔣️policy.json`, `directRun.stepsAside`). The TypeScript route then runs the whole task. So a declined target must be run with `--dry-run` first.

## Targets

| # | Target (file:line) | Form | Language | Cache, deps | Reads / writes | Native status in the tree as read | Why safe / what can make it slow or unsafe |
|---|---|---|---|---|---|---|---|
| 1 | `workspace:agents-check` (root:1752) | `repo agents check` (not a `.ts` script) | repo tooling | cached, 0 deps | reads AGENTS.md and config inputs; writes nothing declared | declines `shell` (`current_plan.rs:147`, `literal()` needs a `.ts` script) | Decline check only. Read-only as far as the command name says; not verified in its script. Dry-run first. |
| 2 | `@semio-tech/framework-plugin-web:support` (`💻️os/🔨️modules/🔌️plugin/📦️packages/🟦️typescript/📋️project.json:18`) | `repo ./📜️script.ts support` | TypeScript | cached, 0 deps | reads 3 inputs, writes `{projectRoot}/.🧾️store/support.json` | declines `cached` at line 124 first; after that the receipt output is declined at line 125/126 (`receipt`) | Shows the receipt decline. Writes only its own receipt. Dry-run first. |
| 3 | `@semio-tech/pets-react:dev` (`🐾️pets/🎯️targets/⚛️react/📦️packages/🟦️typescript/📋️project.json:73`) | `repo ./📜️script.ts dev` | TypeScript | uncached, 0 deps | starts a dev server | declines `continuous` (line 117, reason `executor`) | Would start a long-running server on the TypeScript route. **Dry-run only.** |
| 4 | `workspace:deps-python` (root:2504) | quoted `repo "…/📜️script.ts" sync python` | repo tooling | uncached, deps `ui-styling-py:deps`, `energy-oracle-py:deps` | installs Python packages, mutates host store | declines `orchestration` (metadata at root:2518, check at line 116) and the quoted form is `shell` (line 147) | Installs and downloads. **Dry-run only.** |
| 5 | `@semio-tech/framework-actor:test` (`🎭️actor/📦️packages/🟦️typescript/📋️project.json:12`) | `repo ./📜️script.ts test` | TypeScript | cached, 0 deps, named inputs `default`, `^default`, `testEnv`, `reads` | reads sources; no outputs | declines `cached` today; served after patches 2 and 5 | Smallest cached target with no dependencies. Unknown: whether the script starts other tools; check the script before the first run. **Empty-store target A.** |
| 6 | `@semio-tech/framework-os-dev:generate-playground-session` (`💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/📋️project.json:729`) | `repo ./📜️script.ts playground-session` | TypeScript | cached, 0 deps | writes one declared generated file under `🤖️generated/🎮️playground-session/` | declines `cached` today | Writes a generated file in the shared worktree; that file is declared, so allowed, but compare by digest. **Empty-store target B** (cached with outputs). |
| 7 | `@semio-tech/repo-test-domain:test-report` (`🦑️repo/🔨️modules/🧪️test/📋️project.json:97`) | `repo ./📜️script.ts report` | TypeScript | cached, 0 deps, runtime input `repo tools exec --light node -- …` | runtime input; writes declared `.🧬semio/🦑️repo/⚡️cache/tests/reports/latest/📋️junit.xml` | declines `cached` today | Runtime-input form. Runs `node` through `repo tools exec`, which may need the tool to be installed; open. |
| 8 | `@semio-tech/framework-replication:test-retained-wire-field` (`🔨️modules/📡️replication/📦️packages/🟦️typescript/📋️project.json:143`) | `repo ./📜️script.ts test-retained-wire-field` | TypeScript (with Rust-named inputs) | cached, 0 deps, 10 inputs incl. environment `SEMIO_TEST_LEVEL`, `SEMIO_TEST_BUDGET_MS`, `SEMIO_BUILD_BUDGET_MS` | reads fixtures and `.rs` files | declines `cached` today | Environment-input form. Open: the inputs name Rust files, so the script may call Cargo; the script was not read. |
| 9 | `@semio-tech/repo-lib:typecheck-units` (`🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📋️project.json:1453`) | `repo ./📜️script.ts typecheck units` | TypeScript | **uncached** (`cache: false`), 0 deps | reads sources; no outputs | served natively (no refusal on this path) | Uncached script form. Can be slow (unit-by-unit typecheck); may need a time limit. |
| 10 | `@semio-tech/framework-schema:check` (`🔨️modules/🧬️schema/📦️packages/🦀️rust/📋️project.json:43`) | `repo ./📜️script.ts check` | Rust | cached, 0 deps | Cargo check of the crate; path dependencies on about eight workspace crates | declines `cached` today; after that `cargo` (line 129) if a Cargo directory is set | Check only, no codegen. Only one Rust build at a time, and no large crates in this closure. Open: the closure is not counted; `cargo check` compiles dependency crates. |
| 11 | `@semio-tech/repo-events-go:test` (`🦑️repo/🔨️modules/📡️events/📦️packages/🐹️go/📋️project.json:17`) | `repo ./📜️script.ts test` | Go | cached, 0 deps, inputs incl. `goToolchain` | reads sources; no outputs | declines `cached` today | Go form. Open: `go test` may download modules if the module cache is cold; no network allowed, so check the cache first. |
| 12 | `@semio-tech/repo-lib:test` (`🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📋️project.json:1529`) | `repo ./📜️script.ts test`, closure of 2 own tasks | TypeScript | cached, deps `test-runtime-wasm-custody`, `test-private-native-birth` | reads sources; no outputs | declines `cached` today | Several dependencies that can run in parallel. Heavy (wasm). **Empty-store target C** (closure). |
| 13 | `@semio-tech/stdio-js:check` (`✏️s/🧑‍💻dev/🗄️stdio/📦️packages/🟦️typescript/📋️project.json:122`) | `repo ./📜️script.ts check`, `dependsOn: ["^build"]` | TypeScript | cache absent, caret dependency | depends on `build` of its dependency projects | declines `cached` today (absent counts as not false) | Only caret closure in the tree (three targets, all `stdio-js`). `options-outputs.md` says `stdio-js:build` cannot build at all, so this closure is expected to fail. **Open**; dry-run first. |
| 14 | `@semio-tech/energy-oracle-py:test` (`✏️s/🔌️plugins/🔋️energy/🔮️oracles/📦️packages/🐍️python/📋️project.json:121`) | `repo ./📜️script.ts test`, depends on `deps` | Python | cached, 1 dependency (`deps`) | `deps` installs packages | declines `cached` today | Python language. The dependency installs packages, so **dry-run only** until `deps` is already satisfied. |
| 15 | `@semio-tech/repo-test-dotnet:build` (`🦑️repo/🔨️modules/🧪️test/📦️packages/🔷️dotnet/📋️project.json:21`) | `repo ./📜️script.ts build`, depends on `deps` | .NET | cached, 1 dependency (`deps`), output `{projectRoot}/.🧾️store/build.json` | restore downloads NuGet packages | declines `cached` today, then `receipt` (line 125/126) | .NET language. **Dry-run only** until the NuGet cache is warm; the receipt output also declines. |

Not in the table: `parallelism: false` (4 targets, e.g. root `deps-trunk`); configured targets (64, all declined by `configuration` on line 136 unless env-only); `rustUnit` and `readyWhen` (none authored in this tree).

## Forms with no authored target in this tree

- **Several commands in order:** no target has a `commands` list (scan of all 4187 targets), and no command contains `&&`, `;` or `||`. Order comes only from `dependsOn` (row 12).
- **Probe:** no target has a probe form. `repo-lib:probe-nx-owner-arguments` is named a probe but is an ordinary uncached test script; it is not a separate form.
- **Continuous that is served:** none. Every continuous target is declined (row 3).
- **Caret closure that works:** none found; row 13 is the only caret closure, and it is expected to fail.

## Commands, both routes

Native route: add `--tool=semio` (or set `SEMIO_BUILD_TOOL=semio`). Plain run without a tool name is native only for uncached literal scripts.

TypeScript route for the same command: set `SEMIO_BUILD_PARALLEL=<n>` (use the same value on both routes). This makes `plan_words` return nothing (`pinned_inputs.rs:187`), so the native request is not admitted and the TypeScript semio route runs. No file is changed. This covers `run`, `run-many` and `affected` only. **No verified switch exists for `exec`**; open.

- Single target: `repo run <project>:<target> --tool=semio`
- `run-many`: `repo run-many --targets=test --projects=@semio-tech/framework-actor,@semio-tech/framework-replication --tool=semio`
- `affected`: `repo affected --targets=test --files=<one file> --tool=semio`, with the file `🧰️framework/🔨️modules/🎭️actor/📦️packages/🟦️typescript/📋️project.json`. The `--files=` option comes from `design.md`; the TypeScript parser was not read, so it is open.
- `exec` (harmless): `repo exec --projects=@semio-tech/framework-actor,@semio-tech/repo-test-domain --tool=semio -- echo ok` (form confirmed by the error text in `🧮️task-model/🟦️.ts:21`).

## Empty-store measurement (three targets: rows 5, 6, 12)

No environment variable for the semio store was found. The products store `.cache/b/p/m` comes from the workspace root (`withRepositoryCacheStoreV1(workspace, "products", …)`, `⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts:322`). `SEMIO_UNIT_CACHE_ROOT` is the Cargo unit cache, and `SEMIO_STORE_ROOT` is read only by fleet status (`🚢️fleet-status/⌨️command/🦀️.rs:65`). So an empty store needs a scratch workspace copy, which was not checked against disk space (about 15 GB free). **Open.**

## Run order (cheapest first)

1. `workspace:agents-check` (dry-run, decline)
2. `framework-plugin-web:support` (dry-run, decline)
3. `pets-react:dev` (dry-run, decline)
4. `workspace:deps-python` (dry-run, decline)
5. `framework-actor:test` (empty-store A)
6. `generate-playground-session` (empty-store B)
7. `repo-test-domain:test-report`
8. `framework-replication:test-retained-wire-field`
9. `repo-lib:typecheck-units`
10. `framework-schema:check` (Rust)
11. `repo-events-go:test` (Go)
12. `repo-lib:test` (empty-store C, closure)
13. `stdio-js:check` (caret, expected to fail)
14. `energy-oracle-py:test` (Python, after `deps` is warm)
15. `repo-test-dotnet:build` (.NET, after NuGet is warm)

## Open points

- Whether cached tasks are native only after patches 2 to 5; the tree as read declines them.
- Whether the scripts of rows 5, 8, 9, 11 call Cargo, Go modules or tools that download.
- Whether `affected --files=` and `exec` have a verified TypeScript switch.
- Empty-store disk and birth cost on a scratch copy.
- Rows 13, 14, 15 need warm caches before they can be compared.

## The script (23 Dec)

`compare-routes.py` runs the samples of `compare-routes.json` over both routes; `compare-routes.test.py` checks it against a pretend `repo` (12 cases pass). It has not run on the installed `repo` yet.

- Plan only: `python3 -I compare-routes.py <repository> <new folder outside it>`; add `--run` for the runs, `--heavy` for `closure` and `uncached`, `--rust` for the one that compiles, `--only=small,go` for single ones.
- Compared: plan with all edges, exit code, order against the edges, cache key of every task, outputs with mode and digest, task text without times. Shown without judging: route really taken with the reason, time, time until the first task.
- Pass without the cache: native, then TypeScript. Pass with it: TypeScript, then native, so the native run must accept what TypeScript stored.
- Outputs are put aside first and put back after every run. A sample whose outputs cannot be named exactly is not run.

Corrections to the text above:

- `SEMIO_BUILD_PARALLEL` also moves `exec` to the TypeScript route (`plan_words` handles all four words).
- Since patches 2 to 6b are live, the source no longer declines `cached`; the installed `repo` still does until the next install.
- `stdio-js:build` has its `artifactPackage` since patch 0b; row 13 is no longer expected to fail for that reason.

Two conditions seen on this Mac at 03:45:

- The native route needs a sealed graph. There was none (`NoLocalGeneration`), so the command went on in TypeScript. First measure `--without-graph`, then seal once, then compare with `--run`.
- The TypeScript route asked for 4459 MB (at least 2048 MB) to read the graph and waited for more than 85 s with about 0.5 GB to spare. Times taken while waiting do not count; the script marks them.

### Without a sealed graph

`--without-graph` holds slice 7 to its goals: median below 300 ms after one warming call, peak below 300 MB, no TypeScript process, same plan as TypeScript. Peak memory is that of the largest single process.

- It works only while the machine holds no sealed graph, and refuses otherwise. All samples are planned natively first; a TypeScript plan may seal a graph.
- A native plan that hands over is stopped at once, so it costs no TypeScript planning.
- Hiding the graph by moving `SEMIO_MACHINE_STATE_DIRECTORY` was rejected: the replica identity moves with it, and `mesh.ensure` may start an enrolment that inherits it.

Order in the quiet window: `--without-graph`, seal, plain, `--run`.
