# Native `repo cargo` refusals under Nx tasks

## Cause

1. `framework-actor-rs:typegen` ("Prepared pinned Cargo test runner required")
   - `test_verb::run` (`🏗️build/⌨️command/🦀️cargo/🎚️test/🦀️.rs`) asks `policy::nextest_available` against the ambient `PATH` only.
   - The Nx task `PATH` has no directory of the provisioned `cargo-nextest` (`.cache/b/t/m/native/cargo-nextest/<version>/<host>-<digest>/`); `repo tools list` does register it. The TS path never reached this check for typegen: `runNativeCargoTestsV1` is new peer work.
   - Reproduced with the installed binary: `repo cargo test ...` fails with the same refusal unless the nextest directory is put on `PATH` by hand.
2. `ui-contract-rs:generate` ("no machine capacity grant or registered Cargo tool")
   - `UNADMITTED` is the catch-all for any `None` from `tools::try_light_exec`. Here the `None` comes from `capacity_observation::tool_admission`.
   - The Nx task inherits `SEMIO_HOST_CAPACITY_GRANT` from `repo run`. That grant row (`~/Library/Caches/semio/host-capacity/grants/<id>.json`) was written by the TS gate and has no `revision` field (the schema says `revision` is written by the physical/native writer only).
   - `tool_admission` required `LedgerTransaction::versioned_grant(id)` (a revision-fenced borrow), so every nested native Cargo under a TS-held `repo run` returned `None`.
   - The TS inheritance path (`🎫️gate/🟦️.ts`, inherited branch) never fenced: a live current grant runs the nested body at once under the carried plan (the holder samples the whole process tree).
   - Not reproduced by running the task (memory); established from the live grant row, the code path, and the `repo run` process environments.

## Fix

- `🏗️build/🌡️host-capacity/🎫️gate/📋️rows/🦀️.rs`: new `LedgerTransaction::unversioned_grant(id)` returns jobs and reserved memory of a live unversioned grant.
- `🏗️build/🌡️host-capacity/⌨️command/🏃️run/🦀️.rs` (native crate): `ToolAdmission.carried`. An unversioned live inherited grant is carried instead of refused: the child takes the holder plan (`SEMIO_HOST_CAPACITY_PLAN` when it names the grant, else the grant row), Cargo gets `-j`/jobs from it, nothing is booked, cancellation and settlement use the owned child (`carried_budget`, `carried_status`, `run_carried`).
- `⌨️cli/🧭️repo-cli/🧰️tools/🦀️.rs`: `registered_tool_directory(root, id)` resolves the registered executable directory.
- `🏗️build/⌨️command/🦀️cargo/🎚️test/🦀️.rs`: before resolving the policy, `repo cargo test|lint` puts the registered `cargo-nextest` directory in front of `PATH` (`path_with_runner`). The Nx task environment is untouched.

## Tests added (vectors are language-agnostic JSON)

- `⌨️command/🏃️run/🧪️tests/carried-budget.json` with `carried_budget_follows_the_holder_plan_of_the_same_grant`; `carried_status_maps_every_settlement`.
- `⌨️command/🦀️cargo/🎚️test/🧪️tests/runner-path.json` with `prepared_runner_directory_leads_path_once`.

## Test results

NOT RUN. `repo cargo test --packages semio-framework-repo-cli ...` is refused by the installed binary (failure 1 itself); with nextest put on `PATH` by hand it reaches Cargo and stops at `error: no matching package named serde_json found ... --offline` (`cargo metadata --locked --offline`: the offline dependency store lacks the crate registry). The code was reviewed for types against the neighbouring call sites only; it is uncompiled.

## Needed

- Rust fix: the native CLI must be reinstalled (`repo run repo-mcp:install`, not run by me). A sealed snapshot promote is not enough.
- Before that, run the dependency sync so the offline store resolves, then `repo cargo test --packages semio-framework-repo-cli --manifest-path <repo-cli Cargo.toml> -- carried_ prepared_runner` (with `SEMIO_BUILD_MODE=prototype`).
- Other nested consumers of an inherited grant (`run_scoped` in `🚀️exec/capture.rs`, `✅️verify`) still refuse an unversioned grant; not changed.
- The coordinator's try 2 log (`🗑️generated/comp-note.txt`) was still byte-identical to try 1 (20:35) when I checked, so it cannot yet confirm or deny the refusal. Both refusals come from the installed binary and will repeat until the reinstall.

## Follow-up: `no matching package named base64` (typegen, `cargo metadata --locked --offline`)

### Cause
- The registry is not source-replaced: `.cargo/config.toml` has no `[source]` or vendor section. Offline resolution depends only on `CARGO_HOME`.
- The TS compiler path binds `CARGO_HOME` to `<store>/cargo/home` (`repositoryCompilerLayoutV1().homeDirectory` in `🏗️compiler/📍️layout/🟦️.ts`, policy `cargo-home` in `🧾️ledger/🔣️policy.json`). The live TS native-build child has `CARGO_HOME=.cache/b/r/m/cargo/home`.
- The native `repo cargo` route (compile and test) set no `CARGO_HOME` at all, so Cargo and nextest used `~/.cargo`. That registry cache has 10 crates and no `base64`; `.cache/b/r/m/cargo/home` has `base64-0.22.1` and `0.23.1`. `ui-contract-rs:generate` only needs crates that happen to exist in `~/.cargo`, which is why it passed.
- `CARGO_NET_OFFLINE` is not the difference (`--offline` is passed explicitly by nextest; the ambient value is `false` on both routes).
- Not reproduced with plain cargo (the repo rustc wrapper refuses outside the launcher); established from the two registry caches, the layout code, and the environment of a live TS native-build process.

### Fix (Rust)
- `⌨️command/🦀️cargo/🛤️session/🦀️.rs`: `cargo_home(root)` and `bind_cargo_home(root)`.
- Called in `⌨️command/🦀️cargo/🦀️.rs` (compile path) and `⌨️command/🦀️cargo/🎚️test/🦀️.rs` (test and lint path) next to the `RUSTC` binding, so every Cargo, nextest and metadata child inherits it through `tools exec`.
- Vector test: `🛤️session/🧪️tests/cargo-home.json` with `cargo_home_lies_in_the_rust_backing` (not run: the repo-cli crate test build needs the offline store; after reinstall run `repo cargo test --packages semio-framework-repo-cli ... -- cargo_home carried_ prepared_runner`).

### Needed
- Rust change: reinstall the native CLI.

## Follow-up 2: the capacity refusal returns on generation 6ff9 (inherited grant, upgraded phase)

### What I verified
- The grant row `_4tq8qAfPJ_Nl082joIlVQ` validates as a `Grant` (no extra keys, all required present), has the `.format` marker of the current format (6) and is not `Foreign`. `.upgrade`, `.phases` and `.stats` are never read by `read_grant_isolated` or `unversioned_grant`, so the phase, `upgradedAtMs`/`resumedAtMs` and a pending `.upgrade` marker cannot cause the refusal.
- `policy_holds` is not the cause: the installed binary admits a plain `repo tools exec cargo -- locate-project` (queues, then runs). The host schema was edited at 21:27, one minute after the 21:26 install, but the binary still agrees with it.
- With `SEMIO_HOST_CAPACITY_GRANT=_4tq8qAfPJ_Nl082joIlVQ` set from my shell the same command runs. The failure appears only inside the Nx task.

### Cause (by elimination, not directly observed)
- `tool_admission` turned two transient conditions of a busy ledger into a refusal: `LedgerTransaction::try_acquire(..).ok()??` returned `None` whenever another writer held the writer lock (the holder heartbeats and rewrites its own row every second, and parallel tasks admit at the same time), and `versioned_grant(..).ok()?` / `unversioned_grant(..).ok()??` turned a `WouldBlock` (row rewritten between the two reads) into the same `None`.
- Typegen and generate start in the first seconds of a run, when the upgrade and the other tasks write most. The generation 5970 pass was a lucky read.
- The catch-all text hid all of this.

### Fix (Rust)
- `⌨️command/🏃️run/🦀️.rs`: the parent grant is read by `parent_of`, which waits for the writer lock and retries a `WouldBlock` read (poll 25 ms, at most 10 s, both in `🧬️schema/🔣️.json`, cancellable); fenced and carried parents are read the same way in every phase.
- Every refusal of `tool_admission` now records its own reason (`deny`, texts in `📖️texts/refusals.json`: unsupportedHost, noDirectory, contractChanged, switchedOff, handover, inheritWithoutGrant, disabled, gatePolicy, hostMemory, requestSizing, ledgerUnavailable, ledgerBusy, grantUnreadable, grantGone, cancelled), and `take_refusal` hands it to the Cargo route.
- `⌨️command/🦀️cargo/🦀️.rs` and `🎚️test/🦀️.rs` print `Repository Cargo cannot start natively: <reason>` (English / German); the old text stays only for refusals before any capacity decision (registry, launcher, working directory) and now says so.
- Tests (not run, same offline-store blocker): `an_upgraded_grant_without_a_revision_is_carried_with_its_sidecars` (gate crate, vector `🎫️gate/🧪️tests/upgraded-unversioned-grant.json`, the real row plus `.format`, `.upgrade`, `.phases`, `.stats`) and `every_refusal_reason_has_an_english_and_a_german_text`.

### Needed
- Rust change: reinstall the native CLI. If the refusal still appears after that it now names its reason.

## Follow-up 3: `error: profile 'prototype' is not defined` (typegen test build)

### Cause
- The test policy builds with `--profile prototype` (nextest: `--cargo-profile`), but `prototype` is no Cargo built-in and no `[profile.prototype]` exists in `.cargo/config.toml` or any manifest. The TS renderer (`🎚️mode/🦀️profile/🟦️.ts`, `renderCargoProfileConfigurationV1`) defines it per request as `--config profile.prototype.<key>=<value>` selectors, which the TS test route appended (`cargoProfileInvocationArgumentsV1`).
- The compile path does not render anything either: `cargo:command` forwards the words its TS caller built, and the TS caller already appended the selectors (or passed no `--profile`, as `ui-contract-rs:generate` does, so Cargo used `dev`). So there is no helper in the compile path to share. The native test route is the first Rust caller that names the profile and nobody gave it the definition.

### Fix (Rust)
- New module `🛤️native/🎚️test-policy/🎛️profile/🦀️.rs`: renders the selectors for the native role from the same authored data the TS renderer reads (settings of `🎚️mode/🦀️profile/🧬️schema`, package constraints of `🎚️mode/🦀️profile/📋️constraints`), resolving the workspace owner of the manifest (`package.workspace`, else the nearest ancestor with `[workspace]`).
- `policy::compiles(step)` (the former inline test of `execution_arguments`) and the new `policy::invocation_arguments(step, selectors)` add the selectors as `--config` pairs on every compiling step, before the libtest separator, next to `--locked --offline`. `🎚️test/🦀️.rs` uses it for every step (build, nextest list, assert, clippy) and refuses with the invalid-request text when the workspace owner cannot be resolved.
- Scope: native role, host target (TS fixtures use `x86_64-unknown-linux-gnu`; the table does not depend on the host triple for native).
- Vectors (not run): `🎚️test-policy/🧪️tests/🧫️fixtures/profile-selectors.json` is the real output of the TS renderer (generated with `profile-selector-vector.ts` in this ticket folder) for prototype and release, the root workspace, the hub, the framework workspace and an isolated owner; `selectors_equal_the_typescript_renderer` compares the Rust output with it, and `a_compiling_step_carries_the_selectors_before_the_libtest_separator` covers the argument placement and that a prebuilt `nextest run` is untouched.

### Other failed tasks in `comp-note.txt` (22:56)
- Only `@semio-tech/framework-actor-rs:typegen:prototype` failed (`profile 'prototype' is not defined`). `@semio-tech/os-plugin-describe-rs:build:prototype` and `@semio-tech/framework-plugin-web:support:prototype` are "Not run because a task they depend on failed" (with `semio-hub-note-component:component:prototype` and `workspace:deps-wasm-opt:prototype`). They may still hit their own blockers once typegen passes.

### Needed
- Rust change: reinstall the native CLI. The code is uncompiled; if the reinstall build rejects it, the likely spots are the `string_field` import path in the new profile module and the `{@link}` docstring, nothing else.
