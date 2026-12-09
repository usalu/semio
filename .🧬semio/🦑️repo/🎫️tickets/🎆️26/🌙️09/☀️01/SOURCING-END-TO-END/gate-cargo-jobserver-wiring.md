# Gate Cargo builds on the resizable jobserver and the growth controller

## Root cause

The artifact build (`native-build/🟦️.ts`, the `cargo build --locked` spawn) decided "a jobserver is inherited" with `Boolean(MAKEFLAGS || CARGO_MAKEFLAGS)`. A bare `-j5` (no `--jobserver-auth=`) names no pool, so the build skipped `openCargoJobPoolV1`, set a fixed `CARGO_BUILD_JOBS` and ran without growth. Several siblings used the same test (`!env.MAKEFLAGS && !env.CARGO_MAKEFLAGS`) and then set a fixed `CARGO_BUILD_JOBS`. An explicit `CARGO_BUILD_JOBS` additionally disabled the pool altogether (`limit < 1024`).

## One owner

`🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🌱️growth/🟦️.ts` is now the only place that writes `MAKEFLAGS` / `CARGO_MAKEFLAGS` and opens the pool endpoint for a gate-spawned Cargo:

- `cargoJobserverInheritedV1(env)`: true only for a real `--jobserver-auth` (uses `jobserverAuthFromEnvironmentV1`).
- `openCargoJobPoolV1`: an explicit `CARGO_BUILD_JOBS` now only lowers the granted jobs (and stops growth); it no longer bypasses the pool. `directory` is the optional parent of the pool directory; `ports` is an optional override of the growth ports (tests). `close()` returns the typed retirement warnings (`retireJobserverV1`).
- `withCargoJobPoolV1(options, run)`: inherited pool is kept unchanged, otherwise open pool, run, retire.
- Public re-export `@semio-tech/process/artifacts/native-build/growth` (new package entry + file).

## Paths routed through it

| Path | File | Change |
| --- | --- | --- |
| Artifact build (`--source-cut` dev builds) | `native-build/🟦️.ts` | inherited test via `cargoJobserverInheritedV1`; pool always opened without an inherited pool; fixed `CARGO_BUILD_JOBS` line removed |
| Cargo relay | `native-build/🌊️relay/🟦️.ts` | fixed `CARGO_BUILD_JOBS` removed, `captureOwnedProcess` runs under `withCargoJobPoolV1` |
| wasm-pack/Cargo | `wasm-build/🟦️.ts` | fixed `CARGO_BUILD_JOBS` removed, pool opened with the environment and closed in the cleanup chain |
| Exact Cargo laws | `🧪️testing/🦀️cargo/🎯️exact/🟦️.ts` | fixed jobs removed, probe under `withCargoJobPoolV1` |
| Test executable build | `🦀️cargo/🧪️testing/📦️executable/🟦️.ts` | fixed jobs removed, build under `withCargoJobPoolV1` |
| `repo cargo` TS launcher | `🦀️cargo/🚪️launcher/🟦️.ts` | own `createJobserverV1` + `retireJobserverV1` replaced by `openCargoJobPoolV1` (pool directory under the store `TMPDIR`); `jobserverDirectoryPrefix` removed from its schema (unused) |

## Not changed (reasons)

- Component pass (`native-build/🧩️component-pass`): owns one jobserver shared by all Cargo passes, jobs and post-link stages, sized to the admission broker's memory budget, and already has its own unit-growth scheme (`serialCompilerGrowth`). Layering the job controller on it would grow tokens beyond the broker budget; it needs its own design.
- Rust session of `repo cargo` (`🏗️build/⌨️command/🦀️cargo/🛤️session/🦀️.rs`): has a resizable Rust jobserver (auth always present) but no job-growth controller; porting `runGrowthV1` is a separate task.
- Ready sidecar stage (`🚦️ready/🟦️.ts`) still exports `CARGO_BUILD_JOBS` and `MAKEFLAGS=-jN` for the machine bootstrap stage (guarded by its own test). Cargo inside it now gets a pool bounded by that explicit limit but no growth; a likely source of the observed bare `-j5`.

## Test

New language-agnostic fixture `native-build/🌱️growth/🧪️tests/🚀️spawn/🔣️.json` with `🟦️.ts`: a real child process spawned under `withCargoJobPoolV1` reads the fifo itself and reports auth, `CARGO_BUILD_JOBS` and published tokens. Cases: bare `-j5` gets a fifo pool, one job stays one job, inherited pool kept, explicit limit lowers and stops growth, an admitted booking grows the pool under the running child (published 1 to 4), a refused booking leaves it unchanged. Posix only (the Windows semaphore is not readable by a plain child).

## Results

`repo test-file`:

| Suite | Result |
| --- | --- |
| `growth/🧪️tests/🚀️spawn` (new fixture) | pass |
| `growth/🧪️tests` (controller fixtures) | pass (4) |
| `wasm-build/🧪️tests/🎰️parallelism` (source assertions updated to the pool wiring) | pass |
| `jobserver/🧪️tests/🔁️resize`, `🔢️local-limit` | pass |
| `🎟️admission/🧪️tests/🧵️frontend-threads` | pass (4) |
| `🎯️recipe/🧪️tests/🚀️spawn` (updated to inject `openCargoJobPoolV1`/`cargoJobserverInheritedV1`) | fails before reaching the pool: its `compileUnitsForHostV1` mock expects a `targets` argument the artifact build does not pass at HEAD (unrelated to this change) |
| `component-pass/🧪️tests/🏃️jobs`, `🧪️testing/📦️executable/🧪️tests` | fail with "A test reached the live repository store of the checkout" (isolation guard of the replica checkout, not the pool) |
| `jobserver/🧪️tests/🟦️.ts` (real Cargo) | exceeded its 300 s budget on the busy host (420 s) |


## Follow-up triage

| Suite | Caused by the wiring? | Root cause | Fix | Result |
| --- | --- | --- | --- | --- |
| `🎯️recipe/🧪️tests/🚀️spawn` | No (HEAD passes no `targets` either) | Production omission: `captureCargoArtifacts` knows `admittedUnits` but did not hand them to `compileUnitsForHostV1`, so the memory-fitting grant ignored the admitted targets. The fixture was right. | `native-build/🟦️.ts`: `compileUnitsForHostV1({...,targets:admittedUnits})` | pass |
| `component-pass/🧪️tests/🏃️jobs` | No (every stub-based component-pass suite fails the same way, e.g. `🔁️retry`) | The stub workspaces lived in `SEMIO_TEST_ARTIFACT_DIR`, outside any private repository, so the Cargo lock custody (`repositoryLeaseDirectoryV1(workspaceRoot)`) resolved to the live store of the checkout and tripped the store fence; the first failure closed the admission, so all 16 tests failed. | `🎭️stub/🟦️.ts`: `artifacts` is now a scratch directory of `privateRepositoryWorkspaceV1()` (guard untouched). The guard error is gone and the stub runs reach real Cargo planning. | not green: the file no longer fails fast but ran 420 s against its 300 s suite budget on a loaded host (load 8 to 15, 167 s waiting for capacity), with no per-test output because the harness kills the file. Unproven whether a test hangs or the file is simply longer than its budget. Needs a quiet host or a per-test run. |
| `🦀️cargo/🧪️testing/📦️executable/🧪️tests` | Partly (see below) | (a) the real test opened its store through `withBuildTestInvocationV1`, which re-injects the live root: it must run under `repository.invoke`; (b) nesting a second `withRepositoryCompilerStoreV1` made the production lane's control not a refinement of it; (c) the fixture manifest sat outside the workspace (schema forbids `..`); (d) the fixture lacked `cargo-features=["trim-paths"]` that the CLI profile needs; (e) Cargo hard links its test product (3 links) while the pin refuses multi-link sources; (f) the `runtime-selection` mock lacked `machinePathV1`, `withCargoJobPoolV1` (stale vs the wiring) and a `{graph}` result from `admitCargoSelectionV1` | test: `repository.invoke`, source in `repository.scratch`, trim-paths, no outer store, `SEMIO_UNIT_CACHE_REMOTE=off` during the run (a detached fleet uploader otherwise held the image), mock ports added. Production: the executable is copied to a private single-link staging file when `nlink!==1` and pinned from there. | 4 of 5 pass, including the real Cargo build and run of the test product through `withCargoJobPoolV1`. One `(unnamed)` failure remains: the `afterAll` retirement of the private repository fails with EBUSY on `.../b/r/m/u` because a nested unit-cache lane image (`u/l/p...`) cannot be detached while the test process still holds directory handles under `u/sealed/...`. Not related to the pool; the same retirement path serves every real-lane private repository. |
| `🎰️jobserver/🧪️tests` (real Cargo) | No | The suite built the whole admission crate (`--bins --examples`, including the scheduler binary) for a law that needs only `jobserver-oracle`, in a suite shared with 12 other files under one 300 s budget. | `schedulerBinaries(...names)` builds only the named targets (`--example jobserver-oracle`); the file moved to its own suite `native-jobserver` (own launch declarations for prototype and release, `project.json` target `test-native-jobserver`). | pass (150 s wall including the capacity wait) |

Files touched: `native-build/🟦️.ts`, `native-build/🧪️tests/🦀️cargo/🟦️.ts`, `🎰️jobserver/🧪️tests/🟦️.ts`, `component-pass/🧪️tests/🎭️stub/🟦️.ts`, `🧪️testing/🗂️suites/🔣️.json`, `📋️project.json`, `🦀️cargo/🧪️testing/📦️executable/🟦️.ts` and its `🧪️tests/🟦️.ts` and `🌿️runtime-selection/🟦️.ts`.
