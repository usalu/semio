# Native-build tempfail retry: progress-based, cause-classified

## Root cause (log playground-attempt11.log)
1. Run 1 failed on a tempfail unit; the process owner recorded that failure and closed its admission. Run 2 was then refused at admission with `Original process admission closed - first failure: <tempfail>`, a plain error whose `cause` is the first failure. Detection read message text and reason lines, so this cascade was not a tempfail and the build ended as a hard failure.
2. The retry was also bounded by a time budget (`queueMilliseconds`, 45 min), not by progress.

## Changes
- Schema `🎟️admission/🧬️schema/🔣️.json`: new `Policy.bounds.tempfailStalledRuns` (3, the N) and definition `CargoAdmissionTempfailEvidenceV1` (`{version:1,kind:"cargo-admission-tempfail",status:101}`, strict).
- `🎟️admission/🔁️tempfail/🟦️.ts`: `cargoAdmissionTempfailEvidenceV1()`; `isArtifactCompilerTempfailV1` now walks the `cause` chain for a `failed native-build.cargo-artifact-build` refusal carrying the evidence (cascade classified by root cause; message text never read); `retryArtifactCompilerTempfailV1` keeps re-running while the progress port grows and throws the last error after N consecutive runs without new finished units (no time budget); `recordFinishedUnitsV1`/`finishedUnitsV1` in-process counter as default progress.
- `native-build/🟦️.ts`: `BoundedDiagnosticsV1.tempfailOnly`, exported `cargoArtifactTempfailEvidenceV1(diagnostics,status,cancelled,launchFailed)`; the refusal gets the evidence as `cause`; finished (non-fresh `compiler-artifact`) units are recorded per run.
- Caching `💽️recovery/🟦️.ts`: `runContainedArtifactAttemptV1` (uses `withContainedIssuedResourceControlV1`); caching `🟦️.ts` runs each production attempt contained, so a failed attempt no longer closes the owner and run 2 is admitted at all.
- Tests: admission `🧪️tests/🔁️tempfail/🟦️.ts` (7: progressing run beyond old limit of 23 runs, stall stops after N, reset on progress, cascade, schema validation via Ajv, hard/cancel never retried) and caching `🧪️tests/💽️recovery/🟦️.ts` (9, rows now carry typed evidence).

## structured.test.ts
Implemented as the same feature: `cargoArtifactTempfailEvidenceV1`, `CargoAdmissionTempfailEvidenceV1`, `runContainedArtifactAttemptV1`, `cargoAdmissionTempfailEvidenceV1` exist now and the test passes (4/4). Detection is evidence-based, so the earlier message-based detection was removed (that was the conflict).

## Results (repo test_file)
Pass: admission tempfail 7, recovery 9, structured 4, diagnostics 4, refused-unit 16.
Still failing, not mine: `🧪️tests/component-tempfail.test.ts` (its 3rd test imports `componentPassTempfailOnlyV1` from `🧯️warden-retry`, not implemented; the 2 evidence tests in it pass logically).

## Caveats
- Not run: typecheck, playground. The contained attempt passes `{...options,control:child}`; the live-source refinement checks (`requireIssuedResourceControlRefinementV1(origin.control, child)`) are unverified against a real run.
- Progress counter is process-wide, not per manifest.
- `buildCargoArtifacts` (direct process-path callers) is not wrapped in the retry at present (earlier note claimed it was; the code no longer has it). The Rust `repo cargo` rerun in `hooks.rs` still uses `queueMilliseconds` and is untouched.

## Component pass (attempt 13: memory-wait deadline in `boot-components`)
Under `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/`:
- `🎟️admission/🔁️tempfail/🟦️.ts`: `TempfailFactsV1` (per Cargo run: a waiting unit `[admission-tempfail]` seen and no other failure, via `failureLineV1` plus plain compiler error lines) and `AdmissionTempfailErrorV1` (its `cause` is the same typed `CargoAdmissionTempfailEvidenceV1`); `isArtifactCompilerTempfailV1` accepts it. No new schema: the evidence and `tempfailStalledRuns` are reused.
- `🧯️warden-retry/🟦️.ts`: `componentPassTempfailOnlyV1(failedPassFlags, {cancelled,driverFailed,stageFailed,jobFailed})`, true only for at least one failed pass, every flag true and nothing else failed.
- `🧩️component-pass/🟦️.ts`: each pass's stderr feeds `TempfailFactsV1`; fresh `compiler-artifact` units are recorded as finished (`recordFinishedUnitsV1`); at the final failure (after the warden branches) a tempfail-only build throws `AdmissionTempfailErrorV1` (original message kept, lane held for restart so finished units stay) instead of the plain "Native build failed" error.
- `🧩️component-pass/💾️storage-gate/🟦️.ts`: `retryComponentBuildStorageV1` runs every contained attempt inside `retryArtifactCompilerTempfailV1`, the same shared progress logic (re-run while finished units grow, stop after `tempfailStalledRuns` runs without progress).
- Tests added to the admission tempfail test (9 now): facts classification and typed component error retried while progressing / stopped when stalled.

Results (test_file): admission tempfail 9, `component-tempfail.test.ts` 3 (now passing), `warden-retry.test.ts` 11, storage-gate scope 2, structured 4, recovery 9, diagnostics 4: all pass.

Caveats: not run end to end (playground is the coordinator's); no unit test drives the real component pass. The Rust twin `🧯️warden-retry/🦀️.rs` has no `componentPassTempfailOnlyV1` counterpart yet. Concurrent edits to `component-pass/🟦️.ts` were churning during the run; re-read before further edits.

## Rust twin
- `component_pass_tempfail_only` in `🧯️warden-retry/🦀️.rs` mirrors `componentPassTempfailOnlyV1`; shared vectors `🧪️tests/component-tempfail.json` (9 cases) run by the TS test and the Rust test `a_component_build_is_tempfail_only_by_the_shared_vectors` (passes).

## Rust twin of `componentPassTempfailOnlyV1`
`component_pass_tempfail_only` + `TempfailOthers` in `native-build/🧯️warden-retry/🦀️.rs`; shared vectors `native-build/🧪️tests/component-tempfail.json` (9 cases) run by `component-tempfail.test.ts` (TS) and by `a_component_build_is_tempfail_only_by_the_shared_vectors` in `component-pass/🧪️tests/🦀️.rs` (Rust, passed via `test_rust`).

## Renderer engines / wasm path (attempt 14, `renderer-engines`)
Why it bypassed the retry: `ensureRendererEngines` and `ensurePlaygroundEngines` run each engine's `WasmScript` (e.g. `framework/surface/rs`), which builds through `buildAdmittedWasmWebV1` -> wasm-pack/Cargo via `runWasmBuildCommandV1` (`🏃️process/📦️artifacts/🕸️wasm-build/`). That is a separate Cargo path from the native artifact build; its failure is a plain `OwnedCommandFailure` with no evidence and no retry.

Changes:
- `TempfailFactsV1` (admission tempfail module) now also yields `finished` = units Cargo printed `Compiling` for that no admission refusal named (Cargo prints no per-unit finish line; units finished before are not printed again, so this is new progress per run).
- `runWasmBuildCommandV1`: scans every output line; a failed command whose only failure was a waiting unit throws `AdmissionTempfailErrorV1` (typed evidence, not message text); every run records its `finished` units.
- `buildAdmittedWasmWebV1` (`🕸️wasm-build/🔌️provider/🟦️.ts`): each attempt runs contained (`runContainedComponentPassV1`) inside the shared `retryArtifactCompilerTempfailV1` (re-run while units finish, stop after `tempfailStalledRuns`). This covers every engine `WasmScript` (11 callers), so both `renderer-engines` and `playground-engines`.

Audit of the other cargo entries of the playground stages:
- `boot-components` and `model-passes` -> `buildComponentClosureV1` -> `retryComponentBuildStorageV1`: covered (previous section).
- `ensureNativeTranspileV1`, `buildDescriptorEmitterV1`, and the `buildAdmittedCargoArtifactsV1` callers -> `buildRepositoryCargoArtifacts` -> `withRepositoryCargoArtifactPlanV1`: covered by the contained, progress-based retry (produce purpose).
- `ensurePlaygroundGeneratedInputsV1` runs `runOwnedBuildChildInvocationV1` child invocations: each child runs its own cargo through the paths above; not wrapped here.
- `runNativeCargoTestsV1` (test runs, not a playground stage): not wrapped.

Tests (test_file, all pass): new `wasm-build/🧪️tests/🔁️tempfail/🟦️.ts` (2: typed tempfail from a fake command with progress 1; compile error beside a wait stays original), admission tempfail 10, wasm-build `lane-full` 5, wasm-build `admission.test.ts` 5, `component-tempfail.test.ts` 4.
Caveats: not run end to end; the wasm progress is derived from `Compiling` lines (approximation); the contained `control` passed as `request.control` is unverified against a real wasm build.
