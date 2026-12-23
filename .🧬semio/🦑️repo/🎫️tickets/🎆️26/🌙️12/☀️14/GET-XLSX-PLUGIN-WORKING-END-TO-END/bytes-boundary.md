# Byte arrays through the value codec (13:07, by reading and a source scan; nothing changed)

## Findings
- `ToValue for [T]` and `Vec<T>` always build `DslValue::Array`, one value per byte.
- In the live tree `FromValue for Vec<T>` accepts only `Array`. The staged tree (`features-large`, line 137 of `container-codecs`) adds a `Bytes` arm to `from_value`, which converts byte by byte through `from_value`; that arm came with our stage. `controlled::sequence` accepts only `Array` in both. Neither takes the base64 `String` that `Bytes` becomes in JSON (`pack/json/dsl-value-bridge`).
- `Effect::LoadDocument { pack, spr }` crosses the component boundary as typed WIT `list<u8>` (`plugin/schema/effects.wit`, `load-document-effect`), not through `to_value`. It is not shown to be on the open, save or read-back path of the 64 MiB request.
- The kernel return JSON (`kernel/return/json`) writes `Vec<u8>` as a JSON array of numbers; whether it carries document bytes in the pane was not traced.
- The host turns `load-document` bytes into `number[]` (`Array.from`, `PluginRuntime/retained-ui-patch`): JS heap, not guest memory.
- The call that makes the 67,108,864 byte request is not found.
- Browser profile of opening 10,000 cells (ad263265d60ebfbde): no large message carries arrays of numbers. Guest memory after open is 140 MiB. This speaks against the value list on that path; it does not cover 100,000 cells or bytes inside the guest.

## Plan for the root fix
1. `ToValue` gains `slice_to_value` and `slice_to_value_controlled` (default `Array`; `u8` gives `Bytes`, reserved exactly).
2. `FromValue` gains `sequence_from_value` and its controlled form (default `Array`; `u8` also takes `Bytes` and base64 `String`).
3. TypeScript readers of these fields, golden vectors and fixtures change in the same stage.
4. Law: `to_value` of 3 MiB makes one allocation of at most 3 MiB plus a constant; round trips through Pack and JSON.

## Blast radius: types that derive `ToValue` and hold `Vec<u8>` fields
The scan finds derived types only. Hand-written `to_value` calls on byte vectors (for example the `ArtifactGenesis` digest) and `[u8; N]` digests are not listed.

195 types, 263 fields, 152 files.

- `Wfc2dFillTickPayload` (source_revision): `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🔣️fill/🦀️.rs`
- `Wfc2dTransient` (source_revision): `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🫧️transient/🦀️.rs`
- `SetSolve` (source_revision): `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🫧️transient/🧬️schema/🧬️mutations/🏁️set-solve/🦀️.rs`
- `Wfc2dTransientDiff` (source_revision): `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🫧️transient/🧬️schema/🧬️mutations/🦀️.rs`
- `Wfc2dInferenceRequest` (checkpoint): `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/🔨️modules/🏠️host/💡️inferences/🦀️.rs`
- `Grid2dCachedSolve` (source_revision): `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣fill/🦀️.rs`
- `Grid2dInferenceRequest` (checkpoint): `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🔨️modules/🏠️host/💡️inferences/🦀️.rs`
- `BitmapEditorCommand` (pixels): `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎛️command-and-action-bridge/🦀️.rs`
- `BitmapInferenceCommit` (pixels): `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🦀️.rs`
- `BitmapInferencePartial` (pixels, decided): `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🦀️.rs`
- `BitmapInput` (pixels): `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🦀️.rs`
- `BitmapPixelRegion` (pixels): `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs`
- `SetInputPixels` (pixels): `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🖌️set-input-pixels/🦀️.rs`
- `BitmapInferenceRequest` (checkpoint): `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🔨️modules/🏠️host/💡️inferences/🦀️.rs`
- `Wfc3dFillTickPayload` (source_revision): `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/📑️fill/🦀️.rs`
- `Wfc3dTransient` (source_revision): `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🫧️transient/🦀️.rs`
- `SetSolve` (source_revision): `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🫧️transient/🧬️schema/🧬️mutations/🏁️set-solve/🦀️.rs`
- `Wfc3dTransientDiff` (source_revision): `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🫧️transient/🧬️schema/🧬️mutations/🦀️.rs`
- `Wfc3dInferenceRequest` (checkpoint): `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🔨️modules/🏠️host/💡️inferences/📜️contract-and-request/🦀️.rs`
- `Grid3dFillPayload` (source_revision): `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣️fill/🦀️.rs`
- `Grid3dInferenceRequest` (checkpoint): `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/🔨️modules/🏠️host/💡️inferences/🦀️.rs`
- `LowpolyPaintLayer` (pixels): `✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🦀️.rs`
- `LowpolyMeshTexture` (bytes): `✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🕸️mesh/🦀️.rs`
- `PixelRun` (bytes): `✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs`
- `ByteBuffer` (0): `✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🧮️buffers/🦀️.rs`
- `RasterPixelRegion` (samples): `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🧱️delta-model/🦀️.rs`
- `RasterImageAsset` (data): `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🖼️asset-content-and-patch/🦀️.rs`
- `WritePixelRegion` (samples, runs): `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔲write-pixel-region/🦀️.rs`
- `LargeSnapshot` (bytes): `✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/✏️editing/🩹️patch/🧪️tests/🦀️.rs`
- `LasVlr` (data): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/☁️las/🏅️standards/🔖️1.0/🪆️subsets/🎩️header/🧬️schema/📸️snapshot/🦀️.rs`
- `LasVlrDiff` (data): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/☁️las/🏅️standards/🔖️1.0/🪆️subsets/🎩️header/🧬️schema/🔺️diff/🧱️vlr-diff/🦀️.rs`
- `SetVlrData` (data): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/☁️las/🏅️standards/🔖️1.0/🪆️subsets/🎩️header/🧬️schema/🧬️mutations/🗃️set-vlr-data/🦀️.rs`
- `SetEntryData` (data): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/🏅️standards/🔖️2.0/🪆️subsets/🌐️iso21320/🧬️schema/🧬️mutations/✍️set-entry-data/🦀️.rs`
- `ZipCentralHeaderMetadata` (unicode_path_legacy_name, unicode_comment_legacy): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/🏅️standards/🔖️2.0/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/🦀️.rs`
- `ZipEntry` (data): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/🏅️standards/🔖️2.0/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/🦀️.rs`
- `ZipExtraField` (data): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/🏅️standards/🔖️2.0/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/🦀️.rs`
- `ZipLocalHeaderMetadata` (unicode_path_legacy_name): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/🏅️standards/🔖️2.0/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/🦀️.rs`
- `ZipEntryDiff` (data): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/🏅️standards/🔖️2.0/🪆️subsets/🧱️base/🧬️schema/🔺️diff/🦀️.rs`
- `SetEntryData` (data): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/🏅️standards/🔖️2.0/🪆️subsets/🧱️base/🧬️schema/🧬️mutations/✍️set-entry-data/🦀️.rs`
- `OpcPartPatch` (bytes): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/📦️opc/🔺️diff/🦀️.rs`
- `OpcPart` (bytes): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/📦️opc/🦀️.rs`
- `GifImage` (indices): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/🏅️standards/7️⃣87a/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🦀️.rs`
- `GifImageDiff` (indices): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/🏅️standards/7️⃣87a/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs`
- `SetImagePixels` (indices): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/🏅️standards/7️⃣87a/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🎞️set-image-pixels/🦀️.rs`
- `GifAppExtension` (data): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/🏅️standards/9️⃣89a/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/🦀️.rs`
- `GifFrame` (indices): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/🏅️standards/9️⃣89a/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/🦀️.rs`
- `GifFrameDiff` (indices): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/🏅️standards/9️⃣89a/🪆️subsets/🧱️base/🧬️schema/🔺️diff/🦀️.rs`
- `SetFramePixels` (indices): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/🏅️standards/9️⃣89a/🪆️subsets/🧱️base/🧬️schema/🧬️mutations/🎞️set-frame-pixels/🦀️.rs`
- `Mp4AvcExtension` (sps_ext): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎥️mp4/🏅️standards/🔖️isobmff/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🦀️.rs`
- `Mp4Codec` (sps, pps): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎥️mp4/🏅️standards/🔖️isobmff/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🦀️.rs`
- `Mp4HevcNalArray` (nal_units): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎥️mp4/🏅️standards/🔖️isobmff/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🦀️.rs`
- `Mp4Sample` (data): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎥️mp4/🏅️standards/🔖️isobmff/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🦀️.rs`
- `Mp4SampleDiff` (data): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎥️mp4/🏅️standards/🔖️isobmff/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs`
- `Id3Content` (payload, bytes): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎵️mp3/🏅️standards/🔖️mpeg1-layer3/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🏷️metadata/🦀️.rs`
- `Mp3Frame` (payload): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎵️mp3/🏅️standards/🔖️mpeg1-layer3/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🦀️.rs`
- `BcfRawPart` (data): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💬️bcf/🏅️standards/🔖️2.1/🪆️subsets/🖊️markup/🧬️schema/📸️snapshot/🦀️.rs`
- `BcfViewpoint` (snapshot): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💬️bcf/🏅️standards/🔖️2.1/🪆️subsets/🖊️markup/🧬️schema/📸️snapshot/🦀️.rs`
- `BcfPartDiff` (data): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💬️bcf/🏅️standards/🔖️2.1/🪆️subsets/🖊️markup/🧬️schema/🔺️diff/🦀️.rs`
- `SetViewpointSnapshot` (snapshot): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💬️bcf/🏅️standards/🔖️2.1/🪆️subsets/🖊️markup/🧬️schema/🧬️mutations/📸set-viewpoint-snapshot/🦀️.rs`
- `BinarySnapshot` (bytes): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💾️binary/🏅️standards/🔖️raw/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🦀️.rs`
- `ByteSplice` (insert): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💾️binary/🏅️standards/🔖️raw/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs`
- `BinaryArtifact` (bytes): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💾️binary/🏅️standards/🔖️raw/🪆️subsets/✳️any/🧬️schema/🦀️.rs`
- `ReplaceByteRange` (insert): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💾️binary/🏅️standards/🔖️raw/🪆️subsets/✳️any/🧬️schema/🧬️mutations/✂️replace-byte-range/🦀️.rs`
- `AppendBytes` (data): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💾️binary/🏅️standards/🔖️raw/🪆️subsets/✳️any/🧬️schema/🧬️mutations/➕️append-bytes/🦀️.rs`
- `PdfColorSpace` (palette): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/📐️model/🌈️colour-and-graphics-state/🦀️.rs`
- `PdfEmbeddedFile` (data): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/📐️model/📄️document-metadata/🦀️.rs`
- `PdfStreamFilter` (globals): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/📐️model/🔗️object-model/🦀️.rs`
- `PdfImageBody` (packed): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/📐️model/🖼️xobjects/🦀️.rs`
- `PdfValueDiff` (value, data): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/🔺️diff/🌳️value-trees/🦀️.rs`
- `PdfStreamRoleValue` (bytes, components): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/🪪️stream-roles/🦀️.rs`
- `IdmlPartPatch` (bytes): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📚️idml/🧬️schema/🔺️diff/🦀️.rs`
- `IdmlPart` (bytes): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📚️idml/🧬️schema/🦀️.rs`
- `IdmlMutation` (bytes): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📚️idml/🧬️schema/🧬️mutations/🦀️.rs`
- `DocxPartContent` (bytes): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📜️docx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧬️mutations/📦set-part/🦀️.rs`
- `PngChunk` (data): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📷️png/🏅️standards/🔖️1.2/🪆️subsets/✳️any/🚪️io/🧾️records-and-chunk-io/🦀️.rs`
- `PngAncillaryChunk` (data): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📷️png/🏅️standards/🔖️1.2/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🦀️.rs`
- `PngTransparency` (alpha): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📷️png/🏅️standards/🔖️1.2/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🦀️.rs`
- `JpgHuffmanTable` (values): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🚪️io/💾️binary/📸️snapshot/🧾️observations/🦀️.rs`
- `JfifThumbnail` (rgb_data): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🧬️schema/📸️snapshot/🦀️.rs`
- `JpgImage` (pixels): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🧬️schema/📸️snapshot/🦀️.rs`
- `JpgSegment` (data): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🧬️schema/📸️snapshot/🦀️.rs`
- `JpgDiff` (pixels): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🧬️schema/🔺️diff/🦀️.rs`
- `JpgSegmentDiff` (data): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🧬️schema/🔺️diff/🦀️.rs`
- `ReplacePixelsMutation` (pixels): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🧬️schema/🧬️mutations/🔲️replace-pixels/🦀️.rs`
- `AviChunk` (data): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📼️avi/🏅️standards/🔖️1.0/🪆️subsets/🎛️hdrl/🧬️schema/📸️snapshot/🦀️.rs`
- `AviStreamFormat` (extra, data): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📼️avi/🏅️standards/🔖️1.0/🪆️subsets/🎛️hdrl/🧬️schema/📸️snapshot/🦀️.rs`
- `AviStreamHeader` (strh_extra): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📼️avi/🏅️standards/🔖️1.0/🪆️subsets/🎛️hdrl/🧬️schema/📸️snapshot/🦀️.rs`
- `RiffChunk` (data): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📼️avi/🏅️standards/🔖️1.0/🪆️subsets/🎛️hdrl/🧬️schema/📸️snapshot/🦀️.rs`
- `AviChunkDiff` (data): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📼️avi/🏅️standards/🔖️1.0/🪆️subsets/🎛️hdrl/🧬️schema/🔺️diff/🦀️.rs`
- `RiffChunk` (data): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔊️wav/🏅️standards/🔖️riff-pcm/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🦀️.rs`
- `WavFmt` (ext): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔊️wav/🏅️standards/🔖️riff-pcm/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🦀️.rs`
- `DwgIndexedPreview` (pixel_indices): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📄️document/🦀️.rs`
- `DwgXRecordValue` (octets): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📦️objects/🏷️xrecord/🦀️.rs`
- `Encoder` (input): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗜️deflate/🏅️standards/🔖️rfc1950/🪆️subsets/✳️any/🚪️io/🗜️dynamic/🦀️.rs`
- `MinizEncoder` (input): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗜️deflate/🏅️standards/🔖️rfc1950/🪆️subsets/✳️any/🚪️io/🗜️dynamic/🦀️.rs`
- `BitWriter` (out): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗜️deflate/🏅️standards/🔖️rfc1950/🪆️subsets/✳️any/🚪️io/🧮️zlib/🔢️adler-bit-io-and-huffman/🦀️.rs`
- `DeflateSnapshot` (payload): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗜️deflate/🏅️standards/🔖️rfc1950/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🦀️.rs`
- `DeflateDiff` (payload): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗜️deflate/🏅️standards/🔖️rfc1950/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs`
- `DeflateArtifact` (payload): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗜️deflate/🏅️standards/🔖️rfc1950/🪆️subsets/✳️any/🧬️schema/🦀️.rs`
- `SetPayload` (payload): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗜️deflate/🏅️standards/🔖️rfc1950/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦set-payload/🦀️.rs`
- `GltfSnapshot` (buffers): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/📸️snapshot/🧳️snapshot-root/🦀️.rs`
- `GltfArtifact` (buffers): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/🦀️.rs`
- `GltfCreateBufferPayload` (bytes): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/🧬️mutations/💿️buffer/🌱️create/🦀️.rs`
- `SemioVideoSample` (data): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🎬️video/🧬️schema/📸️snapshot/🦀️.rs`
- `SemioVideoSampleDiff` (data): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🎬️video/🧬️schema/🔺️diff/🦀️.rs`
- `SetSampleData` (data): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🎬️video/🧬️schema/🧬️mutations/📀set-sample-data/🦀️.rs`
- `DocImage` (bytes): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📑️document/🧬️schema/📸️snapshot/🦀️.rs`
- `DocImageDiff` (bytes): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📑️document/🧬️schema/🔺️diff/🧬️diff-types/🦀️.rs`
- `SetImageBytes` (bytes): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📑️document/🧬️schema/🧬️mutations/📀️set-image-bytes/🦀️.rs`
- `SlidePictureImage` (bytes): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📽️presentation/🧬️schema/📸️snapshot/🦀️.rs`
- `SlidePictureImageDiff` (bytes): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📽️presentation/🧬️schema/🔺️diff/🧬️diff-types/🦀️.rs`
- `SemioValue` (value): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔢️value/🧬️schema/📸️snapshot/🦀️.rs`
- `SemioValueDiff` (value): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔢️value/🧬️schema/🔺️diff/🦀️.rs`
- `SemioTexture` (bytes): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔺️mesh/🧬️schema/📸️snapshot/🦀️.rs`
- `SemioTextureDiff` (bytes): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔺️mesh/🧬️schema/🔺️diff/🦀️.rs`
- `ReplaceTextureBytes` (new_bytes): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔺️mesh/🧬️schema/🧬️mutations/📀replace-texture-bytes/🦀️.rs`
- `DrawNode` (bytes): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🧬️schema/📸️snapshot/🦀️.rs`
- `DrawImageDiff` (bytes): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🧬️schema/🔺️diff/🦀️.rs`
- `SemioImageFrame` (rgba8): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧬️schema/📸️snapshot/🦀️.rs`
- `SemioImageSnapshot` (icc): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧬️schema/📸️snapshot/🦀️.rs`
- `SemioImageFrameDiff` (rgba8): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧬️schema/🔺️diff/🦀️.rs`
- `SemioImageArtifact` (icc): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧬️schema/🦀️.rs`
- `SetIcc` (icc): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧬️schema/🧬️mutations/🎨️set-icc/🦀️.rs`
- `SetFramePixels` (rgba8): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧬️schema/🧬️mutations/🖌️set-frame-pixels/🦀️.rs`
- `BmpImage` (opaque_gap, opaque_trailer): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🪟️bmp/🏅️standards/🔖️v3/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🦀️.rs`
- `BmpPixels` (indices): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🪟️bmp/🏅️standards/🔖️v3/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🦀️.rs`
- `BmpSampleRect` (indices): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🪟️bmp/🏅️standards/🔖️v3/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🦀️.rs`
- `ReplaceSamples` (indices): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🪟️bmp/🏅️standards/🔖️v3/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧩️replace-samples/🦀️.rs`
- `Transparent` (0): `🧰️framework/🔨️modules/🌱️value/✨️derive/🧪️tests/🧭️typed-path/🦀️.rs`
- `EnumVariantFieldMsg` (bytes): `🧰️framework/🔨️modules/🌱️value/✨️derive/🧪️tests/🪗️flatten-with-skip/🦀️.rs`
- `OctetOutputBridge` (value, optional): `🧰️framework/🔨️modules/🌱️value/🔁️codec/🧪️tests/🛫️controlled/🦀️.rs`
- `DerivedRoles` (octets, tail, maybe): `🧰️framework/🔨️modules/🎒️pack/🔤️json/🛫️encode/🧭️tree/🧪️tests/🦀️.rs`
- `ClipboardFragment` (pack_bytes): `🧰️framework/🔨️modules/🎠️kernel/🦀️.rs`
- `Effect` (pack, spr, pack, spr, payload, payload, bytes, body, ops, expected_hash, bytes, input, input, bytes): `🧰️framework/🔨️modules/🎠️kernel/🦀️.rs`
- `SceneSnapshot` (patches): `🧰️framework/🔨️modules/🎭️actor/⏱️scheduler-and-scene/🦀️.rs`
- `OriginalJobSource` (input, checkpoint): `🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/💼️job/📥️source/🦀️.rs`
- `OriginalJobOutputChunk` (bytes): `🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/💼️job/🤝️provider/🦀️.rs`
- `Payload` (bytes): `🧰️framework/🔨️modules/🎭️actor/📖️vocabulary/✉️envelope-and-payload/🦀️.rs`
- `TurnResult` (ui_patches, effects, command_ingress): `🧰️framework/🔨️modules/🎭️actor/📖️vocabulary/📬️turn-result-and-mailbox/🦀️.rs`
- `TurnStatus` (detail, preview): `🧰️framework/🔨️modules/🎭️actor/📖️vocabulary/📬️turn-result-and-mailbox/🦀️.rs`
- `CapabilityGrant` (scope): `🧰️framework/🔨️modules/🎭️actor/📖️vocabulary/🚑️capability-and-failure-policy/🦀️.rs`
- `ActorStatus` (checkpoint): `🧰️framework/🔨️modules/🎭️actor/📖️vocabulary/🧩️actor-status-and-shards/🦀️.rs`
- `JobCheckpoint` (state): `🧰️framework/🔨️modules/🎭️actor/📖️vocabulary/🧵️job-operation-records/🦀️.rs`
- `JobCommitCandidate` (state, output): `🧰️framework/🔨️modules/🎭️actor/📖️vocabulary/🧵️job-operation-records/🦀️.rs`
- `JobStepOutcome` (preview, detail): `🧰️framework/🔨️modules/🎭️actor/📖️vocabulary/🧵️job-operation-records/🦀️.rs`
- `ColdPairIngressStatus` (fault): `🧰️framework/🔨️modules/🎭️actor/📥️cold-pair/🦀️.rs`
- `MeshTexture` (bytes): `🧰️framework/🔨️modules/🏗️mesh-engine/📋️model/🦀️.rs`
- `NaturalSourceWireAck` (notice): `🧰️framework/🔨️modules/📡️replication/📡️wire/🎮️command/📥️ingress/📥️natural-source.rs`
- `NaturalSourceWireAction` (args): `🧰️framework/🔨️modules/📡️replication/📡️wire/🎮️command/📥️ingress/📥️natural-source.rs`
- `CommandIngressStatus` (fault): `🧰️framework/🔨️modules/📡️replication/📡️wire/🎮️command/📥️ingress/🦀️.rs`
- `MountedDownloadChunk` (bytes): `🧰️framework/🔨️modules/📡️replication/📡️wire/🎮️command/📥️ingress/🦀️.rs`
- `UnionFind` (rank): `🧰️framework/🔨️modules/🕸️graph/🧮️algorithms/🦀️.rs`
- `VectorNode` (bytes): `🧰️framework/🔨️modules/🚪️io/🔌️ports/🦀️.rs`
- `MeshTransfer` (edge_is_seam): `🧰️framework/🔨️modules/🧊️3d/🥽️mesh/📄️document/🧱️mesh-records/🦀️.rs`
- `DocumentReplacement` (pack, spr): `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🔀️dispatch/🔌️channel-port/🦀️.rs`
- `PreparedOps` (document, config, draft, children): `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🔀️dispatch/🔌️channel-port/🦀️.rs`
- `ShellToGateway` (state, patch, frames): `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧵️bridge/📤️shell-to-gateway/🦀️.rs`
- `GatewayToShell` (command, command): `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧵️bridge/📥️gateway-to-shell/🦀️.rs`
- `ArtifactEvent` (message, archive, payload): `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/📡️actor-message-bytes-status-and-events/🦀️.rs`
- `ArtifactActorMsg` (message, archive, payload, pack, spr): `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🗄️persistence-binding-actor-config-and-messages/🦀️.rs`
- `RawFixtureInbound` (frame_bytes): `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🦀️.rs`
- `DurableBoundOneItemOutcomeV1` (next_clock_canonical_json, edit_canonical_json, post_snapshot_pack): `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/📜️wire/📥️lifted/🗄️durable-group/📋️outcome-and-journal-receipt-types/🦀️.rs`
- `DurableUnboundOneItemOutcomeV1` (next_clock_canonical_json, edit_without_group_canonical_json, post_snapshot_pack): `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/📜️wire/📥️lifted/🗄️durable-group/📋️outcome-and-journal-receipt-types/🦀️.rs`
- `DurableOwnedGroupMemberV1` (recovery_pack): `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/📜️wire/📥️lifted/🗄️durable-group/🧾️group-schema-constants-anchors-and-decision-errors/🦀️.rs`
- `InferenceBridgeItem` (payload): `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/💼️jobs/💡️infer/🦀️.rs`
- `JobCheckpointEntry` (input, checkpoint): `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/💼️jobs/🦀️.rs`
- `InstanceCheckpoint` (document_pack): `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/📸️checkpoint/🦀️.rs`
- `TaskRestart` (command): `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/📸️checkpoint/🦀️.rs`
- `HttpResponseWire` (body): `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐host/🦀️.rs`
- `IoIdentifyFilter` (payload): `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐host/🦀️.rs`
- `WireArtifactInferenceRequest` (policy, previous_state, canonical_payload): `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️builder/🔌️program/🛬️lifted/💡️inference/🦀️.rs`
- `WireArtifactInferenceResult` (policy, previous_state, canonical_payload): `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️builder/🔌️program/🛬️lifted/💡️inference/🦀️.rs`
- `WireArtifactMutationPlanRequest` (snapshot_pack, payload): `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📇️registration/🦀️.rs`
- `WireArtifactMutationPlanResult` (owner_ops): `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📇️registration/🦀️.rs`
- `ChildEmit` (ops): `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📨️emission/🦀️.rs`
- `ChildEmitGenesis` (initial_pack): `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📨️emission/🦀️.rs`
- `ProvisionalChildLeaf` (child_ops): `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📨️emission/🦀️.rs`
- `SeededInferenceRequest` (checkpoint): `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🛬️lifted/💡️inference/🧵️job-service/🦀️.rs`
- `HttpResponseWire` (body): `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/⚡️effects/🎛️async-effect-executor/🦀️.rs`
- `HostArtifactMutationPlanRequest` (snapshot_pack, payload): `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧭️routers/🎯️mutation-router/🦀️.rs`
- `HostArtifactMutationPlanResult` (owner_ops): `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧭️routers/🎯️mutation-router/🦀️.rs`
- `InferenceRouteRequest` (policy, previous_state, canonical_payload): `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧭️routers/💡️inference-router/🦀️.rs`
- `ComposeInput` (key, sources): `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧭️routers/🚪️io-router/🦀️.rs`
- `OwnedRestoreInput` (state): `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧠️interpreter/🏃️runtime/📥️snapshot-operation-and-input-records/🦀️.rs`
- `OwnedPending` (retained_input): `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧠️interpreter/🏃️runtime/🛰️owned-operation-and-guest-instance/🦀️.rs`
- `OwnedStage` (input, output): `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧠️interpreter/🏃️runtime/🛰️owned-operation-and-guest-instance/🦀️.rs`
- `JobStep` (progress, output, error): `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️guest-contract/🦀️.rs`
- `CodecInput` (pack, spr, ops): `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️schema/🔁️persistent-local/🦀️.rs`
- `CodecPair` (pack, spr): `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️schema/🔁️persistent-local/🦀️.rs`
- `JobStep` (progress, output, error): `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️schema/🔁️persistent-local/🦀️.rs`
- `RestoreInput` (state): `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️schema/🔁️persistent-local/🦀️.rs`
- `SnapshotFile` (bytes, diagnostics): `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️schema/🪶️sqlite/🦀️.rs`
- `SnapshotInput` (payload): `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️schema/🪶️sqlite/🦀️.rs`
- `SnapshotPayload` (bytes, diagnostics): `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️schema/🪶️sqlite/🦀️.rs`
- `SnapshotRejection` (diagnostics): `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️schema/🪶️sqlite/🦀️.rs`

## Conditions before code
Added by the independent review (by reading and grep). The byte boundary is its own stage after the landing.

1. `ToValue for [T; N]` calls `as_slice().to_value()` (`value/codec/container-codecs`), so a `u8` hook on `[T]` also turns every `[u8; N]` hash, id and digest into Bytes, while `FromValue for [T; N]` accepts only `Array` in both forms. Keep `[T; N]` on `Array` explicitly, or add it to the blast radius.
2. Digests over the value tree change for values holding bytes: media `fingerprint` (Bytes is tag 6, Array tag 7, `manifest/media`) and store `edit_digest` (`store/ledger`). Settle whether the edit digest is persisted or compared across builds.
3. Dictionary native JSON (`value/dictionary/native-json`) tags Bytes as "bytes" and Array as "array": the stored form changes.
4. Every TypeScript reader of a listed field must accept a base64 string: `Uint8Array.from(string)` or a `number[]` type silently yields zeros.
5. JSON schemas declaring integer items with maximum 255 (about 58 places) reject the string form: change them with the fixtures.
6. `value_shape_at_path` and `value_at_path` of `Vec<u8>` must agree with `to_value` (Bytes, not Array).
7. Hand-written `to_value` sites with byte fields the derive scan misses: replication wire local-interaction (`bytes`), foreign mutation (`payload`), causal transition (`payload`).

Not checked, to be checked before code: Pack typed-record encode against specs that declare a byte field as a list; hand-written `DslValue::Array` readers beyond the dictionary.

## Review by a29f6806373453bf7 (13:10): the list is not complete; settle before any code
1. `[T; N]` encodes through the slice code: the `u8` hook would also turn every `[u8; N]` hash, id and digest into bytes (base64 in JSON), while decoding `[T; N]` accepts only arrays.
2. The media fingerprint and the store's edit digest change for values holding bytes (persistence of the edit digest not checked).
3. Dictionary native JSON would tag the same data `bytes` instead of `array`.
4. TypeScript readers expecting `number[]` could read zeros from a string; about 58 JSON schema places declare bytes as integer lists.
5. Path access would still report byte fields as arrays.
