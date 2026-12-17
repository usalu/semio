# Cargo Workspace Directory Reconciliation

Replica restored eight workspace members whose image-related crate directories are absent, seven CLI path dependencies to those deleted crates, and stale lock entries. Removed those exact members, dependencies and lock packages/references while retaining CLI replica-boundary and js-regex and adding them to its lock dependency list. The native Cargo session still has no reference to the deleted image-shards crate.

Bun TOML parse and member existence invariant run `20261216T074926999Z-83778-irfyh8` passed: all 960 workspace member manifests exist, the lock contains 2,082 packages, and both retained CLI direct dependencies are present. No installer was started.

Reconciled the lock after the later CLI `cargo-out-of-space` admission failure: inserted the exact normalized package entry from capture `055b403ca558`, added the CLI dependency alongside boundary and js-regex, and removed the eight restored image package blocks and obsolete references. Light Bun TOML validation `20261216T090854958Z-89768-wd6z91` passed with 2,083 packages and the expected out-of-space dependency triple.
