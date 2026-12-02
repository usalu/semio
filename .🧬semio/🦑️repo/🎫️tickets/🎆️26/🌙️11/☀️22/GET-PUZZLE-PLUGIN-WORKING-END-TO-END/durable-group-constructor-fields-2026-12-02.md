# Durable-group constructor fields

The current `DurableOwnedThreeStoreCommitV1` no longer declares `validation_transition_settling` or `validation_error`. Both retained commit and retained recovery constructors still initialized them, producing four E0560 diagnostics in the warm WASIp2 attempt. Removed those four obsolete initializers; the recovery constructor still validates the decision and checks the supplied receipt before construction. A source scan confirms neither obsolete name remains in durable-group Rust files. No compiler was run in this lane; the coordinator's warm retry must verify the complete crate against its current dependency graph.

The resumed WASIp2 Cargo build compiled the corrected durable-group library as unit 21 and progressed into dependent plugin crates. The build was still running when recorded. Receipt `codex-wasip2-current-warm-durable-dec02.log`.
