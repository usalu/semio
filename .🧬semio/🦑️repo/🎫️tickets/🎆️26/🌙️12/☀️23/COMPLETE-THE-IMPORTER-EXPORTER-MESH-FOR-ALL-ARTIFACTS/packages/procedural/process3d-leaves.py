"""One-shot author of the process3d exchange module and leaves (kept as the record of the edit)."""
import pathlib, textwrap

repo = pathlib.Path("/Users/ueli/Documents/semio")
io = repo / "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io"
IN = "📥️import/🧩️deserializers/🗿️artifacts"
OUT = "📤️export/🧵️serializers/🗿️artifacts"

def write(rel, text):
    path = io / rel
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text)

SCENE = "use semio_s_artifact_process_process3d_model::snapshot::ProcessWorkingScene;\n"

write(f"{OUT}/📐️step/🔖️ap214/✳️any/🦀️.rs", '''//! 📤️ process3d -> step: the exact B-Rep of the replayed stock in metres.

use semio_framework_3d_brep_engine_solid_exchange::SolidExporter;
''' + SCENE + '''use semio_s_artifact_stdio_step::geometry::StepMetresSolidExporter;

/// 📤️ The STEP file of the stock at the cursor; `None` when no solid remains.
pub fn serialize_model(scene: &ProcessWorkingScene, resolved_up_to: Option<usize>) -> Result<Option<Vec<u8>>, String> {
    let mut session = semio_s_artifact_process_process3d_inferences::ProcessKernelReplay::new();
    let Some(handle) = semio_s_artifact_process_process3d_inferences::replay_process(&mut session, scene, resolved_up_to).map_err(|error| error.to_string())? else {
        return Ok(None);
    };
    semio_framework_async::poll::resolve_ready(StepMetresSolidExporter.export(session.kernel(), &[handle], crate::exchange::PROCESS3D_TESSELLATION_TOLERANCE)).map(Some).map_err(|error| error.to_string())
}
''')

write(f"{IN}/📐️step/🔖️ap214/✳️any/🦀️.rs", '''//! 📥️ process3d <- step: one exact closed solid, scaled to metres, becomes the stock.

use crate::exchange::{Process3dImportError, Process3dLoss, Process3dStock};
use semio_framework_3d_brep_engine::Brep;
use semio_framework_3d_brep_engine_solid_exchange::SolidImporter;
use semio_s_artifact_stdio_step::geometry::StepSolidImporter;

/// 📥️ The stock of a STEP file.
pub fn deserialize_model(bytes: &[u8]) -> Result<Process3dStock, Process3dImportError> {
    let invalid = |cause: String| Process3dImportError::InvalidData(cause);
    let source = std::str::from_utf8(bytes).map_err(|error| invalid(error.to_string()))?;
    let scale = semio_s_artifact_stdio_step::step_length_in_metres(source).ok().flatten().ok_or(Process3dImportError::UnsupportedStepUnits)?;
    let mut kernel = Brep::new();
    let handles = semio_framework_async::poll::resolve_ready(StepSolidImporter.import(&mut kernel, bytes, crate::exchange::PROCESS3D_TESSELLATION_TOLERANCE)).map_err(|error| invalid(error.to_string()))?;
    let mut solids = handles.into_iter().filter(|handle| kernel.geometry_solid(handle).is_ok());
    let handle = solids.next().ok_or(Process3dImportError::MissingSolid)?;
    if solids.next().is_some() {
        return Err(Process3dImportError::MultipleSolids);
    }
    let handle = if scale == 1.0 { handle } else { kernel.scale_sync(&handle, scale, [0.0; 3]).map_err(|error| invalid(error.to_string()))? };
    let losses = source.contains("STYLED_ITEM").then(|| Process3dLoss::new("process3d.media.loss.presentation", Vec::new())).into_iter().collect();
    Ok(Process3dStock { solid: crate::exchange::captured_solid(&kernel, &handle)?, losses })
}
''')

MESH = [("stl", "🔺️stl/🔖️ascii", "Stl"), ("obj", "🧊️obj/🔖️3.0", "Obj"), ("ply", "🧱️ply/🔖️1.0", "Ply"), ("dwg", "🖊️dwg/🔖️ac1024", "Dwg"), ("dxf", "🖋️dxf/🔖️r12", "Dxf")]
for name, folder, variant in MESH + [("png", "📷️png/🔖️1.2", "Png")]:
    write(f"{OUT}/{folder}/✳️any/🦀️.rs", f'''//! 📤️ process3d -> {name}: the evaluated mesh through the semio mesh {name} codec.

''' + SCENE + f'''use semio_s_artifact_stdio_semio_mesh::io::SemioMeshFormat;

/// 📤️ The {name.upper()} file of the workpiece at the cursor; `None` when nothing remains.
pub fn serialize_model(scene: &ProcessWorkingScene, resolved_up_to: Option<usize>) -> Result<Option<Vec<u8>>, String> {{
    crate::exchange::evaluated_mesh(scene, resolved_up_to)?.map(|mesh| semio_s_artifact_stdio_semio_mesh_export::encode_mesh(&mesh, SemioMeshFormat::{variant})).transpose()
}}
''')

for name, folder, variant in [m for m in MESH if m[0] in ("stl", "obj", "ply")]:
    write(f"{IN}/{folder}/✳️any/🦀️.rs", f'''//! 📥️ process3d <- {name}: the semio mesh {name} codec, then a solid or a display-only stock.

use crate::exchange::{{Process3dImportError, Process3dStock}};
use semio_s_artifact_stdio_semio_mesh::io::SemioMeshFormat;

/// 📥️ The stock of a {name.upper()} file.
pub fn deserialize_model(bytes: &[u8]) -> Result<Process3dStock, Process3dImportError> {{
    let mesh = semio_s_artifact_stdio_semio_mesh_import::decode_mesh(bytes, SemioMeshFormat::{variant}).map_err(Process3dImportError::InvalidData)?;
    crate::exchange::mesh_stock(&mesh, None, Vec::new())
}}
''')

write(f"{IN}/🖋️dxf/🔖️r12/✳️any/🦀️.rs", '''//! 📥️ process3d <- dxf: the surfaces of the drawing become the stock; entities without a surface are reported.

use crate::exchange::{Process3dImportError, Process3dLoss, Process3dStock};
use semio_plugin::ArtifactDeserializer;
use semio_s_artifact_stdio_semio_mesh_import::deserializers::artifacts::dxf::v_r12::any::{dxf_skipped_entities, SemioMeshFromDxf};

/// 📥️ The stock of a DXF file.
pub fn deserialize_model(bytes: &[u8]) -> Result<Process3dStock, Process3dImportError> {
    let invalid = |cause: String| Process3dImportError::InvalidData(cause);
    let text = std::str::from_utf8(bytes).map_err(|error| invalid(error.to_string()))?;
    let drawing = semio_s_artifact_stdio_dxf::standards::v_r12::subsets::any::io::text::snapshot::parse_dxf_document(text).map_err(invalid)?;
    let skipped = dxf_skipped_entities(&drawing);
    let mesh = semio_framework_async::poll::resolve_ready(SemioMeshFromDxf::deserialize(&drawing)).map_err(|error| invalid(error.to_string()))?;
    crate::exchange::mesh_stock(&mesh, None, Process3dLoss::skipped_entities(skipped).into_iter().collect())
}
''')

write(f"{IN}/🖊️dwg/🔖️ac1024/✳️any/🦀️.rs", '''//! 📥️ process3d <- dwg: polyface meshes and 3D faces become the stock; other entities are reported.

use crate::exchange::{Process3dImportError, Process3dLoss, Process3dStock};
use semio_plugin::ArtifactDeserializer;
use semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::dwg_mesh_rows;
use semio_s_artifact_stdio_semio_mesh_import::deserializers::artifacts::dwg::v_ac1024::any::SemioMeshFromDwg;

/// 📥️ The stock of a DWG file.
pub fn deserialize_model(bytes: &[u8]) -> Result<Process3dStock, Process3dImportError> {
    let invalid = |cause: String| Process3dImportError::InvalidData(cause);
    let drawing = semio_s_artifact_stdio_dwg_read::standards::v_ac1024::subsets::any::io::import::decode_dwg(bytes).map_err(invalid)?;
    let skipped = drawing.drawing.to_native().map_err(invalid)?.entities.iter().filter(|entity| dwg_mesh_rows(&entity.geometry).1.is_empty()).count();
    let mesh = semio_framework_async::poll::resolve_ready(SemioMeshFromDwg::deserialize(&drawing)).map_err(|error| invalid(error.to_string()))?;
    let losses = (skipped > 0).then(|| Process3dLoss::new("process3d.media.loss.entities", vec![("count", skipped.to_string()), ("kinds", "DWG".into())]));
    crate::exchange::mesh_stock(&mesh, None, losses.into_iter().collect())
}
''')

write(f"{OUT}/🎬️gltf/🔖️2.0/✳️any/🦀️.rs", '''//! 📤️ process3d -> gltf / glb: the evaluated mesh through the semio mesh glTF serializer.

use semio_plugin::ArtifactSerializer;
''' + SCENE + '''use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::export::{encode_glb, serialize_gltf_document};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMeshSnapshot;
use semio_s_artifact_stdio_semio_mesh_export::serializers::artifacts::gltf::v2_0::any::SemioMeshToGltf;

fn document(mesh: &SemioMeshSnapshot) -> Result<GltfSnapshot, String> {
    semio_framework_async::poll::resolve_ready(SemioMeshToGltf::serialize(mesh)).map_err(|error| error.to_string())
}

/// 📦️ `mesh` as one binary `.glb` container.
pub fn mesh_to_glb(mesh: &SemioMeshSnapshot) -> Result<Vec<u8>, String> {
    encode_glb(&document(mesh)?)
}

/// 📤️ The `.gltf` JSON file of the workpiece at the cursor; `None` when nothing remains.
pub fn serialize_gltf_model(scene: &ProcessWorkingScene, resolved_up_to: Option<usize>) -> Result<Option<Vec<u8>>, String> {
    crate::exchange::evaluated_mesh(scene, resolved_up_to)?.map(|mesh| Ok(serialize_gltf_document(&document(&mesh)?))).transpose()
}

/// 📤️ The `.glb` file of the workpiece at the cursor; `None` when nothing remains.
pub fn serialize_glb_model(scene: &ProcessWorkingScene, resolved_up_to: Option<usize>) -> Result<Option<Vec<u8>>, String> {
    crate::exchange::evaluated_mesh(scene, resolved_up_to)?.map(|mesh| mesh_to_glb(&mesh)).transpose()
}
''')

write(f"{IN}/🎬️gltf/🔖️2.0/✳️any/🦀️.rs", '''//! 📥️ process3d <- gltf / glb: the semio mesh glTF deserializer, then a solid or a display-only stock.

use crate::exchange::{Process3dImportError, Process3dLoss, Process3dStock};
use semio_plugin::ArtifactDeserializer;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::{decode_glb, parse_gltf_document};
use semio_s_artifact_stdio_semio_mesh_import::deserializers::artifacts::gltf::v2_0::any::SemioMeshFromGltf;

/// 📥️ The stock of a `.glb` or `.gltf` file.
pub fn deserialize_model(bytes: &[u8]) -> Result<Process3dStock, Process3dImportError> {
    let invalid = |cause: String| Process3dImportError::InvalidData(cause);
    let binary = bytes.starts_with(b"glTF");
    let gltf = if binary { decode_glb(bytes) } else { parse_gltf_document(bytes) }.map_err(invalid)?;
    let placed = gltf.document.nodes.iter().any(|node| node.matrix.is_some() || node.translation.is_some() || node.rotation.is_some() || node.scale.is_some());
    let mesh = semio_framework_async::poll::resolve_ready(SemioMeshFromGltf::deserialize(&gltf)).map_err(|error| invalid(error.to_string()))?;
    let losses = placed.then(|| Process3dLoss::new("process3d.media.loss.placements", Vec::new()));
    crate::exchange::mesh_stock(&mesh, binary.then_some(bytes), losses.into_iter().collect())
}
''')

write("🔀️exchange/🦀️.rs", '''//! 🔀️ process3d model exchange: the format tables, the losses each direction reports and the dispatch onto the import and export leaves.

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
                None => importers_glb(&triangles).map_err(invalid)?,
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

fn importers_glb(mesh: &SemioMeshSnapshot) -> Result<Vec<u8>, String> {
    exporters::gltf::v2_0::any::mesh_to_glb(mesh)
}
//#endregion 🔖️MeshBridge

//#region 🔖️Export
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
        losses.push(Process3dLoss::new("process3d.media.loss.material", vec![format(), ("material", format!("{material:?}"))]));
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
''')

# io root
root = io / "🦀️.rs"
text = root.read_text()

LEAVES = [("step", "v_ap214", "📐️step/🔖️ap214"), ("gltf", "v2_0", "🎬️gltf/🔖️2.0"), ("obj", "v3_0", "🧊️obj/🔖️3.0"), ("stl", "v_ascii", "🔺️stl/🔖️ascii"), ("ply", "v1_0", "🧱️ply/🔖️1.0"), ("dwg", "v_ac1024", "🖊️dwg/🔖️ac1024"), ("dxf", "v_r12", "🖋️dxf/🔖️r12")]
def mounts(base, leaves):
    return "".join(f'''            #[path = "."]
            pub mod {name} {{
                #[path = "."]
                pub mod {version} {{
                    #[path = "."]
                    pub mod any {{
                        #[path = "{base}/{folder}/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }}
                }}
            }}
''' for name, version, folder in leaves)

for base, leaves, marker in [(IN, LEAVES, "pub mod deserializers {"), (OUT, LEAVES + [("png", "v1_2", "📷️png/🔖️1.2")], "pub mod serializers {")]:
    at = text.index(marker)
    at = text.index("pub mod artifacts {\n", at) + len("pub mod artifacts {\n")
    text = text[:at] + mounts(base, leaves) + text[at:]

start = text.index("//#region 🔖️MediaImportExport")
end = text.index("//#endregion 🔖️MediaImportExport") + len("//#endregion 🔖️MediaImportExport\n")
text = text[:start] + '''#[path = "🔀️exchange/🦀️.rs"]
pub mod exchange;
pub use exchange::*;
''' + text[end:]
text = text.replace("use semio_s_artifact_stdio_step::geometry::StepMetresSolidExporter;\nuse semio_s_artifact_stdio_step::geometry::StepSolidImporter;\n", "")
text = text.replace('''pub fn import_stdio_kinds() -> &'static [&'static str] {
    &["stdio.json", "stdio.txt"]
}
pub fn export_stdio_kinds() -> &'static [&'static str] {
    &["stdio.json", "stdio.txt"]
}''', '''/// 📥️ The stdio kinds with a mounted import leaf.
pub fn import_stdio_kinds() -> &'static [&'static str] {
    semio_s_artifact_process_process3d_model::snapshot::PROCESS3D_IMPORT_STDIO_KINDS
}
/// 📤️ The stdio kinds with a mounted export leaf.
pub fn export_stdio_kinds() -> &'static [&'static str] {
    semio_s_artifact_process_process3d_model::snapshot::PROCESS3D_EXPORT_STDIO_KINDS
}''')

# derived composition
a = text.index("    const DEP_JSON: Dialect")
b = text.index("    pub struct Process3dComposerComposition;")
DIALECTS = [("step", "ap214"), ("gltf", "2.0"), ("obj", "3.0"), ("stl", "ascii"), ("ply", "1.0"), ("dwg", "ac1024"), ("dxf", "r12"), ("json", "rfc8259"), ("txt", "utf-8")]
def dialect(name, standard):
    return f'Dialect {{ artifact_kind: "s.stdio.{name}", standard: StandardId("{standard}"), subset: SubsetId("*") }}'
text = text[:a] + "    const DEPENDENCIES: &[(Dialect, &str)] = &[\n" + "".join(f'        ({dialect(n, s)}, "stdio.{n}"),\n' for n, s in DIALECTS) + "    ];\n\n" + text[b:]
a = text.index("        fn reads() -> &'static [Dialect] {")
b = text.index("pub use derived_composition::*;")
text = text[:a] + '''        fn reads() -> &'static [Dialect] {
            static READS: std::sync::LazyLock<Vec<Dialect>> = std::sync::LazyLock::new(|| std::iter::once(DIALECT).chain(DEPENDENCIES.iter().map(|(dialect, _)| *dialect)).collect());
            &READS
        }

        fn compose(sources: &[ComposeSource<'_>]) -> Result<Composition<Self::Snapshot>, ComposeError> {
            for source in sources {
                let bytes: &[u8] = match &source.payload {
                    AnalyzeSource::Text(t) => t.as_bytes(),
                    AnalyzeSource::Binary(b) => b,
                };
                if source.dialect == DIALECT {
                    let native = match &source.payload {
                        AnalyzeSource::Text(t) => AnalyzeSource::Text(t),
                        AnalyzeSource::Binary(b) => AnalyzeSource::Binary(b),
                    };
                    let analysis = Process3dAnalyzer::analyze(&[native]);
                    if let Some(snapshot) = analysis.parts.snapshot {
                        return Ok(Composition { snapshot, confidence: analysis.confidence, diagnostics: analysis.diagnostics });
                    }
                }
                if let Some((_, kind)) = DEPENDENCIES.iter().find(|(dialect, _)| source.dialect == *dialect) {
                    if let Ok(import) = crate::exchange::import_process3d_bytes(kind, bytes) {
                        return Ok(Composition { snapshot: import.snapshot, confidence: semio_plugin::io::Confidence::Medium, diagnostics: crate::exchange::loss_diagnostics(&import.losses) });
                    }
                }
            }
            Err(ComposeError { message: "Process3dComposerComposition: no source in a known read dialect".into(), diagnostics: Vec::new() })
        }
    }
}
''' + text[b:]

# composer export entries
a = text.index("    const EXPORT_JSON_DIALECT: Dialect")
b = text.index("    //#endregion 🔖️ExportEntries")
OUTS = [("step", "ap214", "step"), ("gltf", "2.0", "glb"), ("obj", "3.0", "obj"), ("stl", "ascii", "stl"), ("ply", "1.0", "ply"), ("dwg", "ac1024", "dwg"), ("dxf", "r12", "dxf"), ("png", "1.2", "png"), ("json", "rfc8259", "json"), ("txt", "utf-8", "txt")]
block = "".join(f'    const EXPORT_{n.upper()}_DIALECT: Dialect = {dialect(n, s)};\n' for n, s, _ in OUTS)
block += '''
    fn compose_export<'a>(sources: &'a [ErasedComposeSource], dialect: Dialect, format: &'static str) -> semio_plugin::ComposeFuture<'a> {
        Box::pin(async move {
            let failed = |message: String| ComposeError { message, diagnostics: Vec::new() };
            let snapshot = rebuild_native_snapshot(sources)?;
            let export = crate::exchange::export_process3d_model(&snapshot, None, format).map_err(failed)?.ok_or_else(|| failed("no workpiece remains to export".into()))?;
            let semio_framework::DslValue::String(data) = export.data else { return Err(failed("the export carries no file".into())) };
            let bytes = if export.encoding.is_some() { base64_codec::base64_standard_decode(data.as_bytes()).map_err(|error| failed(error.to_string()))? } else { data.into_bytes() };
            Ok(ComposedArtifact { dialect, payload: IoPayload::Binary(bytes), diagnostics: crate::exchange::loss_diagnostics(&export.losses), confidence: semio_plugin::io::Confidence::Medium })
        })
    }
'''
block += "".join(f'''    fn compose_export_{n}(sources: &[ErasedComposeSource]) -> semio_plugin::ComposeFuture<'_> {{
        compose_export(sources, EXPORT_{n.upper()}_DIALECT, "{f}")
    }}
''' for n, s, f in OUTS)
text = text[:a] + block + text[b:]
a = text.index("                    ComposerEntry { writes: EXPORT_JSON_DIALECT")
b = text.index("                ]\n            })\n            .as_slice()", a)
text = text[:a] + "".join(f'                    ComposerEntry {{ writes: EXPORT_{n.upper()}_DIALECT, reads: &[PROCESS3D_DIALECT], compose: compose_export_{n} }},\n' for n, _, _ in OUTS) + text[b:]

a = text.index("#[cfg(test)]\nmod gltf_format_tests {")
text = text[:a] + '''#[cfg(test)]
#[path = "🧪️tests/🔬️exchange/🦀️.rs"]
mod exchange_tests;
'''
root.write_text(text)

ex = io / "🔀️exchange/🦀️.rs"
ex.write_text(ex.read_text().replace('''fn importers_glb(mesh: &SemioMeshSnapshot) -> Result<Vec<u8>, String> {
    exporters::gltf::v2_0::any::mesh_to_glb(mesh)
}
''', '').replace("None => importers_glb(&triangles).map_err(invalid)?,", "None => exporters::gltf::v2_0::any::mesh_to_glb(&triangles).map_err(invalid)?,").replace("//#region 🔖️Export\n", '''//#region 🔖️Export
/// ⚠️ The losses as composition diagnostics: the notice code with its placeholder values.
pub fn loss_diagnostics(losses: &[Process3dLoss]) -> Vec<semio_framework_diagnostic::Diagnostic> {
    losses.iter().map(|loss| semio_framework_diagnostic::Diagnostic::warning(loss.code, semio_framework_diagnostic::TextSpan::at(1, 1), loss.params.iter().map(|(name, value)| format!("{name}={value}")).collect::<Vec<_>>().join(", "))).collect()
}

'''))
