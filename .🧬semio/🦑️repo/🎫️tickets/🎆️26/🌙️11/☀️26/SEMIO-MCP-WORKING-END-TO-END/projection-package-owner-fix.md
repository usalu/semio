# Projection package owner

The release compiler found `semio_plugin_original_job_ownership::projection` missing because the `semio-plugin-decl-projection` manifest selected a two-line shim for a module not exported by the original job ownership crate. The actual projection implementation already lives at `📸️projection/🦀️.rs`, with its four existing payload, producer, birth and mailbox modules and its actual Original ownership dependency. The manifest now selects that source directly and the invalid shim is removed. No ownership implementation or authority was substituted.

Python TOML parsing verified the package selects the existing actual source and its four module files exist; the pinned Rust compiler parsed that source. This does not typecheck or link the package; the native release retry must establish those facts. No Cargo build was started in this slice.
