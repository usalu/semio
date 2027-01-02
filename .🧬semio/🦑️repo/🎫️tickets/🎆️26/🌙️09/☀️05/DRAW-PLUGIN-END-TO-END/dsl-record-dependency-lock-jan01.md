# DSL record encoder dependency ownership correction

The initial scan incorrectly treated the DSL record facade manifest as the compiler owner of `🛫️encode/🦀️.rs`. The actual owner is `🧬️schema/📐️model/🦀️.rs:17–18`, which loads that file as `native_encoding`. Its model Cargo.toml already declares `semio-framework-dsl-record-ownership`, `semio-framework-value-paged-text`, `semio-framework-value-persistent`, and `semio-framework-pack-json` at lines 24, 29, 30 and 35. A scan of the DSL schema Rust sources found no second direct owner of this encode module. The absence of those edges from the facade Cargo.lock row is therefore not evidence of a defect.

All explicit out-of-line path targets inside the encoder exist except the independently owned `🌿️canonical-pack.rs` reported by the failed release. A path-only graph scan found no dependency cycle from any of the four providers back to the facade.

The mistaken facade dependency entries were confined to an isolated ticket stage. `repo stage lock` run `20270101T175442092Z-56234-djih0b` was cancelled while waiting on its first governed workspace reservation; no live manifest or lock was changed or landed. The subsequent facade-lock scan was also cancelled. No compile or build was run.
