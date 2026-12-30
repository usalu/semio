# Receiver and codec pairings corrected

82 declarations in 82 files. Each declared the full Pack receiver (`original_pack_value_operation_receiving!`), or for `FormsConfigMutation` the ordinal receiver, while its `OpBinary` writes other bytes.
`wire` rows now use `…(T, raw)`; all other rows use `original_decoded_operation_receiving!`.

| Vocabulary | Codec | File |
|---|---|---|
| `RemodelingTransientMutation` | macro-generated JSON codec (transient_root!) | `✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🫧️transient/🦀️.rs` |
| `FlowMutation` | own codec (JSON, text or binary) | `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/🧬️mutations/🦀️.rs` |
| `NormViewportWindowConfigMutation` | variant-ordinal record codec | `✏️s/🔌️plugins/📕️norm/🪟️viewport/🎚️config/🚪️io/💾️binary/🧬️mutations/🦀️.rs` |
| `NormResultsWindowConfigMutation` | variant-ordinal record codec | `✏️s/🔌️plugins/📕️norm/🪟️results/🎚️config/🚪️io/💾️binary/🧬️mutations/🦀️.rs` |
| `$mutation` | tagged wire value | `✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🖥️app-surface/🫧️live-lanes/🧱️lane-stores/🦀️.rs` |
| `PlaygroundMutation` | own codec (JSON, text or binary) | `✏️s/🔌️plugins/🎪️demonstrator/🗿️artifacts/🎪️playground/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🦀️.rs` |
| `BcfMutation` | own codec (JSON, text or binary) | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💬️bcf/🏅️standards/🔖️2.1/🪆️subsets/🖊️markup/🧬️schema/🧬️mutations/🦀️.rs` |
| `StlMutation` | own codec (JSON, text or binary) | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔺️stl/🏅️standards/🔖️ascii/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🦀️.rs` |
| `AviMutation` | tagged wire value | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📼️avi/🏅️standards/🔖️1.0/🪆️subsets/🎛️hdrl/🧬️schema/🧬️mutations/🦀️.rs` |
| `DxfMutation` | own codec (JSON, text or binary) | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖋️dxf/🏅️standards/🔖️r12/🪆️subsets/📰️header/🧬️schema/🧬️mutations/🦀️.rs` |
| `IfcMutation` | own codec (JSON, text or binary) | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🦀️.rs` |
| `Ifc2x3Mutation` | own codec (JSON, text or binary) | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧬️schema/🧬️mutations/🦀️.rs` |
| `EpwMutation` | tagged wire value | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🌦️epw/🏅️standards/🔖️energyplus/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🦀️.rs` |
| `WavMutation` | tagged wire value | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔊️wav/🏅️standards/🔖️riff-pcm/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🦀️.rs` |
| `BmpMutation` | own codec (JSON, text or binary) | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🪟️bmp/🏅️standards/🔖️v3/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🦀️.rs` |
| `Mp3Mutation` | tagged wire value | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎵️mp3/🏅️standards/🔖️mpeg1-layer3/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🦀️.rs` |
| `SvgMutation` | tagged wire value | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎨️svg/🏅️standards/🔖️1.1/🪆️subsets/🧱️base/🧬️schema/🧬️mutations/🦀️.rs` |
| `SvgBasicMutation` | tagged wire value | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎨️svg/🏅️standards/🔖️1.1/🪆️subsets/🔰️basic/🧬️schema/🧬️mutations/🦀️.rs` |
| `SvgTinyMutation` | tagged wire value | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎨️svg/🏅️standards/🔖️1.1/🪆️subsets/🔬️tiny/🧬️schema/🧬️mutations/🦀️.rs` |
| `JpgMutation` | own codec (JSON, text or binary) | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🧬️schema/🧬️mutations/🦀️.rs` |
| `SemioDrawingMutation` | own codec (JSON, text or binary) | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🧬️schema/🧬️mutations/🦀️.rs` |
| `SemioAnimationMutation` | own codec (JSON, text or binary) | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🎞️animation/🧬️schema/🧬️mutations/🦀️.rs` |
| `SemioTextMutation` | own codec (JSON, text or binary) | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔤️text/🧬️schema/🧬️mutations/🦀️.rs` |
| `SemioCadMutation` | own codec (JSON, text or binary) | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📐️cad/🧬️schema/🧬️mutations/🦀️.rs` |
| `SemioTableMutation` | own codec (JSON, text or binary) | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📊️table/🧬️schema/🧬️mutations/🦀️.rs` |
| `SemioMeshMutation` | own codec (JSON, text or binary) | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔺️mesh/🧬️schema/🧬️mutations/🦀️.rs` |
| `SemioObjectMutation` | own codec (JSON, text or binary) | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📦️object/🧬️schema/🧬️mutations/🦀️.rs` |
| `SemioPresentationMutation` | own codec (JSON, text or binary) | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📽️presentation/🧬️schema/🧬️mutations/🦀️.rs` |
| `SemioVideoMutation` | own codec (JSON, text or binary) | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🎬️video/🧬️schema/🧬️mutations/🦀️.rs` |
| `SemioKitMutation` | own codec (JSON, text or binary) | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧰️kit/🧬️schema/🧬️mutations/🦀️.rs` |
| `SemioBrepMutation` | own codec (JSON, text or binary) | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🧬️schema/🧬️mutations/🦀️.rs` |
| `SemioImageMutation` | own codec (JSON, text or binary) | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧬️schema/🧬️mutations/🦀️.rs` |
| `SemioMutation` | own codec (JSON, text or binary) | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/✉️base/🧬️schema/🧬️mutations/🦀️.rs` |
| `SemioAudioMutation` | own codec (JSON, text or binary) | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔊️audio/🧬️schema/🧬️mutations/🦀️.rs` |
| `SemioDocumentMutation` | own codec (JSON, text or binary) | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📑️document/🧬️schema/🧬️mutations/🦀️.rs` |
| `SemioValueMutation` | own codec (JSON, text or binary) | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔢️value/🧬️schema/🧬️mutations/🦀️.rs` |
| `HtmlMutation` | own codec (JSON, text or binary) | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🌐️html/🏅️standards/🔖️5/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🦀️.rs` |
| `StepMutation` | own codec (JSON, text or binary) | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/🏅️standards/🔖️ap214/🪆️subsets/🧱️base/🧬️schema/🧬️mutations/🦀️.rs` |
| `PptxMutation` | tagged wire value | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📽️pptx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧬️mutations/🦀️.rs` |
| `PptxStrictMutation` | tagged wire value | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📽️pptx/🏅️standards/🔖️ecma-376/🪆️subsets/🔒️strict/🧬️schema/🧬️mutations/🦀️.rs` |
| `XmlValidMutation` | tagged wire value | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/✅️valid/🧬️schema/🧬️mutations/🦀️.rs` |
| `XmlMutation` | tagged wire value | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🧬️schema/🧬️mutations/🦀️.rs` |
| `MdMutation` | own codec (JSON, text or binary) | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📝️md/🏅️standards/🔖️commonmark/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🦀️.rs` |
| `TiffMutation` | own codec (JSON, text or binary) | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖼️tiff/🏅️standards/🔖️6.0/🪆️subsets/🧾️document/🧬️schema/🧬️mutations/🦀️.rs` |
| `TiffBaselineMutation` | tagged wire value | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖼️tiff/🏅️standards/🔖️6.0/🪆️subsets/🧱️baseline/🧬️schema/🧬️mutations/🦀️.rs` |
| `TxtMutation` | own codec (JSON, text or binary) | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔤️txt/🏅️standards/🔖️utf-8/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🦀️.rs` |
| `IdmlMutation` | own codec (JSON, text or binary) | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📚️idml/🧬️schema/🧬️mutations/🦀️.rs` |
| `PngMutation` | own codec (JSON, text or binary) | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📷️png/🏅️standards/🔖️1.2/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🦀️.rs` |
| `DwgMutation` | tagged wire value | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🦀️.rs` |
| `JsonMutation` | tagged wire value | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧾️json/🏅️standards/🔖️rfc8259/🪆️subsets/🧱️base/🧬️schema/🧬️mutations/🦀️.rs` |
| `JsonIJsonMutation` | tagged wire value | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧾️json/🏅️standards/🔖️rfc8259/🪆️subsets/🛜️i-json/🧬️schema/🧬️mutations/🦀️.rs` |
| `WorksheetPinMutation` | bare wire value | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/📌️worksheet-pin/🎚️config.rs` |
| `PlyMutation` | own codec (JSON, text or binary) | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧱️ply/🏅️standards/🔖️1.0/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🦀️.rs` |
| `DocxStrictMutation` | tagged wire value | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📜️docx/🏅️standards/🔖️ecma-376/🪆️subsets/📏️strict/🧬️schema/🧬️mutations/🦀️.rs` |
| `DocxMutation` | own codec (JSON, text or binary) | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📜️docx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧬️mutations/🦀️.rs` |
| `PdfPresenceMutation` | variant-ordinal record codec | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/👥️presence/🧬️schema/🧬️mutations/🦀️.rs` |
| `PdfViewTransientMutation` | variant-ordinal record codec | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🫧️transient/🧬️schema/🧬️mutations/🦀️.rs` |
| `LasMutation` | own codec (JSON, text or binary) | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/☁️las/🏅️standards/🔖️1.0/🪆️subsets/🎩️header/🧬️schema/🧬️mutations/🦀️.rs` |
| `GltfMutation` | own codec (JSON, text or binary) | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/🧬️mutations/🦀️.rs` |
| `CsvMutation` | own codec (JSON, text or binary) | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📊️csv/🏅️standards/🔖️rfc4180/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🦀️.rs` |
| `TsvMutation` | tagged wire value | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📑️tsv/🏅️standards/🔖️iana/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🦀️.rs` |
| `Wfc3dTransientMutation` | variant-ordinal record codec | `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🫧️transient/🧬️schema/🧬️mutations/🦀️.rs` |
| `Grid3dWindowConfigMutation` | own codec (JSON, text or binary) | `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🪟️window/🦀️.rs` |
| `Grid3dTransientMutation` | variant-ordinal record codec | `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🫧️transient/🧬️schema/🧬️mutations/🦀️.rs` |
| `BitmapOutputWindowConfigMutation` | own codec (JSON, text or binary) | `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🧩️output/🎚️config/🦀️.rs` |
| `BitmapInputWindowConfigMutation` | own codec (JSON, text or binary) | `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️input/🎚️config/🦀️.rs` |
| `BitmapTransientMutation` | variant-ordinal record codec | `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🫧️transient/🧬️schema/🧬️mutations/🦀️.rs` |
| `Wfc2dTransientMutation` | variant-ordinal record codec | `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🫧️transient/🧬️schema/🧬️mutations/🦀️.rs` |
| `Grid2dWindowConfigMutation` | own codec (JSON, text or binary) | `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🪟️window/🦀️.rs` |
| `Grid2dTransientMutation` | variant-ordinal record codec | `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🫧️transient/🧬️schema/🧬️mutations/🦀️.rs` |
| `GridWindowConfigMutation` | own codec (JSON, text or binary) | `✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🔢️grid/🎚️config/🦀️.rs` |
| `ShootingTransientMutation` | macro-generated JSON codec (transient_root!) | `✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🫧️transient/🦀️.rs` |
| `LayoutConfigMutation` | bare wire value | `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/🦀️.rs` |
| `FemGumballTransientMutation` | macro-generated JSON codec (transient_root!) | `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🫧️transient/🦀️.rs` |
| `ModulePayloadMutation` | own codec (JSON, text or binary) | `✏️s/🔌️plugins/📖️playbook/🧩️extensions/🌀️procedural/🧬️schema/🧬️mutations/🦀️.rs` |
| `LowpolyTransientMutation` | macro-generated JSON codec (transient_root!) | `✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖌️session/🦀️.rs` |
| `EnergyModelViewerWindowConfigMutation` | bare wire value | `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎭️modes/👁️view/🪟️windows/🧊️model/🎚️config/🚪️io/💾️binary/🧬️mutations/🦀️.rs` |
| `EnergyResultsWindowConfigMutation` | bare wire value | `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📈️results/🎚️config/🚪️io/💾️binary/🧬️mutations/🦀️.rs` |
| `EnergyModelWindowConfigMutation` | bare wire value | `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️model/🎚️config/🚪️io/💾️binary/🧬️mutations/🦀️.rs` |
| `TransferMutation` | own codec (JSON, text or binary) | `🧰️framework/🛍️products/💻️os/🔨️modules/🚪️io/🧪️tests/🪶️transfer/🦀️.rs` |
| `HashMutation` | own codec (JSON, text or binary) | `🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/🧪️tests/🔬️unit/🗝️hash-projection-and-recovery-fixtures/🦀️.rs` |
| `FormsConfigMutation` | own codec (JSON, text or binary) | `✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/🎚️config/🚪️io/💾️binary/🧬️mutations/🦀️.rs` |

`FormsConfigMutation` used the ordinal receiver for operation text; the other 81 used the full Pack receiver.

## Cause

A stored history holds each operation as the bytes of `OpBinary::encode_op` (`artifact_persisted_binary_operation!`). A load reads them through `OpBinaryReceiving`, declared separately. The Pack receiver checks the header CRC at offset 20 before the magic, so foreign bytes read as `checksum mismatch in header at offset 20`. Nothing is torn, concatenated or rewritten.

## Stored and published documents

- The stored bytes are the codec's own output, so they are intact. A build with the corrected receiver reads them as they are: no conversion, no compatibility layer. This is proven from source and, for glTF, by the receive law; it has not been replayed against an archive captured from a browser.
- A drawing that failed to load is not written to (`Nothing is written to it meanwhile`), so its edits are still in browser storage. `Open the previous copy` creates a new drawing and leaves the original.
- The published draw site uses `DrawingMutation` (variant-ordinal codec, ordinal receiver) and two window configurations (Pack codec, Pack receiver). Current source pairs them correctly and the law covers them. The published binary itself has not been exercised.

## Guard

`🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/🫴️receiving/🧪️tests/🔀️codec-pairing/🟦️.test.ts` resolves the codec behind every receiver declaration in shipped sources and refuses a mispairing. It reads sources; it does not execute codecs. The pairing is not enforced by the type system.

## Still open

When a history cannot be read, the offered `previous copy` is one stored revision back. After a first edit that is the empty document. Offering the readable prefix needs a salvage mode in persisted history hydration (stop at the first operation that does not decode, keep the edits before it) and is not implemented.
