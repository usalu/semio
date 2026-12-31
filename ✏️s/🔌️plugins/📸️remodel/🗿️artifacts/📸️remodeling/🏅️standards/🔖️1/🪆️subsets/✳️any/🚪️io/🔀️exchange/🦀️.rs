//! 🔀️ Files in and out of a remodeling document: one table row per format. Mesh codecs are stdio's `semio/mesh`
//! bridges; a format that cannot hold part of the document names what it leaves out.

use super::*;
use std::borrow::Cow;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::{decode_glb, parse_gltf_document};
use semio_s_artifact_remodel_remodeling_schema::standards::v1::subsets::any::schema::{REMODELING_EXPORT_STDIO_KINDS, REMODELING_IMPORT_STDIO_KINDS};
use semio_s_artifact_stdio_semio_mesh::io::SemioMeshFormat;

/// 📏️ Largest model file read; its data URL stays inside one retained import.
pub const REMODELING_MODEL_FILE_MAXIMUM_BYTES: usize = 40 << 20;
/// 🔺️ Largest vertex count and triangle count of an imported mesh.
pub const REMODELING_MODEL_MAXIMUM_ELEMENTS: usize = if REMODELING_IMPORT_MESH_VERTICES < REMODELING_IMPORT_MESH_TRIANGLES { REMODELING_IMPORT_MESH_VERTICES } else { REMODELING_IMPORT_MESH_TRIANGLES };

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
    NoGeometry,
    TooLarge,
    TooMany,
}

impl std::fmt::Display for ExchangeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Format(detail) => write!(formatter, "unsupported format: {detail}"),
            Self::Empty(detail) => write!(formatter, "nothing to exchange: {detail}"),
            Self::Codec(detail) => formatter.write_str(detail),
            Self::NoGeometry => formatter.write_str("the file holds no triangles or points"),
            Self::TooLarge => write!(formatter, "the file is larger than {} MiB", REMODELING_MODEL_FILE_MAXIMUM_BYTES >> 20),
            Self::TooMany => write!(formatter, "the model has more than {REMODELING_MODEL_MAXIMUM_ELEMENTS} vertices or triangles"),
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
    snapshot.validate_component_assembly().map_err(|reason| format!("invalid component assembly: {reason}"))?;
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
            let mut semio = scene_mesh_semio(scene).and_then(|_| scene_textured_mesh_semio(scene)).map_err(ExchangeError::Empty)?;
            world_to_gltf(&mut semio);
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
            (stating_metres(semio_s_artifact_stdio_semio_mesh_export::encode_mesh(&semio, codec).map_err(ExchangeError::Codec)?, codec), surface_omissions(scene, codec, cloud))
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

/// 📏️ The unit the numbers of a mesh file were read in, and whether the file states it itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileUnit {
    pub symbol: &'static str,
    pub per_metre: u16,
    pub stated: bool,
}

const FILE_NOTE: &str = "semio remodel";
const FILE_NOTE_BYTES: usize = 256;

/// 🧾️ The unit, and whether Y points up, that this editor wrote into the head of a mesh file.
fn stated_unit(bytes: &[u8]) -> Option<(FileUnit, bool)> {
    let head = String::from_utf8_lossy(&bytes[..bytes.len().min(FILE_NOTE_BYTES)]);
    let line = head[head.find(FILE_NOTE)?..].split(['\n', '\0']).next()?;
    let word = |key: &str| line.split_whitespace().find_map(|word| word.strip_prefix(key));
    let (symbol, per_metre) = match word("unit=")? {
        "m" => ("m", 1),
        "cm" => ("cm", 100),
        "mm" => ("mm", 1000),
        _ => return None,
    };
    Some((FileUnit { symbol, per_metre, stated: true }, word("up=") == Some("y")))
}

/// 📐️ Brings the numbers of an STL, OBJ or PLY mesh to metres with Z up. Without a note an STL holds millimetres, as
/// is customary for it, unless it is under ten across; OBJ and PLY are read as metres.
fn in_metres(semio: &mut SemioMeshSnapshot, format: SemioMeshFormat, bytes: &[u8]) -> Option<FileUnit> {
    if !matches!(format, SemioMeshFormat::Stl | SemioMeshFormat::Obj | SemioMeshFormat::Ply) {
        return None;
    }
    let (unit, y_up) = stated_unit(bytes).unwrap_or_else(|| {
        let (mut low, mut high) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for point in semio.meshes.iter().flat_map(|mesh| &mesh.primitives).flat_map(|primitive| &primitive.positions) {
            for (axis, value) in [point.x, point.y, point.z].into_iter().enumerate() {
                low[axis] = low[axis].min(value);
                high[axis] = high[axis].max(value);
            }
        }
        let millimetres = format == SemioMeshFormat::Stl && (0..3).any(|axis| high[axis] - low[axis] >= 10.0);
        (FileUnit { symbol: if millimetres { "mm" } else { "m" }, per_metre: if millimetres { 1000 } else { 1 }, stated: false }, false)
    });
    let scale = 1.0 / f64::from(unit.per_metre);
    for primitive in semio.meshes.iter_mut().flat_map(|mesh| &mut mesh.primitives) {
        for point in &mut primitive.positions {
            let (y, z) = if y_up { (-point.z, point.y) } else { (point.y, point.z) };
            (point.x, point.y, point.z) = (point.x * scale, y * scale, z * scale);
        }
        if y_up {
            for normal in &mut primitive.normals {
                (normal.y, normal.z) = (-normal.z, normal.y);
            }
        }
    }
    Some(unit)
}

/// 🧾️ States in the head of an exported STL, OBJ or PLY that its numbers are metres with Z up.
fn stating_metres(mut bytes: Vec<u8>, format: SemioMeshFormat) -> Vec<u8> {
    let note = format!("{FILE_NOTE} unit=m up=z");
    let line_end = |bytes: &[u8], from: usize| bytes[from..].iter().position(|byte| *byte == b'\n').map(|at| from + at + 1);
    match format {
        SemioMeshFormat::Obj => {
            bytes.splice(0..0, format!("# {note}\n").into_bytes());
        }
        SemioMeshFormat::Ply => {
            if let Some(at) = line_end(&bytes, 0).and_then(|first| line_end(&bytes, first)) {
                bytes.splice(at..at, format!("comment {note}\n").into_bytes());
            }
        }
        SemioMeshFormat::Stl if bytes.starts_with(b"solid") => {
            if let Some(end) = line_end(&bytes, 0) {
                bytes.splice(0..end, format!("solid {note}\n").into_bytes());
            }
        }
        SemioMeshFormat::Stl if bytes.len() >= 84 => {
            let mut head = note.into_bytes();
            head.resize(80, 0);
            bytes[..80].copy_from_slice(&head);
        }
        _ => {}
    }
    bytes
}

/// 📦️ One read file; `skipped` counts the entities of the file that have no surface.
#[derive(Clone, Debug, PartialEq)]
pub struct Imported {
    pub kind: ImportedKind,
    pub scene: Box<RemodelingSnapshot>,
    pub skipped: Vec<(String, usize)>,
    pub unit: Option<FileUnit>,
}

fn codec(reason: &str) -> ExchangeError {
    ExchangeError::Codec(reason.to_string())
}

/// 🔺️ The bytes of an STL file as its decoder reads them: ASCII text made readable, or the binary records alone.
fn plain_stl(bytes: &[u8]) -> Result<Cow<'_, [u8]>, ExchangeError> {
    let declared = bytes.get(80..84).and_then(|count| <[u8; 4]>::try_from(count).ok()).map(|count| u32::from_le_bytes(count) as usize);
    let exact = declared.and_then(|count| count.checked_mul(50)?.checked_add(84));
    if bytes.trim_ascii_start().starts_with(b"solid") && !bytes.contains(&0) && exact != Some(bytes.len()) {
        let text = String::from_utf8_lossy(bytes.trim_ascii_start()).into_owned();
        if !text.contains("endsolid") {
            return Err(codec("the STL file is truncated"));
        }
        return Ok(Cow::Owned(text.into_bytes()));
    }
    let (Some(count), Some(length)) = (declared, exact) else { return Err(codec("the STL file is truncated")) };
    if count > REMODELING_MODEL_MAXIMUM_ELEMENTS {
        return Err(ExchangeError::TooMany);
    }
    bytes.get(..length).map(Cow::Borrowed).ok_or_else(|| codec("the STL file declares more triangles than it holds"))
}

/// 🗽️ OBJ text without object and group lines, which the merged surface does not keep: faces outside a named
/// object would be lost and many group names multiply memory. Names in other encodings become replacement marks.
fn plain_obj(bytes: &[u8]) -> Result<Cow<'_, [u8]>, ExchangeError> {
    let source = String::from_utf8_lossy(bytes);
    let mut text = String::with_capacity(source.len());
    let mut triangles = 0usize;
    for line in source.lines() {
        match line.split_whitespace().next() {
            Some("o" | "g") => continue,
            Some("f") => triangles = triangles.saturating_add(line.split_whitespace().count().saturating_sub(3)),
            _ => {}
        }
        if triangles > REMODELING_MODEL_MAXIMUM_ELEMENTS / 3 {
            return Err(ExchangeError::TooMany);
        }
        text.push_str(line);
        text.push('\n');
    }
    Ok(Cow::Owned(text.into_bytes()))
}

/// 📏️ Width, height and depth of the mesh result in the units of the file it came from.
pub fn model_size(scene: &RemodelingSnapshot) -> String {
    let positions = scene_mesh_data(scene).map(|mesh| mesh.positions).unwrap_or_default();
    let (mut low, mut high) = ([f32::MAX; 3], [f32::MIN; 3]);
    for point in positions.chunks_exact(3) {
        for axis in 0..3 {
            low[axis] = low[axis].min(point[axis]);
            high[axis] = high[axis].max(point[axis]);
        }
    }
    let [x, y, z]: [f32; 3] = std::array::from_fn(|axis| (high[axis] - low[axis]).max(0.0));
    format!("{x:.3} × {y:.3} × {z:.3}")
}

fn ply_width(kind: &str) -> Option<usize> {
    match kind {
        "char" | "int8" | "uchar" | "uint8" => Some(1),
        "short" | "int16" | "ushort" | "uint16" => Some(2),
        "int" | "int32" | "uint" | "uint32" | "float" | "float32" => Some(4),
        "double" | "float64" => Some(8),
        _ => None,
    }
}

/// 🧱️ One declared PLY property: the width of its list count when it is a list, and the width of one value.
struct PlyColumn {
    count: Option<(usize, bool)>,
    width: usize,
}

fn guard_ply(bytes: &[u8]) -> Result<(), ExchangeError> {
    let truncated = || codec("the PLY file declares more data than it holds");
    let marker = b"end_header";
    let at = bytes.windows(marker.len()).position(|window| window == marker).ok_or_else(|| codec("the PLY header does not end"))?;
    let body_start = at + bytes[at..].iter().position(|&byte| byte == b'\n').ok_or_else(truncated)? + 1;
    let header = std::str::from_utf8(&bytes[..body_start]).map_err(|_| codec("the PLY header is not text"))?;
    let body = &bytes[body_start..];
    let (mut ascii, mut big) = (false, false);
    let mut elements: Vec<(usize, Vec<PlyColumn>)> = Vec::new();
    let mut faces = 0usize;
    for line in header.lines().map(str::trim) {
        if let Some(rest) = line.strip_prefix("format ") {
            ascii = rest.trim_start().starts_with("ascii");
            big = rest.trim_start().starts_with("binary_big_endian");
        } else if let Some(rest) = line.strip_prefix("element ") {
            let count = rest.split_whitespace().nth(1).and_then(|count| count.parse::<usize>().ok()).ok_or_else(|| codec("a PLY element has no count"))?;
            if rest.split_whitespace().next() == Some("face") {
                faces = count;
            }
            if count > body.len() || elements.len() == 8 {
                return Err(truncated());
            }
            elements.push((count, Vec::new()));
        } else if let Some(rest) = line.strip_prefix("property ") {
            let words: Vec<&str> = rest.split_whitespace().collect();
            let column = match words.as_slice() {
                ["list", count, value, ..] => PlyColumn { count: Some((ply_width(count).filter(|_| !count.starts_with("float") && *count != "double").ok_or_else(|| codec("a PLY list count is not an integer"))?, !count.starts_with('u'))), width: ply_width(value).ok_or_else(|| codec("unknown PLY property type"))? },
                [kind, ..] => PlyColumn { count: None, width: ply_width(kind).ok_or_else(|| codec("unknown PLY property type"))? },
                [] => return Err(codec("an empty PLY property")),
            };
            let (_, columns) = elements.last_mut().ok_or_else(|| codec("a PLY property precedes its element"))?;
            if columns.len() == 32 {
                return Err(codec("a PLY element has too many properties"));
            }
            columns.push(column);
        }
    }
    if faces > 0 && elements.iter().any(|(count, _)| *count > REMODELING_MODEL_MAXIMUM_ELEMENTS) {
        return Err(ExchangeError::TooMany);
    }
    let mut tokens = if ascii { std::str::from_utf8(body).map_err(|_| codec("the PLY body is not text"))?.split_whitespace() } else { "".split_whitespace() };
    let mut offset = 0usize;
    for (count, columns) in &elements {
        if columns.is_empty() && *count > 0 {
            return Err(codec("a PLY element has no properties"));
        }
        for _ in 0..*count {
            for column in columns {
                if ascii {
                    let token = tokens.next().ok_or_else(truncated)?;
                    if column.count.is_some() {
                        let items = token.parse::<usize>().ok().filter(|items| *items <= body.len()).ok_or_else(truncated)?;
                        for _ in 0..items {
                            tokens.next().ok_or_else(truncated)?;
                        }
                    }
                    continue;
                }
                let items = match column.count {
                    Some((width, signed)) => {
                        let raw = body.get(offset..offset + width).ok_or_else(truncated)?;
                        offset += width;
                        let value = (0..width).fold(0u64, |value, index| (value << 8) | u64::from(raw[if big { index } else { width - 1 - index }]));
                        if signed && value >> (8 * width - 1) != 0 {
                            return Err(codec("a PLY list count is negative"));
                        }
                        value as usize
                    }
                    None => 1,
                };
                offset = items.checked_mul(column.width).and_then(|length| offset.checked_add(length)).filter(|end| *end <= body.len()).ok_or_else(truncated)?;
            }
        }
    }
    Ok(())
}

fn guard_gltf(bytes: &[u8]) -> Result<(), ExchangeError> {
    let gltf = if bytes.starts_with(b"glTF") { decode_glb(bytes) } else { parse_gltf_document(bytes) }.map_err(ExchangeError::Codec)?;
    let document = &gltf.document;
    if document.images.len() > 64 {
        return Err(codec("the glTF file has more than 64 images"));
    }
    if document.extensions_required.iter().any(|name| name.contains("draco") || name.contains("meshopt")) {
        return Err(codec("the glTF geometry is compressed (Draco or meshopt); export it without compression"));
    }
    let far = |offset: usize| offset > REMODELING_MODEL_FILE_MAXIMUM_BYTES;
    if document.buffer_views.iter().any(|view| far(view.byte_offset) || view.byte_stride.is_some_and(|stride| stride > 252)) || document.accessors.iter().any(|accessor| far(accessor.byte_offset) || accessor.sparse.as_ref().is_some_and(|sparse| far(sparse.indices.byte_offset) || far(sparse.values.byte_offset))) {
        return Err(codec("a glTF accessor points outside its buffer"));
    }
    let limit = 3 * REMODELING_MODEL_MAXIMUM_ELEMENTS;
    let (mut vertices, mut corners, mut primitives) = (0usize, 0usize, 0usize);
    for primitive in document.meshes.iter().flat_map(|mesh| &mesh.primitives) {
        primitives += 1;
        let position = primitive.attributes.iter().find(|(name, _)| name == "POSITION").map(|(_, index)| *index);
        for index in primitive.attributes.iter().map(|(_, index)| *index).chain(primitive.indices) {
            let accessor = document.accessors.get(index).ok_or_else(|| codec("a glTF accessor is missing"))?;
            if accessor.count > limit || accessor.sparse.as_ref().is_some_and(|sparse| sparse.count > limit) {
                return Err(ExchangeError::TooMany);
            }
            if Some(index) == position {
                vertices = vertices.saturating_add(accessor.count);
            }
            if Some(index) == primitive.indices {
                corners = corners.saturating_add(accessor.count);
            }
        }
        if vertices > REMODELING_MODEL_MAXIMUM_ELEMENTS || corners > limit || primitives > 4_096 {
            return Err(ExchangeError::TooMany);
        }
    }
    Ok(())
}

/// 🛡️ Decodes a model file after checking its size and the counts it declares: the mesh, whether it is a surface,
/// and the entities of the file that have none.
fn read_mesh(bytes: &[u8], format: SemioMeshFormat) -> Result<(SemioMeshSnapshot, bool, Vec<(String, usize)>), ExchangeError> {
    if bytes.len() > REMODELING_MODEL_FILE_MAXIMUM_BYTES {
        return Err(ExchangeError::TooLarge);
    }
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    let plain = match format {
        SemioMeshFormat::Stl => plain_stl(bytes)?,
        SemioMeshFormat::Obj => plain_obj(bytes)?,
        SemioMeshFormat::Ply => {
            guard_ply(bytes)?;
            Cow::Borrowed(bytes)
        }
        SemioMeshFormat::Gltf => {
            guard_gltf(bytes)?;
            Cow::Borrowed(bytes)
        }
        _ => Cow::Borrowed(bytes),
    };
    let mut semio = semio_s_artifact_stdio_semio_mesh_import::decode_mesh(&plain, format).map_err(ExchangeError::Codec)?;
    if format == SemioMeshFormat::Gltf {
        gltf_to_world(&mut semio);
    }
    let skipped = match format {
        SemioMeshFormat::Dxf => {
            let text = std::str::from_utf8(&plain).map_err(|error| ExchangeError::Codec(error.to_string()))?;
            semio_s_artifact_stdio_semio_mesh_import::deserializers::artifacts::dxf::v_r12::any::dxf_skipped_entities(&semio_s_artifact_stdio_dxf::standards::v_r12::subsets::any::io::text::snapshot::parse_dxf_document(text).map_err(ExchangeError::Codec)?)
        }
        _ => Vec::new(),
    };
    for primitive in semio.meshes.iter_mut().flat_map(|mesh| &mut mesh.primitives) {
        if primitive.positions.iter().any(|point| [point.x, point.y, point.z].iter().any(|value| !(*value as f32).is_finite())) {
            return Err(codec("the model has coordinates that are not finite numbers"));
        }
        if primitive.normals.iter().any(|normal| {
            let length = normal.x * normal.x + normal.y * normal.y + normal.z * normal.z;
            !length.is_finite() || length <= 1e-24
        }) {
            primitive.normals.clear();
        }
        if format == SemioMeshFormat::Ply && primitive.topology == SemioTopology::Triangles && primitive.indices.is_empty() {
            primitive.topology = SemioTopology::Points;
        }
    }
    let triangular = |topology: &SemioTopology| !matches!(topology, SemioTopology::Points | SemioTopology::Lines | SemioTopology::LineStrip);
    let surface = semio.meshes.iter().flat_map(|mesh| &mesh.primitives).any(|primitive| triangular(&primitive.topology) && !primitive.positions.is_empty());
    if !surface {
        return match semio.meshes.iter().flat_map(|mesh| &mesh.primitives).all(|primitive| primitive.positions.is_empty()) {
            true => Err(ExchangeError::NoGeometry),
            false => Ok((semio, false, skipped)),
        };
    }
    for mesh in &mut semio.meshes {
        mesh.primitives.retain(|primitive| triangular(&primitive.topology));
    }
    let (mut vertices, mut triangles) = (0usize, 0usize);
    for primitive in semio.meshes.iter().flat_map(|mesh| &mesh.primitives) {
        let corners = if primitive.indices.is_empty() { primitive.positions.len() } else { primitive.indices.len() };
        vertices = vertices.saturating_add(primitive.positions.len());
        triangles = triangles.saturating_add(match primitive.topology {
            SemioTopology::Triangles => corners / 3,
            SemioTopology::TriangleStrip | SemioTopology::TriangleFan => corners.saturating_sub(2),
            SemioTopology::Points | SemioTopology::Lines | SemioTopology::LineStrip => 0,
        });
    }
    if triangles == 0 {
        return Err(ExchangeError::NoGeometry);
    }
    if vertices > REMODELING_MODEL_MAXIMUM_ELEMENTS || triangles > REMODELING_MODEL_MAXIMUM_ELEMENTS {
        return Err(ExchangeError::TooMany);
    }
    Ok((semio, true, skipped))
}

/// 📥️ Reads a picked or dropped file; the name states the format.
pub fn import_file(name: &str, bytes: &[u8]) -> Result<Imported, ExchangeError> {
    let format = exchange_import_format(name).ok_or_else(|| ExchangeError::Format(name.to_string()))?;
    if bytes.is_empty() {
        return Err(ExchangeError::Empty("the file is empty".into()));
    }
    let text = || std::str::from_utf8(bytes).map_err(|error| ExchangeError::Codec(error.to_string()));
    let document = |scene| Imported { kind: ImportedKind::Document, scene: Box::new(scene), skipped: Vec::new(), unit: None };
    match format.codec {
        ExchangeCodec::Json => Ok(document(from_json_text(text()?).map_err(ExchangeError::Codec)?)),
        ExchangeCodec::Dsl => {
            let payload = semio_framework::io_schema::IoPayload::Text(text()?.to_string());
            Ok(document(semio_os_kernel::io::io_mechanism::deserialize_dsl_txt::<RemodelingSnapshot>(&payload).map_err(|error| ExchangeError::Codec(error.cause.message().to_string()))?.value))
        }
        ExchangeCodec::Mesh(codec) => {
            let (mut semio, surface, skipped) = read_mesh(bytes, codec)?;
            let unit = in_metres(&mut semio, codec, bytes);
            let (kind, scene) = match surface {
                true => (ImportedKind::Surface, scene_from_semio_mesh(&semio)),
                false => (ImportedKind::Points, scene_from_semio_cloud(&semio)),
            };
            Ok(Imported { kind, scene: Box::new(scene.map_err(ExchangeError::Codec)?), skipped, unit })
        }
    }
}

