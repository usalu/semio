# Native FEM Regression Check, 2026-12-01

- The FEM TypeScript package Vitest configuration ran through `bun x vitest run --config ✏️s/🔌️plugins/🏗️fem/🧪️tests/🎚️config/🟦️.ts`: 13 files passed, 2 skipped; 62 tests passed, 2 skipped.
- The combination-stress command's `verifyCombinationStressOracle` function ran directly under Bun and exited successfully. The package script itself requires the original repo process invocation envelope and cannot be invoked directly under Bun.
- `repo run @semio-tech/fem-js:test` and `repo test-file` spent over six minutes in source snapshot or graph admission; native fallback was used.
- Native Rust 2D and 3D engine and artifact lib tests are compiling in existing short lanes. No current result yet. Previous reports are historical and do not establish current status.

## Native build finding

The 2D cargo run failed before tests because `semio-s-artifact-fem-2d-editor-session-catalog` referenced `semio_s_fem_mesh` without a direct Cargo dependency. The manifest now declares the workspace dependency. The 2D, 3D, bridge and hub locks contain the corresponding dependency edge; `cargo metadata --offline --locked --format-version 1 --no-deps` exited zero in all four workspaces. The requested 2D editor law is compiling in the existing lane. The first 3D build exited before tests with diagnostics lost to output truncation; an incremental diagnostic retry remains active.

The 3D diagnostic retry confirmed the same missing mesh dependency because its Cargo resolution preceded the manifest fix. To protect C: reserve, the owned 3D lane was copied to J: and the targeted 3D wakeup law started there. The 2D follow-up law was stopped before test execution as C: approached 20 GiB; its existing lane is being copied to J: for resumption.

## Focused follow-up checks

- `semio-s-fem-sqlite --lib` has seven focused projection tests, including `forecast_debits_the_original_decode_and_encode_actions` for native work receipts and denial.
- Artifact lib filters `sqlite_snapshot_fem2d_independent_bun_file_edits` and `sqlite_snapshot_fem3d_independent_bun_file_edits` exercise independent Bun SQLite edits and round trips.
- The 3D editor `--test statik_pane_smoke statik_pane_load_document_effect_retires_with_exact_receipts` exercises a real receipt lifecycle.
- The mutation bridge has a binary without Rust tests. Its minimal smoke invokes `list-mutations s.fem.2d 1 any` and the 3D twin, checking the JSON inventory schema and nonempty mutation list.

The 3D focused law then failed to compile because the tracked `typed-operations/📥️staging/⌨️typing/🎟️original` source and its three test/fixture files were deleted. Read-only Git showed its module declaration and callers unchanged from HEAD, and the repository claim showed no owner. The four exact tracked contents were restored through normal writes; the 3D law was restarted on its J: lane. The 2D law remains in progress on its J: lane.

The 3D focused `fem3d_return_to_retiring_modal_rearms_pending_effects_once` law passed on J: (1 passed, 0 failed, 30 filtered out, 0.17 s). The 3D engine and artifact lib tests have been restarted in that lane.
- The generic deferred-effects law is `semio-plugin-runtime-exchange --lib deferred_effects_do_not_discard_the_command_reply`; it is queued after the priority FEM targets in an existing J: lane.

The 2D focused build next failed with five E0433 diagnostics in `semio-s-artifact-fem-2d-editor-commands`: add-region and patch-region use `semio_s_fem_mesh` without a dependency. The manifest and the hub, 2D and 3D lock entries now declare it. An audit of FEM plugin `semio_s_fem_mesh` references found the other direct consumers already declare the dependency; the 3D model match is a doc comment and 3D editor-commands has no match. The 2D law was restarted in its J: lane.

The 3D native lib suite passed with the corrected manifests: artifact 10 passed / 0 failed (including native interior cancellation and independent Bun edits), engine 25 passed / 0 failed. The generic deferred-effects law was started in the same J: lane.

The generic runtime-exchange `deferred_effects_do_not_discard_the_command_reply` law passed (1 passed, 0 failed, 1 filtered out, 0.05 s). The 2D focused law has entered execution and remains CPU-active; the 2D engine/artifact lib suite has started in the freed 3D J: lane.

The 2D native lib suite passed: artifact 8 passed / 0 failed (including native interior cancellation and independent Bun queries/edits), engine 25 passed / 0 failed (including the scikit-fem/SciPy continuum comparison). The focused 2D edit/selection law remains CPU-active without a result.

The FEM SQLite projection and receipt suite passed (7 passed, 0 failed), including exact original decode/encode work debits and refusal before a field read. The 3D Statik pane exact-receipt probe is running in the same J: lane.
The optional 3D Statik receipt probe required substantial extra plugin and stdio compilation despite using a warm lane, and was stopped before test execution to prioritize browser work; its build outputs were preserved.

The 2D focused law ended from the earlier Cargo run with Windows fast-fail status 0xC0000409 and no result; diagnostic output had been filtered. Running the built binary directly at the default test-thread stack produced an immediate stack overflow (0xC00000FD). That does not explain the Cargo run because `.cargo/config.toml` sets `RUST_MIN_STACK=67108864`. An uncensored direct rerun with the repository's 64 MiB stack and `RUST_BACKTRACE=full` is active; its generated log is retained while the diagnostic runs.
The updated 3D wakeup law passed again after the scoped retirement change (1 passed, 0 failed, 30 filtered out). The lifecycle-interest law is compiling from its owning root workspace in the reused J: lane with two jobs.
The lifecycle retirement-interest law passed (1 passed, 0 failed, 25 filtered). Its lib-test build first exposed a shared aggregate-admission fixture mounted under two parents without explicit registry/Value imports; those test-only imports were corrected. The two session credit-ledger laws are being run sequentially in the existing J: lane.
The 2D session credit law `shell_credit_accumulates_past_wasm32_and_returns_to_zero` passed (1 passed, 0 failed, 28 filtered, 0.10 s); its 3D twin is running next.
The 3D session credit law `shell_credit_accumulates_and_returns_every_3d_reservation` passed (1 passed, 0 failed, 31 filtered, 0.07 s).

The 64 MiB direct rerun reproduced a concrete fault when the host delivered an admitted reserved job: `receiving decoder absent`, followed by a thread-local cleanup panic and fast-fail. A focused registry-driver test first reproduced that error, then passed after the test-only `RegistryJobDriver` gained a caller-issued receipted decoder, passed it into every turn, and retired it with the original caller. The full repaired overlap law is running with uncensored output in the separate J: lane.
Two existing registry-driver laws also passed on the fixed driver: `fixture_registry_driver_retains_its_original_source_through_terminal_publication` (narrow grant and abandoned cleanup) and `a_faulted_job_ends_through_its_typed_reply_in_a_bounded_step_count` (failure remains terminal under browser and narrow grants), one passed each.
The 2D mode-return law `fem2d_return_to_retiring_modal_rearms_pending_effects_once` passed (1 passed, 0 failed, 29 filtered, 0.24 s). The repaired overlap integration law remains active without output.
The repaired overlap run advanced past the decoder failure but the blocking fixture dispatch then exhausted its typed-operation turn bound without driving host job effects. The test now dispatches each endpoint unsettled and pumps bounded host rounds until the authored value is visible, requiring an in-flight job before the second edit, then retains final convergence and selection/inspector assertions. The revised test compiled and is running; the in-flight check currently observes a driver ID rather than its kind.
The current 2D reconcile law `detached_terminal_buckling_does_not_hide_a_ready_modal_spawn` passed (1 passed, 0 failed, 30 filtered, 0.30 s). The separate overlap binary was built before that latest product change and remains in execution.
The already-linked latest 2D editor-session library full suite passed: 31 passed, 0 failed, 0 filtered, 3.77 s, with two test threads and the repository-configured 64 MiB stack.
The already-linked 3D editor-session library full suite passed: 32 passed, 0 failed, 0 filtered, 98.43 s, with two test threads and the repository-configured 64 MiB stack.
The pre-instrumentation overlap run was stopped after more than 1,020 CPU seconds without a verdict. The shared test settlement helper now exposes bounded progress with its partial receipt, preserving its existing strict wrapper. The overlap-only host path routes job effects from each receipt, waits for pending typed publication as well as result convergence, and logs its stage. The new focused binary compiled; its initial solve is still running.
The final native `a_selection_after_two_consecutive_element_edits_settles_2d` passed: 1 passed, 0 failed, 77 filtered, 938.01 s. The test witnessed both endpoint publications and a live mounted-analysis replacement before the second edit, then exact material selection, converged results, and the material inspector. The generic fixture now drains reserved commit outcomes, and the targeted witness waits through an empty unpublished interaction while rejecting corrupt nonempty frames.
