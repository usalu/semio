# Hub Lock Duplicate Repair

The Hub Cargo lockfile contained two byte-identical registrations of path package `semio-framework-pack-json-core` version `0.1.0`, causing Cargo to reject the lockfile. Removed one entire duplicate registration while preserving all other bytes. The JSON Rust package manifest depends on that package and the core manifest declares it; both remain unchanged.

The post-edit package census found 4,902 package records and no repeated (name, version, source) identity; exactly one JSON core record remains. The independent pre-edit TOML census identified this as the only duplicate identity. The post-edit SHA-256 was `22f93396cf48ebaf1bcfc44e366d2db8b416264cd5c726afac83f5edee05d1c4`.

`repo limits 🌎️hub/Cargo.lock --lang=en` exited successfully but reported zero files and manifests, so it does not validate Cargo resolution. A Cargo parse/fetch was not repeated because of the concurrent memory-constrained Sourcing run; the earlier locked fetch had failed on the duplicate.
