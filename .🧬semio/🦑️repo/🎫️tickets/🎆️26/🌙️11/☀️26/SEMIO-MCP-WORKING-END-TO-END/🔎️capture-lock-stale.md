# Stale Cargo.lock in the planning capture

## Root cause
`native-build/🟦️.ts` (build retry, `pinWorkspaceLock`) runs `ensureCargoLockCurrentV1`, reads the live `Cargo.lock`, and copies it to a private `captures/lk-*/Cargo.lock` (`withCargoResolverLockV1`). Planning (`captureCargoCompilationPlanV1`) then runs `cargo metadata/build --locked --offline --config resolver.lockfile-path=<copy>` against the LIVE manifests.
With an owned lock the `locked()` wrapper skipped the refresh (`if(ownedLock||...)throw error`). Any manifest edit between the settle and the planning child (the live 50-machine worktree edits `Cargo.toml` constantly) made cargo report "cannot update the lock file ... --locked", which surfaced as a hard `cargo:planning-capture failed (101)` after a 34 min build. `recheckCargoResolverLockV1` only compares lock closure bytes, never manifests.
The lock was not captured from a different snapshot; it was settled before a later manifest edit.

## Fix
`🕸️units/📥️capture/🟦️.ts`: new `cargoOwnedLockStaleEditV1`; for an owned lock a stale failure is thrown as `concurrentEditV1("input", <live Cargo.lock>, ..., "build")`. The existing `retryOnConcurrentEditV1("build", ..., {converge:true})` in native-build re-runs `ensureCargoLockCurrentV1` (offline refresh, settles against current manifests) and copies a fresh lock. No network, no new retry machinery; persistent staleness still exhausts the bounded profile with the churn text.
The non-owned path (refresh with `force` then retry once) is unchanged.

## Tests
`🕸️units/📥️capture/🧪️tests/🟦️.ts` + `🔣️.json` (`ownedLockStale`): classification, unrelated failures stay hard, and the build retry re-runs after one stale attempt.
