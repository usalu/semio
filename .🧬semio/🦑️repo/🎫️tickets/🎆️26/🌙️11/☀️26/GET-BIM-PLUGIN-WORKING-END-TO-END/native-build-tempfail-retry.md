# Native-build cargo artifact build retries admission-tempfail

## Root cause
A tempfail retry already existed (`retryArtifactCompilerTempfailV1`, wrapped around `buildRepositoryCargoArtifacts`, which the fonts `📜️script.ts` reaches via `buildAdmittedCargoArtifactsV1` -> provider `buildArtifacts`), but it was dead: it detected the failure with `error.message.startsWith("Cargo artifact build failed:")` and split the message on `\n`. Since refusals became `RepoErrorV1`, `message` is the machine line `failed native-build.native-build.cargo-artifact-build {"value":...,"value2":"\n..."}`: no English prefix, and the reason's line breaks are JSON-escaped. So `[admission-tempfail]` was never recognised and the process path (`native-build/🟦️.ts` ~1496) threw straight through. The same dead check disabled the disk-full retry.

## Changes
Process module `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/`:
- `🎟️admission/🔁️tempfail/🟦️.ts` is now the single home of the policy: `ADMISSION_BOUNDS_V1`, `onlyTempfailV1`, `tempfailPauseV1`, `retryWhenTempfailV1` (moved down from the caching `refused-unit`), `isArtifactCompilerTempfailV1`, `retryArtifactCompilerTempfailV1` (moved down from caching `recovery`), and new `cargoArtifactBuildFailureLinesV1(error)` which reads the reason lines from the refusal data (`key` + `values.value`/`value2`), language independent.
- `🟦️.ts`: `buildCargoArtifacts` (direct process-path callers, e.g. wasm renderer) now runs inside `retryArtifactCompilerTempfailV1` (control check + signal, bilingual progress line per retry). `withCargoArtifactPlanV1` itself is not wrapped.

Caching `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/`:
- `📦️artifacts/🏗️native-build/💽️recovery/🟦️.ts`: imports the shared retry/detection; `isArtifactCompilerFullV1` uses `cargoArtifactBuildFailureLinesV1`; `retryProducedArtifactV1` (produce only).
- `📦️artifacts/🏗️native-build/🟦️.ts`: `withRepositoryCargoArtifactPlanV1` retries produce runs (covers issuer/provider/release callers); the old layer in `buildRepositoryCargoArtifacts` removed.
- No doubled budget: caching calls the unwrapped process `withCargoArtifactPlanV1`; only direct `buildCargoArtifacts` callers get the process-level retry.
- `🦀️cargo/🗃️unit-cache/🔁️refused-unit/🟦️.ts`, `⏳️admit/🟦️.ts` and the refused-unit test import the moved names from the process module.

## Tests (bun 1.4.2, direct binary)
- New process test `🎟️admission/🧪️tests/🔁️tempfail/🟦️.ts`: 3 pass (data-based detection with real `refuseNativeBuildV1`, first attempt tempfail then success with 1 report and schema pause, compiler error and cancellation never rerun).
- Caching `🧪️tests/💽️recovery/🟦️.ts`: 7 pass (rows now build `RepoErrorV1`s; produce-vs-inspect case).
- `refused-unit` test 16 pass; process `diagnostics.test.ts` 4 pass; admit and process modules import cleanly.
- Not run: typecheck, cargo, the playground command. No test drives `buildCargoArtifacts` itself (needs a real Cargo).

## Open item (not mine)
`caching/.../🧪️tests/💽️recovery/structured.test.ts` + `structured.json` (dated 12:16 today) specify a different, typed-evidence design (`cargoArtifactTempfailEvidenceV1`, `cargoAdmissionTempfailEvidenceV1`, `CargoAdmissionTempfailEvidenceV1` schema, `runContainedArtifactAttemptV1`) that is not implemented anywhere; it fails on a missing export both before and after my change. I only repointed its two imports to the moved functions. Its expectations (retry decided by `cause` evidence, empty `values`) contradict data-based detection, so someone must pick one design.
