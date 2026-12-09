# Octet fixture census (2026-12-08)

Read-only census. Scripts: `octet-fixture-census.py` (this folder) and `octet-fixture-convert.py` (existing converter). Raw output was kept in the scratchpad, not the ticket. Paths are relative to `/Users/ueli/Documents/semio`, and `✏️s/🔌️plugins/` is shortened to `plugins/`.

## 1. Rust fields annotated with a bytes `with=` path

Matched `#[value(with|serialize_controlled_with = "...bytes...")]` in `🦀️.rs` files. Test-only structs are marked `(test)`. Hits inside string literals in derive tests (field `x`) are excluded as false positives.

| Field | Owning type | Source file (line) | Scope |
|---|---|---|---|
| `payload` | `OctetsWire` | `🧰️framework/🔨️modules/🎒️pack/🔤️json/📥️decode/🧳️receiving/🧪️tests/🦀️.rs` (160) | (test) |
| `octets` | `DerivedRoles` | `🧰️framework/🔨️modules/🎒️pack/🔤️json/🛫️encode/🧭️tree/🧪️tests/🦀️.rs` (455) | (test) |
| `tail` | `DerivedRoles` | `🧰️framework/🔨️modules/🎒️pack/🔤️json/🛫️encode/🧭️tree/🧪️tests/🦀️.rs` (457) | (test) |
| `maybe` | `DerivedRoles` | `🧰️framework/🔨️modules/🎒️pack/🔤️json/🛫️encode/🧭️tree/🧪️tests/🦀️.rs` (460) | (test) |
| `payload` | `DerivedMarker` | `🧰️framework/🔨️modules/🎒️pack/🔤️json/🛫️encode/🧭️tree/🧪️tests/🦀️.rs` (474) | (test) |
| `payload` | `ExternalRich` | `🧰️framework/🔨️modules/🎒️pack/🔤️json/🛫️encode/🧭️tree/🧪️tests/🦀️.rs` (758) | (test) |
| `value` | `OctetOutputBridge` | `🧰️framework/🔨️modules/🌱️value/🔁️codec/🧪️tests/🛫️controlled/🦀️.rs` (81) | (test) |
| `optional` | `OctetOutputBridge` | `🧰️framework/🔨️modules/🌱️value/🔁️codec/🧪️tests/🛫️controlled/🦀️.rs` (81) | (test) |
| `recovery_pack` | `DurableOwnedGroupMemberV1` | `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/📜️wire/📥️lifted/🗄️durable-group/🧾️group-schema-constants-anchors-and-decision-errors/🦀️.rs` (57) | prod |
| `data` | `RasterImageAsset` | `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🖼️asset-content-and-patch/🦀️.rs` (13) | prod |
| `samples` | `WritePixelRegion` | `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔲write-pixel-region/🦀️.rs` (23) | prod |
| `samples` | `RasterPixelRegion` | `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🧱️delta-model/🦀️.rs` (25) | prod |
| `values` | `JpgHuffmanTable` | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🚪️io/💾️binary/📸️snapshot/🧾️observations/🦀️.rs` (85) | prod |
| `rgb_data` | `JfifThumbnail` | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🧬️schema/📸️snapshot/🦀️.rs` (39) | prod |
| `data` | `JpgSegment` | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🧬️schema/📸️snapshot/🦀️.rs` (47) | prod |
| `pixels` | `JpgImage` | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🧬️schema/📸️snapshot/🦀️.rs` (57) | prod |
| `icc` | `SemioImageArtifact` | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧬️schema/🦀️.rs` (27) | prod |
| `rgba8` | `SemioImageFrame` | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧬️schema/📸️snapshot/🦀️.rs` (51) | prod |
| `icc` | `SemioImageSnapshot` | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧬️schema/📸️snapshot/🦀️.rs` (94) | prod |
| `rgba8` | `SetFramePixels` | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧬️schema/🧬️mutations/🖌️set-frame-pixels/🦀️.rs` (16) | prod |
| `icc` | `SetIcc` | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧬️schema/🧬️mutations/🎨️set-icc/🦀️.rs` (15) | prod |
| `rgba8` | `SemioImageFrameDiff` | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧬️schema/🔺️diff/🦀️.rs` (33) | prod |
| `globals` | `PdfStreamFilter` | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/📐️model/🔗️object-model/🦀️.rs` (93) | prod |
| `packed` | `PdfImageBody` | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/📐️model/🖼️xobjects/🦀️.rs` (17) | prod |
| `data` | `PdfEmbeddedFile` | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/📐️model/📄️document-metadata/🦀️.rs` (117) | prod |
| `pixels` | `BitmapInput` | `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🦀️.rs` (61) | prod |
| `pixels` | `SetInputPixels` | `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🖌️set-input-pixels/🦀️.rs` (22) | prod |
| `pixels` | `BitmapPixelRegion` | `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs` (84) | prod |
| `pixels` | `BitmapInferenceCommit` | `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🦀️.rs` (68) | prod |
| `pixels` | `BitmapEditorCommand` | `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎛️command-and-action-bridge/🦀️.rs` (19) | prod |
| `bytes` | `PixelRun` | `✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs` (363) | prod |
| `pixels` | `LowpolyPaintLayer` | `✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🦀️.rs` (88) | prod |

Schema JSON declaring `bytes64` for a keyed field (record-spec):

- `icc` and `rgba8` in `plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧬️schema/📸️snapshot/🗺️record-spec/🔣️.json` (lines 93, 126).
- `blob` in `🧰️framework/🔨️modules/🎒️pack/🌱️value/🧪️tests/🧫️fixtures/🔑️schema-hash/🔣️.json` (line 75): a schema-hash fixture, not a value.

Field names across Rust and schema: `payload`, `octets`, `tail`, `maybe`, `value`, `optional`, `recovery_pack`, `data`, `samples`, `values`, `rgb_data`, `pixels`, `icc`, `rgba8`, `globals`, `packed`, `bytes`, `blob`.

Not `with=` bytes, so excluded: `serialize_with`/`deserialize_with` helpers such as `envelope_serde` (actor-message-bytes) and `presence_pack_serde` (peer-records). They do not route through the bytes bridge.

## 2. Fixtures holding a JSON int array (0-255) under an octet field name

Counts are per file (`files`) and per array occurrence (`arrays`). Ticket-folder scratch files are counted separately and are out of scope. The converter column says whether `octet-fixture-convert.py` converts the key in that file (it only converts keys `rgba8` and `icc`, in the four ROOTS plus `complete-semantic.json`).

| Key | Source files | Arrays | Ticket files | Converter covers |
|---|---|---|---|---|
| `bytes` | 290 | 771 (all) | 16 | 0 (key not in converter) |
| `value` | 159 | 602 (all) | 7 | 0 (key not in converter) |
| `values` | 86 | 238 (all) | 5 | 0 (key not in converter) |
| `pixels` | 69 | 362 (all) | 2 | 0 (key not in converter) |
| `data` | 69 | 329 (all) | 2 | 0 (key not in converter) |
| `payload` | 61 | 415 (all) | 0 | 0 (key not in converter) |
| `rgba8` | 55 | 137 (all) | 2 | 52 of 55 |
| `octets` | 18 | 34 (all) | 0 | 0 (key not in converter) |
| `samples` | 16 | 36 (all) | 2 | 0 (key not in converter) |
| `x` | 7 | 22 (all) | 0 | 0 (key not in converter) |
| `packed` | 7 | 11 (all) | 0 | 0 (key not in converter) |
| `icc` | 6 | 11 (all) | 2 | 5 of 6 |
| `rgbData` | 6 | 6 (all) | 0 | 0 (key not in converter) |
| `tail` | 5 | 5 (all) | 0 | 0 (key not in converter) |
| `blob` | 4 | 4 (all) | 0 | 0 (key not in converter) |
| `globals` | 2 | 2 (all) | 0 | 0 (key not in converter) |
| `maybe` | 1 | 1 (all) | 0 | 0 (key not in converter) |

Generic names (`bytes`, `value`, `values`, `data`, `payload`, `x`, `tail`, `maybe`) also match unrelated int arrays, e.g. DSL intrinsic-bytes vectors and `octets` test vectors. They need a type-scoped check before any flip.

### `rgba8` (octet field, image record-spec and SemioImageFrame)

- 1 array(s), converter-covered: `🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🌈️apply-filter/↔️flips/🔺️diff/🔣️.json`
- 1 array(s), converter-covered: `🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🌈️apply-filter/✂️clips/🔺️diff/🔣️.json`
- 1 array(s), converter-covered: `🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🌈️apply-filter/🌈️inverts/🔺️diff/🔣️.json`
- 1 array(s), converter-covered: `🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🌈️apply-filter/🌫️blurs/🔺️diff/🔣️.json`
- 1 array(s), converter-covered: `🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🌈️apply-filter/🔆️brightens/🔺️diff/🔣️.json`
- 1 array(s), converter-covered: `🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🔄️transform-image/↩️rotates-left/🔺️diff/🔣️.json`
- 1 array(s), converter-covered: `🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🔄️transform-image/↪️rotates-right/🔺️diff/🔣️.json`
- 1 array(s), converter-covered: `🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🔄️transform-image/✂️crops/🔺️diff/🔣️.json`
- 1 array(s), converter-covered: `🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🔄️transform-image/📏️resizes/🔺️diff/🔣️.json`
- 1 array(s), converter-covered: `🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🔄️transform-image/🫧️smooths/🔺️diff/🔣️.json`
- 1 array(s), converter-covered: `🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🖇️add-layer-asset/🖼️declines/🦠️mutation/🔣️.json`
- 1 array(s), converter-covered: `🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🖌️paint-stroke/✂️clips/🔺️diff/🔣️.json`
- 1 array(s), converter-covered: `🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🖌️paint-stroke/🎭️masks/🔺️diff/🔣️.json`
- 1 array(s), converter-covered: `🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🖌️paint-stroke/🖌️paints/🔺️diff/🔣️.json`
- 1 array(s), converter-covered: `🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🪣️fill-region/✂️clips/🔺️diff/🔣️.json`
- 1 array(s), converter-covered: `🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🪣️fill-region/🎭️masks/🔺️diff/🔣️.json`
- 1 array(s), converter-covered: `🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🪣️fill-region/🧱️walls/🔺️diff/🔣️.json`
- 1 array(s), converter-covered: `🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🪣️fill-region/🪣️fills/🔺️diff/🔣️.json`
- 1 array(s), converter-covered: `🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🫗️fill-selection/✂️clips/🔺️diff/🔣️.json`
- 1 array(s), converter-covered: `🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🫗️fill-selection/🎭️masks/🔺️diff/🔣️.json`
- 1 array(s), converter-covered: `🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🫗️fill-selection/🫗️fills/🔺️diff/🔣️.json`
- 2 array(s), converter-covered: `🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/✉️base/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🎛️complete-semantic.json`
- 3 array(s), converter-covered: `🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/✉️base/🧪️tests/🧫️fixtures/🖼️apply-image-applied/➡️after.json`
- 3 array(s), converter-covered: `🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/✉️base/🧪️tests/🧫️fixtures/🖼️apply-image-applied/⬅️before.json`
- 1 array(s), converter-covered: `🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/✏️editor/🧪️tests/🔬️unit/🔣️natural-file.json`
- 1 array(s), converter-covered: `🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧪️tests/🧫️fixtures/🖼️mutate-semio-image/➕️insert-frame/🦠️mutation/🔣️.json`
- 1 array(s), converter-covered: `🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧪️tests/🧫️fixtures/🖼️mutate-semio-image/🖌️set-frame-pixels/🦠️mutation/🔣️.json`
- 2 array(s), converter-covered: `🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧪️tests/🧫️fixtures/🧬️mutations/⏱️set-frame-delay/⏳️slows/📸️snapshot/➡️after/🔣️.json`
- 2 array(s), converter-covered: `🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧪️tests/🧫️fixtures/🧬️mutations/⏱️set-frame-delay/⏳️slows/📸️snapshot/⬅️before/🔣️.json`
- 2 array(s), converter-covered: `🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧪️tests/🧫️fixtures/🧬️mutations/➕️insert-frame/🆕️appends/📸️snapshot/➡️after/🔣️.json`
- 1 array(s), converter-covered: `🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧪️tests/🧫️fixtures/🧬️mutations/➕️insert-frame/🆕️appends/📸️snapshot/⬅️before/🔣️.json`
- 1 array(s), converter-covered: `🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧪️tests/🧫️fixtures/🧬️mutations/➕️insert-frame/🆕️appends/🔺️diff/🔣️.json`
- 1 array(s), converter-covered: `🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧪️tests/🧫️fixtures/🧬️mutations/➕️insert-frame/🆕️appends/🦠️mutation/🔣️.json`
- 1 array(s), converter-covered: `🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧪️tests/🧫️fixtures/🧬️mutations/🌈️set-colorspace/🌈️records/📸️snapshot/➡️after/🔣️.json`
- 1 array(s), converter-covered: `🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧪️tests/🧫️fixtures/🧬️mutations/🌈️set-colorspace/🌈️records/📸️snapshot/⬅️before/🔣️.json`
- 1 array(s), converter-covered: `🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧪️tests/🧫️fixtures/🧬️mutations/🎨️set-icc/🎨️attaches/📸️snapshot/➡️after/🔣️.json`
- 1 array(s), converter-covered: `🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧪️tests/🧫️fixtures/🧬️mutations/🎨️set-icc/🎨️attaches/📸️snapshot/⬅️before/🔣️.json`
- 1 array(s), converter-covered: `🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧪️tests/🧫️fixtures/🧬️mutations/🏷️set-metadata-entry/✍️rewrites/📸️snapshot/➡️after/🔣️.json`
- 1 array(s), converter-covered: `🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧪️tests/🧫️fixtures/🧬️mutations/🏷️set-metadata-entry/✍️rewrites/📸️snapshot/⬅️before/🔣️.json`
- 3 array(s), converter-covered: `🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧪️tests/🧫️fixtures/🧬️mutations/🔀️move-frame/⏮️moves/📸️snapshot/➡️after/🔣️.json`
- 3 array(s), converter-covered: `🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧪️tests/🧫️fixtures/🧬️mutations/🔀️move-frame/⏮️moves/📸️snapshot/⬅️before/🔣️.json`
- 1 array(s), converter-covered: `🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧪️tests/🧫️fixtures/🧬️mutations/🔀️move-frame/⏮️moves/🔺️diff/🔣️.json`
- 1 array(s), converter-covered: `🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧪️tests/🧫️fixtures/🧬️mutations/🔢️set-bit-depth/🔢️raises/📸️snapshot/➡️after/🔣️.json`
- 1 array(s), converter-covered: `🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧪️tests/🧫️fixtures/🧬️mutations/🔢️set-bit-depth/🔢️raises/📸️snapshot/⬅️before/🔣️.json`
- 1 array(s), converter-covered: `🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧪️tests/🧫️fixtures/🧬️mutations/🖌️set-frame-pixels/⬛️repaints/📸️snapshot/➡️after/🔣️.json`
- 1 array(s), converter-covered: `🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧪️tests/🧫️fixtures/🧬️mutations/🖌️set-frame-pixels/⬛️repaints/📸️snapshot/⬅️before/🔣️.json`
- 1 array(s), converter-covered: `🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧪️tests/🧫️fixtures/🧬️mutations/🖌️set-frame-pixels/⬛️repaints/🔺️diff/🔣️.json`
- 1 array(s), converter-covered: `🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧪️tests/🧫️fixtures/🧬️mutations/🖌️set-frame-pixels/⬛️repaints/🦠️mutation/🔣️.json`
- 1 array(s), converter-covered: `🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧪️tests/🧫️fixtures/🧬️mutations/🗑️remove-metadata-entry/💬️removes/📸️snapshot/➡️after/🔣️.json`
- 1 array(s), converter-covered: `🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧪️tests/🧫️fixtures/🧬️mutations/🗑️remove-metadata-entry/💬️removes/📸️snapshot/⬅️before/🔣️.json`
- 1 array(s), converter-covered: `🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧪️tests/🧫️fixtures/🧬️mutations/🚫️remove-frame/🚫️removes/📸️snapshot/➡️after/🔣️.json`
- 2 array(s), converter-covered: `🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧪️tests/🧫️fixtures/🧬️mutations/🚫️remove-frame/🚫️removes/📸️snapshot/⬅️before/🔣️.json`
- 20 array(s), NOT converted: `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🧪️tests/🧫️fixtures/🌐️grid-visual/🔣️.json`
- 35 array(s), NOT converted: `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🧪️tests/🧫️fixtures/🎨️scene-shading/🔣️.json`
- 13 array(s), NOT converted: `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🧪️tests/🧫️fixtures/🖼️reference-visual/🔣️.json`

### `icc` (octet field, SemioImageArtifact / SemioImageSnapshot / SetIcc)

- 1 array(s), NOT converted: `🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/🧬️mutations/receiving.json`
- 2 array(s), converter-covered: `🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/✉️base/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🎛️complete-semantic.json`
- 1 array(s), converter-covered: `🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧪️tests/🧫️fixtures/🖼️mutate-semio-image/🎨️set-icc/🦠️mutation/🔣️.json`
- 1 array(s), converter-covered: `🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧪️tests/🧫️fixtures/🧬️mutations/🎨️set-icc/🎨️attaches/📸️snapshot/➡️after/🔣️.json`
- 1 array(s), converter-covered: `🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧪️tests/🧫️fixtures/🧬️mutations/🎨️set-icc/🎨️attaches/🔺️diff/🔣️.json`
- 1 array(s), converter-covered: `🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧪️tests/🧫️fixtures/🧬️mutations/🎨️set-icc/🎨️attaches/🦠️mutation/🔣️.json`

### `samples` (WritePixelRegion, RasterPixelRegion)

- 2 array(s), NOT converted: `📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/📤️export/📖️drawing-read/🧪️pdf.json`
- 3 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🧪️tests/🔬️unit/🧪️image-paint.json`
- 3 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🔨️modules/🖋️content/🧪️tests/🔬️unit/🧪️inline-image-masks.json`
- 5 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🔨️modules/🖋️content/🧪️tests/🔬️unit/🧪️inline-images.json`
- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json`
- 3 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📷️png/🏅️standards/🔖️1.2/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🎮️commands/🎨️paint-native-region/🧪️tests/🧫️fixtures/🔣️.json`
- 3 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📷️png/🏅️standards/🔖️1.2/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🌈️scanline/🔣️.json`
- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📷️png/🏅️standards/🔖️1.2/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️owned-native-samples/🔣️.json`
- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📷️png/🧪️tests/🧫️fixtures/🧬️native-paint-controlled/🔣️.json`
- 3 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🚪️io/💾️binary/📸️snapshot/🧮️decoded-components/🧪️tests/🧫️fixtures/🧮️owned-exact-components/🔣️.json`
- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/🖼️tiff/🏅️standards/🔖️6.0/🪆️subsets/🧾️document/🏭️generator/🧪️tests/🧬️owned-recipes/🔣️.json`
- 1 array(s), NOT converted: `🎓️teaching/🏛️architecture/🏗️bim/🎬️clip/🧪️cases/🔣️.json`
- 1 array(s), NOT converted: `🧰️framework/🔨️modules/🌱️value/🔁️codec/🧪️tests/🧫️fixtures/🛫️controlled/🔣️.json`
- 2 array(s), NOT converted: `🧰️framework/🔨️modules/🌱️value/🔁️codec/🧭️path/🧪️tests/🧫️fixtures/🔣️.json`
- 2 array(s), NOT converted: `🧰️framework/🔨️modules/🎭️actor/🚪️lifetime/🚨️fault.fixture.json`
- 2 array(s), NOT converted: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🧪️tests/🏋️unit-admission/🔣️.json`

### `pixels` (BitmapInput, SetInputPixels, BitmapPixelRegion, BitmapInferenceCommit, JpgImage, LowpolyPaintLayer)

- 1 array(s), NOT converted: `🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json`
- 4 array(s), NOT converted: `🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🧪️tests/retained.json`
- 1 array(s), NOT converted: `🌀️procedural/🫀️foundation/🖼️semantic-ui/📊️channel-values/🧪️tests/🖼️images.json`
- 1 array(s), NOT converted: `💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json`
- 2 array(s), NOT converted: `📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🔀️interchange/🧪️fixtures/🔣️.json`
- 1 array(s), NOT converted: `📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🧪️tests/🔬️unit/🔣️raster-png.json`
- 1 array(s), NOT converted: `📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️reconstruction-session/🧪️tests/🧫️fixtures/📐️resize.json`
- 2 array(s), NOT converted: `🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🎬️vector/🔣️.json`
- 3 array(s), NOT converted: `🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🔣️.json`
- 2 array(s), NOT converted: `🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🎬️scene/📷️raster/🔣️.json`
- 12 array(s), NOT converted: `🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🎬️scene/📷️raster/🖼️assets/⚠️invalid/🔣️.json`
- 36 array(s), NOT converted: `🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🎬️scene/📷️raster/🖼️assets/🔣️.json`
- 24 array(s), NOT converted: `🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🎬️scene/📷️raster/🖼️images/🔣️.json`
- 1 array(s), NOT converted: `🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🎬️scene/🔀️booleans/🧹️retirement/🔣️.json`
- 10 array(s), NOT converted: `🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🎬️scene/🔍️trace/🔣️.json`
- 1 array(s), NOT converted: `🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🎬️scene/🔍️trace/🧹️retirement/🔣️.json`
- 1 array(s), NOT converted: `🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/🗺️plan-model/🎟️owned/🧪️tests/📐️.json`
- 1 array(s), NOT converted: `🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/🗺️plan-model/🎟️owned/🧪️tests/🔣️.json`
- 4 array(s), NOT converted: `🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🥞️flatten-layers/🧪️tests/🧫️fixtures/🔣️.json`
- 5 array(s), NOT converted: `🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🫳️merge-down/🧪️tests/🧫️fixtures/🔣️.json`
- 1 array(s), NOT converted: `🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️export/🧪️tests/🧫️fixtures/🔣️.json`
- 2 array(s), NOT converted: `🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧩️composite-and-media/🧵️prepare/🧪️tests/🧫️fixtures/🔣️.json`
- 1 array(s), NOT converted: `🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🔬️contract/🎭️mask/🔣️.json`
- 4 array(s), NOT converted: `🗄️stdio/📇️registry/🧬️contract/✏️editing/🖼️raster/🧪️tests/🧫️fixtures/🔣️.json`
- 1 array(s), NOT converted: `🗄️stdio/📇️registry/🧬️contract/✏️editing/🩹️patch/🧪️tests/🧫️fixtures/🔣️.json`
- 2 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📷️png/🏅️standards/🔖️1.2/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🎮️commands/🩹️patch-pixel-region/🧪️tests/🧫️fixtures/🔣️.json`
- 4 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📷️png/🏅️standards/🔖️1.2/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🚦️audit/🔣️.json`
- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📷️png/🏅️standards/🔖️1.2/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🩹️patch-pixels-applied/➡️after.json`
- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📷️png/🏅️standards/🔖️1.2/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🩹️patch-pixels-applied/⬅️before.json`
- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json`
- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🧪️tests/🧫️fixtures/📸️snapshot/🫳️ownership/🔣️.json`
- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🧪️tests/🧫️fixtures/🧬️mutations/📥️insert-other-segment/🎯️direct/📸️snapshot/➡️after/🔣️.json`
- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🧪️tests/🧫️fixtures/🧬️mutations/📥️insert-other-segment/🎯️direct/📸️snapshot/⬅️before/🔣️.json`
- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🧪️tests/🧫️fixtures/🧬️mutations/🔲️replace-pixels/🎯️direct/📸️snapshot/➡️after/🔣️.json`
- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🧪️tests/🧫️fixtures/🧬️mutations/🔲️replace-pixels/🎯️direct/📸️snapshot/⬅️before/🔣️.json`
- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🧪️tests/🧫️fixtures/🧬️mutations/🔲️replace-pixels/🎯️direct/🔺️diff/🔣️.json`
- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🧪️tests/🧫️fixtures/🧬️mutations/🔲️replace-pixels/🎯️direct/🦠️mutation/🔣️.json`
- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🧪️tests/🧫️fixtures/🧬️mutations/🖼️replace-image/🎯️direct/📸️snapshot/➡️after/🔣️.json`
- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🧪️tests/🧫️fixtures/🧬️mutations/🖼️replace-image/🎯️direct/📸️snapshot/⬅️before/🔣️.json`
- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🧪️tests/🧫️fixtures/🧬️mutations/🖼️replace-image/🎯️direct/🔺️diff/🔣️.json`
- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🧪️tests/🧫️fixtures/🧬️mutations/🖼️replace-image/🎯️direct/🦠️mutation/🔣️.json`
- 2 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🧪️tests/🧫️fixtures/🧬️mutations/🖼️replace-image/🔣️.json`
- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🧪️tests/🧫️fixtures/🧬️mutations/🗑️remove-other-segment/🎯️direct/📸️snapshot/➡️after/🔣️.json`
- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🧪️tests/🧫️fixtures/🧬️mutations/🗑️remove-other-segment/🎯️direct/📸️snapshot/⬅️before/🔣️.json`
- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🧪️tests/🧫️fixtures/🧬️mutations/🪪️change-jfif-header/🎯️direct/📸️snapshot/➡️after/🔣️.json`
- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🧪️tests/🧫️fixtures/🧬️mutations/🪪️change-jfif-header/🎯️direct/📸️snapshot/⬅️before/🔣️.json`
- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/🖼️tiff/🏅️standards/🔖️6.0/🪆️subsets/🧱️baseline/🧪️tests/🧫️fixtures/📍️set-strip-offsets/➡️after.json`
- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/🖼️tiff/🏅️standards/🔖️6.0/🪆️subsets/🧱️baseline/🧪️tests/🧫️fixtures/📍️set-strip-offsets/⬅️before.json`
- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/🖼️tiff/🏅️standards/🔖️6.0/🪆️subsets/🧱️baseline/🧪️tests/🧫️fixtures/🗑️remove-tile-tags/➡️after.json`
- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/🖼️tiff/🏅️standards/🔖️6.0/🪆️subsets/🧱️baseline/🧪️tests/🧫️fixtures/🗑️remove-tile-tags/⬅️before.json`
- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/🖼️tiff/🏅️standards/🔖️6.0/🪆️subsets/🧱️baseline/🧪️tests/🧫️fixtures/🗜️set-compression/➡️after.json`
- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/🖼️tiff/🏅️standards/🔖️6.0/🪆️subsets/🧱️baseline/🧪️tests/🧫️fixtures/🗜️set-compression/⬅️before.json`
- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/🖼️tiff/🏅️standards/🔖️6.0/🪆️subsets/🧱️baseline/🧪️tests/🧫️fixtures/🧬️mutations/🗜️set-compression/🎯️history-edit/📸️snapshot/⬅️before/🔣️.json`
- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/🖼️tiff/🏅️standards/🔖️6.0/🪆️subsets/🧱️baseline/🧪️tests/🧫️fixtures/🧱️insert-tile-tags/➡️after.json`
- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/🖼️tiff/🏅️standards/🔖️6.0/🪆️subsets/🧱️baseline/🧪️tests/🧫️fixtures/🧱️insert-tile-tags/⬅️before.json`
- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/🪟️bmp/🏅️standards/🔖️v3/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/🧪️tests/🧫️fixtures/🔤️native-source-hex/🔣️.json`
- 1 array(s), NOT converted: `🧰️framework/🔨️modules/🔲️pixels/✍️editing/🧪️tests/🧫️fixtures/job-storage.json`
- 19 array(s), NOT converted: `🧰️framework/🔨️modules/🔲️pixels/✍️editing/🧪️tests/🧫️fixtures/🔣️.json`
- 21 array(s), NOT converted: `🧰️framework/🔨️modules/🔲️pixels/🎨️sampling/↗️affine/🧪️tests/🧫️fixtures/🔣️.json`
- 1 array(s), NOT converted: `🧰️framework/🔨️modules/🔲️pixels/📷️png/✍️encode/🧪️tests/🧫️fixtures/🔣️.json`
- 32 array(s), NOT converted: `🧰️framework/🔨️modules/🔲️pixels/📷️png/📥️decode/🧪️tests/🧫️fixtures/🔣️.json`
- 7 array(s), NOT converted: `🧰️framework/🔨️modules/🔲️pixels/📸️jpeg/📥️decode/🧪️tests/🧫️fixtures/🔣️.json`
- 47 array(s), NOT converted: `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧪️tests/🧫️fixtures/🔣️.json`
- 16 array(s), NOT converted: `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧪️tests/🧫️fixtures/🧭️orientation/🔣️.json`
- 2 array(s), NOT converted: `🧰️framework/🔨️modules/🔲️pixels/🧩️compositing/🗂️layers/🧪️tests/🧫️fixtures/🔣️.json`
- 42 array(s), NOT converted: `🧰️framework/🔨️modules/🔲️pixels/🧩️compositing/🧪️tests/🧫️fixtures/🔣️.json`
- 6 array(s), NOT converted: `🧰️framework/🔨️modules/🔲️pixels/🧪️tests/🧫️fixtures/📉️triangle-resize/🔣️.json`
- 1 array(s), NOT converted: `🧰️framework/🔨️modules/🖱️ui/🎨️styling/🛡️verification/🧪️tests/🧫️fixtures/📏️relative-sizing/🔣️.json`
- 1 array(s), NOT converted: `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/📥️source/🧪️tests/🔣️.json`

### `packed` (PdfImageBody)

- 3 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🔨️modules/🖼️images/🧪️tests/🔬️unit/🧫️fixtures/🔣️.json`
- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🚪️io/📝️text/📸️snapshot/🪪️native-json/🖼️resource/🧪️tests/🧫️fixtures/🔣️.json`
- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🚪️io/🪶️sqlite/📸️snapshot/📄️document/🧪️tests/🧫️fixtures/🔣️.json`
- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🚪️io/🪶️sqlite/📸️snapshot/🖋️content/🧪️tests/🧫️fixtures/🔣️.json`
- 2 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🚪️io/🪶️sqlite/📸️snapshot/🖼️resource/🧪️tests/🧫️fixtures/🔣️.json`
- 2 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json`
- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🪪️stream-roles/🔣️.json`

### `globals` (PdfStreamFilter)

- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🚪️io/🪶️sqlite/📸️snapshot/🧩️cos/🧪️tests/🧫️fixtures/🔣️.json`
- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json`

### `rgbData` (JfifThumbnail)

- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json`
- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🧪️tests/🧫️fixtures/📸️snapshot/🫳️ownership/🔣️.json`
- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🧪️tests/🧫️fixtures/🧬️mutations/🖼️replace-image/🎯️direct/📸️snapshot/➡️after/🔣️.json`
- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🧪️tests/🧫️fixtures/🧬️mutations/🖼️replace-image/🎯️direct/🔺️diff/🔣️.json`
- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🧪️tests/🧫️fixtures/🧬️mutations/🖼️replace-image/🎯️direct/🦠️mutation/🔣️.json`
- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🧪️tests/🧫️fixtures/🧬️mutations/🖼️replace-image/🔣️.json`

### `blob` (durable/pack test fixture key; Rust field is not in the census)

- 1 array(s), NOT converted: `🧰️framework/🔨️modules/🚪️io/🪶️sqlite-snapshot/♻️retirement/🧪️tests/🧫️fixtures/🔣️.json`
- 1 array(s), NOT converted: `🧰️framework/🔨️modules/🚪️io/🪶️sqlite-snapshot/🔁️transfer/🫴️receiving/🧪️tests/🧫️fixtures/🔣️.json`
- 1 array(s), NOT converted: `🧰️framework/🔨️modules/🚪️io/🪶️sqlite-snapshot/🔁️transfer/🫴️receiving/🧬️schema/🔣️.json`
- 1 array(s), NOT converted: `🧰️framework/🔨️modules/🚪️io/🪶️sqlite-snapshot/🧩️artifact/🧪️tests/🧫️fixtures/🧮️allocation/🔣️.json`

### `octets` (DSL bytes64 harness vectors; Rust `octets` field only in test derive)

- 2 array(s), NOT converted: `💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/🧪️tests/🧫️fixtures/🔬️bytes/🔣️.json`
- 1 array(s), NOT converted: `📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json`
- 5 array(s), NOT converted: `🗄️stdio/📇️registry/🧬️contract/✏️editing/🧪️tests/🧫️fixtures/🟰️octet-equivalence/🔣️.json`
- 2 array(s), NOT converted: `🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/✉️base/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🧵️hex-octets/🔣️.json`
- 1 array(s), NOT converted: `🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/✉️base/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🫙️prefix/🌳️forest.json`
- 1 array(s), NOT converted: `🧰️framework/🔨️modules/⚠️diagnostic/📤️wire/👣️cursor/🧩️domain/🧪️tests/🧫️fixtures/🔣️.json`
- 1 array(s), NOT converted: `🧰️framework/🔨️modules/🌱️value/✨️derive/🧵️canonical/🧪️tests/🧫️fixtures/🔣️.json`
- 1 array(s), NOT converted: `🧰️framework/🔨️modules/🌱️value/🔁️codec/🧪️tests/🧫️fixtures/🛫️controlled/🔣️.json`
- 1 array(s), NOT converted: `🧰️framework/🔨️modules/🌱️value/🔁️codec/🧪️tests/🧫️fixtures/🛬️controlled/🔣️.json`
- 5 array(s), NOT converted: `🧰️framework/🔨️modules/🌱️value/🧬️bytes/🧪️tests/🧬️base64/🧫️fixtures/🔣️.json`
- 1 array(s), NOT converted: `🧰️framework/🔨️modules/🗣️dsl/🧪️tests/🧫️fixtures/🛬️decoding/🔣️.json`
- 1 array(s), NOT converted: `🧰️framework/🔨️modules/🚪️io/🪶️sqlite-snapshot/🧪️tests/🧫️fixtures/🏗️projection/🔣️.json`
- 2 array(s), NOT converted: `🧰️framework/🔨️modules/🚪️io/🪶️sqlite-snapshot/🧪️tests/🧫️fixtures/🫙️prefix/🔣️.json`
- 2 array(s), NOT converted: `🧰️framework/🔨️modules/🚪️io/🪶️sqlite-snapshot/🧪️tests/🧫️fixtures/🫙️prefix/🪶️database.json`
- 3 array(s), NOT converted: `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🧫️fixtures/🔣️.json`
- 1 array(s), NOT converted: `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/💾️media-export-and-natural-files/file-open.json`
- 3 array(s), NOT converted: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🧫️fixtures/📄️natural-file-lifecycle/🔣️.json`
- 1 array(s), NOT converted: `🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/🧪️tests/🧫️fixtures/🛬️decoding/🔣️.json`

## 3. Converter coverage summary

- `octet-fixture-convert.py` converts only `rgba8` and `icc` arrays, in ROOTS (4 raster/image trees) and `complete-semantic.json`. It covers 52 `rgba8` and 5 `icc` source files.
- NOT converted at all: `samples`, `pixels`, `packed`, `globals`, `rgbData`, `blob`, `data`, `values`, `payload`, `bytes`, `value`, `octets`, `tail`, `maybe`, `x`. Any of these that is a real octet field needs the converter extended to its key, or a manual edit.
- NOT converted but `rgba8`/`icc` matched: `icc` in `plugins/🖨️raster/.../🚪️io/💾️binary/🧬️mutations/receiving.json` (outside ROOTS); `rgba8` in three `♾️infinite/🌍️world/🧪️tests/🧫️fixtures/` files (grid-visual 20 arrays, scene-shading 35, reference-visual 13). These are outside the raster roots and may use a non-octet type. Check before converting.
- Ticket-folder JSON with octet arrays (2 files for `rgba8`, `icc`, `samples`, `pixels`, and 16 total hits) is not converted; that is intended.
- `VALUE_BYTES` in the converter is defined but unused. `complete-semantic.json` `valueBytes` is a scalar byte count (for example `cases[14]` = 867, not an array), so the converter does not flip it; the plan's manual measurement still applies.

## 4. `.pack.semio` binaries

145 `.pack.semio` files: 143 start with `\x89SEM`, 1 with `semi`, 1 with `PUZZ`. One of them is in the ticket folder. None contain the plaintext keys `"rgba8"`, `"icc"`, `"samples"`, `"pixels"`, `"packed"`, `"globals"`, `"rgbData"`, or `"values"`. This only shows they are not stored as JSON text. Octet arrays inside them would need the pack decoder to confirm, and `octet-fixture-convert.py` does not touch them. A later regeneration is needed for any pack whose octet fields change encoding.

## 5. Open items

1. Decide whether `samples`, `pixels`, `packed`, `globals`, `rgbData`, and `blob` should join `KEYS` in `octet-fixture-convert.py`. Each is a Rust bytes field (except `blob`, which is schema-only).
2. Verify the `infinite/world` `rgba8` fixtures and the `receiving.json` `icc` fixture against their owning types.
3. Re-generate or verify `.pack.semio` files after the writer flip.

