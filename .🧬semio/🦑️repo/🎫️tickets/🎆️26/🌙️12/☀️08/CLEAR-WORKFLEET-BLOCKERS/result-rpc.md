# RPC lane result (REPAIR tickets under ✏️s, 93 open)

No cargo was run: `flight60.landed` never appeared (checked until 15:5x). No Cargo.toml edited, so no manifest parse and no lockfile refresh was needed or done (RPA's dev-dependency on `semio-s-artifact-gis-gismap-tests` still needs a `repo` lock refresh after landing). Helper scripts: `🗑️generated/rpc/ctl.py` (adds IoRunControl to serialize/deserialize test calls), `nat.py` (sqlite snapshot tests to owners helpers).

## Edited, not compiled
- stdio-bcf-test-oracle: `ViewpointRefRaw` now `pub(super)` (`...🖊️markup/🔮️oracles/🧰️engine/💬️markup-and-viewpoint-xml/🦀️.rs`).
- stdio-docx-test-oracle: `DPath`, `DPathSegment` now `pub(super)` (`...🧱️base/🔮️oracles/🧮️json-values-and-addressing/🦀️.rs`).
- flow-editor-leaves: drag unit test uses the new `prepare_child_one(effect)` / `ChildEmitPreparationStep::{Pending,Ready,Refused}(..)` through one `prepare_child` helper (`OriginalWorkFixture`, same shape as the connect-media-ports test).
- gisterrain-editor: `Gis3dCommandJobFactory::new` is `pub(crate)` (peers use the same); mounted view test imports the crate-root `context` instead of the removed `unit_tests::context`.
- equation-inferences: diff unit test imports `protocol::ColdMutationDiff` (`absorb`) and calls `ColdDiffAlgebra::inverse`.
- writer-inferences: removed `diff_set_snapshot` replaced by a local `snapshot_diff` helper built from `diff_set_text`.
- writer-rename-writer, writer-v1, writer-operations (io tests), vcs-vcs-tests, vcs-vcs, sequence-sequence-v1: serialize/deserialize test calls now pass `IoRunControl::{encoding,decoding}(owner.native(), original_grant())` under `semio_framework_test_original_snapshot_owners::{with_encoding,with_decoding}` (10 writer files, 3 vcs/sequence files; crates already depend on owners, async, os-kernel).
- writer-tests-2: `UnusedWriterEditRetirementFactory` implements the current `ArtifactOwnedValueRetirementFactory` (work demand, demands, `retire_owned`, `recover_retire_owned`); transient `partial` test migrated to `advance_publish_one(.., &mut receiving)`, `Published(..)`, `OriginalRetirementPump` close turns (copy of the trinity bounded test).
- sqlite snapshot six-argument group: vcs (`export_sqlite`/`import_sqlite`/`decode_native`/`encode_native` from owners crate, 22 call sites) and playground (13 call sites) migrated. procedural-3d io sqlite is already migrated in source by a peer (uses `encode_native`/`decode_native`), not compiled.
- demonstrator-playground-editor: `ToolJobFactory` imported; `command_from_action(.., &mut Option, &mut None)`.
- process3d-viewer: `window_config: None` added to the copy-work request.
- flow-brep-tests (`🌊️flow/🧩️extensions/📐️brep/🧪️tests/🔬️unit`): closure annotations (retained-heal, line-conic), `import_shape(&ShapeValue)`, box-placement inner doc comment became `///` (it is `include!`d), `run_polygon_preview` -> `run_funded_preview`, `dyn FnMut -> ColdOwner<Dictionary>` in the two remaining closures.
- RPA's files unchanged and still uncompiled (starter crates: see result-rpa.md).

## Already fixed in source, not compiled
- gismap-tests/windows (RPA), norm-en1993 x8, vcs-schema, gisterrain-operations (RPA test-support pattern), shooting x7 (stale), procedural-3d-io-sqlite, wfc-bitmap-fill (`semio-os-kernel` is a declared dependency; recorded error is a cascade of a broken kernel build).

## Open
- flow-mutations `retirement` and the composed-source scene tests (`🪆️composed-source/🧵️assembly/🧪️scene.rs`): needs a rewrite onto SharedOriginalStorage/RetainedCloneSource admission (`OriginalModelLease` implements removed `RetireOwned::retirement`, uses removed `close_original_retained_step` shape); also `widget_from_node` path. Needs compile iteration.
- csv-io-registry: bespoke `with_original_decode` harness; `decode_sqlite_snapshot_native` and `(provider.export)` now return outcomes with an output slot and `ControlledRetirement::step(body, effect)`; error type needs `.kind`. Open.
- procedural-3d family (generation3d: panels `get`, set-widget-input Dictionary index, transforms/geometry-inputs `close_original`/`step(effect)`, retained-source-laws `admit_shared_retirement`, geometry/math-values type annotations), wfc 2d/3d mutations/tests, sequence-sequence/-editor/-tests, writer-v1/operations other errors, vcs-editor-unit-tests (`close_with_self_funded_context`), equation-leaf-tests/equation, flow-flow-unit-tests/command-retirement-tests/editor (donation.json missing), gismap-inferences: not analysed or only first error read. `vcs` mutation/config/presence crates still gate serde on `cfg(test)`; whether a dependent test needs them is unknown until compile.
- flow-wasm: lives under 🧰️framework (RPB lane), not touched. animate and spatial-kernel session: GXA.

## Flight 60 follow-up: six crates (semio-os, renderer-wgpu, engine-attach-tests, host-winit, runtime-mailbox-tests, shell-tests-input-2)

Command: `SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- check --tests --keep-going -p semio-os -p semio-renderer-wgpu -p semio-renderer-wgpu-engine-attach-tests -p semio-renderer-wgpu-host-winit -p semio-renderer-wgpu-runtime-mailbox-tests -p semio-renderer-wgpu-shell-tests-input-2`
Exit code: 0 (second run; first run exit 101 on one E0004, fixed).

Fixes:
- semio-os host-unit tests: `LocalizedLabel::data(..)` instead of `.into()`; import `crate::open_file_space_backbone` in host-unit root.
- renderer-wgpu: `original_native_source_test_guard` moved out of `cfg(test)` into `any(test, feature = "testkit")` in native-io source (guard, SOURCE_LAWS, install_launch now live in source/🦀️.rs; tests module uses them via `super::*`); re-exported at the library root under `cfg(test)`.
- engine-attach-tests: import `SurfaceKind, UiComponentSceneNode`; Scenes standalone test match handles `SceneDragMode::MapTouch` like `MapPan` (no-op in the mouse-move model).
- runtime-mailbox-tests: Cargo.toml gained shell-pointer and ui-engine (testkit) deps (manifest parsed OK, lockfile refresh by repo); `ViewModel::new(Locale::En, Terminology::Native)` replaces `default()`; `RuntimeDispatchReturn::new(..)`.
- shell-tests-input-2: `ViewModel::new(..)` instead of `default()` (shared shortcuts-palette test).
- host-winit (os-host standalone test): `close_abandoned_step` now takes a StepContext and refuses for an abandoned host, so the test asserts that refusal and max-1 reservation instead of draining; retained page bytes read from the fetch owner pages (`retained_fetch_page_bytes`).

Open risk (runtime only, check passes): the shared fixture `native-asset-response` localPageCancellation (`retainedPageBytesBeforeClose` 16384, `pageRetirementTurns` 1, and the TS twin) describes the removed `NativeAssetHandoff.payload`; production now drops a cancelled page inside the stream, so the Rust test will likely read 0 at run time. Decision for the owner: update fixture and TS law, or restore a retained payload.

Not done: plugin workspaces writer, gis, sequence, mathematical (and my earlier uncompiled plugin edits) were not compiled in this pass.

## Status (written after the coordinator stopped the host-winit run; one line per crate)

| Crate / ticket | Compiles (`check --tests`) | Tests | Open |
|---|---|---|---|
| semio-os | yes, exit 0, run 20261212T175548584Z-22004-lluz9j (six-crate check) | not run: two six-crate `test` runs ended in `[admission-tempfail]` / tool time limit (143) before any test binary ran | run tests when the host is calm |
| semio-renderer-wgpu | yes, same run | not run, same reason | the `original_native_source_test_guard` fix (testkit-gated in host-plumbing native-io) is only compile-proven |
| semio-renderer-wgpu-engine-attach-tests | yes, same run (after the `MapTouch` arm) | not run | - |
| semio-renderer-wgpu-runtime-mailbox-tests | yes, same run | not run | new deps shell-pointer + ui-engine (testkit) need the repo lock refresh |
| semio-renderer-wgpu-shell-tests-input-2 | yes, same run | not run | - |
| semio-renderer-wgpu-host-winit | yes (check), plus lib-test build with `--features semio-renderer-wgpu-host-winit/testkit` | run 20261212T222858741Z-78171-dhukvl: 29 passed, 2 failed (below). After that I edited the test and Cargo.toml; the rerun was stopped by the coordinator (pid 58946, flight 65 check) and by capacity refusals, so no verdict yet | see below |

### host-winit, item 1 (abandoned slot): decided from product code
- `close_abandoned_step(_cx)` was a stub added in commit 7af1259dba8 (it returns Err while any host is abandoned); the previous version drained one published slot per call. Nothing called the stub, and nothing else frees a published slot (`Drop` publishes into the fixed registry, `close_step` no longer drained it). That is a product leak, not a contract: each abandoned host would hold a registry slot forever, and 32 abandonments would exhaust the fixed registry.
- Fix at the owner (os-host `🦀️.rs`): `close_abandoned_step(cx)` takes the published state out of one slot (scan cursor), runs `OsHostRetirementState::close_step(cx)` under the caller's original turn, and when it is terminal-empty drops it, clears the slot and decrements `OS_HOST_RETIREMENT_ABANDONMENT_OCCUPIED`; on error it puts the state back and propagates. `OsHostRetirement::close_step` calls it first again, as before.
- Test `interrupted_host_retirement_is_rediscovered_and_fixed_registry_refuses_max_plus_one` asserts the drain again (occupied 1 -> 0 under an original turn, then full capacity reserves and max+1 refuses). It passed in run 20261212T222858741Z-78171-dhukvl.

### host-winit, the two failures of that run (not yet re-proven)
1. `a_cancelled_local_component_page_...`: `entered` was false, the real local ReadPage never reached the page barrier. Cause found: the local-file fetch goes through native I/O, which needs the installed launch admission; the test never installed it. I added `original_native_source_test_guard()` (host-plumbing, now reachable under `testkit`) at the start of the test, added `semio-renderer-wgpu-host-plumbing/testkit` to host-winit's `testkit` feature and a dev-dependency with `testkit` (manifest parsed OK).
2. `a_component_world_close_begins_with_its_exact_checked_out_asset_before_world_transfer`: World A did not reach terminal retirement (line 312). Root cause not established; the log shows `TFXDBG drop phase=Settled ... copy_bytes: 848` (a peer's debug print in framework value-control, not mine). Hypothesis: the retirement demand (848 copy bytes) exceeds the fixture grant so `close_asset_world_step` takes the `Ok(_)` branch and sets `faulted`. I extended the assertion message to print turns, phase, faulted and world_fault so the next run names the cause. No assertion was weakened.
- Plain `cargo test -p semio-renderer-wgpu-host-winit` (without `--features .../testkit`) fails to compile its lib test (13 errors: missing testkit items of runtime-mailbox and ui-contract-values). The earlier `check` was green only through feature unification with other crates. Run host-winit tests with the feature until its dev-dependencies self-enable it.

### Item 2: cancelled page retention (`native-asset-response` / `localPageCancellation`): not decided
- Not run to a verdict (test 1 above never reached the page). Static reading: `NativeAssetHandoff.payload` is gone; a cancelled page is now dropped inside `stream_native_renderer_asset` (`drop(page)`) and returned to its supplier at once, so the handoff retains 0 bytes and needs 0 retirement turns. If that return is exact and bounded (OriginalSuppliedJobPage ticket return), the fixture (`retainedPageBytesBeforeClose` 16384, `pageRetirementTurns` 1) and its TS twin are stale. I will only change them after the Rust test reaches the barrier and shows the real numbers.

### Item 4: plugin workspaces (writer, gis, sequence, mathematical)
- Not started: no host capacity while the six-crate tests and the install compete. Manifests: writer 5 crates, sequence 4, equation (mathematical) 4, gismap 3, gisterrain 3. Earlier uncompiled edits there still stand; gismap lock refresh still pending.

Next, once "FLIGHT 65 SEALED" is in coordination.md: one foreground run `repo cargo --store=shared --configuration=prototype -- test --no-fail-fast -p semio-renderer-wgpu-host-winit --features semio-renderer-wgpu-host-winit/testkit`, then the six-crate test, then the four plugin workspaces.

## Update after FLIGHT 65: host-winit (run 20261212T222858741Z-78171-dhukvl kept; later runs below)

Run 20261213 (feature run `--features semio-renderer-wgpu-host-winit/testkit`, log `🗑️generated/rpc/test-winit3.txt`): 29 passed, 2 failed, now with real causes.

1. World A retirement (`a_component_world_close_begins_...`): assertion message showed `turns=262144 phase=World faulted=true world_fault=Some(Ownership(UnsupportedOwner))`. Cause is a product gap, not the fixture grant: `close_component_world_step` (Shell surfaces `🖼️chrome-frame-and-main-window/🦀️.rs`) never began the dynamic retirement, answered the terrain step `Idle` (terrain has nothing left) with `UnsupportedOwner`, and never returned `Complete`, so the taken World owner was never released and its admission reservation never acknowledged. Fix at the owner: begin `begin_world3d_dynamic_retirement` when the exact owner is taken; on terrain `Idle` run `step_world3d_dynamic_retirement`; when it and `world3d_dynamic_retirement_terminal_is_empty` hold, drop the owner, `acknowledge_retired_owner()` and return `Complete`. This is the same protocol the fixture's `retire_component_world_fixture` runs. Not yet compiled or run.
2. Cancelled page (`a_cancelled_local_component_page_...`): now reaches the barrier (launch guard fix works); real numbers `retained_page_bytes = 0` (expected 16384). Decision from the memory-accounting contract: the page is an `OriginalSuppliedJobPage`; its `Drop` hands the page back to the supplier registry in O(1) (`target.return_page(..)`, no copy, no allocation), so the bytes stay accounted at the supplier and are released by the supplier's own controlled retirement; the handoff holds 0 bytes and needs 0 retirement turns. Accounting stays exact and per-turn work bounded, so the product change is right and the fixture was stale. Updated: fixture `native-asset-response` `localPageCancellation.retainedPageBytesBeforeClose` 16384 -> 0 and `pageRetirementTurns` 1 -> 0, and the TS twin (`⏱️wgpu-worker-step-budget/📦️native-response-and-decode-retirement/🟦️.ts`) to `toBe(0)` for both. The Rust test reads the same fixture; the other assertions (entered, published bytes 0, terminal owners 0, no frame faults) are unchanged.
3. Plain `-p semio-renderer-wgpu-host-winit` test: added dev-dependencies with `testkit` for contracts, engine-registry, frame-actions, runtime-mailbox, ui-contract-values, shell-state, shell-window-actions (manifest parsed OK) so the lib test no longer depends on feature unification. Not yet compiled.

BLOCKED: since 00:51 the live root Cargo.toml is a 2-member workspace (DEC 01:03 in coordination.md), so every `-p <crate>` fails with "did not match any packages" and my plain run 20261212T235351016Z-83849-7nkl7d ended 101 for that reason; the retry 20261212T235932645Z-5847-kpqi4j ended 130 (interrupted while waiting for capacity). Neither says anything about the changes. Open until the root Cargo.toml is restored: the three fixes above are proven by nothing but a reading of the code; six-crate test run and the sequence/equation/gismap/gisterrain workspaces (and the two lock refreshes) are not started. Writer is RPA's.
