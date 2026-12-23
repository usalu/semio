//! 🚪️ IO s.cad (1/✳️any) — registration now flows through 🎹️composer::register
//! (called once from ⚙️engine::register), not per-leaf register().

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

pub use semio_s_artifact_cad_cad_spatial_archive as spatial;

//#region 🧩️Modules
#[path = "."]
pub mod import {
    #[path = "."]
    pub mod deserializers {
        #[path = "."]
        pub mod artifacts {
            #[path = "."]
            pub mod json {
                #[path = "."]
                pub mod v_rfc8259 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📥️import/🧩️deserializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
        }
    }
}
#[path = "."]
pub mod export {
    #[path = "."]
    pub mod serializers {
        #[path = "."]
        pub mod artifacts {
            #[path = "."]
            pub mod json {
                #[path = "."]
                pub mod v_rfc8259 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📤️export/🧵️serializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
        }
    }
}
//#endregion 🧩️Modules

pub fn import_stdio_kinds() -> &'static [&'static str] {
    &["stdio.json"]
}
pub fn export_stdio_kinds() -> &'static [&'static str] {
    &["stdio.json"]
}
pub fn cad_to_wire(from: &semio_s_artifact_cad_cad_model::snapshot::CadSnapshot) -> Vec<u8> {
    pack::snapshot::ArtifactPack::encode_pack(from)
}
pub fn cad_from_wire(bytes: &[u8]) -> Result<semio_s_artifact_cad_cad_model::snapshot::CadSnapshot, store::PackError> {
    <semio_s_artifact_cad_cad_model::snapshot::CadSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes)
}
//#region 🎹️DerivedComposition
pub mod derived_composition {
    use crate::CadAnalyzer;
    use semio_s_artifact_cad_cad_model::snapshot::CadSnapshot;
    use {semio_plugin::io::AnalyzeSource,semio_plugin::ArtifactComposition,semio_plugin::io::ComposeError,semio_plugin::io::ComposeSource,semio_plugin::io::Composition,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

    const DIALECT: Dialect = Dialect { artifact_kind: "s.cad.cad", standard: StandardId("1"), subset: SubsetId("*") };
    const DEP_JSON: Dialect = Dialect { artifact_kind: "s.stdio.json", standard: StandardId("rfc8259"), subset: SubsetId("*") };

    pub struct CadComposerComposition;

    impl ArtifactComposition for CadComposerComposition {
        type Snapshot = CadSnapshot;
        const WRITES: Dialect = DIALECT;

        fn reads() -> &'static [Dialect] {
            &[DIALECT, DEP_JSON]
        }

        fn compose(sources: &[ComposeSource<'_>]) -> Result<Composition<Self::Snapshot>, ComposeError> {
            for source in sources {
                if source.dialect == DIALECT {
                    let native = match &source.payload {
                        AnalyzeSource::Text(t) => AnalyzeSource::Text(t),
                        AnalyzeSource::Binary(b) => AnalyzeSource::Binary(b),
                    };
                    let analysis = CadAnalyzer::analyze(&[native]);
                    if let Some(snapshot) = analysis.parts.snapshot {
                        return Ok(Composition { snapshot, confidence: analysis.confidence, diagnostics: analysis.diagnostics });
                    }
                }
                if source.dialect == DEP_JSON {
                    let text: Option<String> = match &source.payload {
                        AnalyzeSource::Text(t) => Some(t.to_string()),
                        AnalyzeSource::Binary(b) => std::str::from_utf8(b).ok().map(|s| s.to_string()),
                    };
                    if let Some(text) = text {
                        if let Ok(snapshot) = crate::import::deserializers::artifacts::json::v_rfc8259::any::deserialize_text(&text) {
                            return Ok(Composition { snapshot, confidence: semio_plugin::io::Confidence::Medium, diagnostics: Vec::new() });
                        }
                    }
                }
            }
            Err(ComposeError { message: "CadComposerComposition: no source in a known read dialect".into(), diagnostics: Vec::new() })
        }
    }
}
pub use derived_composition::*;
//#endregion 🎹️DerivedComposition

//#region 🚪️DerivedIoRegistry
// 🐛️ Relocated verbatim from the deleted `⚙️engine/🦀️.rs` (ticket
// 26/08/12/ENGINELESS-ARTIFACTS-AND-APP-STATE-MACHINES) -- io_registry/ComposerEntry wiring is
// io by definition (rule 5), not artifact-engine compute. The artifact root
// (`🗿️artifacts/📐️cad/🦀️.rs`)'s own shadowing `io_registry` wrapper module and
// `declaration()`'s `.composers(...)` call were repointed here.
pub mod io_registry {
    use crate::CadBuilder as CadAnyBuilder;
    use crate::CadComposer as CadAnyComposer;
    use {semio_plugin::composer_entry_of,semio_plugin::ArtifactBuilder,semio_plugin::io::ComposeError,semio_plugin::io::ComposedArtifact,semio_plugin::io::ComposerEntry,semio_framework_artifact_reference::Dialect,semio_plugin::io::ErasedComposeSource,semio_plugin::io::IoPayload,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
    use std::sync::OnceLock;

    static ENTRIES: OnceLock<Vec<ComposerEntry>> = OnceLock::new();

    //#region 🔖️ExportEntries
    /// 🗄️ Ticket 26/08/10/STDIO-ARTIFACTS-AND-IO W15: the typed registry (W11-W14) only ever grew
    /// IMPORT-direction entries (each composer's own `reads()`) -- nothing registers the REVERSE
    /// ("this domain artifact can be exported AS format Y"), because `ArtifactComposer` only models
    /// "produce my own snapshot." These entries wrap the artifact's EXISTING `🚪️io/📤️export/🧵️serializers`
    /// leaves (which already convert this artifact's snapshot straight to target-format bytes/text) as
    /// their own `ComposerEntry` rows: `writes` = the target format's dialect, `reads` = just this
    /// artifact's own dialect. `register_composer_entries` already inserts BOTH an Import key (target
    /// reads from us) and an Export key (we export to target) per entry, so no framework change was
    /// needed, only populating the missing direction. Generated by generators/w15_add_export_entries.py
    /// -- hand-validated pattern on note/json first (see that file's own tests), pilot kept as reference.
    const CAD_DIALECT: Dialect = Dialect { artifact_kind: "s.cad.cad", standard: StandardId("1"), subset: SubsetId("*") };
    const CAD_JSON_BRIDGE_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.json", standard: StandardId("rfc8259"), subset: SubsetId("*") };

    fn rebuild_native_snapshot(sources: &[ErasedComposeSource]) -> Result<semio_s_artifact_cad_cad_model::snapshot::CadSnapshot, ComposeError> {
        if let Some(source) = sources.iter().find(|s| s.dialect == CAD_DIALECT) {
            let builder = match &source.payload {
                IoPayload::Text(t) => CadAnyBuilder::from_text(t).map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() })?,
                IoPayload::Binary(b) => CadAnyBuilder::from_binary(b).map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() })?,
            };
            return builder.build().map_err(|diagnostics| ComposeError { message: "CadComposer export: build() failed".into(), diagnostics });
        }
        if let Some(source) = sources.iter().find(|s| s.dialect == CAD_JSON_BRIDGE_DIALECT) {
            let text = match &source.payload {
                IoPayload::Text(t) => t.clone(),
                IoPayload::Binary(b) => String::from_utf8_lossy(b).into_owned(),
            };
            return crate::import::deserializers::artifacts::json::v_rfc8259::any::deserialize_text(&text).map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() });
        }
        Err(ComposeError { message: "CadComposer export: no native or json-bridge source provided".into(), diagnostics: Vec::new() })
    }
    const EXPORT_JSON_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.json", standard: StandardId("rfc8259"), subset: SubsetId("*") };
    fn compose_export_json(sources: &[ErasedComposeSource]) -> semio_plugin::io::ComposeFuture<'_> {
        Box::pin(async move {
            let snapshot = rebuild_native_snapshot(sources)?;
            let text = crate::export::serializers::artifacts::json::v_rfc8259::any::serialize_text(&snapshot).map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() })?;
            Ok(ComposedArtifact { dialect: EXPORT_JSON_DIALECT, payload: IoPayload::Text(text), diagnostics: Vec::new(), confidence: semio_plugin::io::Confidence::Medium })
        })
    }
    //#endregion 🔖️ExportEntries

    pub fn entries() -> &'static [ComposerEntry] {
        ENTRIES
            .get_or_init(|| {
                vec![
                    composer_entry_of::<CadAnyComposer>(),
                    ComposerEntry { writes: EXPORT_JSON_DIALECT, reads: &[CAD_DIALECT], compose: compose_export_json },
                ]
            })
            .as_slice()
    }
}
//#endregion 🚪️DerivedIoRegistry

//#region 🌉️SolidExport
// 🐛️ Relocated from the deleted `⚙️engine/🦀️.rs` (ticket
// 26/08/12/ENGINELESS-ARTIFACTS-AND-APP-STATE-MACHINES) -- native-geometry solid export bridging
// to stdio's real semio/mesh + semio/brep codecs is io by definition (rule 5), not artifact-engine
// compute.
use semio_framework_value::DslValue;
use semio_framework::mesh_io::MeshImporter;
use semio_plugin::{ArtifactDeserializer, ArtifactSerializer};
use semio_s_artifact_stdio_obj::standards::v3_0::engine::encode_obj;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use semio_s_artifact_stdio_semio_brep_export::serializers::artifacts::step::v_ap214::any::SemioBrepToStep;
use semio_s_artifact_stdio_semio_brep_import::deserializers::artifacts::step::v_ap214::any::SemioBrepFromStep;
use semio_framework_3d_brep_engine::{Brep, BrepKernel, GeometryHandle};
use semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot;
#[cfg(test)]
use semio_s_artifact_stdio_semio_mesh_export::serializers::artifacts::gltf::v2_0::any::SemioMeshToGltf;
use semio_s_artifact_stdio_semio_mesh_export::serializers::artifacts::obj::v3_0::any::SemioMeshToObj;
use semio_s_artifact_stdio_semio_mesh_export::serializers::artifacts::stl::v_ascii::any::SemioMeshToStl;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioMesh, SemioMeshSnapshot, SemioPrimitive, SemioTopology, STDIO_SEMIOMESH_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_contract::part21::{parse_part21, write_part21};
use semio_s_artifact_stdio_step::StepSnapshot;
use semio_s_artifact_stdio_stl::standards::v_ascii::engine::encode_stl_binary;

/// 📤️ A native-geometry export ready to be wrapped into a `Effect::DownloadMediaExport`.
pub struct CadSolidExport {
    pub filename: String,
    pub data: DslValue,
    pub mime_type: String,
    pub encoding: Option<String>,
}

// 🌉️ Ticket 26/08/11/SEMIO-ARTIFACT-UNIFIED-IMPORT-EXPORT-AND-MEDIA-FORMAT-RETIREMENT W6: the
// deprecated framework format-enum layer is retired in favor of the plain `"s.stdio.<format>"`
// dialect id strings used throughout this ticket's io_dispatch/Dialect machinery.
pub const CAD_SOLID_EXPORT_DIALECT_OBJ: &str = "s.stdio.obj";
pub const CAD_SOLID_EXPORT_DIALECT_STL: &str = "s.stdio.stl";
pub const CAD_SOLID_EXPORT_DIALECT_STEP: &str = "s.stdio.step";
pub const CAD_SOLID_EXPORT_DIALECT_GLTF: &str = "s.stdio.gltf";
pub const CAD_SOLID_EXPORT_DIALECT_DWG: &str = "s.stdio.dwg";

/// 🧾️ One native-geometry export format: the single row the app manifest's format choice, the command's mapping, the downloaded file name, its media type and its payload encoding are all read from, so they cannot drift.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CadSolidExportFormat {
    pub id: &'static str,
    pub dialect: &'static str,
    pub extension: &'static str,
    pub mime_type: &'static str,
    pub binary: bool,
    pub label: &'static str,
}

/// 🧾️ Every native-geometry export format in the order the format choice offers it, the first being the default.
pub static CAD_SOLID_EXPORT_FORMATS: [CadSolidExportFormat; 5] = [
    CadSolidExportFormat { id: "step", dialect: CAD_SOLID_EXPORT_DIALECT_STEP, extension: "step", mime_type: "model/step", binary: false, label: "STEP" },
    CadSolidExportFormat { id: "obj", dialect: CAD_SOLID_EXPORT_DIALECT_OBJ, extension: "obj", mime_type: "model/obj", binary: false, label: "OBJ" },
    CadSolidExportFormat { id: "stl", dialect: CAD_SOLID_EXPORT_DIALECT_STL, extension: "stl", mime_type: "model/stl", binary: true, label: "STL" },
    CadSolidExportFormat { id: "gltf", dialect: CAD_SOLID_EXPORT_DIALECT_GLTF, extension: "gltf", mime_type: "model/gltf+json", binary: false, label: "glTF" },
    CadSolidExportFormat { id: "dwg", dialect: CAD_SOLID_EXPORT_DIALECT_DWG, extension: "dwg", mime_type: "image/vnd.dwg", binary: true, label: "DWG" },
];

/// 🧾️ The export format a choice id such as `"gltf"` names; `None` for an id the table does not hold.
pub fn cad_solid_export_format_of_id(id: &str) -> Option<&'static CadSolidExportFormat> {
    CAD_SOLID_EXPORT_FORMATS.iter().find(|format| format.id == id)
}

/// 🧾️ The export format a `s.stdio.<format>` dialect id names; `None` for a dialect the table does not hold.
pub fn cad_solid_export_format_of_dialect(dialect_id: &str) -> Option<&'static CadSolidExportFormat> {
    CAD_SOLID_EXPORT_FORMATS.iter().find(|format| format.dialect == dialect_id)
}

/// 🧾️ File extension for a `s.stdio.<format>` dialect id, as used in `export_solids_as`'s downloaded filename.
fn cad_solid_export_extension(dialect_id: &str) -> Option<&'static str> {
    cad_solid_export_format_of_dialect(dialect_id).map(|format| format.extension)
}

/// 📎️ MIME type for a `s.stdio.<format>` dialect id.
fn cad_solid_export_mime_type(dialect_id: &str) -> Option<&'static str> {
    cad_solid_export_format_of_dialect(dialect_id).map(|format| format.mime_type)
}

/// 🌉️ Tessellates every solid in `solids` (via the live kernel) into one `SemioMeshSnapshot` —
/// one `SemioMesh`/one `SemioPrimitive` per solid, real positions/normals carried, `uvs`/`colors`
/// left empty (the kernel's `MeshTransfer` carries neither). Solids that fail to tessellate or
/// tessellate to zero triangles are skipped (never a fabricated triangle); `None` only when NOT A
/// SINGLE solid produced real geometry.
fn semio_mesh_snapshot_from_solids(kernel: &mut Brep, solids: &[GeometryHandle], deflection: f64) -> Option<SemioMeshSnapshot> {
    let mut meshes = Vec::new();
    for (index, handle) in solids.iter().enumerate() {
        let Ok(transfer) = kernel.tessellate(handle, deflection) else { continue };
        if transfer.index.is_empty() || transfer.position.is_empty() {
            continue;
        }
        let positions: Vec<SemioPoint3> = transfer.position.as_chunks::<3>().0.iter().map(|c| SemioPoint3 { x: c[0] as f64, y: c[1] as f64, z: c[2] as f64 }).collect();
        let normals: Vec<SemioPoint3> = transfer.normal.as_chunks::<3>().0.iter().map(|c| SemioPoint3 { x: c[0] as f64, y: c[1] as f64, z: c[2] as f64 }).collect();
        meshes.push(SemioMesh {
            id: format!("{}-{index}", handle.as_str()),
            primitives: vec![SemioPrimitive { id: format!("{}-{index}-prim-0", handle.as_str()), topology: SemioTopology::Triangles, positions, normals, uvs: Vec::new(), colors: Vec::new(), indices: transfer.index.clone(), material_id: None }],
        });
    }
    if meshes.is_empty() {
        return None;
    }
    Some(SemioMeshSnapshot { schema: STDIO_SEMIOMESH_DOCUMENT_SCHEMA.into(), meshes, materials: Vec::new(), textures: Vec::new() })
}

/// 🌉️ Real AP214 STEP text → `SemioBrepSnapshot`, via stdio's own Part-21 tokenizer + the genuine
/// `SemioBrepFromStep` entity-graph walk (never a re-implementation of either).
fn semio_brep_snapshot_from_step_text(text: &str) -> Option<SemioBrepSnapshot> {
    let document = parse_part21(text).ok()?;
    let step_snapshot = StepSnapshot::from_part21_document(&document);
    ::semio_framework_async::poll::resolve_ready(SemioBrepFromStep::deserialize(&step_snapshot)).ok()
}

/// 🌉️ Inverse of `semio_brep_snapshot_from_step_text` — real `SemioBrepToStep` serialize +
/// stdio's own Part-21 writer.
fn step_text_from_semio_brep_snapshot(brep: &SemioBrepSnapshot) -> Option<String> {
    let step_snapshot = ::semio_framework_async::poll::resolve_ready(SemioBrepToStep::serialize(brep)).ok()?;
    Some(write_part21(&step_snapshot.to_part21_document()))
}

/// 📤️ Encodes `solids` for `format`, routed through stdio's real semio-subset codecs
/// instead of a local hand-rolled encoder: OBJ/STL tessellate `solids` (via the live kernel) into
/// a `semio/mesh` snapshot and call stdio's own `SemioMeshToObj`/`SemioMeshToStl` + text/binary
/// grammar encoders; STEP still SOURCES its geometry from the framework brep kernel's native
/// `export_step` (the STEP owner’s AP214 writer — a real, working, geometry-exact encoder that
/// lives one layer below this plugin, not ad-hoc plugin-level codec duplication) but the BYTES
/// actually returned now come from re-encoding that text through a real `semio/brep` round trip
/// (`StepSnapshot` → `SemioBrepFromStep` → `SemioBrepToStep` → `StepSnapshot` → Part-21 text),
/// which both validates the kernel's output against stdio's AP214 entity-graph walk and produces
/// the export from the SAME codec stdio/semio uses everywhere else. STL is base64-wrapped since it
/// is a binary format, OBJ/STEP stay UTF-8 text. glTF (self-contained JSON with its buffer as a data URI) and DWG (base64-wrapped binary) tessellate the same way and are written by stdio's single `encode_mesh` writer.
pub fn export_solids_as(kernel: &mut Brep, solids: &[GeometryHandle], format: &str, stem: &str) -> Option<CadSolidExport> {
    let extension = cad_solid_export_extension(format)?;
    let filename = format!("{stem}.{extension}");
    let mime_type = cad_solid_export_mime_type(format)?.to_string();
    let (curves, surfaced): (Vec<GeometryHandle>, Vec<GeometryHandle>) = solids.iter().cloned().partition(|shape| kernel.wire_edge_ids(shape).is_ok());
    if format == CAD_SOLID_EXPORT_DIALECT_STEP && !curves.is_empty() {
        let text = semio_s_artifact_stdio_step::geometry::export_step(kernel, solids).ok()?;
        return Some(CadSolidExport { filename, data: DslValue::String(text), mime_type, encoding: None });
    }
    let solids = surfaced.as_slice();
    if solids.is_empty() {
        return None;
    }
    match format {
        CAD_SOLID_EXPORT_DIALECT_OBJ => {
            let mesh_snapshot = semio_mesh_snapshot_from_solids(kernel, solids, 0.1)?;
            let obj_snapshot = ::semio_framework_async::poll::resolve_ready(SemioMeshToObj::serialize(&mesh_snapshot)).ok()?;
            let text = encode_obj(&obj_snapshot);
            Some(CadSolidExport { filename, data: DslValue::String(text), mime_type, encoding: None })
        }
        CAD_SOLID_EXPORT_DIALECT_STL => {
            let mesh_snapshot = semio_mesh_snapshot_from_solids(kernel, solids, 0.1)?;
            let stl_snapshot = ::semio_framework_async::poll::resolve_ready(SemioMeshToStl::serialize(&mesh_snapshot)).ok()?;
            let bytes = encode_stl_binary(&stl_snapshot);
            let encoded = base64_codec::base64_standard_encode(bytes);
            Some(CadSolidExport { filename, data: DslValue::String(encoded), mime_type, encoding: Some("base64".into()) })
        }
        CAD_SOLID_EXPORT_DIALECT_STEP => {
            let kernel_text = semio_s_artifact_stdio_step::geometry::export_step(kernel, solids).ok()?;
            let brep_snapshot = semio_brep_snapshot_from_step_text(&kernel_text)?;
            let text = step_text_from_semio_brep_snapshot(&brep_snapshot)?;
            Some(CadSolidExport { filename, data: DslValue::String(text), mime_type, encoding: None })
        }
        CAD_SOLID_EXPORT_DIALECT_GLTF => {
            let mesh_snapshot = semio_mesh_snapshot_from_solids(kernel, solids, 0.1)?;
            let bytes = semio_s_artifact_stdio_semio_mesh_export::encode_mesh(&mesh_snapshot, semio_s_artifact_stdio_semio_mesh::io::SemioMeshFormat::Gltf).ok()?;
            Some(CadSolidExport { filename, data: DslValue::String(String::from_utf8(bytes).ok()?), mime_type, encoding: None })
        }
        CAD_SOLID_EXPORT_DIALECT_DWG => {
            let mesh_snapshot = semio_mesh_snapshot_from_solids(kernel, solids, 0.1)?;
            let bytes = semio_s_artifact_stdio_semio_mesh_export::encode_mesh(&mesh_snapshot, semio_s_artifact_stdio_semio_mesh::io::SemioMeshFormat::Dwg).ok()?;
            Some(CadSolidExport { filename, data: DslValue::String(base64_codec::base64_standard_encode(bytes)), mime_type, encoding: Some("base64".into()) })
        }
        _ => None,
    }
}
//#endregion 🌉️SolidExport

//#region 📥️FilePayloadImport
// 🐛️ Relocated from the deleted `⚙️engine/🦀️.rs` -- decoding a `requestFileOpen`
// payload and routing it to the matching native-geometry importer by extension is deserialization
// (rule 5), not artifact-engine compute.
/// 📦️ Decodes a `requestFileOpen` payload (a `data:` URL when `readAs: "dataUrl"` was
/// requested, otherwise a raw string) into bytes.
pub fn cad_file_bytes_from_payload(payload: &DslValue) -> Option<std::borrow::Cow<'_, [u8]>> {
    if let Some(bytes) = payload.as_bytes() {
        return Some(std::borrow::Cow::Borrowed(bytes));
    }
    let raw = payload.as_str()?;
    if raw.starts_with("data:") {
        let (_, encoded) = raw.split_once(',')?;
        base64_codec::base64_standard_decode(encoded).ok().map(std::borrow::Cow::Owned)
    } else {
        Some(std::borrow::Cow::Borrowed(raw.as_bytes()))
    }
}

/// 📦️ Borrows intrinsic UTF-8 text or decodes an explicitly encoded file payload.
pub fn cad_file_text_from_payload(payload: &DslValue) -> Option<std::borrow::Cow<'_, str>> {
    match cad_file_bytes_from_payload(payload)? {
        std::borrow::Cow::Borrowed(bytes) => std::str::from_utf8(bytes).ok().map(std::borrow::Cow::Borrowed),
        std::borrow::Cow::Owned(bytes) => String::from_utf8(bytes).ok().map(std::borrow::Cow::Owned),
    }
}

/// 🧊️ Imports actual STEP topology and transfers its owned snapshot with the model element.
pub fn import_step_object(text: &str) -> Option<CadImportedObject> {
    let mut kernel = semio_s_artifact_cad_cad_inferences::cad_brep_kernel();
    let handle = semio_s_artifact_stdio_step::geometry::import_step(&mut kernel, text).ok()?.into_iter().next()?;
    Some(model_element_from_solid_handle(&kernel, "object-step", handle))
}

/// 🧊️ Imports an OBJ payload into the shared kernel as a new `SemioModelElement` — see
/// `import_step_object`'s doc comment for the returned shape's rationale.
pub fn import_obj_object(text: &str) -> Option<CadImportedObject> {
    let mut kernel = semio_s_artifact_cad_cad_inferences::cad_brep_kernel();
    let handle = kernel.import_obj(text, 0.01).ok()?;
    Some(model_element_from_solid_handle(&kernel, "object-obj", handle))
}

/// 🧊️ Imports an STL payload into the shared kernel as a new `SemioModelElement`.
pub fn import_stl_object(bytes: &[u8]) -> Option<CadImportedObject> {
    let mut kernel = semio_s_artifact_cad_cad_inferences::cad_brep_kernel();
    let handle = kernel.import_stl(bytes, 0.01).ok()?;
    Some(model_element_from_solid_handle(&kernel, "object-stl", handle))
}

/// 🧊️ Imports a GLB payload by decoding it to a tessellated mesh (via the shared
/// `MeshImporter` codec) and re-importing that mesh into the kernel as a solid, matching the
/// DWG-derived import path since GLB carries no exact B-Rep to preserve.
pub fn import_glb_object(bytes: &[u8]) -> Option<CadImportedObject> {
    let mesh = semio_framework::mesh_io::GlbImporter.import(bytes).ok()?;
    let mut kernel = semio_s_artifact_cad_cad_inferences::cad_brep_kernel();
    let handle_id = mesh_to_obj_text_for_import(&mesh).and_then(|text| kernel.import_obj(&text, 0.01).ok())?;
    Some(model_element_from_solid_handle(&kernel, "object-glb", handle_id))
}

/// 🌉️ Transfers actual topology out of the importer before its local kernel is dropped.
fn model_element_from_solid_handle(kernel: &Brep, kind: &str, handle: GeometryHandle) -> CadImportedObject {
    use semio_s_artifact_stdio_semio_base::schema::geometry::SemioTransform;
    use semio_s_artifact_stdio_semio_model::schema::snapshot::{ElementClass, GeometryRef, SemioModelElement};
    let geometry = semio_s_artifact_stdio_semio_brep::schema::snapshot::body::snapshot_from_body(kernel.representation());
    let element = SemioModelElement { id: kind.into(), class: ElementClass::Other { name: "spatial.shape.imported".into() }, placement: SemioTransform::identity(), geometry: GeometryRef::Brep { brep_id: handle.0 }, spatial_id: None, psets: Vec::new() };
    CadImportedObject { element, geometry }
}

/// 🧊️ Actual imported topology remains owned until its composed child publishes or cancels.
pub struct CadImportedObject {
    pub element: semio_s_artifact_stdio_semio_model::schema::snapshot::SemioModelElement,
    pub geometry: SemioBrepSnapshot,
}

/// 🌉️ Same OBJ-text bridge `cad_object_from_mesh` used before this wave's rewrite (reused, not
/// reimplemented) — factored out so `import_glb_object` can mint a kernel handle without going
/// through the geometry-import module's now-`pub(crate)`-only `CadObject`.
fn mesh_to_obj_text_for_import(mesh: &semio_plugin::MeshData) -> Option<String> {
    let snapshot = semio_s_artifact_cad_cad_model::geometry::semio_mesh_snapshot_from_mesh_data(mesh)?;
    let obj_snapshot = ::semio_framework_async::poll::resolve_ready(SemioMeshToObj::serialize(&snapshot)).ok()?;
    Some(encode_obj(&obj_snapshot))
}

/// 🗂️ Routes a `requestFileOpen` payload to the matching native-geometry import by the
/// picked file's extension; returns `None` for anything else so the caller can fall back to the
/// spatial-JSON document path.
pub fn import_cad_object_by_extension(name: &str, payload: &DslValue) -> Option<CadImportedObject> {
    if name.ends_with(".stp") || name.ends_with(".step") {
        return import_step_object(&cad_file_text_from_payload(payload)?);
    }
    if name.ends_with(".obj") {
        return import_obj_object(&cad_file_text_from_payload(payload)?);
    }
    if name.ends_with(".stl") {
        return import_stl_object(&cad_file_bytes_from_payload(payload)?);
    }
    if name.ends_with(".glb") {
        return import_glb_object(&cad_file_bytes_from_payload(payload)?);
    }
    None
}

/// 🗂️ Routes a `requestFileOpen` payload whose picked file's extension is a drawing format to a whole CAD document: a `.dwg` is decoded by stdio's DWG reader and each non-empty layer becomes a real object of the document ([`cad_document_from_dwg`]). `None` when `name` is not a drawing file or carries no readable payload bytes.
pub fn import_cad_document_by_extension(name: &str, payload: &DslValue) -> Option<Result<DslValue, String>> {
    if !name.to_ascii_lowercase().ends_with(".dwg") {
        return None;
    }
    let bytes = cad_file_bytes_from_payload(payload)?;
    Some(semio_s_artifact_stdio_dwg_read::standards::v_ac1024::subsets::any::io::import::dwg_from_bytes(&bytes).and_then(|drawing| cad_document_from_dwg(&drawing)))
}
//#endregion 📥️FilePayloadImport

//#region 🌉️GeometryBridges
// 🐛️ Relocated from the deleted `⚙️engine/🦀️.rs` -- foreign-format(bytes/struct)-to-
// cad-document conversions are deserialization (rule 5). Kept reachable at THIS exact path
// (`crate::standards::v1::subsets::any::io::{cad_document_from_dwg, cad_document_from_mesh,
// cad_mesh_from_document}`) because two OTHER plugins import them at the artifact-level (not
// through an app-internal engine): 🎪️demonstrator/🎪️panes/📐️koordinator and 💠️lowpoly's schema.
pub fn unwrap_spatial_load_payload(raw: &DslValue) -> Option<DslValue> {
    if raw.get("modelSpace").is_some() {
        return raw.get("modelSpace").cloned();
    }
    if raw.get("model").is_some() {
        return raw.get("model").cloned();
    }
    if raw.get("raw").is_some() {
        return raw.get("raw").cloned();
    }
    Some(raw.clone())
}

/// 🌉 Real per-pane object extraction from a `spatial.modelspace`/`spatial.model` payload — the
/// SAME fixture-import machinery (`geometry_import::parse_geometry` + `objects_from_host_snapshot_model`)
/// the Concrete Forest Left quad fixture is built from (`crate::editor::cad::forest_working_scene`),
/// since both are the identical `spatial.model`-shaped wire form. A `spatial.modelspace` payload
/// wraps zero or more `{id|modelDefinitionId, model}` entries in `models[]`; a bare `spatial.model`
/// payload IS one implicit entry. Each entry that resolves to a known `CadPaneId` and carries real
/// objects gets its own real `SemioModelSnapshot` minted (`geometry_import::semio_model_snapshot_from_objects`)
/// and composed as that pane's `CadModelChild` (`crate::cad_model_child_handle`) —
/// panes with no objects, or an id this document doesn't recognize, are left `None` rather than
/// fabricating an empty child. Ticket `26/08/12/UNIFIED-COMPOSABLE-ARTIFACT-SYSTEM` wave 3.
pub fn scene_from_spatial_payload(payload: &DslValue) -> Option<semio_s_artifact_cad_cad_model::snapshot::CadSnapshot> {
    use semio_s_artifact_cad_cad_model::{geometry::objects_from_host_snapshot_model, geometry::parse_geometry, geometry::semio_model_snapshot_from_objects};
    use semio_s_artifact_cad_cad_inferences::{cad_brep_kernel, default_document, CAD_MODEL_DEFINITION_SHAPE};
    use semio_s_artifact_cad_cad_model::{snapshot::cad_model_child_handle, snapshot::cad_pane_from_model_definition_id, snapshot::CadPaneId};
    let schema = payload.get("schema").and_then(|value| value.as_str());
    if schema != Some("spatial.modelspace") && schema != Some("spatial.model") {
        return None;
    }
    let mut document = default_document();
    let owned_models: Vec<DslValue>;
    let models: Vec<&DslValue> = if schema == Some("spatial.modelspace") {
        payload.get("models").and_then(DslValue::as_array).map(|entries| entries.iter().collect()).unwrap_or_default()
    } else {
        owned_models = vec![payload.clone()];
        owned_models.iter().collect()
    };
    for entry in models {
        let model_definition_id = entry.get("id").and_then(DslValue::as_str).or_else(|| entry.get("modelDefinitionId").and_then(DslValue::as_str)).unwrap_or(CAD_MODEL_DEFINITION_SHAPE);
        let Some(pane) = cad_pane_from_model_definition_id(model_definition_id) else {
            continue;
        };
        let model_value = entry.get("model").unwrap_or(entry);
        let Some(objects_value) = model_value.get("objects").and_then(DslValue::as_array) else {
            continue;
        };
        if objects_value.is_empty() {
            continue;
        }
        let geometry = parse_geometry(model_value.get("geometry"));
        let mut kernel = cad_brep_kernel();
        let objects = objects_from_host_snapshot_model(&mut kernel, objects_value, &geometry);
        if objects.is_empty() {
            continue;
        }
        let model = semio_model_snapshot_from_objects(&objects);
        let content_json = semio_framework_pack_json::to_json_string(&model);
        let handle = Some(cad_model_child_handle(pane, &content_json));
        match pane {
            CadPaneId::Shape => document.shape_model = handle,
            CadPaneId::Building => document.building_model = handle,
            CadPaneId::Energy => document.energy_model = handle,
            CadPaneId::StructureClassic => document.structure_classic_model = handle,
        }
    }
    Some(document)
}

pub fn cad_mesh_from_document(doc: &DslValue) -> Result<semio_plugin::MeshData, String> {
    let scene: semio_s_artifact_cad_cad_model::snapshot::CadSnapshot = semio_framework_value::FromValue::from_value(doc.clone()).map_err(|err: semio_framework_value::ValueError| err.to_string())?;
    Ok(semio_s_artifact_cad_cad_inferences::export_mesh_from_scene(&scene))
}

/// 🌉 Imports each DWG layer with triangulated faces into the live CAD kernel.
pub fn cad_working_scene_from_dwg(drawing: &semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::DwgDrawing) -> Result<semio_s_artifact_cad_cad_model::snapshot::CadWorkingScene, String> {
    use semio_s_artifact_cad_cad_play::cad_object_from_mesh;
    use semio_s_artifact_cad_cad_inferences::{cad_brep_kernel, next_cad_id};
    use semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::dwg_entities_to_mesh;
    let mut kernel = cad_brep_kernel();
    let mut objects = Vec::new();
    for (layer_index, layer) in drawing.layers.iter().enumerate() {
        let entities = drawing.entities.iter().filter(|entity| entity.layer == layer_index);
        let mesh = dwg_entities_to_mesh(entities).map_err(|error| format!("DWG layer {}: {error}", layer.name))?;
        if !mesh.indices.is_empty() {
            objects.push(cad_object_from_mesh(&mut kernel, next_cad_id("object"), layer.name.clone(), "spatial.shape.imported", &mesh));
        }
    }
    Ok(semio_s_artifact_cad_cad_model::snapshot::CadWorkingScene { objects, ..Default::default() })
}

/// 🌉 Real per-layer DWG import: every non-empty layer becomes a real `CadObject`
/// (`cad_working_scene_from_dwg`), wrapped into a `SemioModelSnapshot` and minted as a
/// deterministic, content-addressed `shape_model` CHILD HANDLE (`cad_model_child_handle`) — the
/// same "mint the child, dispatch create-<pane>-model against the result" two-step gesture
/// `scene_from_spatial_payload` documents, done here for the ONE piece (the child's own content) a
/// pure function CAN produce. An empty drawing retains the document's canonical empty-pane
/// child; it contributes no imported object. Ticket
/// `26/08/12/UNIFIED-COMPOSABLE-ARTIFACT-SYSTEM` wave 3.
pub fn cad_document_from_dwg(drawing: &semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::DwgDrawing) -> Result<DslValue, String> {
    use semio_s_artifact_cad_cad_model::geometry::semio_model_snapshot_from_objects;
    use semio_s_artifact_cad_cad_inferences::default_document;
    use semio_s_artifact_cad_cad_model::{snapshot::cad_model_child_handle, snapshot::CadPaneId};
    let working = cad_working_scene_from_dwg(drawing)?;
    let mut document = default_document();
    if !working.objects.is_empty() {
        let model = semio_model_snapshot_from_objects(&working.objects);
        let content_json = semio_framework_pack_json::to_json_string(&model);
        document.shape_model = Some(cad_model_child_handle(CadPaneId::Shape, &content_json));
    }
    Ok(semio_framework_value::ToValue::to_value(&document))
}

/// 🌉 Converts a triangle mesh into one real `CadObject` whose solid the CAD kernel owns: the mesh is
/// bridged through stdio's `semio/mesh` → OBJ codec into the kernel, exactly like each DWG layer in
/// [`cad_working_scene_from_dwg`]. Errors name why a mesh is refused (no complete triangle list, or
/// a mesh the kernel cannot close into a solid) instead of answering an empty document.
pub fn cad_working_scene_from_mesh(mesh: &semio_plugin::MeshData) -> Result<semio_s_artifact_cad_cad_model::snapshot::CadWorkingScene, String> {
    use semio_s_artifact_cad_cad_play::cad_object_from_mesh;
    use semio_s_artifact_cad_cad_inferences::cad_brep_kernel;
    if mesh.positions.is_empty() || !mesh.positions.len().is_multiple_of(3) || mesh.indices.is_empty() || !mesh.indices.len().is_multiple_of(3) {
        return Err("cad.mesh.invalid: the mesh carries no complete triangle list".into());
    }
    if mesh.indices.iter().any(|index| *index as usize >= mesh.positions.len() / 3) {
        return Err("cad.mesh.invalid: a triangle index points past the mesh positions".into());
    }
    let mut kernel = cad_brep_kernel();
    let object = cad_object_from_mesh(&mut kernel, "object-mesh", "mesh", "spatial.shape.imported", mesh);
    if object.solid_handle.is_none() {
        return Err("cad.mesh.unsolid: the CAD kernel could not close the mesh into a solid".into());
    }
    Ok(semio_s_artifact_cad_cad_model::snapshot::CadWorkingScene { objects: vec![object], ..Default::default() })
}

/// 🌉 Mints the document a [`semio_framework::mesh_io::MeshImporter`] result becomes: the mesh's
/// real object (see [`cad_working_scene_from_mesh`]) wrapped into a `SemioModelSnapshot` and minted
/// as the deterministic, content-addressed `shape_model` child handle, the same single gesture
/// [`cad_document_from_dwg`] performs for a drawing.
// 🌉️ Return type is `semio_framework_pack_json::Value`, not `DslValue`: this function is registered as
// `MeshDocumentImporter = fn(&MeshData) -> Result<dsl::os_pack::json::Value, String>`
// (`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🦀️.rs`), a framework-owned boundary type.
pub fn cad_document_from_mesh(mesh: &semio_plugin::MeshData) -> Result<semio_framework_pack_json::Value, String> {
    use semio_s_artifact_cad_cad_model::geometry::semio_model_snapshot_from_objects;
    use semio_s_artifact_cad_cad_inferences::default_document;
    use semio_s_artifact_cad_cad_model::snapshot::{cad_model_child_handle, CadPaneId};
    let working = cad_working_scene_from_mesh(mesh)?;
    let model = semio_model_snapshot_from_objects(&working.objects);
    let content_json = semio_framework_pack_json::to_json_string(&model);
    let mut document = default_document();
    document.shape_model = Some(cad_model_child_handle(CadPaneId::Shape, &content_json));
    Ok(semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(&document)))
}
//#endregion 🌉️GeometryBridges

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

#[cfg(test)]
#[path = "🧪️tests/🔬️dwg-import/🦀️.rs"]
mod dwg_import_tests;

#[path = "🛡️import-admission/🦀️.rs"]
pub mod import_admission;

#[path = "💾️binary/🦀️.rs"]
pub mod binary;

#[path = "📝️text/🦀️.rs"]
pub mod text;


pub mod derived_construction {
    use semio_s_artifact_cad_cad_model_diff::CadDiff;
    use semio_s_artifact_cad_cad_mutations::CadMutation;
    use semio_s_artifact_cad_cad_model::{snapshot::CadSnapshot, snapshot::CAD_PLAY_DOCUMENT_SCHEMA};
    use semio_plugin::ArtifactBuilder;
    use semio_s_artifact_cad_cad_model::CadReferenceIndex;

    //#region Builder
    fn empty_snapshot() -> CadSnapshot {
        CadSnapshot {
            schema: CAD_PLAY_DOCUMENT_SCHEMA.into(),
            id: String::new(),
            shape_model: None,
            building_model: None,
            energy_model: None,
            structure_classic_model: None,
            drawings: Vec::new(),
            breps: Vec::new(),
            references_by_model_definition_id: CadReferenceIndex::new(),
            nodes: Vec::new(),
        }
    }

    /// ✏️ Builds a `cad` snapshot.
    #[derive(Clone, Debug)]
    pub struct CadBuilderConstruction {
        snapshot: CadSnapshot,
        diagnostics: Vec<semio_framework_diagnostic::Diagnostic>,
    }

    impl ArtifactBuilder for CadBuilderConstruction {
        type Snapshot = CadSnapshot;
        type Mutation = CadMutation;
        type Diff = CadDiff;

        fn empty() -> Self {
            Self { snapshot: empty_snapshot(), diagnostics: Vec::new() }
        }

        fn from_snapshot(snapshot: Self::Snapshot) -> Self {
            Self { snapshot, diagnostics: Vec::new() }
        }

        fn from_text(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
            Ok(Self::from_snapshot(<CadSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text)?))
        }

        fn from_binary(bytes: &[u8]) -> Result<Self, store::PackError> {
            Ok(Self::from_snapshot(<CadSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes)?))
        }

        fn mutate(mut self, mutation: Self::Mutation) -> (Self, protocol::MutationOutcome<Self::Diff>) {
            let outcome = <CadMutation as protocol::ColdMutation<CadSnapshot>>::diff(&mutation, &self.snapshot);
            match protocol::apply_diff_cold(outcome.diff(), &self.snapshot) {
                Ok(snapshot) => self.snapshot = snapshot,
                Err(error) => self.diagnostics.push(semio_framework_diagnostic::Diagnostic::error("build.apply", semio_framework_diagnostic::TextSpan::at(1, 1), error.to_string())),
            }
            (self, outcome)
        }

        fn absorb(mut self, diff: Self::Diff) -> protocol::MutationApplyResult<Self> {
            let snapshot = protocol::apply_diff_cold(&diff, &self.snapshot)?;
            self.snapshot = snapshot;
            Ok(self)
        }

        fn build(self) -> Result<Self::Snapshot, Vec<semio_framework_diagnostic::Diagnostic>> {
            if self.diagnostics.is_empty() {
                Ok(self.snapshot)
            } else {
                Err(self.diagnostics)
            }
        }
    }
    //#endregion Builder
}
pub use derived_construction::*;

pub mod derived_analysis {
    use semio_s_artifact_cad_cad_model::snapshot::CadSnapshot;
    use {semio_plugin::io::Analysis,semio_plugin::io::AnalyzeSource,semio_plugin::ArtifactAnalysis,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

    /// 🔍️ The semio binary envelope a payload declares, read from the header alone without copying the body.
    fn binary_envelope(bytes: &[u8]) -> Option<store::semio_format::SemioEnvelope> {
        let magic = store::semio_format::BINARY_MAGIC;
        let token_length = u32::from_le_bytes(bytes.get(magic.len()..magic.len() + 4)?.try_into().ok()?) as usize;
        let start = magic.len() + 4;
        if bytes.get(..magic.len())? != magic {
            return None;
        }
        let token = std::str::from_utf8(bytes.get(start..start.checked_add(token_length)?)?).ok()?;
        let (identity, version) = token.rsplit_once(" v")?;
        let (artifact, component) = identity.rsplit_once('.')?;
        store::semio_format::SemioEnvelope::from_envelope_id(artifact, store::semio_format::Component::parse(component)?, version.parse().ok()?).ok()
    }

    #[derive(Clone, Debug, Default)]
    pub struct CadParts {
        pub snapshot: Option<CadSnapshot>,
    }

    pub struct CadAnalyzerAnalysis;

    impl ArtifactAnalysis for CadAnalyzerAnalysis {
        type Parts = CadParts;
        const DIALECT: Dialect = Dialect { artifact_kind: "s.cad.cad", standard: StandardId("1"), subset: SubsetId("*") };

        fn sniff(source: &AnalyzeSource<'_>) -> semio_plugin::io::Confidence {
            use semio_plugin::io::Confidence;
            use store::semio_format::{Component, SemioEnvelope};
            let id = <CadSnapshot as pack::snapshot::ArtifactDsl>::envelope_id();
            let (component, declared) = match source {
                AnalyzeSource::Text(text) => (Component::Dsl, store::semio_format::split_text_preamble(text).ok().map(|(envelope, _)| envelope)),
                AnalyzeSource::Binary(bytes) => (Component::Pack, binary_envelope(bytes)),
            };
            match declared {
                Some(envelope) if envelope.matches_identity(id, component, 1) => Confidence::High,
                Some(envelope) if SemioEnvelope::from_envelope_id(id, component, envelope.version).is_ok_and(|expected| expected == envelope) => Confidence::Medium,
                Some(_) => Confidence::Low,
                None => match source {
                    AnalyzeSource::Text(text) if text.chars().take(256).collect::<String>().contains(&format!("schema={}", semio_s_artifact_cad_cad_model::snapshot::CAD_PLAY_DOCUMENT_SCHEMA)) => Confidence::Medium,
                    _ => Confidence::Low,
                },
            }
        }

        fn analyze(sources: &[AnalyzeSource<'_>]) -> Analysis<Self::Parts> {
            let mut parts = CadParts::default();
            let mut diagnostics = Vec::new();
            let mut confidence = semio_plugin::io::Confidence::High;
            for source in sources {
                match source {
                    AnalyzeSource::Text(text) => match <CadSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text) {
                        Ok(snapshot) => parts.snapshot = Some(snapshot),
                        Err(err) => {
                            confidence = semio_plugin::io::Confidence::Low;
                            diagnostics.push(semio_framework_diagnostic::Diagnostic::error("analyze.text", semio_framework_diagnostic::TextSpan::at(1, 1), err.to_string()));
                        }
                    },
                    AnalyzeSource::Binary(bytes) => match <CadSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes) {
                        Ok(snapshot) => parts.snapshot = Some(snapshot),
                        Err(err) => {
                            confidence = semio_plugin::io::Confidence::Low;
                            diagnostics.push(semio_framework_diagnostic::Diagnostic::error("analyze.binary", semio_framework_diagnostic::TextSpan::at(1, 1), err.to_string()));
                        }
                    },
                }
            }
            Analysis { parts, dialect: Self::DIALECT, confidence, diagnostics }
        }
    }
}
pub use derived_analysis::*;

semio_plugin::derive_artifact_facets!(
    pub spec CadBuilderFacets {
        construction: CadBuilderConstruction,
        analysis: CadAnalyzerAnalysis,
        composition: CadComposerComposition,
    }
    builder: CadBuilder,
    analyzer: CadAnalyzer,
    composer: CadComposer,
);
