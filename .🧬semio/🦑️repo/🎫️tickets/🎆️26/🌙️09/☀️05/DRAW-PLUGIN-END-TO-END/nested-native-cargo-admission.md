# Nested native `repo cargo` refusals from an nx task

## Root causes

### 1. "Repository Cargo cannot start natively" (`UNADMITTED`): native side, not the spawn environment
`try_light_exec` returns `None` in `tool_admission` (`host-capacity/⌨️command/🏃️run/🦀️.rs`). The nx task inherits the grant of its parent `repo run` (`SEMIO_HOST_CAPACITY_GRANT`, `_PLAN`, `_PHASE_MARKS`), so the nested child takes the inherited branch, which required `LedgerTransaction::versioned_grant(id)`. Every live grant in `~/Library/Caches/semio/host-capacity/grants/*.json` was published by the directory-lock writer and has no `revision` field (checked: all three live rows), and the rows doc says such a grant "can be carried by its holder's plan but never borrowed with a fence". A native child therefore refused it, with no admission and no message.

Reproduced from a clean shell without nx: `repo capacity run --memory=1 -- repo cargo ... -- locate-project` prints `UNADMITTED`; removing PLAN, MARKS, DIRECTORY or TOOL_REPO from the child did not change it (`nested-native-cargo-admission-variants.sh`). Env probes (fast, before any capacity wait): `SEMIO_SCHEDULED_JOB` without a grant, `SEMIO_HOST_CAPACITY=off`, `SEMIO_KILL_LEDGER`, an unreadable `SEMIO_HOST_CAPACITY_DIRECTORY` or a grant id not in the ledger all give the same message; `SEMIO_BUILD_TOOL=nx`, `SEMIO_WORKSPACE_ROOT`, `SEMIO_TOOL_REPO`, missing `LANG` do not.

Forwarding is already correct: the TS spawn keeps the grant and plan, and it must (dropping them would double-book the machine under a full queue). The fix is native: a nested tool under an unversioned grant carries the holder's plan (`carried_budget`, `run_carried`, `LedgerTransaction::parent_grant_held`). A peer has already written that into the live `host-capacity/⌨️command/🏃️run/🦀️.rs` while this ticket ran (tests: `🧪️tests/carried-budget.json`); I did not touch it. It reaches no command until the snapshot is promoted and the native CLI rebuilt.

### 2. "Prepared pinned Cargo test runner required": TS spawn environment
`repo cargo test|lint` reads `cargo-nextest` from the `PATH` of its caller (`nextest_available(&ambient, ..)` in `🎚️test-policy/🦀️.rs`) and never provisions it. This is independent of nx: from a clean shell `repo cargo test ...` fails the same way, and with `.cache/b/t/m/native/cargo-nextest/0.9.140/darwin-arm64-.../` first on `PATH` it passes the check (it then fails later on the manifest I used, which is unrelated). The provisioning is done by the TS Cargo preparation, which returns the environment with the pinned directories (`pinnedCargoToolsEnvironmentV1`), but `runNativeCargoWordsV1` spawned the child with the task's plain `PATH`.

## Fix (TS, no rebuild)
`🧰️framework/🔨️modules/🏃️process/🧪️testing/🦀️cargo/🛤️native/🟦️.ts`: `nativeCargoEnvironmentV1(parent, environment, workspace?)` now puts the pinned Cargo tool directories that the checkout has provisioned (`provisionedToolPathV1(.., CARGO_TOOL_IDS_V1)`: `cargo-nextest`, `cargo-llvm-cov`) first on `PATH`. A tool that is not provisioned adds nothing; the call never installs and never fails. `runNativeCargoWordsV1` passes `SEMIO_WORKSPACE_ROOT` or `workspaceRootOfProcessV1`. This covers `runNativeCargoTestsV1`, `runNativeCargoLintV1` and the compile command of `runRepositoryCargoCommandV1`.

Who provisions: `repo tools setup` / the Cargo preparation of the task; the native verb stays a pure consumer.

## Tests
`🛤️native/🧪️tests/🟦️.ts` + `🔣️.json` (`pinnedTools`): three recorded rows (both tools provisioned in pin order, one provisioned, none provisioned) and a fake `repo` binary that records the `PATH` it receives. Written first and failing (`Expected nextest dir, Received /usr/bin`), now 7 pass, 0 fail.
Run: `bun test ./🟦️.ts` in that `🧪️tests` folder.

## Native rebuild
Needed only for cause 1 (the peer's live native change). Cause 2 is fixed without it.

## Files
- changed: `🛤️native/🟦️.ts`, `🛤️native/🧪️tests/🟦️.ts`, `🛤️native/🧪️tests/🔣️.json` (under `🧰️framework/🔨️modules/🏃️process/🧪️testing/🦀️cargo/`)
- ticket: `nested-native-cargo-admission-repro.sh`, `nested-native-cargo-admission-variants.sh`, this file

## 3. "profile `prototype` is not defined" (follow-up): TS caller supplies the selectors

Cause: commit 698 removed `[profile.<mode>]` from the manifests. The native test policy only emits `--cargo-profile|--profile <mode>` and forwards `--config` build arguments (`REQUIRED_BUILD`, `partition_nextest_filters`); it never renders selectors, and nothing in the native `repo cargo` verb does (grep of `🏗️build/⌨️command/🦀️cargo` and `🏃️process/🦀️cargo/🛤️native` finds no `profile.` rendering). The profile policy (authored per-package constraints, host triple) lives in the TS library (`renderCargoProfileConfigurationV1`), so the caller owns it, as for every other Cargo consumer: the compiler ingress renders and inserts selectors via `cargoProfileInvocationArgumentsV1` (`withRepositoryCargoConfigurationV1`), and `repo cargo -- <cmd>` receives already-rendered arguments.

Uniformity: every Rust `:test`/lint caller (dispatch, tool-run, actor typegen, `runRepositoryCargoTests` of the provider, ...) goes through `runNativeCargoTestsV1` / `runNativeCargoLintV1`, so the fix sits there, not in each caller.

Fix (TS, no native rebuild):
- `🧪️testing/🦀️cargo/🛤️native/🟦️.ts`: new `nativeCargoProfiledRequestV1(operation, request)`; `runNativeCargoTestsV1` (operation `test`) and `runNativeCargoLintV1` (`clippy`) insert `--config profile.<mode>.*` pairs before the first `--` of `extraArgs` (`appendCargoProfileConfigurationArgumentsV1`), mode from `SEMIO_BUILD_MODE`, workspace from `SEMIO_WORKSPACE_ROOT`.
- Layering: the framework cannot import the repo product, so the rendering goes through the existing Cargo admission provider port: `🧪️testing/🦀️cargo/🔌️provider/🟦️.ts` gets `profileSelectors` + `admittedCargoProfileSelectorsV1`; the product implements it as `cargoProfileSelectorsV1` in `🏃️process/🦀️cargo/🎟️admission/🟦️.ts` (workspace owner by `cargoWorkspaceForManifest`, kind repository/isolated by the workspace manifest's `metadata.semio.repository`, host triple by `rustupHostTripleV1`) and registers it in `🏃️process/🦀️cargo/🔌️provider/🟦️.ts`.
- A script process must have the provider designation (`SEMIO_SCRIPT_PROVIDERS`), as it already needs for `runAdmittedCargoCommandV1`; typegen has it.

Tests: `🛤️native/🧪️tests/🟦️.ts` + `🔣️.json` (`profiles`): test and lint of the actor crate; the child's arguments after the delimiter equal head operands, then the selectors rendered directly by `renderCargoProfileConfigurationV1` for workspace `🧰️framework/Cargo.toml`, then the libtest tail. 8 pass, 0 fail. Two older tests that called `runNativeCargoTestsV1` on a temp manifest now call `runNativeCargoWordsV1` (a temp directory has no registered profile workspace).

Real nested call: `nested-native-cargo-profile-real.ts` (calls `runNativeCargoTestsV1` for `semio-framework-actor --test typegen`, `SEMIO_LANGUAGE=en`); result below.

Rebuild: none for this fix.
