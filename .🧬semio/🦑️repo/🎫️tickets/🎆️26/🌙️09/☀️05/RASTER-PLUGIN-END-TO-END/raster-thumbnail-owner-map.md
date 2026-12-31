# Raster image-owner preview impact map

The following pre-change list is a literal-symbol inventory of non-test Raster Rust sources, not proof that every semantic producer uses one spelling. The typed image is stored in the only `ArtifactChild.local_owner` Any slot, and every listed exact downcast would fail if replaced by an aggregate without coordinated edits. Clipboard also uses a direct Any downcast. PSD import is concurrently owned by another worker and is listed only for coverage.

## Owner reads and installs

- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🖼️asset-publication/🦀️.rs:66`: `local_owner::<SemioImageSnapshot>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🖼️asset-publication/🦀️.rs:69`: `with_local_owner(`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🔲️pixel-publication/🦀️.rs:86`: `local_owner::<SemioImageSnapshot>, with_local_owner(`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🔲️pixel-publication/🦀️.rs:157`: `with_local_owner(`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🔲️pixel-publication/🧱️region-inverse/🦀️.rs:33`: `local_owner::<SemioImageSnapshot>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🔲️pixel-publication/🧱️region-inverse/🦀️.rs:46`: `local_owner::<SemioImageSnapshot>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🔲️pixel-source/🦀️.rs:62`: `local_owner::<SemioImageSnapshot>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🔲️pixel-compute/🦀️.rs:396`: `local_owner::<SemioImageSnapshot>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🔲️pixel-compute/🔒️alpha-lock/🦀️.rs:34`: `local_owner::<SemioImageSnapshot>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🔲️pixel-result/🦀️.rs:51`: `local_owner::<SemioImageSnapshot>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🔲️pixel-result/🦀️.rs:125`: `local_owner::<SemioImageSnapshot>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧿️image-hub/🦀️.rs:85`: `local_owner::<SemioImageSnapshot>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧿️image-hub/🦀️.rs:119`: `local_owner::<SemioImageSnapshot>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧿️image-hub/🦀️.rs:214`: `with_local_owner(`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🏭️format-bridges/🥞️psd/🦀️.rs:45`: `with_local_owner(`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🏭️format-bridges/🥞️psd/📤️export/🦀️.rs:56`: `local_owner_ref::<SemioImageSnapshot>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🏭️format-bridges/🥞️psd/📤️export/🦀️.rs:83`: `local_owner_ref::<SemioImageSnapshot>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🏭️format-bridges/🥞️psd/📤️export/🧵️plane/🦀️.rs:22`: `local_owner_ref::<SemioImageSnapshot>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🏭️format-bridges/🧩️append/🦀️.rs:55`: `local_owner::<SemioImageSnapshot>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🎞️scene-projection/🦀️.rs:114`: `local_owner::<SemioImageSnapshot>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs:41`: `with_local_owner(`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧩️composite-and-media/🦀️.rs:47`: `local_owner::<SemioImageSnapshot>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧩️composite-and-media/🦀️.rs:134`: `local_owner::<SemioImageSnapshot>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧩️composite-and-media/🦀️.rs:175`: `local_owner::<SemioImageSnapshot>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧩️composite-and-media/🦀️.rs:293`: `with_local_owner(`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧩️composite-and-media/🧵️prepare/🦀️.rs:50`: `local_owner::<SemioImageSnapshot>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧩️composite-and-media/🧵️prepare/🦀️.rs:52`: `local_owner::<SemioImageSnapshot>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🖼️media-bridge/🦀️.rs:30`: `with_local_owner(`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪪️asset-and-kind/🦀️.rs:9`: `local_owner::<SemioImageSnapshot>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs:17`: `local_owner::<SemioImageSnapshot>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/📦️record/🦀️.rs:209`: `local_owner::<SemioImageSnapshot>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/📦️record/🦀️.rs:299`: `set_local_owner(`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/📦️record/🪄️paged-transform/🖼️assets/🦀️.rs:189`: `set_local_owner(`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🖼️asset-content-and-patch/🦀️.rs:66`: `local_owner::<SemioImageSnapshot>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🖼️asset-content-and-patch/🦀️.rs:67`: `set_local_owner(`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🖼️asset-content-and-patch/🦀️.rs:250`: `with_local_owner(`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🖼️asset-content-and-patch/🦀️.rs:255`: `local_owner::<SemioImageSnapshot>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🖌️paint-stroke/🦀️.rs:220`: `local_owner::<SemioImageSnapshot>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🗂️remove-layer-asset/↩️inverse/🦀️.rs:6`: `local_owner::<SemioImageSnapshot>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🖇️add-layer-asset/↩️inverse/🦀️.rs:6`: `local_owner::<SemioImageSnapshot>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🖌️repaint-canvas/🦀️.rs:28`: `local_owner::<SemioImageSnapshot>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🖌️repaint-canvas/🦀️.rs:59`: `local_owner::<SemioImageSnapshot>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🦀️.rs:55`: `local_owner::<SemioImageSnapshot>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🫧️draft-preview/🦀️.rs:26`: `local_owner::<SemioImageSnapshot>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🗿️artifact/🦀️.rs:91`: `local_owner_ref::<SemioImageSnapshot>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️inspection/🎛️parameters/🦀️.rs:274`: `local_owner::<SemioImageSnapshot>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📋️clipboard/🖼️source/🦀️.rs:28`: `downcast_ref::<SemioImageSnapshot>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎭️mask-from-selection/🧵️work/🦀️.rs:52`: `local_owner::<SemioImageSnapshot>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎭️mask-from-selection/🧵️work/🦀️.rs:170`: `local_owner::<SemioImageSnapshot>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🥞️flatten-layers/🧵️work/🦀️.rs:63`: `local_owner::<SemioImageSnapshot>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎬️set-active-example/🦀️.rs:48`: `with_local_owner(`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🫥️select-opaque-pixels/🧮️coverage/🦀️.rs:83`: `local_owner::<SemioImageSnapshot>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎞️reserved-import/🪜️base64/📏️image-storage/🦀️.rs:102`: `local_owner::<SemioImageSnapshot>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎞️reserved-import/🪜️base64/📏️image-storage/🦀️.rs:154`: `local_owner::<SemioImageSnapshot>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎞️reserved-import/🪜️base64/📏️image-storage/🦀️.rs:179`: `local_owner::<SemioImageSnapshot>`

## Image/child allocation quote and construction sites

- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🧬️snapshot-clone/🦀️.rs:131`: `size_of::<(String,RasterAssetChild)>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🧬️snapshot-clone/🦀️.rs:154`: `size_of::<(String,RasterAssetChild)>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🧬️snapshot-clone/📜️demands/🦀️.rs:13`: `size_of::<(String,RasterAssetChild)>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🖼️asset-publication/🦀️.rs:27`: `size_of::<RasterAssetChild>, size_of::<(String,RasterAssetChild)>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🖼️asset-publication/🦀️.rs:58`: `size_of::<(String,RasterAssetChild)>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🖼️asset-publication/🦀️.rs:62`: `size_of::<(String,RasterAssetChild)>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🖼️asset-publication/🦀️.rs:69`: `size_of::<(String,RasterAssetChild)>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🖼️asset-publication/🦀️.rs:72`: `size_of::<RasterAssetChild>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🔲️pixel-publication/🦀️.rs:49`: `size_of::<RasterAssetChild>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🔲️pixel-publication/🦀️.rs:98`: `size_of::<(String,RasterAssetChild)>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🔲️pixel-publication/🦀️.rs:102`: `size_of::<(String,RasterAssetChild)>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🔲️pixel-publication/🦀️.rs:126`: `RasterImagePayload::owned_birth_demands()`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🔲️pixel-publication/🦀️.rs:157`: `size_of::<(String,RasterAssetChild)>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🔲️pixel-publication/🦀️.rs:162`: `size_of::<RasterAssetChild>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🔲️pixel-publication/🦀️.rs:164`: `size_of::<RasterAssetChild>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🔲️pixel-publication/🦀️.rs:167`: `size_of::<(String,RasterAssetChild)>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🔲️pixel-publication/🦀️.rs:174`: `size_of::<(String,RasterAssetChild)>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🔲️pixel-publication/📜️demands/🦀️.rs:12`: `size_of::<(String,RasterAssetChild)>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🔲️pixel-publication/📜️demands/🦀️.rs:14`: `RasterImagePayload::owned_birth_demands()`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🔲️pixel-publication/📜️demands/🦀️.rs:26`: `size_of::<(String,RasterAssetChild)>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🔲️pixel-publication/📜️demands/🦀️.rs:27`: `size_of::<RasterAssetChild>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🔲️pixel-publication/📜️demands/🦀️.rs:28`: `size_of::<(String,RasterAssetChild)>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🔲️pixel-publication/📜️demands/🦀️.rs:30`: `size_of::<(String,RasterAssetChild)>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧿️image-hub/🦀️.rs:214`: `Arc::new(image)`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🏭️format-bridges/🥞️psd/🦀️.rs:45`: `Arc::new(image)`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs:41`: `Arc::new(image)`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧩️composite-and-media/🦀️.rs:293`: `Arc::new(image)`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🖼️media-bridge/🦀️.rs:30`: `Arc::new(image)`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/🧬️mutations/original.rs:176`: `RasterImagePayload::owned_birth_demands()`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/📦️record/🦀️.rs:299`: `Arc::new(image)`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/📦️record/🪄️paged-transform/🖼️assets/🦀️.rs:72`: `size_of::<RasterAssetChild>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/📦️record/🪄️paged-transform/🖼️assets/🦀️.rs:189`: `Arc::new(image)`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🖼️image-payload/🦀️.rs:17`: `shared_allocation_value_demand::<SemioImageSnapshot>`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📋️clipboard/📌️paste/🦀️.rs:232`: `RasterImagePayload::owned_birth_demands()`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎭️mask-from-selection/🧵️work/🦀️.rs:101`: `RasterImagePayload::owned_birth_demands()`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🥞️flatten-layers/🧵️work/🦀️.rs:47`: `RasterImagePayload::owned_birth_demands()`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🥞️flatten-layers/🧵️work/🦀️.rs:59`: `RasterImagePayload::owned_birth_demands()`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎬️set-active-example/🦀️.rs:48`: `Arc::new(image)`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎞️reserved-import/🦀️.rs:73`: `RasterImagePayload::owned_birth_demands()`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎞️reserved-import/🦀️.rs:233`: `RasterImagePayload::owned_birth_demands()`

`RasterImagePayload` quotes shared Arc birth in its owner method and aliases through `ArcLeaseRetirement`. Snapshot-clone pays tuple and map-page movements and adopts the same typed Arc. Asset-publication and pixel-publication quote/receipt their own image alias, child tuple, header strings and map page. Paged archive transform quotes header, exact Arc allocation and map-page insertion; its receipt must grow for any added sidecar. Undo/redo, close, cancellation and rejected insert transfer displaced children through the current controlled retirement paths. A replacement must update those paths and their grant laws together; adding a bare Arc or String does not establish paid ownership.


## Used typed-read prerequisite

The Raster model now exposes `raster_asset_image_ref`: it returns the exact existing local image borrow and does not clone its Arc. The Artifact panel and clipboard source use this domain boundary, replacing the panel generic typed read and clipboard direct `Any` downcast. This is a preparatory read boundary, not a new preview owner; the other mapped exact reads and all construction/receipt paths remain unchanged. The schema-first fixture covers absent, wrong-type and exact image owner; the Rust law additionally checks pointer identity and unchanged strong count. The independent lodash fixture interpretation passed run `20261230T190817777Z-96049-ik4fvq`; the actual Rust law has not been compiled or run. No heavyweight build or browser was started.

## Required derived-owner semantics

A Raster-specific sidecar must co-own or otherwise safely bind the immutable `SemioImageSnapshot` and one complete 16×16 preview to the actual child identity, with no address-only cache and no mutable alias of source pixels. The encoded palette preview is derived read-model data: it must not enter the stdio image metadata, image canonical bytes, content identity, document undo history or exported source metadata. If it is persisted in the Raster schema, the GraphQL/JSON/proto/TypeScript snapshot twins and both snapshot record codecs must declare it explicitly and the decoder must validate it against actual image content; if local-only, every archive hydration and external composition must rebuild it under paid work before treating it as ready. Either choice needs the same input invalidation and exact provenance law; silently accepting an unverified saved preview is not sufficient.

The producer must integrate a resumable sparse scan and bounded PNG/palette encoding into both `RasterAssetMutationWork` (AddLayerAsset, including import/paste) and `RasterPixelResultWork`/`RasterPixelPublicationWork` (paint/filter/transform), with source and result carried through cancellation, inverse/replay and displaced-owner retirement. It must also cover paged snapshot hydration before `Phase::SealImage`, cold `snapshot/📦️record` and all external composition constructors in the inventory. Snapshot clone and every quoted image/child allocation, receipt and `ArcLeaseRetirement` handback must account for the chosen sidecar. A reused destination must retain the matching existing preview, and a new content identity must never reuse the previous preview. Artifact-panel reads should receive only a completed same-owner result; incomplete work renders a placeholder and a host-visible completion witness. Source supersession, undo/redo, cancel during every phase, close, reopen and decoded external image all require mounted laws. No full preview owner or browser gate is claimed by this prerequisite.


## Exact typed-owner and retirement boundary — 2026-12-30

`RasterAssetChild` is a type alias to `ArtifactChild<SemioImageSnapshot>`, whose generic parameter is phantom. The real `local_owner` is `Option<Arc<dyn Any + Send + Sync>>`; `with_local_owner`/`set_local_owner` admit any `Arc<T>`, `local_owner::<T>` clones and downcasts the erased Arc, and `local_owner_ref::<T>` borrows it. Identity, equality and DSL/pack encoding ignore that owner. The exact owner type is therefore a runtime contract, not enforced by the alias.

`ArtifactChild<S>: RetireOwned` delegates to `(child_id, target, local_owner.map(ArtifactChildLocalOwnerAlias))`. That alias is still erased, and `AliasRetirement::close_into` simply drops it after one work unit. It has no typed hook into `ArcLeaseRetirement`. If an `Arc<RasterLocalImage>` holds an `Arc<SemioImageSnapshot>`, a final alias release may drop the wrapper and the last image Arc in this one-unit path. Funding a larger allocation alone therefore does not meet the requested controlled-lifetime guarantee. This same erased last-alias assumption exists in the current child, so it must be handled explicitly rather than quietly extended with a second ownership layer.

`ArtifactChild::into_typed_retained_parts<T>` offers a checked transfer of the exact erased owner while preserving the original child on type mismatch, but the generic child `RetireOwned` implementation does not call it. A Raster-specific newtype with its own typed retirement cursor, or a framework-owned type-erased controlled-retirement capability with paid construction, is required before a new wrapper can safely own and release the image root. The newtype must preserve serialization and composition traits and snapshot clone/retirement behavior, and must transfer its nested `Arc<SemioImageSnapshot>` into `ArcLeaseRetirement`; a plain alias cannot override the existing blanket implementation. The wrapper also requires a separately admitted shared allocation, with its size and receipt added to every hot/cold construction path listed above. The existing map is not yet a complete inventory of newtype trait obligations or downstream generic `ArtifactChild` constraints. No aggregate owner or partial conversion was installed.

A complete local-only schema should describe: `RasterLocalImage { image: Arc<SemioImageSnapshot>, preview: Option<FixedPreview> }`, `FixedPreview { source_content_id, source_revision, cells: [[u8; 4]; 256] }`, with `None` for uncomputed preview. Those are conceptual fields, not an implemented schema: source revision must be the authoritative mounted snapshot generation/revision rather than an arbitrary mutable counter; the full identity must be validated before publication, and payload bytes and canonical source identity must remain unaffected. The source and derived owner must be transferred and retired in funded steps, and the 1024-byte fixed result must be quoted in the owner allocation.

A concrete typed direction is `struct RasterAssetChild(ArtifactChild<SemioImageSnapshot>)` with private construction and explicit schema/clone/composition delegation. Its `RetireOwned` cursor must consume checked `into_typed_retained_parts::<RasterLocalImage>()`, retire the headers incrementally, then retire the exact `Arc<RasterLocalImage>` through `ArcLeaseRetirement`. `RasterLocalImage` itself must implement controlled retirement of its image lease; blindly deriving a drop over a nested Arc is insufficient. Since `retirement_seed` cannot return a type-mismatch error, all construction and decoding boundaries must enforce the invariant before a value can enter this newtype, and mismatch recovery must preserve the untouched child rather than dropping it. An alternative is extending the framework child with an explicitly funded erased retirement capability, which expands its global schema and every child allocation receipt. Neither is a local type substitution.

For an immutable `Arc<RasterLocalImage>`, compute the fixed preview incrementally before sealing and installing that wrapper, not by mutating it after aliases exist. The production paths then need a progress-visible preparation phase, source/current-generation validation at commit, and cancellation that hands the source lease to controlled retirement. Existing destinations reuse their exact already-validated wrapper; archive hydration rebuilds it from decoded pixels before installation. If publication must precede completion, the sidecar needs a separately funded owner-bound result cell and scheduler-to-render acknowledgement instead, which this map has not established.
