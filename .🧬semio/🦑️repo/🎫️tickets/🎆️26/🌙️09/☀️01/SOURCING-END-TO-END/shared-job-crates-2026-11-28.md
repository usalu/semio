# 🧪️ Shared Test Job Crates Verification (2026-11-28)

Scope: verify the other crates that share the test job changed in `plugin-tests-14-2-composite-2026-11-28.md` (composite-child ladder, 256 work units per step, `PackMemberSnapshotOpen`, tests-05 dependency). No product or test code was edited.

Command per crate: `cargo test -j 2 -p <crate> -- --test-threads=1` with the shared env from the brief. Runs were sequential, gated on memory free ≥ 30% and disk ≥ 15 GB (both met throughout: memory 79% free, 26 GiB available at start). Build dir `/Users/ueli/t/src-verify` has been deleted.

## Summary

| Crate | Compiles | Tests run | Pass | Fail | Exit |
|---|---|---|---|---|---|
| semio-plugin-tests-05 | yes | 1 | 1 | 0 | 0 |
| semio-plugin-tests-09-2 | no (62 errors) | 0 | 0 | 0 | 101 |
| semio-plugin-tests-10 | no (211 errors) | 0 | 0 | 0 | 101 |
| semio-plugin-tests-11-2 | no (36 errors) | 0 | 0 | 0 | 101 |

## Per crate

### semio-plugin-tests-05

- Compiles: yes (warnings only, unused imports and dead code).
- Result: `1 passed; 0 failed`. The second `0 passed` block is the doc-test/bin harness.
- Failures: none.
- Composite-child ladder / work-unit mention: not applicable.
- Log: `🗑️generated/verify-semio-plugin-tests-05.log` under the ticket folder.

### semio-plugin-tests-09-2

- Compiles: no. `could not compile semio-plugin-tests-09-2 (lib test) due to 62 previous errors`.
- First error: `error[E0432]: unresolved import semio_plugin_ownership::ARTIFACT_LIVE_OUTPUT_SLOTS` (in `plugin-runtime-plugin-builder-contract-part-5/lib.rs:90`).
- Other error kinds: `OriginalTurnFailure` has no `message` field / no `Display` impl; `handle_action` / `handle_command` / `test_dispatch_emit` / `test_snapshot` called with the wrong arity; `VcsArtifactApp` missing `peer_roster_publications`, `maintenance_stage`, `presence_store`.
- Composite-child ladder / work-unit mention: no. The error blocks contain no `composite`, `ladder`, `PackMemberSnapshotOpen`, or work-unit references.
- Note: the failures are API-shape drift between the test sources and the current product signatures. I did not check against a pre-change baseline, so I cannot say whether the change caused the drift.

### semio-plugin-tests-10

- Compiles: no. `could not compile semio-plugin-tests-10 (lib test) due to 211 previous errors`.
- First error: `error[E0425]: cannot find type TestRuntimeApps in this scope` (in `plugin-runtime-plugin-builder-contract-part-2/.../interaction/live/...`).
- Dominant kinds: 106 × `cannot find type X` (E0433, e.g. `RuntimeCloseStatus`), 27 × mismatched types, 16 × `cannot find type/function X` (E0425), 14 × missing field, 6 × unsatisfied trait bound.
- Composite-child ladder / work-unit mention: no. The only `256` hits are array literals (`[0; 256]`) and an unrelated line in part-2; no `composite`, `ladder`, or `PackMemberSnapshotOpen` in error blocks.

### semio-plugin-tests-11-2

- Compiles: no. `could not compile semio-plugin-tests-11-2 (lib test) due to 36 previous errors`.
- First error: `error[E0053]: method close_step has an incompatible type for trait` (in `plugin-runtime-plugin-builder-contract-part-6/.../retained-proof-and-app-maintenance`; trait expects `store::RetainedCloneStep`, impl returns `Result<store::RetainedCloneStep, ValueError>`).
- Other kinds: 7 × mismatched types; `test_snapshot` missing on `VcsArtifactApp<A, M>` (4); `test_controller_id` missing on `AppActionRegistry` (2); `expect` on `RetainedWorkPoll` (2); `clear` on `NonEmptyVec` (2); arity errors.
- Composite-child ladder / work-unit mention: the 8 `ladder` hits are in `maintenance-ladder/.../staging/envelope-ladder` (a different test ladder, the envelope/maintenance ladder). They are not the composite-child ladder. No `composite`, `PackMemberSnapshotOpen`, or 256-work-unit reference.

## Findings

1. semio-plugin-tests-05 is green and unaffected.
2. 09-2, 10, and 11-2 do not compile at all, so zero tests ran in those crates. Their errors are signature and symbol mismatches, not test assertions. None of the error text points at the composite-child ladder or the 256-work-unit change.
3. The errors indicate the shared test sources have not been updated to the current product APIs. This needs a follow-up in those crates before they can validate the shared job. It was not checked whether the composite-child change introduced it.

## Logs

- `🗑️generated/verify-semio-plugin-tests-05.log`
- `🗑️generated/verify-semio-plugin-tests-09-2.log`
- `🗑️generated/verify-semio-plugin-tests-10.log`
- `🗑️generated/verify-semio-plugin-tests-11-2.log`
- `🗑️generated/verify-shared-job-wait.log` (per-crate start and exit timestamps)
- Runner script: `🗑️generated/verify-shared-job.sh`
