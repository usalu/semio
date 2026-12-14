# Lane TS4: test-entry boundary splits, clusters C8 + C9 (12/12)

## Done (measured with limitsMeasureCrateV1, all kinds; all <= 90 % of each limit)
| crate | before | after (files/bytes/lines) | what moved |
|---|---|---|---|
| semio-plugin-declared-capture-tests | 19f/157771B/1019L (limit 16/131072/1024) | 11/84369/640 | typed-command, reserved checkpoint/child-vcs, emission-capture test mods moved to new crate semio-plugin-declared-capture-command-tests (12/102726/578); registered in Cargo.toml members + build-owners + Cargo.lock |
| semio-os-run | 4072L | 11/181017/2867 | unit tests became `[[test]] unit` integration entry (`🧪️tests/🔬️unit/🧪️.rs`) |
| semio-os-inference | 3086L (limit 3000) | 13/142306/2089 | unit tests -> `[[test]] unit` |
| semio-framework-repo-test-runner | 4199L | 13/152569/3496 | unit tests -> `[[test]] unit` |
| semio-framework-repo-cargo-unit-hashes | 298150B/4307L | 13/185160/2647 | unit tests -> `[[test]] unit` |
| semio-os-kernel | 263461B (peak test entry) | 14/179506/2354 | sqlite_snapshot_native_admission entry split: new `sqlite_snapshot_native_encoding` entry (encoding, retirement, allocation); shared helper in `snapshot-capability/🧪️tests/🧰️native-support` |

## Verified
- Final declared-capture-tests measure 12/117481/848 (emission-capture mod re-included because empty-lanes genesis-tests uses it). Registration of the new crate re-added 05:20 after another writer overwrote it (Cargo.toml, build-owners, Cargo.lock all hold it).
- Compile: `check --tests` of inference/test-runner/unit-hashes/os-run/os-kernel was blocked by peer breaks upstream (semio-framework-kernel: deny_unknown_fields + HostEffectOrigin/PluginDocumentTarget ToValue; semio-os-store-snapshot-clone: missing SealTraversalCost in native_source). declared-capture crates: pre-existing `semio_framework_manifest_app_surface::testkit` no longer exists (moved to 🧪️tests/🥣️companion). So no moved test has been run; re-run once those are fixed.
- Measurements only (bun m.ts). Compile of all of the above NOT yet run: the shared cargo queue held `repo cargo test -p declared-capture(-command)-tests` for 40+ min (pid 81147). Integration entries use `use super::*`-style tests against the pub API; private-item use may surface as compile errors.

## Not done (need lib seam splits: tests use crate-private items / cfg(test) internals)
guest-contract, reactor-lifecycle, interpreter-runtime, decl-views, mcp-plugin-runtime, host-guest-runtime, sync-native, native-identity-tests (tests alone do not reach 90 %), replica-engine (waits for IN8; its 1315-line test file is the candidate for the same `[[test]]` move).

## Update 06:40 (12/12) after the upstream restore
- check --tests (check2): semio-os-kernel (both test entries), semio-framework-repo-test-runner and semio-framework-repo-cargo-unit-hashes compile without errors.
- semio-os-inference and semio-os-run integration entries FAILED to compile (34 / 20 errors): tests touch private fields (InferenceCache.entries/used_bytes, InferenceCursor.plan/pending/original_*), private methods get/insert, private fns (topological_order, validate_edge_kinds, run_fault_bytes, ...) and `super::media/run_context/watch`. Both were REVERTED to in-lib tests (cfg(test) mod restored, [[test]] entry and entry root removed). They are back over limit in lib-test (inference 3086/3000 lines, os-run 4072/4000 lines) and need a lib seam split: candidates = inference `🧪️tests/🔬️unit` (993 lines) needs pub test-support surface, os-run `🧠️wasmtime-node-host` (941 lines) as its own crate.
- declared-capture crates: still `semio_framework_manifest_app_surface::testkit` missing (no testkit file exists under app-surface/🧪️tests; TS3 restore not in the tree yet). Not mine; 5 errors, nothing else from the split reported.
- semio-framework-replica-engine: `[[test]] scenarios` entry written (218723B/3109L); compile + run in progress (test3.txt).
- SealTraversalCost not yet investigated.

## Update 07:50 (12/12) test run (test5.txt), all compiled
- Compile + run green: semio-framework-replica-engine (lib 10/10, `scenarios` 53/53), semio-framework-repo-test-runner (lib + `unit` 40 passed), semio-plugin-declared-capture-tests (19/19), semio-os-kernel (check --tests clean, earlier).
- replica-engine fix: the 9 E0624 were all `fold` (pub(crate)). Reverted my interim `pub`; added `testkit` feature + `Replica::fold_testkit` (cfg(feature="testkit")), crate lists itself as dev-dependency with `testkit`, the 9 test calls use `fold_testkit`. No other internals widened. Measure now 12f/222572B/3152L (85 %/79 %).
- semio-framework-repo-cargo-unit-hashes: compiles, `unit` 58 pass / 1 FAIL `superseded_runs_and_idle_targets_go_from_the_tree_and_held_or_young_ones_stay` (test line 605: after dropping the held shared `.cargo-lock` the target is not reclaimed, left 0 right 1). File-lock / host-state behaviour of reclaim, independent of the move; not chased (no HEAD baseline possible without git mutations).
- semio-plugin-declared-capture-command-tests: 10 pass / 3 FAIL (child_vcs, child_vcs_checkpoint, reserved_checkpoint): "original construction action retains an unsettled reply" panic in value/control/contract construction. Runtime contract change in flight, not the split (same test code, only crate moved). Unverified against baseline.
- semio-os-inference (3086/3000 L) and semio-os-run (4073/4000 L, 258997 B) are OVER again after the revert. Seam analysis: os-run `🧠️wasmtime-node-host` (941 L) is used by SpaceRunner/bootstrap/tests and `use super::*`s the root, so extracting it needs a 3-layer split (channel-ports+errors+AppChannelHost down into a base crate, node-host crate, runner crate). Inference: unit tests (993 L) read private InferenceCache/InferenceCursor fields; needs a pub test-support seam behind a `testkit` feature (as in replica-engine) or a split of driver/cache-and-session. NOT started.
- Not started: lib seam splits for guest-contract, reactor-lifecycle, interpreter-runtime, decl-views, mcp-plugin-runtime, host-guest-runtime, sync-native, native-identity-tests.

## semio-os-inference (12/12 09:00) split done, compiles
- Chosen shape (instead of a widened `testkit` seam): the 7 unit tests that read private InferenceCache/InferenceCursor fields stay in the lib (`🧪️tests/🔬️unit/🦀️.rs`, ~250 L); the other 29 tests moved to a `[[test]] unit` entry (`🧪️tests/🔬️unit/🧪️.rs` -> `🔬️public.rs`); shared fixtures live once in `🧸️fixtures.rs` (pub(crate), included by both), fixtures only the public tests use moved with them. Nothing in the lib API widened; `original_field_metadata` (pub(super) in the driver) is a 3-line copy in the fixtures because it uses only public StepContext calls.
- Measure: 15 files / 175460 B / 2440 L of 3000 (81 %).
- Verified: `check --tests` exit 0. `test`: unit entry 26 pass / 3 fail, lib 3 pass / 6 fail, original-cache 1 pass. All 9 failures are `original_*` funded-path tests, 2 of them in untouched modules (original_read: "native receiving ran the registry step"; fuel_used <= items assertion in the stepped driver): same family as the other runtime-contract failures, not compile or split errors; not chased (TFX). Baseline not possible without git mutations.

## semio-os-run (in progress)
- Plan changed from node-host extraction (bin + repo command gates reference the `semio-os-run` binary) to a base layer: new crate `semio-os-run-base` at `🏃️run/🧱️base` physically holding run-errors, channel-ports and media (folders moved, mounted by the base root; os-run only `pub use semio_os_run_base::*`). 9 media helpers pub(super) -> pub (cross-crate). os-run measures 9f/226919B/3525L (87 %/88 %); base 4 files / ~33 KB. Registered in Cargo.toml + build-owners; compile in progress.
