# Worker compiler faults (readiness blockers)

Logs read from `/Users/Shared/semio-store/v1/origins/<origin>/ready-log-*-failed.txt` and the blocker events in `.🧬semio/🦑️repo/🚧️blockers/<origin>.jsonl`.

## 1. Canonical account-owned Darwin compiler fence required (g1-m18-148, g1-m11)

Root cause: a consequence of the lane path shortening (g1-server-226). The partition directory moved from `.cache/compiler/darwin/parent` to `.cache/b/x` (policy edited 10:08, first report 10:30 on m18). `withDarwinCompilerParentSetupV1` derives the fence as `dirname(partition directory)` and demands a real, account-owned directory of exactly mode `0700` (the host-commitment ancestor check in `withDarwinHostCommitmentV1` and `withRecoveredDarwinHostCommitmentV1` demands the same). With the new layout the fence is `.cache/b`, the shared bootstrap namespace of every other partition (`b/c`, `b/d`, `b/r`, ...), which exists with mode `0755` on every worker. So every birth attempt refused on every darwin host, forever (107 sightings).

Fix (schema-first, no code change in the fence logic):
- `📦️budget/🔣️policy.json`: `darwinCompilerParent.directory` is `.cache/x/p` (private fence `.cache/x`, owned by the compiler partition only; same length as `.cache/b/x`, so the lane stays `.cache/x/p-<16 hex>/m/u/l/q######`, 31 characters before `/l`).
- `path-envelope/🧬️schema/🔣️.json`: macos `cacheDirectory` is `.cache/x/p-{sibling}/m/u`.
- `🏪️parent.ts`: the refusal now names the path, the required mode and the observed mode and uid (`Canonical account-owned Darwin compiler fence required: <path> must be ... (found mode 755, uid 501)`), so the next occurrence is diagnosable from the blocker text alone.
- New test `📐️budget/🧪️tests/lane.test.ts`: "the darwin compiler fence is a private directory of its own that no other partition shares" (fence is not `.cache/b`, has two segments, no other partition lives below it). Passed (3 tests) together with the path budget tests.
- Native fallback decision (`🛟️native-fallback`): `custodyAbsent` now also lists the fence refusal and "Exact committed mounted child allocation required" (schema, vectors, TS test and Python oracle rows), so a host whose lane custody cannot be established builds the release natively instead of failing the worker. Decision test passes (`-t decision`).

Coordination: the path-shortening agent documented `.cache/b/x`; the directory is now `.cache/x/p`. Any image already born at `.cache/b/x*` is orphaned (nothing born before: every attempt refused on the fence); remove it with the other orphans.

## 2. repo:install failed (101) (g1-m03-3, g1-m15-21)

Not the 256-character path cause (no "256" in either log). Both logs end in `First failure (rustc) in semio-framework-repo-cargo-unit-hashes: error[E0425]: cannot find function lane_removal_unencumbered in crate lanes`: the replica delivered a peer's half-finished edit (callers in `🧹️apply/🦀️.rs` before the definition in `🛤️lanes/🦀️.rs`). The definition exists now and `cg.sh check -p semio-framework-repo-cargo-unit-hashes` finishes. Source-in-flux transient; g1-m15-21 triaged as duplicate of g1-m03-3, which is resolved. (g1-server-226 is a different fault.)

## 3. Exact committed mounted child allocation required (g1-m18-93)

Seen 05:15 in the sweep of `readNativeStorageCommittedMountedChildV1` while the same run re-birthed the cache partition `b/t` ("not in the current format; moved ... born anew"). A recovered lane whose journal allocation is not committed is a custody-absent state. Birth already tests `repositoryCommittedDarwinCompilerLaneV1` before recovering, and the storage reader has since been refactored (committed-reader test). The release path now falls back natively on this refusal (see 1). Storage-partition code not touched.

## 4. Closed compiler builtin-read import coverage refused (g1-m18-87)

Deliberate guard (`redirectCapturedBuiltinReadsV1`): the compiled `🌱️birth/🟦️.ts` of that snapshot carried a `require("node:fs")`-style read the parser does not see (1 import, 2 rewrites). The current birth sources (`🟦️.ts`, `🏪️parent.ts`, `🛠️setup.ts`) pass the guard (checked by running the redirect on the transpiled files: all `ok`); the pinned test (`🧪️tests/📥️stream`) keeps the guard. Source moved on, resolved.

## 5. rustup could not download (g1-m18-115, g1-m18-117)

Two layers. (a) An installed pinned toolchain no longer needs the network: `rust_toolchain_satisfied` (offline test `🧰️toolchain/🛫️offline`) is already in `🐚️.sh`, and the m18 log at 10:45 shows "no download needed". (b) A toolchain that is really missing and a DNS blip (`dns error: failed to lookup address`) failed the stage on the first try. New: `rustup_install_with_retry` in `🐚️.sh` and the same loop in `🔵️.ps1` (`Invoke-PinnedRustupToolchain`), attempts and backoff declared in the bootstrap schema (`RustupInstallation.downloadAttempts` 4, `downloadBackoffSeconds` 10, backoff grows linearly), bilingual retry notice, exit status of the last attempt kept. Test `🧪️tests/🧰️toolchain/🔁️retry` (vectors plus independent Python model, 2 tests pass).

## 6. Build bootstrap defining Source changed (g1-m11-81)

`ensureBuildEnvironmentV1` compares `package.json` and the lock file with the bytes read at its start after a (here 26 min) ownership walk; on a replicated worktree a peer's `bun.lock` edit arrives meanwhile, so the run failed instead of simply seeing the new Source. Fix: typed `BuildBootstrapSourceChangedErrorV1`; the bootstrap restarts itself on it with one restart less, `SourceOwnerBootstrapProtocol.sourceChangeRestarts` (3, in the dependency install schema) declares the bound, and only the last refusal escapes. Test `🚀️bootstrap/🧪️tests/🔁️source-change` (schema bound, message, owner restarts with `left-1`; 2 pass).

## 7. repository:build made no progress for 18 min (g1-m18-85)

The stage was in the fleet dependency pack publish (547 MB) after a 21 min ownership walk and `adopt-donor` shared leases; no progress line for the publish itself. This is dependency-store territory (node_modules / storage agents), not compiler custody, and no source change was made here. Left with the open dependency-store tickets (see `fleet-dependency-faults.md`); recommendation: emit the progress heartbeat from the pack publish phase so the watchdog does not kill an honest 500 MB copy.

## Verification

- `lane.test.ts` (path-envelope budget): 3 pass. Native fallback decision rows: pass. Toolchain retry: 2 pass. Source-change restart: 2 pass. `cargo check -p semio-framework-repo-cargo-unit-hashes`: finished.
- Two real-cargo tests of the native fallback test file (`a real cargo build through the chain...`, `the install build runs against the closed workspace...`) fail in this checkout (offline `cargo generate-lockfile`/closed workspace, 70 s and 9 s); they do not involve the decision rows and were not touched.
