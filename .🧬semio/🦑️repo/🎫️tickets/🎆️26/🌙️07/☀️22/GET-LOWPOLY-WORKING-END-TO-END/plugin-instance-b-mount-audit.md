# Plugin instance b mount audit

Read-only path-existence audit of authoritative sealed root `/Users/ueli/.l/3f08/c/86dccca90db7` and current live `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance`. The sealed tree has 204 Rust files; live has 206.

The only missing literal `#[path]` target in the sealed tree is `🖼️render/📥️staging/🪟️projections/📌️scoped/🦀️.rs`, declared by the projections source at line 17. The source exists live. There are no other missing explicit path targets in either tree and no unresolved ordinary `mod name;` candidates under the checked tree. Runs: `20261229T202537987Z-77339-o00pdk` and `20261229T202548465Z-77802-tg417o`.

The sealed projections source also has a test-only missing literal include `🧪️tests/📌️scoped.csv` at line 43. It exists live. No other literal `include!`, `include_str!`, or `include_bytes!` target was missing in either tree. Run: `20261229T202602298Z-78332-sr220x`.

The live scoped guard takes `ArtifactFixedQueue<UiDirtyScope>` and acknowledges a pending panel refresh only after an existing scope covers the panel body or a new partial scope is admitted. The newer snapshot `/Users/ueli/.l/3f08/c/df021b6ea95b` also contains the scoped source. These checks do not compile the crate or prove dynamically constructed mounts, conditional Rust resolution, or type correctness.
