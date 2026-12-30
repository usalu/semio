# Framework and Hub Rust path preflight

A 256 MB admitted scan of non-test directories checked literal `.rs` path attributes in Framework modules (3,211 files, 3,628 attributes), OS modules (3,785 files, 4,116 attributes), and Hub (664 files, 388 attributes). The direct unconditional targets absent at recheck were:

- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚙️engine/table-reveal.rs`, declared and exported by its parent `🦀️.rs:56–58`. It can block the WGPU renderer, but its reach in the selected Norms model Cargo graph is not established.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👷️job/📨️emission/🏛️host/🧩️structured/🦀️.rs`, declared by the host and responsible for the actual sealed-cut failure. Startup owns recovery.
- `🌎️hub/🧩️compositions/🌊️flow/🤖️generated/📇️registry/🦀️.rs`, declared by Flow composition `🦀️.rs:4`. This is a generated Flow-specific target; selected Norms reach and any supported generation prerequisite were not established.

The other candidates were verified as present relative to their enclosing inline modules with directory `#[path]` attributes (OS VCS and Flow). The scanner does not interpret arbitrary Rust syntax or cfgs, escaped literals, generated sources or implicit module declarations; it is not a compiler closure proof. No source was changed and no Cargo command was run.


## Retained renderer reach of WGPU engine

The existing renderer release build receipt selects `semio-framework-surface-component` and `semio-framework-editor-component` at `wasm32-unknown-unknown`; the managed notices probe identifies `semio-os-node-graph-component` for the same target. A read-only breadth-first traversal of every dependency recorded by the current Framework and root Cargo.lock files, without excluding target-specific or optional edges, visited 512, 477 and 1,083 package names respectively. None reaches `semio-ui-wgpu-engine`, the crate that unconditionally declares `table-reveal.rs`. Thus the recorded lock graph gives a conservative negative for all three renderer roots. The traversal merges same-name versions and deliberately over-approximates recorded lock dependencies. It cannot prove the current exact target closure if a lock is stale relative to manifests, nor establish future graph changes; no new Cargo metadata or build was run. The previous managed notice probe resolved selected metadata on an earlier held cut, not the current cut.


## Exact held-cut renderer unit graphs

On held cut `3b2779f51b9b`, the authorized locked/offline release unit-graph query for `semio-os-node-graph-component`, `wasm32-unknown-unknown`, succeeded with 823 units. It includes no `semio-ui-wgpu-engine`, job-emission/host, or Flow package. The generated JSON is `🗑️generated/norms-production/renderer-unit-graph-nodegraph-3b2779.json`. This checks Cargo unit membership, not all source paths of included units.

The sequential Framework query for Surface, Editor and canvas-font roots failed before graph generation with Cargo exit 101: the held cut lacks workspace member `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🧪️tests/🥣️companion/📦️packages/🦀️rust/Cargo.toml`. Consequently the exact Framework unit graph remains unproven; the conservative lock traversal above remains the only evidence for it. No lock or source was modified and no compiler was run.


## Retained inventory comparison

A bounded `.snapshot.rows` comparison from native-emitter-passed 298e3db96fb2 to failed 098a7aa8b7ac found no removed Rust files under Hub, OS plugin, Framework job or Framework modules. Five Hub/plugin/job Rust files changed, including the already investigated instance staging and table owners; none was emptied. Among Framework non-test Rust files, 15 changed and none over 500 bytes shrank below one third. This conservative path/hash/size screen does not prove semantic equivalence, selected target reach, or cover every OS/stdio owner. No additional defensible missing owner was identified in this scope.
