# os, semio, cpp native port (stream D)

## Result
- `repo os`, `repo semio`, `repo cpp` are native verbs (`root.json` + `command-tree/🦀️.rs`, `raw()` argument tails), served by `🚦️verbs/🛠️workspace-tool-verbs`. They left the workspace registry, so `plan_with` now selects `domain`. `repo dev mcp stdio os ...` is untouched (still `workspace`, first rule of `plan_with`).
- New crates (taxonomy `📚️library/🎛️commands/`):
  - `🧩️os` -> `semio-framework-repo-command-os`: argument laws, cargo gate interface, runner build, watch frames, watch supervision, watcher locator interface.
  - `🛠️cpp` -> `semio-framework-repo-command-cpp`: closed command router (`all` answered natively, other commands handed to the CMake owner script).
- Cargo: `CargoGate` trait; `RepoCargoGate` validates every request in process with `semio-framework-repo-cargo-request::read_request` (store shared, configuration = `SEMIO_BUILD_MODE` or prototype) and runs this executable as `repo cargo --store=shared --configuration=<mode> -- <cargo args>`. No raw cargo is spawned.
- Watcher: `WatcherLocator` interface; `RegistryWatcher` resolves tool `repo-watch` with the tool-registry `Resolver` (never builds; message tells to run `repo tools setup`).
- Cancellation: `run-and-projection` now attaches the process cancellation control for `export|os|semio|cpp`; child runs are killed (exit 130) on cancel, watch supervision stops runner and watcher.
- Language: all messages are en/de (`Text`), language from the command control.

## Deleted
- `🎛️commands/🧩️os/🟦️.ts`, `👁️watch/*` TS, `🧪️tests/*.ts`, inventory export `inventory/commands/os` (package.json + `📇️inventory/🎛️commands/🧩️os`), allowlist row, registry entries `os`, `semio`, `cpp`.
- Fixtures moved to `🧩️os/🧫️fixtures` (watch frames, runner artifacts, policy-append) plus `🧭️argument-laws.json` generated from the TS functions (node oracle) before deletion.

## Deliberately kept (not dead)
- CMake TS closure `🏗️build/🛠️cmake/**` including `CppScript` and `📜️script.ts`: it is the CMake owner. Nx/Bazel project targets (`repo ./...cmake/📜️script.ts cpp <op>`), the units planner (`📋️units`), the tool registry adapter and the toolchain-pin tests depend on it, and it holds the lease/store/receipt custody (about 46 KB) that has no native equivalent yet. The native router only admits and delegates. Porting that custody is a separate stream.
- Not ported: the TS `buildBudgetMs` relay budget (the cargo relay applies its own default).
- The usage text of `semio` now names `repo semio` (the old text named the retired script form).

## Verification
- Tests: `🧩️os/🧪️tests/🦀️.rs`, `🛠️cpp/🧪️tests/🦀️.rs` (fixture driven; fake gate/owner). Build recipe: plain cargo with `CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER=` under `repo capacity run` because `repo cargo` is broken.
- Supervision against real child processes has no automated test (TS used injected fake processes).
