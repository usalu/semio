# 🧱️ Lane crates, 24 December 2026

## Before (16:15, `repo fleet status --section=health --json`, `tree-20261224T1200`)
- Status counts: 204 broken, 380 blocked, 249 ok. These are sums over the records of several workers.
- Distinct in the records younger than 24 h: 41 broken crates, 410 blocked crates, 394 of them behind a broken one below.
- Environment faults fail whole jobs (compiler partition unavailable, disk reclaim refusal, actor-typegen, jack graph catalog export): sent to lane native at 16:18.
- Capacity ledger and sampling are under `🏃️process`: lane native.

## Causes ranked by blocked dependents
"Only behind it" counts crates no other broken crate blocks: the top causes share their dependents, so all of them must be green to free most.

broken 41, blocked 410, blocked explained by a broken dependency 394

| broken crate | blocked dependents | only behind it | manifest |
|---|---|---|---|
| semio-os-vcs | 388 | 20 | 🧰️framework/🛍️products/💻️os/🔨️modules/🌿️vcs/📦️packages/🦀️rust/Cargo.toml |
| semio-os-store-sync-folder | 368 | 0 | 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/📥️lifted/🔄️sync/📦️packages/🦀️rust/Cargo.toml |
| semio-os-store-sync-native | 367 | 0 | 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/📦️packages/🦀️rust/Cargo.toml |
| semio-plugin-ownership | 289 | 0 | 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏛️ownership/🧱️owner/📦️packages/🦀️rust/Cargo.toml |
| semio-plugin-decl-natural-file-media | 288 | 0 | 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts/📦️packages/🦀️rust/Cargo.toml |
| semio-plugin-interaction | 288 | 0 | 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🕹️interaction/📦️packages/🦀️rust/Cargo.toml |
| semio-plugin-original-turn-output | 240 | 0 | 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🎟️context/🌉️call/📤️turn-output/📦️packages/🦀️rust/Cargo.toml |
| semio-plugin-publication-mounted | 234 | 0 | 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🤝️group/🪟️mounted/📦️packages/🦀️rust/Cargo.toml |
| semio-os-kernel-neural-engine | 132 | 0 | 🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/📦️packages/🦀️rust/Cargo.toml |
| semio-os-infinite-world-scene | 88 | 0 | 🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🧱️scene/📦️packages/🦀️rust/Cargo.toml |
| semio-os-infinite-world-model | 88 | 0 | 🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🗃️model/📦️packages/🦀️rust/Cargo.toml |
| semio-os-flow-host-core | 83 | 0 | 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🧱️flow-host-model/📦️packages/🦀️rust/Cargo.toml |
| semio-plugin-host-operation | 78 | 0 | 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🚪️io/🎛️operation/📦️packages/🦀️rust/Cargo.toml |
| semio-plugin-host-wake-driver | 78 | 0 | 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔔️wake/📃️policy/📦️packages/🦀️rust/Cargo.toml |
| semio-os-flow-drawing | 77 | 0 | 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/📦️packages/🦀️rust/Cargo.toml |
| semio-os-flow-host-session | 74 | 0 | 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🎞️session/📦️packages/🦀️rust/Cargo.toml |
| semio-renderer-wgpu-pending-raster | 51 | 0 | 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪣️pending-raster/📦️packages/🦀️rust/Cargo.toml |
| semio-renderer-wgpu-program-bridge | 40 | 0 | 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪢️program-bridge/📦️packages/🦀️rust/Cargo.toml |
| semio-os-mcp-schema | 20 | 0 | 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📐️schema-contract/📦️packages/🦀️rust/Cargo.toml |
| semio-plugin-host-poll-events | 9 | 0 | 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔁️poll/📥️events/📦️packages/🦀️rust/Cargo.toml |
| semio-os-mcp-guest-document-codec | 9 | 0 | 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🗂️guest-document-codec/📦️packages/🦀️rust/Cargo.toml |
| semio-s-artifact-writer-writer-inferences | 8 | 0 | ✏️s/🔌️plugins/✒️writer/🗿️artifacts/✒️writer/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/Cargo.toml |
| semio-plugin-tests-05-4 | 7 | 0 | 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥬️tests-05-4/📦️packages/🦀️rust/Cargo.toml |
| semio-framework-pixels-vp8l-huffman | 3 | 3 | 🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎼️huffman/📦️packages/🦀️rust/Cargo.toml |
| semio-os-space-testing-sqlite-native-caller | 3 | 0 | 🧰️framework/🛍️products/💻️os/🔨️modules/🪐️space/🧪️tests/🪶️sqlite/🫴️native-caller/📦️packages/🦀️rust/Cargo.toml |
| semio-framework-capacity-ledger | 0 | 0 | 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📦️packages/🦀️rust/Cargo.toml |
| semio-framework-capacity-sampling | 0 | 0 | 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/📦️packages/🦀️rust/Cargo.toml |
| semio-renderer-wgpu-dock-laws | 0 | 0 | 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛰️Dock/🧪️tests/🔬️laws/📦️packages/🦀️rust/Cargo.toml |
| semio-plugin-host-imports | 0 | 0 | 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/📥️imports/📦️packages/🦀️rust/Cargo.toml |
| semio-os-store-durable-group-tests | 0 | 0 | 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🥧️companion/📦️packages/🦀️rust/Cargo.toml |
| semio-os-flow-host-laws | 0 | 0 | 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/⚖️laws/📦️packages/🦀️rust/Cargo.toml |
| semio-plugin-describe | 0 | 0 | 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/📦️packages/🦀️rust/Cargo.toml |
| semio-plugin-job-ledger | 0 | 0 | 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧵️shard/💼️spawned-job-ledger/📦️packages/🦀️rust/Cargo.toml |
| semio-plugin-declared-capture-command-tests | 0 | 0 | 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/👷️jobs/🧪️tests/🎮️declared-capture-command/📦️packages/🦀️rust/Cargo.toml |
| semio-plugin-declared-capture-tests | 0 | 0 | 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/👷️jobs/🧪️tests/🧷️declared-capture/📦️packages/🦀️rust/Cargo.toml |
| semio-plugin-tests-07-2 | 0 | 0 | 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🪡️tests-07-2/📦️packages/🦀️rust/Cargo.toml |
| semio-plugin-tests-09 | 0 | 0 | 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫐️tests-09/📦️packages/🦀️rust/Cargo.toml |
| semio-plugin-tests-11 | 0 | 0 | 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍒️tests-11/📦️packages/🦀️rust/Cargo.toml |
| semio-plugin-tests-16 | 0 | 0 | 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥝️tests-16/📦️packages/🦀️rust/Cargo.toml |
| semio-s-fem-analyses | 0 | 0 | ✏️s/🔨️modules/🏗️fem/⚙️engine/🧮️analyses/📦️packages/🦀️rust/Cargo.toml |
| semio-s-fem-mesh | 0 | 0 | ✏️s/🔨️modules/🏗️fem/⚙️engine/🕸️mesh/📦️packages/🦀️rust/Cargo.toml |


## Progress
- 16:19 one hub check of the root-workspace broken crates started; three Sonnet agents repairing disjoint groups.
