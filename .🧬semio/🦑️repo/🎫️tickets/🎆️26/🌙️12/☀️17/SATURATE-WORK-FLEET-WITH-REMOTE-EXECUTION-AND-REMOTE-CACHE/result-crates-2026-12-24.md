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

## Final state, 25 December 04:40

**42 crates compiled, 4 still broken, 0 unproven.** `run N` is `🗑️generated/crates/check-root-N.log`. A crate counts as compiled from the latest run that has its own `Checking` line.

| crate | verdict |
|---|---|
| `semio-os-vcs` | compiled, run 8 |
| `semio-os-store-sync-folder` | compiled, run 8 |
| `semio-os-store-sync-native` | compiled, run 8 |
| `semio-plugin-ownership` | compiled, run 8 |
| `semio-plugin-decl-natural-file-media` | compiled, run 8 |
| `semio-plugin-interaction` | compiled, run 8 |
| `semio-plugin-original-turn-output` | compiled, run 8 |
| `semio-plugin-publication-mounted` | compiled, run 8 |
| `semio-os-kernel-neural-engine` | compiled, run 8 |
| `semio-os-infinite-world-scene` | compiled, run 8 |
| `semio-os-infinite-world-model` | compiled, run 8 |
| `semio-os-flow-host-core` | compiled, run 8 |
| `semio-plugin-host-operation` | compiled, run 8 |
| `semio-plugin-host-wake-driver` | compiled, run 8 |
| `semio-os-flow-drawing` | compiled, run 8 |
| `semio-os-flow-host-session` | compiled, run 8 |
| `semio-renderer-wgpu-pending-raster` | compiled, run 8 |
| `semio-renderer-wgpu-program-bridge` | **still broken**, run 8 |
| `semio-os-mcp-schema` | compiled, run 8 |
| `semio-plugin-host-poll-events` | compiled, run 8 |
| `semio-os-mcp-guest-document-codec` | compiled, run 8 |
| `semio-s-artifact-writer-writer-inferences` | compiled, `check-writer-1.log` |
| `semio-plugin-tests-05-4` | compiled, run 8 |
| `semio-framework-pixels-vp8l-huffman` | compiled, run 8 |
| `semio-os-space-testing-sqlite-native-caller` | compiled, run 8 |
| `semio-renderer-wgpu-dock-laws` | compiled, run 8 |
| `semio-plugin-host-imports` | compiled, run 8 |
| `semio-os-store-durable-group-tests` | compiled, run 8 |
| `semio-os-flow-host-laws` | compiled, run 8 |
| `semio-plugin-describe` | compiled, run 8 |
| `semio-plugin-job-ledger` | compiled, run 8 |
| `semio-plugin-declared-capture-command-tests` | compiled, run 8 |
| `semio-plugin-declared-capture-tests` | compiled, run 8 |
| `semio-plugin-tests-07-2` | compiled, run 8 |
| `semio-plugin-tests-09` | compiled, run 8 |
| `semio-plugin-tests-11` | compiled, run 8 |
| `semio-plugin-tests-16` | **still broken**, run 8 |
| `semio-s-fem-analyses` | **still broken**, `check-fem-1.log` |
| `semio-s-fem-mesh` | compiled, `check-fem-1.log` |
| `semio-plugin-host-shard` | compiled, run 8 |
| `semio-plugin-tests-02` | **still broken**, run 8 |
| `semio-plugin-plugin-program` | compiled, run 8 |
| `semio-plugin-instance-jobs` | compiled, run 8 |
| `semio-plugin-document-media` | compiled, run 8 |
| `semio-os-store-ephemeral` | compiled, run 8 |
| `semio-plugin-tool-run` | compiled, run 8 |

`semio-framework-capacity-ledger` and `-sampling` are lane native's.

## Handover

### Next check
Refresh the lock first; workers' manifest changes make it stale within minutes.

```bash
repo cargo --store=shared --configuration=prototype --language=en -- update --workspace
```

```bash
repo cargo --store=shared --configuration=prototype --language=en -- check --tests --keep-going -p semio-renderer-wgpu-program-bridge -p semio-plugin-tests-02 -p semio-plugin-tests-16
```

```bash
repo cargo --store=shared --configuration=prototype --language=en -- check --tests --keep-going --manifest-path ✏️s/Cargo.toml -p semio-s-fem-analyses
```

On a worker instead (passed for `wfc` on g1-m02 according to the coordinator; not tried from this lane):

```bash
repo fleet run --on=any --memory=2560 --seconds=3600 cargo check --language=en -- ✏️s
```

Add every "unproven" crate above with `-p` to the second command to settle it. zsh does not split an unquoted variable: pass the `-p` list literally or with `${=var}`.

### Open crates by blocked dependents (16:15 ranking)
| crate | dependents | what fails |
|---|---|---|
| `semio-renderer-wgpu-program-bridge` | 40 | `head_edit_id` on `HistoryPatch`, duplicate `transaction_turn`, missing field `operation`; probably the author's original arrived beside the `gateway-exchange` module restored here, then theirs wins |
| `semio-plugin-tests-02` | 0 | `ChildContentRoot` has private fields |
| `semio-plugin-tests-16` | 0 | one call with 5 of 6 arguments; `witness_pages` missing on `TypedOperationFixtureReceipt` (added here on 24 December, likely overwritten) |
| `semio-s-fem-analyses` | 0 | two calls in `🥓️static-solve-and-rejection-laws` (lines 105 and 150) pass one argument too few |

### Files the coordinator listed as unsent at 00:08
| file | answer at 04:13 |
|---|---|
| `fem/…/🧮️analyses/🧪️tests/🔺️quadratic-triangle/🦀️.rs` | sent (in the hub journal). Crate still fails elsewhere, see above |
| `fem/…/🕸️mesh/🧮️quality/🦀️.rs` | sent. `semio-s-fem-mesh` compiled |
| `fem/…/🕸️mesh/📦️packages/🦀️rust/Cargo.toml` | sent. `semio-s-fem-mesh` compiled |
| WFC `3d` and `grid3d` bridge `Cargo.lock` | not in the hub journal, and stale again (`cargo metadata --locked` exits 101): do not send as they are. Refresh with `update --workspace --manifest-path <bridge>/Cargo.toml`, then verify; not compiled |

`backbone-commits/🦀️.rs` and `energy … 📚️sources/🦀️.rs` were not edited by this lane.

### Not done
- No `REPAIR-*-TEST-BUILD` ticket was reopened or closed. This page is the evidence for closing those whose crate reads "compiled".
- Tests were compiled, not run.
- `lifecycle-batch.json` (ownership) and `projection-birth.json` (tests-16) were written here without a published original; an author's file should replace them.
- The other `vp8l` files (job tests, job decoder, entropy outputs, `subtract-green`) are still older than g1-m17's 16 December versions.

### Counts
Before (24 December 16:15): 41 distinct broken crates, 410 blocked. After: not measured by compile health; worker records made before 20:56 describe the old tree.
