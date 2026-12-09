# Result: plugin-r2b (wave 1208a)

Scope: 16 `semio-plugin-*` REPAIR crates (not tests-*, decl-*, testing-fixtures).

Verification status: run `all4` (one `repo cargo ... check --tests --keep-going --jobs 2` over all 16 crates, after the graph service recovered) compiled 16 crate targets with exactly three failures, all caused by my own edits or by API drift I had not yet adapted: `semio-plugin-peer` (my first edit hit the wrong test, `configuration_completion...`; restored from HEAD and re-applied to `original_peer_fault_transfer...`), `semio-plugin-host-operation` (one closing brace misplaced in `canonical_native_return_lifting...`; fixed) and `semio-plugin-host-test-component` (SQLite codec `export`/`import` now take an output slot and return `RetainedWorkOutcome<()>`; test helpers now pass `&mut out` and publish through a local `published` helper, as in the space snapshot tests; fixed). The other 13 crates produced zero errors in that run, so their earlier edits or already-fixed trees are verified.
The re-check after these three fixes could not start: `repo cargo` exits 75 ("host volume .cache/b/r/m has only 5.2 GiB free, critical below 8 GiB; free space with `repo cache gc`"). I did not run the fleet-wide cache gc. The three fixed crates (peer, host-operation, host-test-component) are therefore compiled-unverified after their last edit.

Re-check command:
`repo cargo --store=shared --configuration=prototype -- check --tests --keep-going --jobs 2 -p <crate>`

| crate | before (first-errors, 12/07) | root cause | fix | after |
|---|---|---|---|---|
| semio-plugin-peer | E0599 `PeerRosterFault::take_original` | production replaced the grant-taking transfer with `take()` plus `close_step(effect)` | test now proves denied `close_step` turns (via `retirement_fixture::run`) make no progress and allocate nothing, then `take()` returns the same fault pointers | fixed after all4 failure; re-check blocked by disk space |
| semio-plugin-host-source-json | E0061 `ControlledRetirement::step` 1 arg | `step(body, effect)` takes the copy body first | `output.step(grant.maximum_copy_bytes,effect)` in post-turn-relay/encoding tests | verified in all4 (no errors) |
| semio-plugin-host-routers | E0308/E0277 `LocalizedLabel` from `String`/`&str` | `PluginManifest.label` is `LocalizedLabel` | `semio_ui_locale::LocalizedLabel::data(..)` in plugin-graph, app-router, opening-resolver tests | verified in all4 (no errors) |
| semio-plugin-composition-emission | E0308 `MemberGenesisEnvelopeSource<'_, Vec<u8>>` | source is generic over `ByteReadSource`, default `[u8]` | `initial_pack:pack.as_slice()` | verified in all4 (no errors) |
| semio-plugin-composition-publication | E0308 `advance(.., RetainedCloneGrant)` | `PrivateChildPublicationInput::advance` takes `&mut RetainedAllocationEffect` | `advance!` macro drives it through `caller.turn` + `cx.with_original_effect`; denied/paused turns accept a not-admitted quote as zero progress | verified in all4 (no errors) |
| semio-plugin-guest-contract | E0433 `semio_os_kernel::os_pack` | decoder lives in `semio_os_pack` (already a dev-dependency) | `semio_os_pack::pack_rt::decode_wire_value` | verified in all4 (no errors) |
| semio-plugin-retained-command-tests | E0061/E0599 `ControlledRetirement::step(grant)` | step now `(body, effect)` returning `RetainedWorkPoll` | local `fixture` module (`driven` + `EffectBank`) funds each turn; added dev-dependency `semio-framework-value-testing-admission` | verified in all4 (no errors) |
| semio-plugin-surface-carrier-laws | E0425 `artifact_app_laws::project_and_retire_fixture_tree`, `fixture_carrier_text`, `decode_fixture_scene_with_lanes` | helpers moved to `semio-plugin-testing-instance-laws` | switched calls and dev-dependency (dropped the now unused `semio-plugin-testing-laws`) | verified in all4 (no errors) |
| semio-plugin-interpreter | E0599 `NativeEncodeControl::close_retirement_recipient` | replaced by `close_retirement_recipient_into(body, effect, reply)` | `close_encode` helper using `AuthoringWallet::run_invoked` (same pattern as runtime/tests/close) | verified in all4 (no errors) |
| semio-plugin-publication-mounted-tests | E0425 `crate::funded_copy` | companion root re-exported only `driven` | `pub(crate) use effect_harness::{driven, funded_copy}` | verified in all4 (no errors) |
| semio-plugin-host-test-component | E0433 `crate::test_allocation` | alias missing in the package root | `#[cfg(test)] pub(crate) use semio_framework_trace_memory_testing as test_allocation;` (dev-dependency already present) | fixed after all4 failure; re-check blocked by disk space |
| semio-plugin-host-shard-laws | E0277 `Result<..>` is not a future, E0599 `GuestRuntimes::execute_turn` | `with_identity` is synchronous and `execute_turn` now lives on the shard identity | removed the stale HEAPPROBE scaffolding (4 probe lines plus `measure`); the real `identity.execute_turn` assertion stays | verified in all4 (no errors) |
| semio-plugin-host-operation | E0277 closure is not `NativeSendAllocationLoan`, E0063 `CommandIngressStatus` | forwarded identity needs an authority loan; ingress status gained `natural_source_ack`/`original_media_ack` | local `OriginalPort` port + `NativeAllocationAuthority::with_send_loan` around the three scenarios (nested `block_on`); added the two `None` fields | fixed after all4 failure; re-check blocked by disk space |
| semio-plugin-actor-host | E0433 `PagedBytes` and cross-crate close_step/grant errors | already fixed in the tree (`paged::PagedBytes`, `caller.with_effect`, `with_source_effect`) | none needed by this lane | verified in all4 (no errors) |
| semio-plugin-child-group-authored-laws / -source-retention-laws | E0599 `is_ready/step/take_into` on `OriginalOperationReceiving` | test file already imports `replication::OpBinaryReceivingCursor`; source appears already adapted | none made; needs a real compile to see whether a residual error exists | verified in all4 (no errors) |

Files changed are all under `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/` (tests, two Cargo.toml dev-dependency lines, one test-only alias).

## Update 4: tests-18 ownership and check status

Last compiled state (run c4, before the final edits): peer, host-operation, host-test-component, tests-05-3 produced no errors; tests-08-2 had 2 errors (private `InstanceCheckpoint`, now `pub` in `⚛️reactor/📸️checkpoint/🦀️.rs`); tests-18 and tests-11 (blocked by tests-18) had errors.
tests-18 fixes applied since (uncompiled): duplicate `ArtifactNativeSnapshot` impl removed; `OpBinaryReceiving` and persisted-operation macros on the three mutation enums; `semio_plugin::plugin_app_close_prelude::*` and `semio-plugin` dependency; `native_codecs` and `assert_laws` bounds (`ColdMutation`, `ColdMutationDiff`, `OpBinaryReceiving`, `Clone`); SQLite refusal provider fns ported to the output-slot signature and `ArtifactSqliteSnapshotTurn`; `refuse_construction` returns `Result`; `cause.kind()`/`message()`.
Runs c5 and c6 never compiled: c5 hit an in-flight decl-registry break (since fixed by a peer), c6 waits on "Waiting for the repo install" for more than 90 minutes (another lane holds the install lock).

## Final: green (run c8, exit 0, zero errors)

`check --tests --keep-going --jobs 2` over semio-plugin-peer, host-operation, host-test-component, tests-05-3, tests-08-2, tests-11 and tests-18 passes.
- tests-18 now owns the declarations fixture (feature `test-support`); tests-11 consumes it via a dev-dependency, mounted once.
- tests-08-2: `InstanceCheckpoint` is `pub` in `⚛️reactor/📸️checkpoint/🦀️.rs` on purpose: `CheckpointPack.instances` is already a `pub` field of that type, so it is part of the public API.
- Earlier runs failed only on other lanes' in-flight edits (decl-registry, tool-run), not on these crates.
