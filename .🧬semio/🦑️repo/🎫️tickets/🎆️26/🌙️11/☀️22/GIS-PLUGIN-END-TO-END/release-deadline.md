# Release Hub build killed after 4 h despite progress

## Root cause
- `repo ./📜️script.ts dev hub ...` reaches `buildRepositoryCargoArtifacts` (`⚡️caching/📦️artifacts/🏗️native-build/🟦️.ts`), which enters `withRepositoryCompilerStoreV1(..., producer=true, "production")`.
- `withRepositoryCargoToolchainV1` (`💾️storage/🔒️enforcement/🏗️compiler/🟦️.ts`) created the production loan with `repositoryCompilerDeadlinePolicyV1("production", authority.child.maximumElapsedMilliseconds, ...)`: class `native-child`, 0 units, maximum = the caller grant `child.maximumElapsedMilliseconds` = 14400000 (4 h) from `📋️native-orchestration/🔣️policy.json`.
- `ProgressDeadlinePolicy` maxima are nonrenewable, so progress only renewed the 1 h idle window; the loan died at exactly 4 h (log: cargo phase 14451 s) with `ResourceLoanDeadlineExhausted` at the `root-end` frame, then SIGKILL of Cargo.
- Not env budgets (defaults 0), not native-build `:388` (`budgetMs` is 0 there), not `nativeCommandPolicyV1`.

## Fix
- `⏱️budget/🟦️.ts`: new `progressDeadlineCeilingPolicyV1(kind)` (class idle window inside the schema ceiling, 24 h); re-exported from the typescript package.
- `🏗️compiler/⏱️deadline/🟦️.ts`: `repositoryCompilerDeadlinePolicyV1` takes the build mode; release production uses `native-release` at the ceiling instead of the 4 h grant. Preparation and prototype are unchanged.
- `🏗️compiler/🟦️.ts`: passes `authority.original.buildMode`.
- `🏗️native-build/🟦️.ts` (`produce`): in release mode the Cargo execution runs under a renewable `native-release` child loan sized from the real planned unit count (`planning.units.length`), bounded by the ceiling and the 1 h idle window. Idle detection is unchanged and strict.

## Tests
- `🏗️compiler/⏱️deadline/🧪️tests/🚀️release.test.ts` (new, failed first with `maximum duration of 240 min`): a 2150-unit release build with progress every 30 min is alive past 4 h and ends only at 24 h; an idle one expires with reason `idle` after the 1 h window.
- `🧪️tests/🔣️.json` and schema gain `mode` plus release rows (production release maximum 24 h, preparation release stays 6 h).
- Passing: deadline tests (4), budget tests (with `SEMIO_TEST_ARTIFACT_DIR`), invocation progress tests (7 alone; one real-time idle test flakes when run together with the budget file). Native-build capture tests fail here for environmental reasons (256-char path envelope, no rustup default); no cargo build was run.
- Sealed tooling promoted with `SEMIO_REPO_SEAL=promote repo capacity status --lang=en`.
