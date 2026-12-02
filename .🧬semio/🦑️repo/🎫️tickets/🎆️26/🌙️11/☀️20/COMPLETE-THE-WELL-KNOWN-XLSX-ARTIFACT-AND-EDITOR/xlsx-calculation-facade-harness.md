# XLSX Calculation Facade Harness

The harness `xlsx-calculation-facade-harness.rs` includes the live production calculation module and supplies lightweight snapshot, defined-name and column vocabulary types. Fifteen assertions passed. They cover preservation of a cached MEDIAN across an unrelated edit, invalidation after a dependent edit, a named reference and a changed name binding, dependent invalidation, circular formulas, conservative handling of an opaque XLOOKUP, the dependency-depth bound and the incomplete marker.

The managed Rust query queued behind a full Cargo capacity request. The repository-pinned nightly compiled and ran the isolated harness directly. Its generated executable is in `🗑️generated`. XML serialization, mutation dispatch and browser integration use their own verification.
