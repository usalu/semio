# m12 merge (OURS + THEIRS of g1-m12)

## Unified tempfail design
- One recognizer: `isArtifactCompilerTempfailV1` in `🎟️admission/🔁️tempfail/🟦️.ts`. It walks the cause chain and accepts the typed evidence (`isCargoAdmissionTempfailEvidenceV1`, schema driven, from THEIRS) only on an `AdmissionTempfailErrorV1` or a `RepoErrorV1` with code `failed` and key `native-build.cargo-artifact-build` or `component-pass.native-build-failed-only-on-compiler-admission-tempfail`.
- One retry: `retryArtifactCompilerTempfailV1` (OURS, progress based, `tempfailStalledRuns`) lives in the tempfail module. THEIRS' time-budget copy, `isComponentPassTempfailV1` and the `tempfail`/`now` ports are gone. `retryWhenTempfailV1` stays for `repo cargo`.
- Evidence producers: `BoundedDiagnosticsV1.onlyTempfail` and `.diskFull` (THEIRS), `cargoArtifactTempfailEvidenceV1`, `cargoArtifactDiskFullEvidenceV1`. OURS' `tempfailOnly` getter dropped.
- Component pass throws THEIRS' typed refusal (`component-pass.native-build-failed-only-on-compiler-admission-tempfail`, cause = evidence), judged per failed pass with `passTempfail: boolean[]`. `TempfailFactsV1` is no longer used by the component pass; it and `AdmissionTempfailErrorV1` stay for the wasm build (plain command output).
- Disk full: THEIRS' typed `isArtifactCompilerFullV1` (`isCargoCompilerDiskFullEvidenceV1`).
- `warden-retry`: removed OURS' duplicate `componentPassTempfailOnlyV1`.
- Kept both: `retryProducedArtifactV1`/`runContainedArtifactAttemptV1` (OURS, whole production contained and retried in `withRepositoryCargoArtifactPlanV1`), `requirePreparedPrototypeComponentV1` (OURS) beside `requirePreparedComponentFactoryRostersV1` and factory rosters (THEIRS) in `held` and `driver-stages`.
- Rust `plugin-app-impl`: `settle_framework_reserved_admission` delegates to `_measured` (OURS).

## Importer fixes
- `driver-stages/🟦️.ts`: retry imported from tempfail module, port `tempfail:` removed.
- `tests/💽️recovery/🟦️.ts`: rewritten for the unified API (typed disk-full + typed tempfail + progress + component refusal).
- `group-routing.test.ts`, `factory-stage.test.ts`: added port `requirePreparedPrototypeComponentV1`.
- Rust: `document-archive-load` `PagedArchiveParent::new(.., true)`; `plugin-app-impl` calls the 3-argument `new_paged`; `maintenance-ladder` uses `hydration_work` (the tree's archive-load no longer has `note_hydration_work`).

## Open (not caused by this merge)
- `factory-boot.test.ts` needs `preparedBootSelectionsV1` / `requirePreparedFactoryBootOutcomeV1` in `playground/📸️prepared/🟦️.ts`; they exist nowhere.
- `factory-stage.test.ts` calls `componentDriverStagesV1` with 16 arguments; the driver (OURS, THEIRS and the merge) has 14.
- `cargo check -p semio-plugin-instance-app` now stops at `semio-plugin-decl-emission::Emit` having no `ephemeral_writes` (`🧵️instance/📨️dispatch/.../📤️emit/🦀️.rs:144`), another lineage.
- `repo test_file` runs a stale lane (`repo-2`, promoted snapshot a620fee17715) for the merged files; suites were verified with `bun test` directly.
