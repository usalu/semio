# WGPU folder restore preflight

The selected `semio-renderer-wgpu-shell-tests-docs-2` filter `local_folders_tests::` exercises the folder transfer fixture, but its `take_detached_folder` helper consumes the detached response and clears the opening itself. It does not drive `FramePumpsCtx::advance_document_opening`, including its session/preparation identity checks, progress observation, completion, and remembered-folder update. This is a coverage gap, not evidence that production fails.

The separate native cancellation-prefix law is in the `semio-renderer-wgpu-shell-window-actions` crate's own test module. A dependency's private `cfg(test)` module is not run by the selected docs test target. Its unique filter and target are:

```text
repo cargo --store=isolated --configuration=prototype --parallelism=1 -- test --locked --manifest-path '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪝️shell-window-actions/📦️packages/🦀️rust/Cargo.toml' -p semio-renderer-wgpu-shell-window-actions --lib cancellation_during_pending_publish_keeps_custody_until_submitted -- --test-threads=1
```

The test command has not been run, and its locked workspace closure has not been verified. Other existing WGPU tests call public `FramePumpsCtx::of(&mut shell)` methods using `semio_framework_async::block_on`; a direct completion law can use the same pattern with `advance_document_opening`. The success path additionally needs a real matching `opening.prepared` and session; simply replacing the existing manual take with a pump call would exercise the refusal branch instead. Start the authored attach/reattach path to install that preparation, or explicitly construct an equivalent valid test owner. Assert progress before completion and the resulting identity, binding and history after completion. The existing mock does not intercept `paged_folder_archive_present`, so recovery after uncertain publication needs its own genuine fixture support.

The inspected live test fixture types and folder-transfer method signatures showed no definite compile error by source inspection. This is not a compiler verdict.

## Genuine completion harness boundary

The current `booted_shell` uses `host_test_shell`, whose bridge is explicitly constructed with `missing-host-panel-guest.wasm` and synthetic instance 77. `reattach_local_folder` does call the real preparation path, but successful frame-pump completion subsequently calls `finish_document_open`, which calls `ProgramBridgeEntry::bind_document_backbone` on that bridge. `ProgramFixtureDocument` overrides archive and history operations, not bind or retire; the latter go to the actual Wasm client. Thus the current fixture cannot establish a real successful prepared session and run the completion path. An actual admitted guest instance and matching bridge, or an authored testkit facility implementing the full backbone lifecycle, is required. No test has been added that would fabricate that authority or pretend this fixture covers completion. No build was run.

## Real-guest harness readiness

The normal interactive entry is `repo dev playground cad wgpu prototype`; it launches the actual app and is not an unattended folder law. The existing native guest harness in `🐚️Shell/🧪️tests/🔗️hub-projection-workspace/🧭️native-guest-journey/🦀️.rs` uses `load_wasm_plugins(SEMIO_PLUGIN, SEMIO_PLUGIN_MODULES)`. The supplied directory must contain the admitted `🔣️runtime.json`, descriptor and digest-bound Wasm paths; a bare Wasm filename is insufficient. Its `native_guest_authored` issues `os.open-artifact` through `ActionsCtx::handle_replay_shell_command` and drives `settle_document_opening`. The latter calls `frame_pump`, which pumps renderer I/O, worker retirements and `PointerCtx::pump_sync_events`; the latter reaches `FramePumpsCtx::advance_document_opening`. It asserts the session, error and sync document identity. It is an ignored test and its neutral fixture is hard-coded to block2d/release, so setting `SEMIO_PLUGIN=cad` alone cannot make it a CAD law. The comment names a `native-guest-journey-check` verb, but no current implementation of that verb was found in the inspected renderer/OS sources; do not rely on that comment as a runnable command.

Existing non-ignored WGPU fake folder law can be selected with:

```text
repo test-rust semio_renderer_wgpu_shell_tests_docs_2::local_folders_tests::a_remembered_folder_comes_back_after_a_restart_and_a_detach_forgets_it
```

For the existing ignored block2d law, with an already-staged and verified block2d runtime directory, set `SEMIO_PLUGIN=block2d` and `SEMIO_PLUGIN_MODULES` to that directory in the calling environment, then from the repository root run:

```text
repo cargo --store=shared --configuration=prototype -- test -p semio-renderer-wgpu-shell-tests-docs-2 --lib hub_projection_workspace_tests::a_native_guest_mounts_and_settles_an_authored_edit_without_a_hub -- --ignored --exact --nocapture
```

These commands were inspected, not run; the ignored law still depends on its authored block2d fixture and the Cargo gate. Set `SEMIO_TEST_ARTIFACT_DIR` to the ticket's `🗑️generated` when running folder laws. CAD reactor-only folder law is separately selectable with `repo test-rust semio_s_artifact_cad_cad_model::cad_model_laws::folder_reopen::durable_small_cad_folder_reopens_with_its_history`; it does not exercise the WGPU shell.

The smallest credible additional test is a separate ignored CAD law in the existing real-guest harness and a separate language-neutral CAD journey fixture (`variant cad`, plugin `cad`, artifact `s.cad.cad@1/*`, app `s.cad.cad@1/*#editor`, schema `cad.scene`), leaving block2d expectations intact. Reuse its real loader, shell command, `frame_pump`, and a staged CAD runtime from the normal playground publication. Use a valid authored CAD mutation and independent archive oracle, with a ticket-owned scratch folder. After a successful mount, call the public `ActionsCtx::attach_sync_backbone_as` folder path: it performs `prepare_document_open`, installs the seed, calls `restore_folder_archive`, and retains the actual `prepared` value on the opening. Pump frames rather than calling `ShellDetached::take`; assert matched prepared/session/document identities, visible progress, completed binding and history. Write a real edited archive, restart a second real shell and reattach it; compare the exact document and history. For cancellation, use the actual opening cancellation token and a sufficiently large bounded archive, assert progress/active owner before cancellation, and require the cancelled state and unchanged earlier document, then run successful reopen. A timing-only race is not a valid deterministic cancellation gate: if no existing source-owned pause can hold the native transfer safely, this part needs a narrowly scoped test-only controlled source seam before claiming cancellation coverage. No fake `ProgramFixtureDocument`, fabricated prepared session, production automation endpoint, separate UI or platform-specific OS automation is required.

No no-manual CAD WGPU folder runner or CLI automation endpoint was established in this inspection; the proposed CAD test and its command do not yet exist. No build or UI was started.

## Authored real CAD success law

`hub_projection_workspace_tests::a_staged_cad_folder_saves_and_reattaches_through_frame_pumps` is now an ignored native law in the existing `🧭️native-guest-journey/🦀️.rs`. It uses the unchanged neutral CAD registration fixture, a real staged runtime, two separately loaded CAD shells, the actual default `addNode` action and applied-history helper, real guest archive export, native folder storage, `attach_sync_backbone_as`, and the existing renderer/worker/shell frame pump. It requires the fresh guest's authenticated pre-attach identity to change to the saved document and compares exact archive, applied history and remembered binding afterward. Archive storage is written directly through `FolderEventLogStorage`; this law does not establish automatic shell save or cancellation. The authored CAD registration fixture's independent Bun/TOML oracle passed run `20261221T023846888Z-88750-844pnd`: 3 tests, 14 assertions. Rust AST-only parsing passed. No Cargo typecheck or real guest execution has run.

With the launched playground's actual staged CAD module directory containing `🔣️runtime.json`, set `SEMIO_PLUGIN=cad`, `SEMIO_PLUGIN_MODULES` to that directory, and `SEMIO_TEST_ARTIFACT_DIR` to this ticket's `🗑️generated`, then from the repository root run:

```text
repo cargo --store=isolated --configuration=prototype -- test -j 1 --locked --manifest-path "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🥪️shell-tests-docs-2/📦️packages/🦀️rust/Cargo.toml" -p semio-renderer-wgpu-shell-tests-docs-2 --lib hub_projection_workspace_tests::a_staged_cad_folder_saves_and_reattaches_through_frame_pumps -- --ignored --exact --nocapture --test-threads=1
```

The active launch has not supplied a concrete retained module directory; none was found in the ticket generated output or the compact components tree during this read-only check. Its launcher must identify a live or retained publication with the runtime manifest, descriptor and digest-bound component before running. The no-argument `addNode` default is authored in `⌨️command-from-action`; its real guest interaction and nonempty history remain runtime assertions rather than established results. No native build or UI was started.

The repository-owned `watch-cad-wgpu-folders.ts` computes target-specific prototype profile selectors and passes them as `--config profile.test.…` alongside the exact locked manifest, with `SEMIO_OFFLOAD=never`, `SEMIO_FLEET_FETCH=off`, and `CARGO_BUILD_JOBS=1`; use that same selector computation when reproducing its precise low-memory profile. The staged runtime must remain under its publication owner’s live lease for the test; no currently held CAD runtime path has been identified.
