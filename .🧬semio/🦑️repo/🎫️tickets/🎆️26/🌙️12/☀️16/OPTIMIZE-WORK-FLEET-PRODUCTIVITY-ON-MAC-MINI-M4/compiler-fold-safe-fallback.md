# Rust Compiler Partition Fold-Safe Fallback (2026-12-17)

## Problem
On default case-insensitive APFS hosts `withRepositoryCompilerStoreOwnedV1` refused the Rust partition with "Case-sensitive host filesystem required for a directory partition" (`repo run repo-mcp:install`, readiness stage `native`), because only case mode `sensitive` was accepted and the case-sensitive Darwin substrate was never born.

## Change
- Schema (`🍎️substrate/🧬️schema/🔣️.json`, Protocol): `acceptedCaseModes` = `sensitive`, `fold-safe`; `caseMode` stays the preferred mode; `foldSafeNotice` carries the EN and DE notice.
- `🍎️substrate/🟦️.ts`: `admitDarwinRustCompilerCaseModeV1(caseMode, notify?)` refuses undeclared modes with the directory protocol refusal, announces the bilingual notice once per process for a non-preferred mode, and returns the admitted mode.
- `🏗️compiler/🟦️.ts`: the partition keeps the backend check; the observed mode goes through the admission. Only the preferred `sensitive` mode on Darwin still requires `requireDarwinRustCompilerSubstrateV1` (preferred path unchanged whenever it exists); `fold-safe` skips it. The admitted mode is passed to `repositoryCompilerReservationV1` and recorded as `caseMode` in the compiler charge receipt (`compiler-<mode>.json`, schema `🧬️schema/🔣️.json`, optional enum `sensitive|fold-safe`).
- `🏗️compiler/📥️preflight.ts`: the pre-toolchain check uses the same admission (it refused fold-safe before).
- Tests: `🍎️substrate/🧪️tests/🪞️case-modes.{json,py,test.ts}` (vectors, Python oracle, bun test).

## Alias analysis
- The anchor declares `caseFold: insensitive` only when the host could not make the partition case sensitive (`allocateNativeDirectoryV1`); `nativeDirectoryCaseModeV1` reads it, so `fold-safe` is a recorded property of the partition, not a guess.
- Cargo/rustc output names under `CARGO_TARGET_DIR`/`CARGO_BUILD_BUILD_DIR`: package and crate names are lowercase-normalised or hash-suffixed (`deps/<crate>-<hash>`, fingerprint directories, `.d`/`.rlib`/`.rmeta` with metadata hash), and crates.io package names are unique case-insensitively. Aliasing by case alone needs two workspace members whose names differ only by case, which Cargo already refuses on case-insensitive hosts that are Cargo's own primary platforms (macOS, Windows).
- Caveat: the fold guard (`nativeDirectoryFoldCollisionsV1`, `requireNativeDirectoryFoldFreeNamesV1`, `scanNativeDirectoryFoldCollisionsV1`) is a library; at this commit nothing in the write path calls it, so the guard is not enforced on compiler output. Collision freedom rests on the naming argument above. Follow-up: scan the target directory with `scanNativeDirectoryFoldCollisionsV1` after each compile on fold-safe partitions.

## Verification
See the ticket for the install outcome; unit tests: `🪞️case-modes.test.ts`, substrate `🟦️.test.ts`, `🔬️charge-order.test.ts` pass. `🔠️target-case` test targets a function that no longer exists (stale, not touched here); `📥️preflight.test.ts` fails on a missing `observeNativeDirectoryStateV1` export from the packages directory module (another agent's area).

## Withdrawn (2026-12-17, about 11:10)
The owner ticket (REPO-RUST-CONTROL-PLANE-END-TO-END, `compiler-target-case-custody.md`) deliberately refuses fold-safe directories for the Rust compiler partition: no fold guard covers compiler and build-script output names. They restored the strict check in `🏗️compiler/🟦️.ts`. The g1-server install then ran 28 min and failed at that check, while preflight still admitted fold-safe. The admission is now strict and consistent: `admitDarwinRustCompilerCaseModeV1` accepts only the declared `caseMode` (`sensitive`), so preflight refuses before any build. `acceptedCaseModes` and `foldSafeNotice` are removed, and the vectors and oracle are updated (1/1). The macOS install stays blocked on the owner's case-sensitive substrate; workers run degraded (`tools`/`cargo` withheld) meanwhile.
