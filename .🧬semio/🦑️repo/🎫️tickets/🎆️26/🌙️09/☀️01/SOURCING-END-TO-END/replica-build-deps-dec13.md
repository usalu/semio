# Replica native build script dependencies

The installer run 20261212T230704978Z-23795-nh05kz failed in two crates. In addition to the two lane-growth E0425 errors handled separately, the replica-native build script imports the shared attest code: its hash import at line 5 and serde_json at line 32 produced one E0432 and two E0433 diagnostics. Cargo compiles build scripts with build-dependencies, not the package's ordinary dependencies.

Added the exact existing semio-framework-hash path and serde_json workspace dependency under build-dependencies. Root Cargo.lock already has those unique package identities in replica-native's dependency row, so no lock change is needed. The ticket Python tomllib test failed before and passed after; an independent @iarna/toml parse confirmed the same identities and lock edges. Scoped repo limits passed. No installer or Rust compilation was run, so a compiler verdict remains pending.
