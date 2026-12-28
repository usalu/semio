# 🧾️ Peer content taken into the tree (23/24 Dec, replica sync off)

For the later sync: a file identical to the peer's version is adopted without a new event; a merge, or a file edited here afterwards, publishes as ours on top. None of it may be published twice as our own work.

## Replica agent: missing-parts sets

| how | path |
|---|---|
| merged or taken | `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🔌️ports/➡️directed/🕸️dag/🗃️model/🦀️.rs` |
| merged or taken | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🧩️retained-ui-engine/♿️accessibility-dispatch-and-focus/🦀️.rs` |
| merged or taken | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/🎬️shell-actions/🦀️.rs` |
| merged or taken | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🪝️window-actions/⚙️settings-and-dock-persistence/🦀️.rs` |
| merged or taken | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/📥️import/🦀️.rs` |
| new | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/🖌️live-stroke/🗺️regions/💄️styles/🟦️.ts` |
| merged or taken | `✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-table/🦀️.rs` |
| merged or taken | `✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📥️import-table-file/🦀️.rs` |
| merged or taken | `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📦️packages/🦀️rust/Cargo.toml` |
| merged or taken | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖌️canvas2d/🔷️shape-fills-and-render/🦀️.rs` |
| merged or taken | `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🧵️interaction/⚙️authority-core/🦀️.rs` |
| merged or taken | `✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/🚚️carrier/🦀️.rs` |
| new | `✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/🚚️carrier/🪆️nesting/🦀️.rs` |
| merged or taken | `✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/❓️add-question/📦️packages/🦀️rust/Cargo.toml` |
| merged or taken | `📋️build-owners.json` |
| new, g1-m17 | `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🧿️semio/🔖️v1/📑️document/🦀️.rs` |

Holding our edits too: Interpreter accessibility-dispatch, Shell shell-actions, Shell settings-and-dock-persistence, stdio gltf import, stdio registry carrier. Conflicting peer versions were not applied (prepared under `/Users/ueli/semio-draw-backup-2026-12-23/missing-parts/prepared-merge/`).

## g1-m15 IFC change, taken as theirs

- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧬️schema/📚️catalog/📦️packages/🦀️rust/Cargo.toml`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧬️schema/📚️catalog/data.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🧬️schema/📚️catalog/📦️packages/🦀️rust/Cargo.toml`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🧬️schema/📚️catalog/data.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/📚️catalog/📦️packages/🦀️rust/Cargo.toml`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/📚️catalog/data.rs`

Removed: 72 bridge files (list in `/Users/ueli/semio-draw-backup-2026-12-23/ifc-m15/plan.json`).

## Coordinator, from g1-m07

- `🧰️framework/🔨️modules/🗺️surface/🗺️tiled-map/✏️editing/🦀️.rs`
- `🧰️framework/🔨️modules/🗺️surface/🗺️tiled-map/🌐️wasm-session/🦀️.rs`
- `🧰️framework/🔨️modules/🗺️surface/🗺️tiled-map/🖱️interaction-and-labels/🦀️.rs`
- `🧰️framework/🔨️modules/🗺️surface/🗺️tiled-map/🏛️map-host/📷️camera-and-picking/🦀️.rs`
- `🧰️framework/🔨️modules/🖱️ui/🎬️scene/🧪️tests/🧫️fixtures/🎨️node-graph-marks/🔣️.json`
- `🧰️framework/🔨️modules/🗺️surface/🏔️terrain/🖌️brush/👁️preview/🧪️tests/🦀️.rs`
- `🧰️framework/🔨️modules/🗺️surface/🏔️terrain/🖌️brush/👁️preview/🦀️.rs`
- `🧰️framework/🔨️modules/🗺️surface/🏔️terrain/🖌️brush/👁️preview/🟦️.ts`

## Agent a1a6fa0ee0903358a, from g1-m07 (byte for byte, not edited afterwards)

Old versions: `🗃️backup-dec24/retained-tree/`.

| how | path |
|---|---|
| overwritten | `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🦀️.rs` |
| overwritten | `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🧩️components/🦀️.rs` |
| overwritten | `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🧲️cursors/🦀️.rs` |
| overwritten | `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🧵️interaction/⚙️authority-core/🦀️.rs` |
| new | `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🏔️terrain-overlay/🦀️.rs` |
| overwritten | `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🧪️tests/📜️journal-sequences/🏔️terrain-stroke.json` |
| overwritten | `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🧪️tests/📜️journal-sequences/🦀️.rs` |
| overwritten | `🧰️framework/🔨️modules/🗺️surface/🏔️terrain/🎯️pick/🦀️.rs` |
| overwritten | `🧰️framework/🔨️modules/🗺️surface/🏔️terrain/📏️measure/🦀️.rs` |
| overwritten | `🧰️framework/🔨️modules/🗺️surface/🏔️terrain/🧭️legend/🦀️.rs` |
| overwritten | `🧰️framework/🔨️modules/🗺️surface/🏔️terrain/🚦️load-status/🦀️.rs` |
| new | `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🔌️ports/➡️directed/🕸️dag/🗃️model/🎨️element-marks/🦀️.rs` |
| new | `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🔌️ports/➡️directed/🕸️dag/🗃️model/✍️drop-rows/🦀️.rs` |
| new | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🏷️marks/🦀️.rs` |
| new | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🏷️marks/🟦️.ts` |
| new | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🏷️marks/🧪️tests/🟦️.test.ts` |
| restored to our previous version, the g1-m07 one is no longer in the tree | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🦀️.rs` |
| overwritten from g1-server (two re-export lines), not edited afterwards; backup `🗃️backup-dec24/retained-tree/plugin-lib.rs` | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🦀️.rs` |

## Agent ade985947885aad60, from g1-server (image, jpg, dxf) and g1-m21 (drawing io, stored link, blob transfer)

Backups and hashes: `🗃️backup-dec24-merge/index.json`.

### New, not edited afterwards

- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🧿️semio/🔖️v1/🖊️drawing/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🚪️io/📥️import/🧪️tests/🌉️hub-conversions/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🧿️semio/🔖️v1/📽️presentation/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🧿️semio/🔖️v1/🕸️graph/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🧿️semio/🔖️v1/🖼️image/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🧿️semio/🔖️v1/📄️pages/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🧿️semio/🔖️v1/📑️document/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🧿️semio/🔖️v1/🖼️image/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🧿️semio/🔖️v1/📑️document/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🧿️semio/🔖️v1/📑️document/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🚪️io/📤️export/🧪️tests/🌉️hub-conversions/🦀️.rs`
- `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🔗️stored-link/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🫧️blob-transfer/🧪️tests/🧫️fixtures/🧱️byte-files/🔣️.json`

### Overwritten with the peer version, not edited afterwards

- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🫧️blob-transfer/🧪️tests/🟦️.ts`
- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🦀️.rs`
- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🦀️.rs`
- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🟦️.ts`
- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/📇️descriptor-parity.json`
- `✏️s/🔌️plugins/🖍️draw/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🚪️io/📤️export/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🚪️io/📥️import/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🚪️io/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🚪️io/🔡️huffman-and-bit-io/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖋️dxf/🏅️standards/🔖️r12/🪆️subsets/📰️header/🧬️schema/🔺️diff/📦️packages/🦀️rust/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖋️dxf/🏅️standards/🔖️r12/🪆️subsets/📰️header/🧬️schema/🧬️mutations/📦️packages/🦀️rust/🦀️.rs`

### Three-way merges (peer and our edits)

In the drawing schema the merge kept g1-m21's form over our `DRAWING_EXPORT_STDIO_KINDS`; the drawing export Cargo.toml has one dependency added by us.

- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🦀️.rs`
- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs`
- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🚪️io/📤️export/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🚪️io/📥️import/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🚪️io/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🚪️io/📤️export/📦️packages/🦀️rust/Cargo.toml`

### Lock files edited by us on top (path edges only)

- `✏️s/Cargo.lock`
- `🌎️hub/Cargo.lock`
- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/Cargo.lock`

Our own content also edited: `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📢️fault-notices/🦀️.rs`.

## Added later by the replica agent (absent files the layout io module mounts)

- `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🧿️semio/🔖️v1/📽️presentation/🦀️.rs` (new, g1-m17)
- `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🧿️semio/🔖️v1/🖊️drawing/🦀️.rs` (new, g1-m21)
- `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🧿️semio/🏗️draft/🦀️.rs` (new, g1-m17)
- `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🧿️semio/🔖️v1/🖼️image/🦀️.rs` (new, g1-m17)

## Agent a1a6fa0ee0903358a, stdio carrier from g1-m07 (not edited afterwards)

- `✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/🚚️carrier/🦀️.rs` (overwritten, replaces the replica agent's merge; backup `🗃️backup-dec24/retained-tree/stdio-carrier.rs`)
- `✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/🚚️carrier/🪆️nesting/🧪️tests/🦀️.rs` (new)

## Replica agent: stdio semio files (flow, value, graph), new, identical to the published peer version

- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🌊️flow/🚪️io/📤️export/🧪️tests/🌉️hub-conversions/🦀️.rs` (g1-m17)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🌊️flow/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🧿️semio/🔖️v1/🕸️graph/🦀️.rs` (g1-m21)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🌊️flow/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🧿️semio/🔖️v1/🕸️graph/🦀️.rs` (g1-m21)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔢️value/🚪️io/📤️export/🧮️tables/🦀️.rs` (g1-m21)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔢️value/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🌐️html/🔖️5/✳️any/🦀️.rs` (g1-m21)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔢️value/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🌐️html/🔖️5/✳️any/🧪️tests/🔬️unit/🦀️.rs` (g1-m21)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔢️value/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📕️xlsx/🔖️ecma-376/✳️any/🦀️.rs` (g1-m21)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔢️value/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📕️xlsx/🔖️ecma-376/✳️any/🧪️tests/🔬️unit/🦀️.rs` (g1-m21)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔢️value/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🌐️html/🔖️5/✳️any/🦀️.rs` (g1-m21)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔢️value/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🌐️html/🔖️5/✳️any/🧪️tests/🔬️unit/🦀️.rs` (g1-m21)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔢️value/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📑️tsv/🔖️iana/✳️any/🦀️.rs` (g1-m21)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔢️value/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📑️tsv/🔖️iana/✳️any/🧪️tests/🔬️unit/🦀️.rs` (g1-m21)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔢️value/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📕️xlsx/🔖️ecma-376/✳️any/🦀️.rs` (g1-m21)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔢️value/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📕️xlsx/🔖️ecma-376/✳️any/🧪️tests/🔬️unit/🦀️.rs` (g1-m21)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔢️value/🚪️io/📥️import/🧮️tables/🦀️.rs` (g1-m21)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🕸️graph/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🧾️json/🔖️rfc8259/🦀️.rs` (g1-m21)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🕸️graph/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🧿️semio/🔖️v1/📊️table/🦀️.rs` (g1-m21)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🕸️graph/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🧾️json/🔖️rfc8259/🦀️.rs` (g1-m21)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🕸️graph/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🧿️semio/🔖️v1/📊️table/🦀️.rs` (g1-m21)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🕸️graph/🚪️io/🧪️tests/🌉️hub-conversions/🦀️.rs` (g1-m17)

## Replica agent: taken from the peers (all five asked agree)

- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔺️mesh/🚪️io/📤️export/📦️packages/🦀️rust/Cargo.toml`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📑️document/🚪️io/📤️export/📦️packages/🦀️rust/Cargo.toml`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📽️presentation/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🎞️pptx/🔖️ecma-376/✳️any/🧪️tests/🔬️unit/🦀️.rs`

## Reconstruction by the coordinator: `withOrchestratorCapacityV1` (the author's version wins)

- File: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts`
- Written after the module's existing test (13/13), because the root `📜️script.ts` calls it and none of the 20 origins that answered defines it.
- The caller was published by g1-m02 on 23 Dec 15:07:55 (first put of the root script that contains it).
- When g1-m02 publishes its own definition, take that one and drop this reconstruction.

## 24 Dec (a1a6): place search of the map
- `TiledMapHost/🧪️tests/🧫️fixtures/🔎️place-search/🔣️.json` (a3982a99e4fc, 1509 B): absent here, published by g1-m16; created as an identical copy from the store blob.
- `TiledMapHost/🔎️place-search/🟦️.ts` (a66652e56157, 1790 B): absent here, published by g1-m16; created as an identical copy from the store blob.
