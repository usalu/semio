# Compiler broker tempfail killed a 90 minute release build

## Root cause
The retry for `[admission-tempfail]` already existed (`retryArtifactCompilerTempfailV1`, wired in `buildRepositoryCargoArtifacts`, backoff 5 s doubling to 30 s, budget `queueMilliseconds` = 45 min, progress report in both languages, cancellation via `check`/`signal`). It never fired in production.

`isArtifactCompilerTempfailV1` and `isArtifactCompilerFullV1` recognized the failure by `error.message.startsWith("Cargo artifact build failed:")`. The error thrown at `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🟦️.ts` (`refuseNativeBuildV1("failed","native-build.cargo-artifact-build",{value,owner,value2})`) is a `RepoErrorV1`, whose `message` is a machine line (`failed native-build.native-build.cargo-artifact-build {json}`), never English prose. The prefix test was always false, so the first tempfail (and the disk-full retry too) rethrew. The tests passed because their fixtures used `Error("Cargo artifact build failed: ...")`, a shape production never creates.

## Fix
`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/💽️recovery/🟦️.ts`: new `ARTIFACT_BUILD_FAILED_KEY_V1` and `artifactCompilerReasonV1(error)` recognize the refusal structurally (`isRepoErrorV1`, key, `values.value==="failed"`) and return `values.value2` (the failure reason lines). `isArtifactCompilerFullV1`, `isArtifactCompilerTempfailV1` and the retry lines use it. A cancelled build (`value==="cancelled"`) is never retried.

## Tests
`.../🧪️tests/💽️recovery/🟦️.ts` and `🔣️.json`: fixtures now build the real `RepoErrorV1` (new `build` field, `message` is the reason only; plain `Error` rows stay for non-build errors; new row: cancelled build with tempfail text is not retried). New test uses the real `refuseNativeBuildV1` refusal, asserts its message is not prose, and that tempfail twice then success returns the build. Existing tests cover N tempfails with growing pauses then success, cancellation during the pause (pause ends, cancellation rethrown, no further run) and during the run, exhausted budget, real error after tempfail.
`repo test-file` on the file: 7 pass, 0 fail. No Rust change, no cargo test needed.

## Notes
- The budget (`queueMilliseconds`, 45 min) is measured from the start of the first run, so a first run that itself took longer than 45 min would not be retried; left as designed by the schema.
- The lockfile warning: the path dependency exists. `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/📦️packages/🦀️rust/Cargo.toml:98` points at `🎓️teaching/🛂️proctor/🔨️modules/🧠️domain/📦️packages/🦀️rust` and the relative path (12 levels up) resolves to the existing directory with a `Cargo.toml`. The warning therefore comes from the offline lock settle not seeing that directory in its source snapshot (outside the plugin's declared source roots), not from a dangling path. Not fixed; needs the snapshot/lock-settle root declaration looked at.
