//! 🔀️ Files in and out of a remodeling document: one table row per format. Mesh codecs are stdio's `semio/mesh`
//! bridges; a format that cannot hold part of the document names what it leaves out.

use super::*;
use semio_s_artifact_remodel_remodeling_schema::standards::v1::subsets::any::schema::{REMODELING_EXPORT_STDIO_KINDS, REMODELING_IMPORT_STDIO_KINDS};
use semio_s_artifact_stdio_semio_mesh::io::SemioMeshFormat;

/// 🧰️ How a format carries the document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExchangeCodec {
    /// 🧊️ Geometry through the `semio/mesh` bridge of that format.
    Mesh(SemioMeshFormat),
    /// 🔣️ The whole document as literal JSON.
    Json,
    /// 📝️ The whole document as DSL text.
    Dsl,
}

/// 🗂️ One file format of the exchange; `kind` names its stdio artifact.
#[derive(Clone, Copy, Debug)]
pub struct ExchangeFormat {
    pub id: &'static str,
    pub label: &'static str,
    pub kind: &'static str,
    pub extensions: &'static [&'static str],
    pub mime: &'static str,
    pub codec: ExchangeCodec,
}

/// 📋️ Every document and geometry format, in menu order. A picture is imported as a photo, not through this table.
pub static EXCHANGE_FORMATS: [ExchangeFormat; 10] = [
    ExchangeFormat { id: "glb", label: "GLB (glTF 2.0)", kind: "stdio.gltf", extensions: &["glb", "gltf"], mime: "model/gltf-binary", codec: ExchangeCodec::Mesh(SemioMeshFormat::Gltf) },
    ExchangeFormat { id: "obj", label: "OBJ", kind: "stdio.obj", extensions: &["obj"], mime: "model/obj", codec: ExchangeCodec::Mesh(SemioMeshFormat::Obj) },
    ExchangeFormat { id: "stl", label: "STL", kind: "stdio.stl", extensions: &["stl"], mime: "model/stl", codec: ExchangeCodec::Mesh(SemioMeshFormat::Stl) },
    ExchangeFormat { id: "ply", label: "PLY", kind: "stdio.ply", extensions: &["ply"], mime: "application/x-ply", codec: ExchangeCodec::Mesh(SemioMeshFormat::Ply) },
    ExchangeFormat { id: "las", label: "LAS", kind: "stdio.las", extensions: &["las"], mime: "application/vnd.las", codec: ExchangeCodec::Mesh(SemioMeshFormat::Las) },
    ExchangeFormat { id: "dwg", label: "DWG", kind: "stdio.dwg", extensions: &["dwg"], mime: "application/acad", codec: ExchangeCodec::Mesh(SemioMeshFormat::Dwg) },
    ExchangeFormat { id: "dxf", label: "DXF", kind: "stdio.dxf", extensions: &["dxf"], mime: "image/vnd.dxf", codec: ExchangeCodec::Mesh(SemioMeshFormat::Dxf) },
    ExchangeFormat { id: "json", label: "JSON", kind: "stdio.json", extensions: &["json"], mime: "application/json", codec: ExchangeCodec::Json },
    ExchangeFormat { id: "txt", label: "TXT", kind: "stdio.txt", extensions: &["txt"], mime: "text/plain", codec: ExchangeCodec::Dsl },
    ExchangeFormat { id: "png", label: "PNG", kind: "stdio.png", extensions: &["png"], mime: "image/png", codec: ExchangeCodec::Mesh(SemioMeshFormat::Png) },
];

/// 📥️ The formats a file open or a drop reads.
pub fn exchange_import_formats() -> impl Iterator<Item = &'static ExchangeFormat> {
    EXCHANGE_FORMATS.iter().filter(|format| REMODELING_IMPORT_STDIO_KINDS.contains(&format.kind) && format.codec != ExchangeCodec::Mesh(SemioMeshFormat::Png))
}

/// 📤️ The formats the export offers.
pub fn exchange_export_formats() -> impl Iterator<Item = &'static ExchangeFormat> {
    EXCHANGE_FORMATS.iter().filter(|format| REMODELING_EXPORT_STDIO_KINDS.contains(&format.kind))
}

/// 📁️ What the file picker accepts for an import.
pub fn exchange_import_accept() -> String {
    exchange_import_formats().flat_map(|format| format.extensions).map(|extension| format!(".{extension}")).collect::<Vec<_>>().join(",")
}

/// 🔎️ The importable format a file name states.
pub fn exchange_import_format(name: &str) -> Option<&'static ExchangeFormat> {
    let extension = name.rsplit_once('.')?.1.to_ascii_lowercase();
    exchange_import_formats().find(|format| format.extensions.contains(&extension.as_str()))
}

/// 🫥️ A part of the document an exported file does not hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Omission {
    /// 🗃️ Photos, streams, cameras, control points, parameters and quality reports.
    Project,
    /// ☁️ Point clouds.
    PointClouds,
    /// 🔺️ Triangles, of which only the corner points travel.
    Faces,
    /// 🖼️ The colour texture.
    Texture,
    /// 🎨️ Vertex colours.
    Colours,
    /// 🧭️ Everything beyond one picture.
    Geometry,
}

/// 📄️ One file ready to save.
#[derive(Clone, Debug, PartialEq)]
pub struct ExportedFile {
    pub name: String,
    pub mime: &'static str,
    pub bytes: Vec<u8>,
    pub omitted: Vec<Omission>,
}

/// ⛔️ Why a file could not be written or read.
#[derive(Clone, Debug, PartialEq)]
pub enum ExchangeError {
    Format(String),
    Empty(String),
    Codec(String),
}

impl std::fmt::Display for ExchangeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Format(detail) => write!(formatter, "unsupported format: {detail}"),
            Self::Empty(detail) => write!(formatter, "nothing to exchange: {detail}"),
            Self::Codec(detail) => formatter.write_str(detail),
        }
    }
}

/// 🔣️ The whole document as literal JSON text.
pub fn to_json_text(scene: &RemodelingSnapshot) -> Result<String, String> {
    let owned = remodeling_json::convert(semio_framework_value::ToValue::to_value(scene), false)?;
    Ok(semio_s_artifact_stdio_json::standards::v_rfc8259::subsets::base::io::text::snapshot::write_json_pretty(&semio_s_artifact_stdio_json::JsonSnapshot::from_value(semio_framework_pack_json::from_dsl_value(&owned)).value))
}

/// 🔣️ The document literal JSON states; an absent `schema` is filled in.
pub fn from_json_text(text: &str) -> Result<RemodelingSnapshot, String> {
    let value = semio_s_artifact_stdio_json::standards::v_rfc8259::subsets::base::io::text::snapshot::parse_json_text(text).map_err(|error| format!("parse failed: {error}"))?;
    let raw = remodeling_json::convert(semio_framework_pack_json::to_dsl_value(&semio_s_artifact_stdio_json::JsonSnapshot::from_value(value).to_pack_value()), true)?;
    let mut snapshot: RemodelingSnapshot = semio_framework_value::FromValue::from_value(raw).map_err(|error| error.to_string())?;
    if snapshot.schema.is_empty() {
        snapshot.schema = semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::REMODELING_DOCUMENT_SCHEMA.to_string();
    }
    Ok(snapshot)
}

/// 🖼️ The raster product or texture as PNG bytes, else a rendered view of the mesh; `true` for the rendered view.
pub fn png_bytes(scene: &RemodelingSnapshot) -> Result<(Vec<u8>, bool), String> {
    match remodeling_png_asset(scene) {
        Ok(asset) if asset.mime == "image/png" => Ok((base64_codec::base64_standard_decode(asset.data.as_bytes()).map_err(|error| error.to_string())?, false)),
        other => {
            let reason = other.map_or_else(|reason| reason, |asset| format!("the selected asset is {}, not image/png", asset.mime));
            let semio = scene_mesh_semio(scene).and_then(|_| scene_textured_mesh_semio(scene)).map_err(|mesh_reason| format!("{reason}; {mesh_reason}"))?;
            Ok((semio_s_artifact_stdio_semio_mesh_export::encode_mesh(&semio, SemioMeshFormat::Png)?, true))
        }
    }
}

fn surface_omissions(scene: &RemodelingSnapshot, format: SemioMeshFormat, cloud_exported: bool) -> Vec<Omission> {
    let mut omitted = Vec::new();
    if !scene.streams.is_empty() || !scene.gcps.is_empty() || !scene.calibration.cameras.is_empty() || scene.results.qc.is_some() {
        omitted.push(Omission::Project);
    }
    let mesh = scene_mesh_data(scene).ok().filter(|mesh| !mesh.positions.is_empty());
    if !cloud_exported && (scene.results.sparse.is_some() || scene.results.dense.is_some()) {
        omitted.push(Omission::PointClouds);
    }
    let Some(mesh) = mesh else { return omitted };
    if format == SemioMeshFormat::Las && !mesh.indices.is_empty() {
        omitted.push(Omission::Faces);
    }
    if mesh.paint_texture_base64.is_some() && format != SemioMeshFormat::Gltf {
        omitted.push(Omission::Texture);
    }
    if !mesh.colors.is_empty() && matches!(format, SemioMeshFormat::Stl | SemioMeshFormat::Obj | SemioMeshFormat::Dwg | SemioMeshFormat::Dxf) {
        omitted.push(Omission::Colours);
    }
    omitted
}

/// 📤️ The document as one file of the format `id`.
pub fn export_file(scene: &RemodelingSnapshot, id: &str) -> Result<ExportedFile, ExchangeError> {
    let format = exchange_export_formats().find(|format| format.id == id).ok_or_else(|| ExchangeError::Format(id.to_string()))?;
    let (bytes, omitted) = match format.codec {
        ExchangeCodec::Json => (to_json_text(scene).map_err(ExchangeError::Codec)?.into_bytes(), Vec::new()),
        ExchangeCodec::Dsl => match semio_os_kernel::io::io_mechanism::serialize_dsl_txt(scene).map_err(|error| ExchangeError::Codec(error.cause.message().to_string()))?.value {
            semio_framework::io_schema::IoPayload::Text(text) => (text.into_bytes(), Vec::new()),
            semio_framework::io_schema::IoPayload::Binary(bytes) => (bytes, Vec::new()),
        },
        ExchangeCodec::Mesh(SemioMeshFormat::Png) => {
            let (bytes, rendered) = png_bytes(scene).map_err(ExchangeError::Empty)?;
            (bytes, vec![if rendered { Omission::Geometry } else { Omission::Project }])
        }
        ExchangeCodec::Mesh(SemioMeshFormat::Gltf) => {
            let semio = scene_mesh_semio(scene).and_then(|_| scene_textured_mesh_semio(scene)).map_err(ExchangeError::Empty)?;
            let gltf = ::semio_framework_async::poll::resolve_ready(semio_s_artifact_stdio_semio_mesh_export::serializers::artifacts::gltf::v2_0::any::SemioMeshToGltf::serialize(&semio)).map_err(|error| ExchangeError::Codec(error.to_string()))?;
            let bytes = semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::export::encode_glb(&gltf).map_err(|error| ExchangeError::Codec(error.to_string()))?;
            (bytes, surface_omissions(scene, SemioMeshFormat::Gltf, false))
        }
        ExchangeCodec::Mesh(codec) => {
            let surface = scene_mesh_semio(scene);
            let (semio, cloud) = match codec {
                SemioMeshFormat::Las => (scene_cloud_semio(scene).map_err(ExchangeError::Empty)?, true),
                SemioMeshFormat::Ply => match surface {
                    Ok(semio) => (semio, false),
                    Err(_) => (scene_mesh_or_cloud_semio(scene).map_err(ExchangeError::Empty)?, true),
                },
                _ => (surface.map_err(ExchangeError::Empty)?, false),
            };
            (semio_s_artifact_stdio_semio_mesh_export::encode_mesh(&semio, codec).map_err(ExchangeError::Codec)?, surface_omissions(scene, codec, cloud))
        }
    };
    Ok(ExportedFile { name: format!("remodeling.{}", format.id), mime: format.mime, bytes, omitted })
}

/// 📥️ What a file states: a whole document, or a scene holding only the surface or only the points read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImportedKind {
    Document,
    Surface,
    Points,
}

/// 📦️ One read file; `skipped` counts the entities of the file that have no surface.
#[derive(Clone, Debug, PartialEq)]
pub struct Imported {
    pub kind: ImportedKind,
    pub scene: Box<RemodelingSnapshot>,
    pub skipped: Vec<(String, usize)>,
}

/// 📥️ Reads a picked or dropped file; the name states the format.
pub fn import_file(name: &str, bytes: &[u8]) -> Result<Imported, ExchangeError> {
    let format = exchange_import_format(name).ok_or_else(|| ExchangeError::Format(name.to_string()))?;
    if bytes.is_empty() {
        return Err(ExchangeError::Empty("the file is empty".into()));
    }
    let text = || std::str::from_utf8(bytes).map_err(|error| ExchangeError::Codec(error.to_string()));
    let document = |scene| Imported { kind: ImportedKind::Document, scene: Box::new(scene), skipped: Vec::new() };
    match format.codec {
        ExchangeCodec::Json => Ok(document(from_json_text(text()?).map_err(ExchangeError::Codec)?)),
        ExchangeCodec::Dsl => {
            let payload = semio_framework::io_schema::IoPayload::Text(text()?.to_string());
            Ok(document(semio_os_kernel::io::io_mechanism::deserialize_dsl_txt::<RemodelingSnapshot>(&payload).map_err(|error| ExchangeError::Codec(error.cause.message().to_string()))?.value))
        }
        ExchangeCodec::Mesh(codec) => {
            let semio = semio_s_artifact_stdio_semio_mesh_import::decode_mesh(bytes, codec).map_err(ExchangeError::Codec)?;
            let surface = semio.meshes.iter().flat_map(|mesh| &mesh.primitives).any(|primitive| !matches!(primitive.topology, SemioTopology::Points | SemioTopology::Lines | SemioTopology::LineStrip) && !primitive.positions.is_empty());
            let skipped = match codec {
                SemioMeshFormat::Dxf => semio_s_artifact_stdio_semio_mesh_import::deserializers::artifacts::dxf::v_r12::any::dxf_skipped_entities(&semio_s_artifact_stdio_dxf::standards::v_r12::subsets::any::io::text::snapshot::parse_dxf_document(text()?).map_err(ExchangeError::Codec)?),
                _ => Vec::new(),
            };
            let (kind, scene) = match surface {
                true => (ImportedKind::Surface, scene_from_semio_mesh(&semio)),
                false => (ImportedKind::Points, scene_from_semio_cloud(&semio)),
            };
            Ok(Imported { kind, scene: Box::new(scene.map_err(ExchangeError::Codec)?), skipped })
        }
    }
}
