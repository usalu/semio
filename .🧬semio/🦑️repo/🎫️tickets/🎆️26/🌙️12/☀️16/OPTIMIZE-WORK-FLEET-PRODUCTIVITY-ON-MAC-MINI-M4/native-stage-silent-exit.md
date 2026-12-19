# Native stage silent exit (g1-m16, m06, m01, m21)

## Causes
- `ready-log-<stage>.txt` is a live mirror of the running attempt; every write ends with the disk-facts footer, so a log that stops at `[capacity] waiting ...` is an in-flight snapshot, not an ended stage. The real end (`ready-log-native-failed.txt`) is a separate file, and the stage log never received a reason line. Fixed: `readyFailureReasonLineV1` is appended to the stage log on every failure.
- m16 failures: cargo workspace read a path of a half-replicated tree (`domain-plans/.../Cargo.toml` missing), i.e. source in flux; the 2048 MB wait (25% of default, 16 GB host, floor 3276 + light lane 1024 + compression charge 1228) is satisfiable and only waits, it is not the exit cause.
- m06: `Original underlying placeholder directory required` (strict identity compare of the partition placeholder). TS side relaxed concurrently (`nativeDirectoryHoldsPlaceholderV1`); Rust grow pass now uses the same rule.
- m21: `package.json engines.node` differed from the bootstrap Node pin (24.15.0 vs 24.22.3) on a stale replica; both are 24.22.3 in the checkout now.
- Coordinator: `cargoPlanInWorkerV1` import was missing (fixed elsewhere).

## Tests
- failure-log, ready tests, mirror: 76 pass (bun); grow Rust: 11 pass.
