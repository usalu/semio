# Compiler admission tempfail retry (2026-12-14)

## Root cause
- `[admission-tempfail]` is produced by the compiler wrapper of the build scheduler (`🎟️admission/🦀️.rs`, `EX_TEMPFAIL` 75 after `bounds.tempfailMilliseconds`). Cargo then ends and `diagnostics.failureReason` carries the single tempfail line.
- `native-build` `🟦️.ts:1496` throws it as `refuseNativeBuildV1("failed","native-build.cargo-artifact-build",{value,owner,value2:"\n"+reason})`, a `RepoErrorV1` whose `message` is the machine line `failed native-build.native-build.cargo-artifact-build {json}`.
- The retry existed (`retryArtifactCompilerTempfailV1` in caching `💽️recovery`, wrapped around `buildRepositoryCargoArtifacts`) but recognized the failure by `message.startsWith("Cargo artifact build failed:")`. That prose message no longer exists, so the predicate never matched: the tempfail became final. The disk-full retry (`isArtifactCompilerFullV1`) had the same dead prefix check.
- `buildCargoArtifacts` (framework, used by the wasm renderer compile) and the plan callers with purpose `produce` (frozen repo release, cargo acquisition issuer) had no retry at all.

## Fix: one shared mechanism in the framework admission
`🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔁️tempfail/🟦️.ts` now owns it all (the repo product imports it, never the other way round):
- moved here from the repo `refused-unit`: `ADMISSION_BOUNDS_V1`, `onlyTempfailV1`, `tempfailPauseV1`, `retryWhenTempfailV1`.
- new `cargoArtifactBuildFailureLinesV1`: reads the reason lines from the data (`values.value2`) of a failed (not cancelled) `cargo-artifact-build` refusal.
- `isArtifactCompilerTempfailV1`: true only when every Cargo build failure found (also inside `AggregateError` children and cause chains, depth 4) failed solely on tempfail lines; a real compile error, another exit status, a cancelled build or plain text never counts.
- `retryArtifactCompilerTempfailV1`: bounded by `queueMilliseconds` with doubling pauses (5 s up to 30 s), a bilingual progress line per rerun, cancellable through `ports.check` and `ports.signal` (also ends the pause), reruns the whole production so Cargo keeps its finished units.

Callers now using it: `buildCargoArtifacts` (framework: wasm renderer), `buildRepositoryCargoArtifacts` (emitter prerequisite, native transpile, fonts, repo MCP, dashboard, ...), frozen repo release compile, cargo acquisition issuer produce. Left alone on purpose: the generic `withRepositoryCargoArtifactPlanV1` provider hook (`withArtifactPlan`), whose body is arbitrary caller code and whose produce callers are listed above.

## Files changed
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔁️tempfail/🟦️.ts` (shared mechanism)
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🟦️.ts` (`buildCargoArtifacts` retries)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/💽️recovery/🟦️.ts` (disk-full predicate on the structured failure; tempfail code removed)
- `.../⚡️caching/📦️artifacts/🏗️native-build/🟦️.ts` (imports the shared retry)
- `.../⚡️caching/🦀️cargo/🗃️unit-cache/🔁️refused-unit/🟦️.ts`, `.../⏳️admit/🟦️.ts` (import moved names from the admission)
- `.../💻️client/🔌️mcp/🔨️build/📦️release/🟦️.ts`, `.../📚️library/🏃️process/🦀️cargo/📦️acquisition/🎟️issuer/🟦️.ts` (produce wrapped)
- Tests: `🎟️admission/🧪️tests/🔁️tempfail/🟦️.ts` (rewritten around the JSON fixture) and new `🎟️admission/🧪️tests/🔁️tempfail/🔣️.json` (11 language-agnostic cases); caching `🧪️tests/💽️recovery/🟦️.ts` and `🔣️.json` (disk-full only, real refusal shape); `🧪️tests/🔁️refused-unit/🟦️.ts` (imports).
- Deleted: caching `🧪️tests/💽️recovery/structured.test.ts` and `structured.json`. They tested a typed-evidence design (`cargoArtifactTempfailEvidenceV1`, `runContainedArtifactAttemptV1`, a `CargoAdmissionTempfailEvidenceV1` schema) of which no implementation exists anywhere; they could only fail. If that design is still wanted, it must be rebuilt on top of this mechanism.

## Test results
- `repo test-file` admission tempfail test: 6 pass, 0 fail.
- `repo test-file` caching recovery test: 2 pass, 0 fail; refused-unit test: 16 pass, 0 fail.
- `repo typecheck` of the 8 changed sources did NOT complete: the run ended cancelled (exit 130, a crash in the routing process terminate path). Not verified; the changed files were only exercised by the passing bun tests above.
- No cargo build was run; the sourcing launch must be restarted to pick the fix up.

## Open
- A live sourcing run was not repeated (memory).
