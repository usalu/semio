# framework/surface/rs: tempfail was not rerun

## Cause
`framework/surface/rs` already goes through `buildAdmittedWasmWebV1`, which wraps the build in `retryArtifactCompilerTempfailV1`. The rerun never fired because `runWasmBuildCommandV1` (`🧰️framework/🔨️modules/🏃️process/📦️artifacts/🕸️wasm-build/🟦️.ts`) threw a plain `Error` whose `cause` was the tempfail evidence. `isArtifactCompilerTempfailV1` accepts evidence only on an `AdmissionTempfailErrorV1` or a `RepoErrorV1` with code `failed` and a tempfail key, so the plain `Error` was treated as an ordinary failure and the stage failed with `framework/surface/rs failed (1)`. The log shows no "running the build again" line for this stage.

## Fix
`runWasmBuildCommandV1` now throws `new AdmissionTempfailErrorV1(error.message)` when `TempfailFactsV1.only` holds (the `[admission-tempfail]` tag in the output is the signal). The existing rerun policy (`retryArtifactCompilerTempfailV1`, pauses, stall budget `tempfailStalledRuns`) is reused with no duplication; every wasm build caller gets it (surface, editor, actor, flow, host, NodeGraph).

## Tests
`🧰️framework/🔨️modules/🏃️process/📦️artifacts/🕸️wasm-build/🧪️tests/🔁️tempfail/🟦️.ts` now asserts `isArtifactCompilerTempfailV1(failure)` is true for a tempfail-only run and false when a compile error is beside it. Both pass with `repo test-file ... --language=en`.

The running Layout dev server was not touched; restart the stage to pick up the fix.
