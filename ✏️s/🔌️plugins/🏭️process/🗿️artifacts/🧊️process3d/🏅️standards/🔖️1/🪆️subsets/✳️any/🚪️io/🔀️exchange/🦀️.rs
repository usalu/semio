//! 🔀️ process3d model exchange: the format tables, the losses each direction reports and the dispatch onto the import and export leaves.

use semio_framework::DslValue;
use semio_framework_3d_brep_engine::{Brep, GeometryHandle};
use semio_framework_3d_brep_engine_solid_exchange::{ObjSolidImporter, SolidImporter};
use semio_s_artifact_process_process3d_model::snapshot::{capture_imported_brep, decode_process3d_model_data_url, process_working_scene_from_snapshot, process_working_scene_to_snapshot, Pose, Process3dSnapshot, ProcessWorkingScene, Stock, WorkingSolid};
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use semio_s_artifact_stdio_semio_mesh::io::SemioMeshFormat;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioMesh, SemioMeshSnapshot, SemioPrimitive, SemioTopology, STDIO_SEMIOMESH_DOCUMENT_SCHEMA};

use crate::export::serializers::artifacts as exporters;
use crate::import::deserializers::artifacts as importers;

pub use semio_s_artifact_process_process3d_model::snapshot::{PROCESS3D_MODEL_DATA_URL_BYTES, PROCESS3D_MODEL_FILE_BYTES};

/// 🕳️ Tessellation tolerance of the exact-solid codecs, equal to the inference family's kernel-replay tolerance.
pub const PROCESS3D_TESSELLATION_TOLERANCE: f64 = 0.05;

//#region 🔖️Formats
/// 🗳️ One export choice: its command argument, stdio kind, file extension, MIME type, carriage and localized labels.
pub struct Process3dExportChoice {
    pub format: &'static str,
    pub kind: &'static str,
    pub extension: &'static str,
    pub mime: &'static str,
    pub binary: bool,
    pub en: &'static str,
    pub de: &'static str,
}

/// 🗂️ The one table of export choices the editor offers and the exporter implements.
pub const PROCESS3D_EXPORT_CHOICES: &[Process3dExportChoice] = &[
    Process3dExportChoice { format: "step", kind: "stdio.step", extension: ".step", mime: "model/step", binary: false, en: "STEP (exact solid)", de: "STEP (exakter Körper)" },
    Process3dExportChoice { format: "glb", kind: "stdio.gltf", extension: ".glb", mime: "model/gltf-binary", binary: true, en: "GLB (binary glTF mesh)", de: "GLB (binäres glTF-Netz)" },
    Process3dExportChoice { format: "gltf", kind: "stdio.gltf", extension: ".gltf", mime: "model/gltf+json", binary: false, en: "glTF (mesh)", de: "glTF (Netz)" },
    Process3dExportChoice { format: "obj", kind: "stdio.obj", extension: ".obj", mime: "model/obj", binary: false, en: "OBJ (mesh)", de: "OBJ (Netz)" },
    Process3dExportChoice { format: "stl", kind: "stdio.stl", extension: ".stl", mime: "model/stl", binary: false, en: "STL (mesh)", de: "STL (Netz)" },
    Process3dExportChoice { format: "ply", kind: "stdio.ply", extension: ".ply", mime: "model/ply", binary: false, en: "PLY (mesh)", de: "PLY (Netz)" },
    Process3dExportChoice { format: "dwg", kind: "stdio.dwg", extension: ".dwg", mime: "image/vnd.dwg", binary: true, en: "DWG (mesh)", de: "DWG (Netz)" },
    Process3dExportChoice { format: "dxf", kind: "stdio.dxf", extension: ".dxf", mime: "image/vnd.dxf", binary: false, en: "DXF (3D faces)", de: "DXF (3D-Flächen)" },
    Process3dExportChoice { format: "png", kind: "stdio.png", extension: ".png", mime: "image/png", binary: true, en: "PNG (picture)", de: "PNG (Bild)" },
    Process3dExportChoice { format: "json", kind: "stdio.json", extension: ".json", mime: "application/json", binary: false, en: "JSON (document)", de: "JSON (Dokument)" },
    Process3dExportChoice { format: "txt", kind: "stdio.txt", extension: ".txt", mime: "text/plain", binary: false, en: "Text (document)", de: "Text (Dokument)" },
];

/// 🗂️ The one table of picked-file formats the process import accepts: the stdio kind and the file extensions it claims.
/// `stdio.json` and `stdio.txt` are whole documents; the rest are model files that become the stock of a fresh document.
pub const PROCESS3D_MODEL_IMPORT_FORMATS: &[(&str, &[&str])] = &[
    ("stdio.step", &["stp", "step"]),
    ("stdio.gltf", &["gltf", "glb"]),
    ("stdio.obj", &["obj"]),
    ("stdio.stl", &["stl"]),
    ("stdio.ply", &["ply"]),
    ("stdio.dwg", &["dwg"]),
    ("stdio.dxf", &["dxf"]),
    ("stdio.json", &["json"]),
    ("stdio.txt", &["txt"]),
];

/// 📂️ The file picker's and drop target's accept list, read from [`PROCESS3D_MODEL_IMPORT_FORMATS`].
pub fn process3d_model_import_accept() -> String {
    PROCESS3D_MODEL_IMPORT_FORMATS.iter().flat_map(|(_, extensions)| extensions.iter()).map(|extension| format!(".{extension}")).collect::<Vec<_>>().join(",")
}
//#endregion 🔖️Formats

//#region 🔖️Outcomes
/// 🕳️ Something a file or the document cannot hold: a notice code of the editor and its placeholder values.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Process3dLoss {
    pub code: &'static str,
    pub params: Vec<(&'static str, String)>,
}

impl Process3dLoss {
    pub fn new(code: &'static str, params: Vec<(&'static str, String)>) -> Self {
        Self { code, params }
    }

    /// 🧮️ The loss of the drawing entities without a surface, `None` when there are none.
    pub fn skipped_entities(skipped: Vec<(String, usize)>) -> Option<Self> {
        let count: usize = skipped.iter().map(|(_, count)| count).sum();
        let kinds = skipped.into_iter().map(|(kind, count)| format!("{count} {kind}")).collect::<Vec<_>>().join(", ");
        (count > 0).then(|| Self::new("process3d.media.loss.entities", vec![("count", count.to_string()), ("kinds", kinds)]))
    }
}

/// 🪵️ The stock one model file yields, with what the file held beyond it.
#[derive(Debug)]
pub struct Process3dStock {
    pub solid: WorkingSolid,
    pub losses: Vec<Process3dLoss>,
}

/// 📥️ One imported document with what the file held beyond it.
#[derive(Debug)]
pub struct Process3dImport {
    pub snapshot: Process3dSnapshot,
    pub losses: Vec<Process3dLoss>,
}

/// 📤️ A pending export ready to become a `Effect::DownloadMediaExport`, with what the file cannot hold.
pub struct Process3dModelExport {
    pub filename: String,
    pub data: DslValue,
    pub mime_type: String,
    pub encoding: Option<String>,
    pub losses: Vec<Process3dLoss>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Process3dImportError {
    InputTooLarge,
    InvalidData(String),
    UnsupportedFormat,
    UnsupportedStepUnits,
    MissingSolid,
    MultipleSolids,
    SolidTooLarge,
}

impl Process3dImportError {
    /// 🏷️ The stable fault-notice code of this refusal; the editor's notice table owns its localized en and de text.
    pub fn code(&self) -> &'static str {
        match self {
            Self::InputTooLarge => "process3d.media.too-large",
            Self::InvalidData(_) => "process3d.media.invalid-data",
            Self::UnsupportedFormat => "process3d.media.unsupported-format",
            Self::UnsupportedStepUnits => "process3d.media.unsupported-step-units",
            Self::MissingSolid => "process3d.media.missing-solid",
            Self::MultipleSolids => "process3d.media.multiple-solids",
            Self::SolidTooLarge => "process3d.stock.brep-budget",
        }
    }

    /// 🎨️ The `{name}` placeholder values of this refusal's notice.
    pub fn params(&self) -> Vec<(&'static str, String)> {
        match self {
            Self::InputTooLarge => vec![("bytes", PROCESS3D_MODEL_FILE_BYTES.to_string())],
            Self::InvalidData(cause) => vec![("cause", cause.clone())],
            Self::SolidTooLarge => vec![("maximum", semio_s_artifact_process_process3d_model::snapshot::PROCESS3D_IMPORTED_BREP_PACK_BYTES.to_string())],
            _ => Vec::new(),
        }
    }
}

impl std::fmt::Display for Process3dImportError {
    fn fmt(&self, output: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InputTooLarge => write!(output, "Select a model file up to {PROCESS3D_MODEL_FILE_BYTES} bytes."),
            Self::InvalidData(cause) => write!(output, "The model file could not be decoded: {cause}"),
            Self::UnsupportedFormat => output.write_str("Select a STEP, glTF, GLB, OBJ, STL, PLY, DWG, DXF, JSON, or TXT file."),
            Self::UnsupportedStepUnits => output.write_str("The STEP model must declare one supported metric length unit."),
            Self::MissingSolid => output.write_str("The model does not contain a closed solid."),
            Self::MultipleSolids => output.write_str("Select a model file with one closed solid for the workpiece."),
            Self::SolidTooLarge => output.write_str("The exact imported geometry exceeds the Process3d document's solid budget."),
        }
    }
}
//#endregion 🔖️Outcomes

//#region 🔖️MeshBridge
/// 🧵️ The triangles of `mesh` with corners of equal position shared, plus the number of points and lines dropped.
fn welded(mesh: &SemioMeshSnapshot) -> Result<(SemioMeshSnapshot, usize), String> {
    let mut positions = Vec::<SemioPoint3>::new();
    let mut known = std::collections::HashMap::<[u64; 3], u32>::new();
    let mut indices = Vec::<u32>::new();
    let mut dropped = 0;
    for primitive in mesh.meshes.iter().flat_map(|mesh| &mesh.primitives) {
        let corners: Vec<usize> = if primitive.indices.is_empty() { (0..primitive.positions.len()).collect() } else { primitive.indices.iter().map(|index| *index as usize).collect() };
        let triangles: Vec<[usize; 3]> = match primitive.topology {
            SemioTopology::Triangles => corners.chunks_exact(3).map(|face| [face[0], face[1], face[2]]).collect(),
            SemioTopology::TriangleStrip => corners.windows(3).enumerate().map(|(at, face)| if at % 2 == 0 { [face[0], face[1], face[2]] } else { [face[1], face[0], face[2]] }).collect(),
            SemioTopology::TriangleFan => corners.windows(2).skip(1).map(|edge| [corners[0], edge[0], edge[1]]).collect(),
            SemioTopology::Points | SemioTopology::Lines | SemioTopology::LineStrip => {
                dropped += corners.len();
                Vec::new()
            }
        };
        for face in triangles {
            let mut shared = [0; 3];
            for (corner, index) in face.into_iter().enumerate() {
                let point = *primitive.positions.get(index).ok_or("a face names a vertex the file does not hold")?;
                if ![point.x, point.y, point.z].into_iter().all(f64::is_finite) {
                    return Err("a vertex position is not finite".into());
                }
                shared[corner] = *known.entry([point.x, point.y, point.z].map(|value| (value + 0.0).to_bits())).or_insert_with(|| {
                    positions.push(point);
                    positions.len() as u32 - 1
                });
            }
            if shared[0] != shared[1] && shared[1] != shared[2] && shared[2] != shared[0] {
                indices.extend(shared);
            }
        }
    }
    let meshes = if indices.is_empty() {
        Vec::new()
    } else {
        vec![SemioMesh { id: "process3d".into(), primitives: vec![SemioPrimitive { id: "process3d-prim-0".into(), topology: SemioTopology::Triangles, positions, indices, ..SemioPrimitive::default() }] }]
    };
    Ok((SemioMeshSnapshot { schema: STDIO_SEMIOMESH_DOCUMENT_SCHEMA.into(), meshes, materials: Vec::new(), textures: Vec::new() }, dropped))
}

/// 🕸️ The mesh of the workpiece at the cursor: the replayed solids, or the display mesh of an unmachined mesh stock.
pub fn evaluated_mesh(scene: &ProcessWorkingScene, resolved_up_to: Option<usize>) -> Result<Option<SemioMeshSnapshot>, String> {
    let mesh = match &scene.stock.solid {
        WorkingSolid::ImportedMesh { mesh_url } if scene.steps.is_empty() => {
            let bytes = decode_process3d_model_data_url(mesh_url).ok_or("the stock mesh carries no base64 payload")?;
            semio_s_artifact_stdio_semio_mesh_import::decode_mesh(&bytes, SemioMeshFormat::Gltf)?
        }
        _ => {
            let Some(data) = semio_s_artifact_process_process3d_inferences::processed_mesh(scene, resolved_up_to).map_err(|error| error.to_string())? else {
                return Ok(None);
            };
            let positions = data.positions.chunks_exact(3).map(|point| SemioPoint3 { x: f64::from(point[0]), y: f64::from(point[1]), z: f64::from(point[2]) }).collect();
            let primitive = SemioPrimitive { id: "process3d-prim-0".into(), topology: SemioTopology::Triangles, positions, indices: data.indices, ..SemioPrimitive::default() };
            SemioMeshSnapshot { meshes: vec![SemioMesh { id: "process3d".into(), primitives: vec![primitive] }], ..Default::default() }
        }
    };
    let (mesh, _) = welded(&mesh)?;
    Ok((!mesh.meshes.is_empty()).then_some(mesh))
}

/// 📦️ The document carriage of one exact solid.
pub fn captured_solid(kernel: &Brep, handle: &GeometryHandle) -> Result<WorkingSolid, Process3dImportError> {
    let shape = kernel.export_shape(handle).map_err(|error| Process3dImportError::InvalidData(error.to_string()))?;
    capture_imported_brep(&shape).ok_or(Process3dImportError::SolidTooLarge)
}

/// 🪵️ The stock of an imported mesh: an exact solid when the triangles close one, else a display-only mesh carried as
/// `source` (the picked `.glb`) or as a `.glb` written from the triangles.
pub fn mesh_stock(mesh: &SemioMeshSnapshot, source: Option<&[u8]>, mut losses: Vec<Process3dLoss>) -> Result<Process3dStock, Process3dImportError> {
    let invalid = |cause: String| Process3dImportError::InvalidData(cause);
    let attributed = !mesh.materials.is_empty() || mesh.meshes.iter().flat_map(|mesh| &mesh.primitives).any(|primitive| !primitive.colors.is_empty() || !primitive.uvs.is_empty());
    let (triangles, dropped) = welded(mesh).map_err(invalid)?;
    if triangles.meshes.is_empty() {
        return Err(Process3dImportError::MissingSolid);
    }
    if attributed {
        losses.push(Process3dLoss::new("process3d.media.loss.attributes", Vec::new()));
    }
    if dropped > 0 {
        losses.push(Process3dLoss::new("process3d.media.loss.non-surface", vec![("count", dropped.to_string())]));
    }
    let obj = semio_s_artifact_stdio_semio_mesh_export::encode_mesh(&triangles, SemioMeshFormat::Obj).map_err(invalid)?;
    let mut kernel = Brep::new();
    let handles = semio_framework_async::poll::resolve_ready(ObjSolidImporter.import(&mut kernel, &obj, PROCESS3D_TESSELLATION_TOLERANCE)).unwrap_or_default();
    let mut solids = handles.into_iter().filter(|handle| kernel.geometry_solid(handle).is_ok());
    let solid = match solids.next() {
        Some(_) if solids.next().is_some() => return Err(Process3dImportError::MultipleSolids),
        Some(handle) => captured_solid(&kernel, &handle)?,
        None => {
            let glb = match source {
                Some(bytes) => bytes.to_vec(),
                None => exporters::gltf::v2_0::any::mesh_to_glb(&triangles).map_err(invalid)?,
            };
            let mesh_url = format!("data:model/gltf-binary;base64,{}", base64_codec::base64_standard_encode(glb));
            if mesh_url.len() > PROCESS3D_MODEL_DATA_URL_BYTES {
                return Err(Process3dImportError::InputTooLarge);
            }
            losses.push(Process3dLoss::new("process3d.media.loss.display-only", Vec::new()));
            WorkingSolid::ImportedMesh { mesh_url }
        }
    };
    Ok(Process3dStock { solid, losses })
}

//#endregion 🔖️MeshBridge

//#region 🔖️Export
/// ⚠️ The losses as composition diagnostics: the notice code with its placeholder values.
pub fn loss_diagnostics(losses: &[Process3dLoss]) -> Vec<semio_framework_diagnostic::Diagnostic> {
    losses.iter().map(|loss| semio_framework_diagnostic::Diagnostic { severity: semio_framework_diagnostic::Severity::Warning, ..semio_framework_diagnostic::Diagnostic::error(loss.code, semio_framework_diagnostic::TextSpan::at(1, 1), loss.params.iter().map(|(name, value)| format!("{name}={value}")).collect::<Vec<_>>().join(", ")) }).collect()
}

fn export_losses(choice: &Process3dExportChoice, scene: &ProcessWorkingScene, resolved_up_to: Option<usize>) -> Vec<Process3dLoss> {
    if matches!(choice.format, "json" | "txt") {
        return Vec::new();
    }
    let format = || ("format", choice.format.to_ascii_uppercase());
    let mut losses = Vec::new();
    if !scene.steps.is_empty() {
        losses.push(Process3dLoss::new("process3d.media.loss.history", vec![format()]));
    }
    if let Some(material) = scene.stock.material {
        losses.push(Process3dLoss::new("process3d.media.loss.material", vec![format(), ("material", material.key().to_string())]));
    }
    if choice.format == "png" {
        losses.push(Process3dLoss::new("process3d.media.loss.picture", Vec::new()));
    } else if choice.format != "step" {
        losses.push(Process3dLoss::new("process3d.media.loss.tessellated", vec![format()]));
        if let Ok(pieces) = semio_s_artifact_process_process3d_inferences::processed_pieces(scene, resolved_up_to) {
            if pieces.len() > 1 {
                losses.push(Process3dLoss::new("process3d.media.loss.pieces", vec![format(), ("count", pieces.len().to_string())]));
            }
        }
    }
    losses
}

/// 📤️ The file of `snapshot` at the cursor in `format`, written by that format's export leaf; `None` when no workpiece remains.
pub fn export_process3d_model(snapshot: &Process3dSnapshot, resolved_up_to: Option<usize>, format: &str) -> Result<Option<Process3dModelExport>, String> {
    let choice = PROCESS3D_EXPORT_CHOICES.iter().find(|choice| choice.format == format).ok_or_else(|| format!("unknown process export format `{format}`"))?;
    let scene = process_working_scene_from_snapshot(snapshot);
    let bytes = match choice.format {
        "step" => exporters::step::v_ap214::any::serialize_model(&scene, resolved_up_to)?,
        "glb" => exporters::gltf::v2_0::any::serialize_glb_model(&scene, resolved_up_to)?,
        "gltf" => exporters::gltf::v2_0::any::serialize_gltf_model(&scene, resolved_up_to)?,
        "obj" => exporters::obj::v3_0::any::serialize_model(&scene, resolved_up_to)?,
        "stl" => exporters::stl::v_ascii::any::serialize_model(&scene, resolved_up_to)?,
        "ply" => exporters::ply::v1_0::any::serialize_model(&scene, resolved_up_to)?,
        "dwg" => exporters::dwg::v_ac1024::any::serialize_model(&scene, resolved_up_to)?,
        "dxf" => exporters::dxf::v_r12::any::serialize_model(&scene, resolved_up_to)?,
        "png" => exporters::png::v1_2::any::serialize_model(&scene, resolved_up_to)?,
        "json" => Some(exporters::json::v_rfc8259::any::serialize_bytes(snapshot).map_err(|error| error.to_string())?),
        _ => Some(exporters::txt::v_utf_8::any::serialize_bytes(snapshot).map_err(|error| error.to_string())?),
    };
    let Some(bytes) = bytes else {
        return Ok(None);
    };
    let (data, encoding) = match (!choice.binary).then(|| String::from_utf8(bytes.clone()).ok()).flatten() {
        Some(text) => (text, None),
        None => (base64_codec::base64_standard_encode(bytes), Some("base64".to_string())),
    };
    Ok(Some(Process3dModelExport { filename: format!("process3d{}", choice.extension), data: DslValue::String(data), mime_type: choice.mime.into(), encoding, losses: export_losses(choice, &scene, resolved_up_to) }))
}
//#endregion 🔖️Export

//#region 🔖️Import
/// 📥️ Imports a picked file through its format's import leaf: a whole document, or a model as the stock of a fresh one.
pub fn import_process3d_model(name: &str, data_url: &str) -> Result<Process3dImport, Process3dImportError> {
    if data_url.len() > PROCESS3D_MODEL_DATA_URL_BYTES {
        return Err(Process3dImportError::InputTooLarge);
    }
    let bytes = decode_process3d_model_data_url(data_url).ok_or_else(|| Process3dImportError::InvalidData("the data URL carries no base64 payload".into()))?;
    if bytes.len() > PROCESS3D_MODEL_FILE_BYTES as usize {
        return Err(Process3dImportError::InputTooLarge);
    }
    let extension = name.rsplit_once('.').map(|(_, extension)| extension.to_ascii_lowercase()).unwrap_or_default();
    let kind = PROCESS3D_MODEL_IMPORT_FORMATS.iter().find(|(_, extensions)| extensions.contains(&extension.as_str())).map(|(kind, _)| *kind).ok_or(Process3dImportError::UnsupportedFormat)?;
    import_process3d_bytes(kind, &bytes)
}

/// 📥️ Imports the bytes of one declared stdio kind.
pub fn import_process3d_bytes(kind: &str, bytes: &[u8]) -> Result<Process3dImport, Process3dImportError> {
    let (stock, label) = match kind {
        "stdio.json" | "stdio.txt" => return import_process3d_document(kind, bytes),
        "stdio.step" => (importers::step::v_ap214::any::deserialize_model(bytes)?, "Imported STEP"),
        "stdio.gltf" => (importers::gltf::v2_0::any::deserialize_model(bytes)?, "Imported glTF"),
        "stdio.obj" => (importers::obj::v3_0::any::deserialize_model(bytes)?, "Imported OBJ"),
        "stdio.stl" => (importers::stl::v_ascii::any::deserialize_model(bytes)?, "Imported STL"),
        "stdio.ply" => (importers::ply::v1_0::any::deserialize_model(bytes)?, "Imported PLY"),
        "stdio.dwg" => (importers::dwg::v_ac1024::any::deserialize_model(bytes)?, "Imported DWG"),
        "stdio.dxf" => (importers::dxf::v_r12::any::deserialize_model(bytes)?, "Imported DXF"),
        _ => return Err(Process3dImportError::UnsupportedFormat),
    };
    let stock_payload = Stock { material: None, id: "stock".into(), label: label.into(), solid: stock.solid, pose: Pose::default() };
    let snapshot = process_working_scene_to_snapshot(&ProcessWorkingScene { stock: stock_payload, steps: Vec::new() }, Default::default());
    Ok(Process3dImport { snapshot, losses: stock.losses })
}

/// 📥️ Imports a whole process document from its JSON or DSL text, refusing one that does not parse or does not replay;
/// the document is rebuilt from its durable scene so its composed children are minted, never trusted from the file.
fn import_process3d_document(kind: &str, bytes: &[u8]) -> Result<Process3dImport, Process3dImportError> {
    let parsed = if kind == "stdio.json" { importers::json::v_rfc8259::any::deserialize_bytes(bytes) } else { importers::txt::v_utf_8::any::deserialize_bytes(bytes) };
    let snapshot = parsed.map_err(|error| Process3dImportError::InvalidData(error.to_string()))?;
    let scene = process_working_scene_from_snapshot(&snapshot);
    semio_s_artifact_process_process3d_inferences::processed_mesh(&scene, None).map_err(|error| Process3dImportError::InvalidData(error.to_string()))?;
    Ok(Process3dImport { snapshot: process_working_scene_to_snapshot(&scene, snapshot.workshop), losses: Vec::new() })
}
//#endregion 🔖️Import
