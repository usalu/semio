# Editors that keep a replaced document but could not replay it (2026-12-28)

## Fault

Every whole-document load over a document that holds work (example switch, import, any `Effect::LoadDocument`) keeps the replaced document in the history so undo returns to it (`keep_load_effect`). That kept document is written without a history head, so reopening it replays the history. The default document-store catalog of `ArtifactApp`, `ArtifactEditor` and `ArtifactViewer` was `bounded_artifact_store_owners`, which installs no replay producer: undo failed with "initialization requires its original installed native semantic producer" and the edit was lost. History edits (supersessions) need the same producer.

## Root and repair: prepared, NOT in the live tree

The change (three trait defaults to `cold_replay_document_store_owners`, `type Mutation` gains `Sync`) was applied, checked on the fleet and then taken back on 2026-12-28 because the plugins could not be checked. Re-apply with `python3 -I 🐍️replay-default.py apply` (undo with `revert`); law: `repo tools exec --light bun -- test <ticket>/🧪️replay-owners.ts`, whose default test fails until the change is applied.

Block is unaffected: its six surfaces override the catalog themselves.

### What the fleet check showed

`repo fleet run cargo check --on=any --lib -- <workspace>`

| Workspace | Worker | Result |
| --- | --- | --- |
| `🕸️dag` artifact | g1-m11 | stopped in `semio-plugin-retained-command` and `semio-os-infinite-world-scene` (others' unfinished edits) |
| `🗄️stdio` `🎒️zip` | g1-m15 | `semio-plugin-decl-app` (the `ArtifactApp` default and `Sync` bound) checked without error; `semio-plugin-decl-surface` had one error, a missing `admit_paged_file_action`, not from this change, and none in the editor or viewer trait defaults |
| `🗄️stdio` `🎒️zip` | g1-m06 | stopped in `semio-os-store-operation-wire`; that worker's copy of the file differed from this machine's |

No plugin crate was reached, so the `Sync` bound is unproven against any plugin mutation. The live tree changed under every run.

Member stores are not covered: `SemioMemberStoreProducer` has a bounded arm without replay (`🧿️semio/…/✉️base/🦀️.rs`). Not examined here.

## Editors affected (89 besides block; 134 viewers likewise)

`*` marks the 20 whose editor issues a whole-document load itself; the others reach it through shell import or restore. Derived by scanning source, not by running each editor.

- **✒️writer** (1): ✒️writer `WriterPlayApp` *
- **🌿️vcs** (1): 🌿️vcs `VcsPlayApp` *
- **🎞️animate** (1): 🎬️presentation `AnimatePresentationPlayApp` *
- **🎪️demonstrator** (1): 🎪️playground `PlaygroundEditor`
- **🎬️sequence** (1): 🎬️sequence `SequencePlayApp` *
- **🏛️architect** (1): 🏛️program `ArchitectPlayApp` *
- **💡️reasoning** (1): 🔌️wires `ReasoningWiresPlayApp` *
- **📋️forms** (1): 📋️forms `FormsPlayApp`
- **📐️cad** (1): 📐️cad `CadPlayApp` *
- **📖️playbook** (2): 📖️playbook `PlaybookPlayApp` *, 🧩️extensions `ModuleApp`
- **📜️imperative** (1): 📜️procedure `ImperativePlayApp` *
- **🕸️dag** (1): 🕸️dag `DagPlayApp` *
- **🖍️draw** (1): 🖍️drawing `DrawingPlayApp` *
- **🗄️stdio** (74): ☁️las/🎩️header `LasAnyEditor`, 🌐️html `HtmlEditor` *, 🌦️epw `EpwEditor`, 🎒️zip/🌐️iso21320 `ZipIso21320Editor`, 🎒️zip/🧱️base `ZipAnyEditor`, 🎞️gif `Gif87aEditor`, 🎞️gif/🧱️base `Gif89aEditor`, 🎥️mp4 `Mp4Editor`, 🎨️svg/🔬️tiny `SvgTinyEditor`, 🎨️svg/🔰️basic `SvgBasicEditor`, 🎨️svg/🧱️base `SvgAnyEditor`, 🎵️mp3 `Mp3Editor`, 🏗️ifc `Ifc4AnyEditor`, 🏗️ifc/🏢️cobie `Ifc2x3CobieEditor`, 🏗️ifc/🤝️cv20 `Ifc2x3Cv20Editor`, 🏗️ifc/🧮️sav `Ifc2x3SavEditor`, 🏗️ifc/🧱️base `Ifc2x3AnyEditor`, 🏗️ifc `Ifc4x3AnyEditor`, 💬️bcf/🖊️markup `BcfAnyEditor`, 📊️csv `CsvEditor` *, 📐️step/1️⃣cc1 `StepCc1Editor`, 📐️step/2️⃣cc2 `StepCc2Editor`, 📐️step/3️⃣cc3 `StepCc3Editor`, 📐️step/4️⃣cc4 `StepCc4Editor`, 📐️step/5️⃣cc5 `StepCc5Editor`, 📐️step/6️⃣cc6 `StepCc6Editor`, 📐️step/🧱️base `StepAnyEditor`, 📑️tsv `TsvEditor` *, 📚️idml `IdmlEditor`, 📜️docx/📏️strict `DocxStrictEditor`, 📜️docx/🔄️transitional `DocxTransitionalEditor`, 📜️docx/🧱️base `DocxEditor`, 📝️md `MdEditor` *, 📰️xml/✅️valid `XmlValidEditor` *, 📰️xml/🧱️base `XmlAnyEditor` *, 📷️png `PngEditor`, 📸️jpg/🧱️baseline `JpgBaselineEditor`, 📸️jpg/🧾️document `JpgAnyEditor`, 📼️avi/🎛️hdrl `AviEditor`, 📽️pptx/🌉️transitional `PptxTransitionalEditor`, 📽️pptx/🔒️strict `PptxStrictEditor`, 📽️pptx/🧱️base `PptxEditor`, 🔊️wav `WavEditor`, 🔤️txt `TxtEditor` *, 🔺️stl `StlAnyEditor`, 🖊️dwg `$editor`, 🖋️dxf/📰️header `DxfAnyEditor`, 🖼️tiff/🧱️baseline `TiffBaselineEditor`, 🖼️tiff/🧾️document `TiffAnyEditor`, 🗜️deflate `DeflateEditor`, 🗽️obj/📐️geometry `ObjAnyEditor`, 🧊️gltf/♾️any `GltfAnyEditor`, 🧱️ply `PlyAnyEditor`, 🧾️json/🛜️i-json `JsonIJsonEditor` *, 🧾️json/🧱️base `JsonAnyEditor` *, 🧿️semio/✉️base `SemioAnyEditor`, 🧿️semio/🌊️flow `SemioFlowEditor`, 🧿️semio/🎞️animation `SemioAnimationEditor`, 🧿️semio/🎬️video `SemioVideoEditor`, 🧿️semio/📊️table `SemioTableEditor`, 🧿️semio/📐️cad `SemioCadEditor`, 🧿️semio/📑️document `SemioDocumentEditor`, 🧿️semio/📦️object `SemioObjectEditor`, 🧿️semio/📽️presentation `SemioPresentationEditor`, 🧿️semio/🔊️audio `SemioAudioEditor`, 🧿️semio/🔢️value `SemioValueEditor`, 🧿️semio/🔤️text `SemioTextEditor`, 🧿️semio/🔺️mesh `SemioMeshEditor`, 🧿️semio/🕸️graph `SemioGraphEditor`, 🧿️semio/🖊️drawing `SemioDrawingEditor`, 🧿️semio/🖼️image `SemioImageEditor`, 🧿️semio/🧊️brep `SemioBrepEditor`, 🧿️semio/🧰️kit `SemioKitEditor`, 🪟️bmp `BmpEditor`
- **🪐️space** (1): 🏠️home `HomeApp`
