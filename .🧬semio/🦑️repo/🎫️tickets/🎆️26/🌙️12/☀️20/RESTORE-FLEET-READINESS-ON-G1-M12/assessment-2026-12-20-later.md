# Later G1 M12 Assessment

- `repo fleet hostname apply` now reports the local hostname already set to `semio-g1-m12`.
- The replica is running with synchronization enabled and the store reachable. At this observation it reported 830 incoming events, 290 overwritten files retained in `.cache/f/lost`, and 25.9 GiB free. This does not establish convergence or recovery of every local edit.
- The conflict ledger still reports the historical retirement Cargo.toml content `c3802eff1b1e61403fbd6b5d057153e11ef6d2284a036f7f0bb2e8ac3cfb976b` unavailable. Its `baseSha256` equals the loser hash; this alone does not establish whether the same bytes exist elsewhere. No conflicts were acknowledged or restored.
- The readiness loop is running but in repo-mcp backoff. Its latest reported error is missing export `readCargoArtifactAuthoredPlanV1` in a `semio-source:` native-build module. Current live source declares the export and the TypeScript package re-exports it, so a stale or inconsistent captured source is possible but unproven.
- The earlier busy-promotion failure was not observed as the current blocker. The old promotion process and old memory-queue observation cannot be used to establish its present state or resolution.
- A targeted `repo typecheck --local` was started for the TypeScript native-build package and was still capturing a consistent source snapshot at the last observation. Blocker `g1-m12-1026` records the readiness failure.
