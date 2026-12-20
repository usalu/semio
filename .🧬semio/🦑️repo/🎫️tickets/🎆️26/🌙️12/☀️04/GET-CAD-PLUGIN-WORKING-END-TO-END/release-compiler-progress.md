# Release Compiler Progress

The live native-build owner imported an absent `createReleaseCompilerProgressV1`; the named import failed (`20261220T104214313Z-88053-gfakk3`). The existing diagnostic filter also referenced a missing `compilerRecords` policy, discovered by the first behavior test. Restored the two declared output modes and Cargo evidence reasons, and added a bounded sink for the existing caller.

The sink is active only for `diagnostics` mode, where release source-cut builds suppress machine compiler records. It publishes only observed `compiler-artifact` records with a boolean `fresh` flag, counts records and reused records without inventing a total, and sends a single completion on the caller's successful completion path. Messages are localized in English and German; counters are bounded. The caller retains its existing admitted control, cancellation and publication handling.

The neutral fixture and independent SQLite oracle passed alongside the existing filter and bilingual diagnostics cases: 8 tests and 144 assertions (`20261220T104411317Z-90734-8j0oca`). The full native-build TypeScript module imports successfully (`20261220T104415927Z-90912-7qcq1t`). No native build or browser acceptance was run for this repair.
