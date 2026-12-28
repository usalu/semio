# Held Shooting component API audit

Read-only audit of held cut `/Users/ueli/.l/3f08/c/cc3a072b143e`, without Cargo or a build. No concrete compile failure was identified in the inspected boundary; this is not a compilation guarantee.

- `🌎️hub/🧩️compositions/🎥️shooting/🧩️component/🦀️.rs` invokes `plugin_exports!` with `semio_hub_shooting::plugin::plugin` and `ShootingApps`. The hub facade `🌎️hub/🧩️compositions/🎥️shooting/📦️packages/🦀️rust/🦀️.rs` exposes `pub mod plugin`; both named items are public in `🌎️hub/🧩️compositions/🎥️shooting/🦀️.rs`.
- `✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🕹️play-app/🦀️.rs:69,76,102` implements the snapshot reference, mutation reference, and document query hooks. Their signatures match the exact held `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs:8,10,12`; the plugin facade aliases `semio_os_kernel` as `protocol` at `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🦀️.rs:242`.
- The hook calls public `StoredReference::parse` and `line`, its `Bytes` variant and `ByteReference` fields, defined in `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🦀️.rs:20–29,54,73`. The separate `asset::interchange::snapshot_byte_references` target is public at `✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📦️asset/🚚️interchange/🦀️.rs:71`.

Evidence runs: `20261228T160154449Z-94653-3p8qwa`, `20261228T160220073Z-95618-pg2fq5`, `20261228T160249841Z-96974-hawi00`, `20261228T160304309Z-97923-i1sum2`.
