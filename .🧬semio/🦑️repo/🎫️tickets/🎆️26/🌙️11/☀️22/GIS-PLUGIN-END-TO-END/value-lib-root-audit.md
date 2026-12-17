# Value Library Root Audit

Scanned 99 manifests and 99 authored library paths for unindented top-level parent-scope imports or visibility. This textual check does not establish Rust syntax scope or inspect implicit library paths.

- Manifest `🧰️framework/🔨️modules/🌱️value/🛬️decode/♻️retirement/📦️packages/🦀️rust/Cargo.toml`; target `🧰️framework/🔨️modules/🌱️value/🛬️decode/♻️retirement/🦀️.rs:2`: `use super::{NativeDecodeControl,NativeDecodeProgress,allocation};`
- Manifest `🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/⚙️engine/🌱️dynamic/📦️packages/🦀️rust/Cargo.toml`; target `🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/⚙️engine/🌱️dynamic/🦀️.rs:4`: `use super::*;`

No read or parse errors.

Manual scope review: the dynamic clone match is inside the `dynamic_cursor_engine` macro body, so it is not an unscoped crate-root import. The retirement match is the already assigned issue. No other clear candidates were found.
