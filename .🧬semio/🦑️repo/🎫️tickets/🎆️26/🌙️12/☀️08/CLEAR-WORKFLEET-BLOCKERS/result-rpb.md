# RPB result (12/12 afternoon, framework + hub REPAIR tickets)

No cargo was run: `flight60.landed` did not appear while this lane waited (about 12 minutes after the source work). Nothing below is verified by a compile.

## Edited, not compiled
- shell-session `write_host_route_archive`: cause is the cfg-gated `DocumentState::write_host_route_archive` (cfg test/testkit of the docs crate, not of the session crate). Added dev-dependency `semio-renderer-wgpu-shell-docs` with feature `testkit` to `wgpu/🚶️shell-session/📦️packages/🦀️rust/Cargo.toml`.
- db-wal `next`: `WalReplayCursor::next` was `cfg(test)` of the wal-log crate; now `cfg(any(test, feature = "testkit"))` in `🛢️db/📝️wal/🧾️log/🔐️authenticated-source-and-replay-cursor/🦀️.rs` (wal dev-deps already enable wal-log `testkit`). Other test-only helpers the wal tests use (e.g. `read_retained`) not checked.
- winit `ui_contract`: the winit lib includes os-host fixtures, which includes `original-turn`, whose test uses `ui_contract::`. Added dev-dependency `ui_contract` (package `semio-ui-contract`) to `🎪️host-winit/📦️packages/🦀️rust/Cargo.toml`.
- chrome-6 `WorkspacePaste`: added the `#[cfg(not(target_arch = "wasm32"))] FrameDeferredWork::WorkspacePaste => "workspacePaste"` arm in `📺️renderer/🧑‍🎨engine/🧪️tests/🫀️settle-pump/🦀️.rs`.
- dsl-derive-expand `variants` (E0382): `for variant in &variants` in `🗣️dsl/✨️derive/🧳️retained/🦀️.rs`.
- Both edited Cargo.toml files parse (`parse-manifests.ts`: 2 parsed, 0 bad).

## Patch only (frozen closure)
- replica-git `made`: `🗑️generated/rpb/replica-git-made.patch` adds `#[cfg(not(any(unix, windows)))] let made = false;` in `🩹️heal/🦀️.rs` (wasm build). Not applied, not compiled. Apply after flight 60 landed (`patch -p0`-style paths from repo root, `-p1`).

## Already fixed in source, not compiled
- media-presenter `queued_frames`: test already imports `AudioOutputPort`.
- mcp-tools-gateway: `PromptDefinition` and `DEFINITIONS` are `pub(crate)`, fields used by the test are `pub(crate)`.
- db-io-driver, db-storage-memory `serde`: dev-dependencies `serde`/`serde_json` present (manifests newer than the ticket).
- db-snapshot `Error`: `type Error = pack::PackRefusal` present in both `PackSource` impls.
- command-release `capture`: `Fake` implements `capture` with the trait's current signature.
- sqlite snapshot six-argument group, framework members (flow, dag, run, workflow, space, collection, space-history, print): tests already call `export/import` with the output argument and the `received/published` wrappers; dag E0277 gone.
- flow-wasm `FlowSession` private: now `pub(super)` like `FlowResource`.
- db-artifact-history private registry types: now `pub(super)`, tests are a child module.
- land-status `directory`: `door_board::directory` is `pub`. cargo-generated-sources `prepare` 10 args: test passes `&|_| ()`.
- shell-tests-input-2/-3 `LocalizedLabel`, is_ready/step(grant) groups: fixed by RPA / peers (see result-rpa.md).

## Under ✏️s, left alone
- relocated-engine `clone` (semio-s-artifact-gis-gisterrain-relocated-engine-tests), and the playground, csv-io-registry, vcs, procedural-3d-io members of the sqlite group.

## Open (needs compile to know)
All other framework/hub tickets marked "unknown" or "likely fixed" in result-art.md (about 55: store-*, kernel-db-*, neural-engine, os-*, plugin-tests-*, renderer-wgpu-*, flow-*, and the missing-symbol "likely fixed" ones such as os-command-tests, os-dsl-tests, engine-attach, runtime-mailbox, shell-windows). Next step for whoever has cargo: `repo cargo --store=shared --configuration=prototype -- check -p <crate> --tests`, one crate at a time, starting with the five edited crates above. repo-closure tickets (cache-status, launcher-workspaces, replica-undo) are frozen and unchecked.

## Flight 60 follow-up: 8 red test crates (verified)

Command (foreground, from the repo root):
`SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- check --tests --keep-going -p semio-os-command-tests -p semio-os-dsl-tests -p semio-os-history-record-decode-tests -p semio-os-kernel-neural-engine-registry -p semio-os-services-native-io -p semio-os-spr-laws-tests -p semio-os-store-command -p semio-os-store-sync-tests-2`

Exit code 0 (run 20261212T173115731Z-78481-0nmtsk); every crate shows its `lib test` target compiled (warnings only, no errors). Nothing is still red in these eight crates.

Fixes, at the owner's current API, no shims:
- native-io: dev-deps `semio-framework-value-control-contract` and `semio-framework-value-testing-effect-bank`; payload close tests use `PayloadCase::close(demand, quote, |effect| ..close_step(effect))`; buffer test work is u128; unit test uses `close_original_effect_step`.
- neural-engine-registry: dev-dep `semio-framework-trace`.
- dsl-tests: dev-deps `semio-os-store-test-support`, `semio-framework-value-testing-admission`; paged-operation-laws drives `retire_one`/`close_one` through a funded `EffectBank` (`bank_primitive`/`bank_run`).
- store-command receiving tests: `Fuel` implements `OriginalWorkRecipient`, `Physical` implements `OriginalConstructionRecipient`, driven through `OriginalWorkAuthority`/`OriginalConstructionAuthority` loans; closes use `native.with_effect(.., |_, effect| close_step(effect))`; fixture work u128 and `field.close_step(effect)`.
- store-sync-tests-2: dev-dep `semio-os-dsl`; harness bounds are `StoreState`/`StoreMutationFor<P>`; `FailClosedOp` has the new `RetireOwned` cursor (`native_retirement_reply!`) and `original_decoded_operation_receiving!`; supersede-replay close calls use `close_driven`.
- command-tests, history-record-decode-tests, spr-laws-tests: compiled green unchanged (fixed by peers or the shared dev-deps).

Compiled only (`check --tests`), not executed; no `cargo test` run.

## Flight 60 follow-up 2: tests of the eight crates

Command: `SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- test --no-fail-fast -p <the eight crates>` -> exit 101 (run 20261212T173721294Z-89354-sl4qmf). command-tests and spr-laws-tests green (70 and 73 passed).

Fixed from my rewrite:
- store-sync-tests-2: 24 tests failed with "original work requires its original caller loan" (harness identity authority had no Work lender). The harness now uses `.with_work_lender(FixtureIdentityWork::new())`; `FixtureIdentityWork`/`FixtureWork` made `pub` with `new()` in `🌿️vcs/…/🪪️entity-identity/🧪️testing/🦀️.rs`; bin-2 manifest enables `semio-os-vcs` feature `identity-testing`.
- dsl-tests paged-operation-laws: the funded close grant lacked a copy-byte axis (`close_one` needs `maximum_copy_bytes > 0`); now 4096. Re-run: 64 of 65 pass (before: 58).

Re-run after the fixes (`-p semio-os-store-sync-tests-2 -p semio-os-dsl-tests`): dsl-tests 64 passed, 1 failed; store-sync-tests-2 did not finish, see below. I killed my own test pid 36187 after it ran for 10+ minutes.

Still red, with cause:
- dsl-tests `owned_intrinsic_bytes_native_literals_and_pack_match_independent_base64` (schema/tests/intrinsic-bytes:11): expected `Array []`, got `String("")`; empty-bytes JSON projection is a string now (product/fixture contract drift; not touched by my rewrite).
- store-command (3 tests, all one cause): the first step of a nested `UndoWithPolicy` frame quotes `copy_bytes: 22977` (the inline frame move) but the fixture turn grant (`🧫️fixtures/🔣️.json`, `turn.maximumCopyBytes`) is 4096, so every step returns an empty progress with work 0 and the cursor never reaches ready. Either the product's frame quote grew (22977 B for one move is a product size fault to review) or the fixture turn must be raised; I did not raise it, to avoid hiding a regression.
- store-sync-tests-2: after the loan fix 8 tests still failed before the hang (`replay_retirement_tests::a_refused_apply_retires_everything_its_replay_built`, `supersede_replay_tests::{a_member_document_with_supersessions_hydrates_to_its_superseded_state, convergence_early_exit_equals_the_full_replay, prefix_ring_evictions_retire_through_the_snapshot_factory, retained_hydration_preserves_the_original_opened_actor_across_stored_authors, state_before_answers_the_projection_before_an_operation_under_drafts, cancelled_hydration_retires_the_same_original_opened_actor_owner, oversize_replay_messages_are_bounded_deterministically_everywhere}`), and `bounded_history_read_cursors_obey_the_neutral_law` ran 10+ minutes without finishing (likely the 100000-turn close loop that never progresses under `fixture_retirement_policy` with `close_driven`). Not diagnosed further.
- native-io (5): `original_scan_extension_closes_only_owned_capacity…`, `original_stream_extent_refuses_oversize_before_payload_birth`, `missing_modified_path_and_fault_rejection_keep_backing…` (heap (requested,released) of `fixture.turn(|cx| job.close_step(cx))` is (9216,4608) instead of (0,0); product job turn allocates) and the two `native_payload` tests (a denied `append_next` returns `copied_items: 1`, not default). The failing assertions are in code I did not edit.
- history-record-decode-tests (14 of 15 fail) and neural-engine-registry (`registry_fixture_preserves_readers_and_retires_every_exact_owner`, "original registry grant stalled on turn 258"): tests I did not edit; not investigated.

## Plugin workspaces from the sweep
`T/🗑️generated/sweep/status`: only `w1` (main workspace, rc=101 three times) is finished; `w2` (generation3d, 13 crates) is still being checked and was skipped. No other plugin workspace has finished, so none taken.

## Diagnosis and fixes of the red tests (follow-up 3)

Shared causes found: (1) a Work quote is now `maximum_work + 1` (`invocation_extent` adds the reply-handoff unit), so a finite test stock must include it; (2) a grant's copy axis must now include the reply handoff (96 bytes) and, for nested frames, the inline frame move; (3) quoted allocations emit `NativeAllocationEvent::Quote`, not `Admit`; (4) `AuthoringWallet::run_invoked` widens the grant it records by 96 copy bytes, so receipts compare against the widened grant; (5) the vcs identity needs a Work lender.

| Test | Cause | Harness or product | Fix | Result |
|---|---|---|---|---|
| store-command: all_twenty_actual_variants, interrupted_prefix | nested `UndoWithPolicy` quote `copy_bytes` 22977 = 2 * size_of cursor (11488, measured; its `NativeReceivingEffect` is 5584) + 1; fixture turn grant was 4096. The cursor source is unchanged since the HEAD commit, so the growth comes from the effect frame types it embeds | contract grew (inline frame move), harness fixture too small | `🛬️receiving/🧪️tests/🧫️fixtures/🔣️.json` turn.maximumCopyBytes 4096 -> 32768 (next power of two above 22977). Product frame size not reduced; shrinking `NativeReceivingEffect` (5584 B) would be the product-side alternative | pass |
| store-command: invalid_header_keeps_true_work | step quote is 2 (1 action + invocation unit) against `Fuel::limit(1)`, so the step was silently not admitted | harness | `Fuel::limit(2)`; asserted work stays 1 | pass (3 of 3) |
| dsl-tests: 5 paged_dsl_operation_* | `close_one` needs `maximum_copy_bytes > 0`; fixture grant had none | harness | grant copy 4096 | pass |
| dsl-tests: sqlite_snapshot_native_schema_lazy_recursive... | cascade of the same dev-dep/API fixes | harness | none beyond the above | pass |
| dsl-tests: owned_intrinsic_bytes_native_literals_and_pack_match_independent_base64 | commit 2dab52f (770) made `From<&DslValue> for serde_json::Value` project Bytes as base64 string and `bytes::from_value` accept base64 strings (two sites); the test still expected the octet array and a rejected `"AA=="`. The independent oracle is the fixture's `base64` field, which the test already uses for `bytes64("...")` print round-trip | stale test, product is right | compare the JSON projection to `case["base64"]`, drop `"AA=="` from the invalid list, add `from_value(case["base64"]) == bytes` | pass (65 of 65) |
| history-decode: message, operation, records (3 tests) | `funded` used `run_invoked`, widening the recorded grant by 96 copy bytes (receipt grant 98 vs 2, 96 vs 0) | harness | `funded` now uses `run` (same as `funded_exact`) in `📜️history/🧪️testing/♻️retirement/🦀️.rs` | pass |
| history-decode: edit, identity-records, conflict, transition, paged records, metadata (the `births == releases`, `owned_bytes == admitted` assertions, left 1552/1072/1392/1168/1264/992, right 0) | tests tally allocation through `Admit` events only; quoted effects now emit `Quote` | harness | port closures accept `Admit | Quote` (7 files) | the tally assertions pass |
| history-decode: edit | step demand `copy_bytes 96 capacity 40` against fixture copy 2 (reply handoff 96) | contract grew | fixture grant.copyBytes 2 -> 98 in metadata, transition, edit, conflict, origin, paged, identity-records, identity | edit passes |
| history-decode: metadata (2 tests) | quote now `copy_bytes 424 capacity 392 depth 5`; grant raised to 424 (diagnosed need) but then `owner.terminal_is_empty()` fails at test line 33 and the fault test hits the product livelock guard "same insufficient grant repeated" at line 56 (a close grant that cannot fund the next close demand) | open: close grant too small for the paid close; not settled | fixture metadata copyBytes 424 | fail |
| history-decode: transition (2), conflict, paged records, origin, origin-json, identity | close/partial loops still `Blocked` or non-terminating ("original origin partial close did not terminate", `permits(g, d)` assertion in `close_original_bounded`, identity line 26 `None`); same family (close grant versus the new close demand) | open, not diagnosed per test | none | fail (see history list below) |
| neural-engine-registry stalled on turn 258 | not investigated | unknown | none | fail |
| store-sync-tests-2: 24 tests "original work requires its original caller loan" | identity authority without Work lender | harness | `FixtureIdentityWork` lender (earlier follow-up) | pass (before the hang) |
| store-sync-tests-2: bounded_history_read_cursors_obey_the_neutral_law (10+ minutes) | not the `close_driven` loop: a stack sample shows the test busy in `FixtureStoreReceiving::receive` -> `NativeRetirementDecodeContinuation::decode` -> `with_construction_recipient` -> `construction::run` (preview step loop), at low CPU | unsettled (test-prelude receiving loop or product receiving) | added a fail-fast guard to `close_driven` (panics after 256 consecutive no-progress turns with grant and quote); it did not fire, which rules the close loop out | still hangs; killed my pid |
| store-sync-tests-2: other 7 supersede/replay tests | not diagnosed | unknown | none | fail |
| native-io heap imbalance (9216 requested, 4608 released) | measured: an empty `fixture.turn`, a turn with `bind_original_retained_total`, and one with `validate_original_stream_extent` each show (0,0), so the harness turn plumbing does not allocate and it is not a leak of the fixture; the imbalance is specific to the observed closure of the failing cases (case rows / `close_step`) and I could not isolate it | unsettled | none | fail |
| native-io `copied_items: 1` for denied `append_next` | not investigated | unknown | none | fail |

Run state (last full runs): store-command 3/3 pass; dsl-tests 65/65 pass; history-record-decode-tests: edit, message, operation, records pass, plus identity-records et al. unverified after the last fixture edits (full crate run timed out once on a hang); store-sync-tests-2, native-io, neural-engine-registry still red.
Files changed this round: store-command fixtures and tests (`Fuel::limit(2)`), dsl intrinsic-bytes test, dsl paged-operation-laws grant, history decode fixtures and port closures, `🧪️testing/♻️retirement/🦀️.rs` of history, store doubles `close_driven`.

## Flow workspace compile repair (follow-up 4)

Result: one `check --tests --keep-going` over `semio-s-artifact-flow-flow`, `-flow-unit-tests`, `-flow-editor`, `-flow-editor-retained`, `-flow-editor-publication`, `-flow-viewer`, `-flow-mutations`, `-flow-command-retirement-tests` finished with exit code 0, including the `set-contributions-registry` test target.

Changes (all under `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow`, source root `🏅️standards/🔖️1/🪆️subsets/✳️any`):
- mutations: `✏️editor/🪆️composed-source/🧵️assembly/🧪️scene.rs` moved to effect-threaded close, `ArcLease`, settled construction and an owned caller; node laws use `close_with_effect` and the schema-root converters.
- child-publication: node laws and leaves laws use `close_with_effect`, `begin_close_owner`, `poll_outcome`, cold releases and the shared-owner catalogue.
- retained: close steps use `close_original_effect_step`; scene-cache and routes tests fixed; clone-source-testing dev-dependency added.
- editor tests: flow-eval-tick latch grants, presence retirement, native-resolve and window-config laws, retirement tests (`step_of`, `ticket_step`, `admit_of` drivers) and evaluate cache identity moved to the new API.
- viewer: `semio-plugin-reactor-app` dev-dependency. Root package: `semio-os-flow-host-core` dev-dependency, sqlite snapshot tests via `original_owners`, set-contributions registry test via `register` and `invalidate`.
- `parse-manifests.ts` run on all edited Cargo.toml files (0 bad).

Tests: not judged. Run 1 was refused for memory (2 units not compiled, other libs killed); run 2 was interrupted (exit 130) while waiting for capacity. No test failure list exists yet.
