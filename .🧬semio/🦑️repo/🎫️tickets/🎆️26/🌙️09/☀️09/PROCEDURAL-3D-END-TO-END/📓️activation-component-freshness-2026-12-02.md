# Activation Component Freshness — 2026-12-02

Bounded read-only inspection of shared prototype module staging. Each of Flow, BRep, Math and procedural has its directory, matching descriptor plugin ID, bridge, artifact marker, component receipt and source list; each receipt binds the list's source digest. For each, the live SHA-256 of at least two listed source files differs from its recorded value, so `readComponentSourceVerdictV1` necessarily returns `stale` at this observation (assuming the remaining receipt/list parse passes). The scan stopped after two differences per package and did not hash core Wasm or enumerate every source. This is a non-atomic shared-tree observation.

| Package | Decisive changed source examples |
| --- | --- |
| Flow | `✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/✏️editing/🪟️details/🌲️detail-tree-and-window/🦀️.rs`, sibling `🧱️xml-tree/🦀️.rs` |
| BRep | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/Cargo.lock`, stdio `✏️editing/🌳️artifact-tree/🦀️.rs` |
| Math | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🧮️math/Cargo.lock`, `🧰️framework/📦️packages/🦀️rust/🦀️.rs` |
| Procedural | generation2d `🌉️apply/🦀️.rs` and its editor artifact panel source |

`preparedComponentVerdict` defaults `SEMIO_DEV_STALE_COMPONENT_POLICY` to `refuse`; it classifies these as stale rather than prepared. `healthyPreparedComponents` refuses the host procedural component and excludes other stale components. Full current-source activation therefore needs matching fresh publications of all four; `serve` is an explicit stale override and supplies no current-source evidence. Re-evaluate after builds because other agents may change the tree or staging.
