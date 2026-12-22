# Waiting run holds only lanes it can enter

Bug: a run waiting for `compiler-writer:headroom` renewed the hold of every held idle lane of its owner. Lanes carry an immutable `origin` (sha256 of the physical source root); every `repo dev playground` launch has a new snapshot root, so stale-origin lanes (3.5 + 1.8 GiB) could never be entered again but were renewed every 60 s.

Fix: `planWaitingRunHoldsV1` applies `sameOrigin` (the pool-acquire rule, `(lane.origin??"")===(run.origin??"")`); `holdLanesForWaitingRunV1` accepts `origin`.

Origin sources: component builds use `componentOriginIdentityV1(sourceRoot).digest` (driver-stages, `runRepositoryComponentDriverRootedV1`); plain `repo cargo` lanes (`withRepositoryCompilerStoreLaneV1`) pass no origin. The compiler store cannot infer the root (the declared caps root can differ from the captured snapshot), so `withRepositoryCompilerStoreV1` takes a trailing `laneSource` (physical source root), supplied by driver-stages at its component store call; `waitingRun()` derives the digest. No `laneSource` means origin-less run, holding only origin-less lanes.

Tests: waiting-run (3), restart-hold (8), capacity 🟦️.ts (15), declared-wait (16): all pass.
