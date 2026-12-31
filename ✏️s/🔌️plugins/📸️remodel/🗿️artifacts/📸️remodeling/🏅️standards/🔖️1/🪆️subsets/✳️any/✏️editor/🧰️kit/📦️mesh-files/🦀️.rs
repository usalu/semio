//! 📦️ Mesh export files: a pure and resumable writer of OBJ (zipped with MTL and texture), binary STL, binary PLY (mesh
//! or point cloud), 3MF, binary glTF, [USDZ](https://openusd.org/release/spec_usdz.html), LAS 1.2 and a zipped
//! [COLMAP](https://colmap.github.io/format.html) text model of cameras and sparse points.
//!
//! Positions arrive z-up in metres. The world transform is applied first (`rotation * (scale * p) + translation`),
//! then the unit factor, then the up axis (`y` maps `(x, y, z)` to `(x, z, -y)`). Texture coordinates count `v`
//! from the bottom of the image, as the document mesh does (only the glTF path flips it), so OBJ `vt` and PLY
//! `s t` carry them unchanged, while binary glTF flips `v`. 3MF carries geometry and vertex colours, no texture; STL carries
//! geometry only. LAS is a z-up coloured point cloud.

use std::io::Write as _;

#[path = "🖼️texture/🦀️.rs"]
mod texture;
pub use texture::*;

const VERTEX_LIMIT: usize = 1 << 23;
const TRIANGLE_LIMIT: usize = 1 << 24;
const TEXTURE_LIMIT: usize = 1 << 28;
const TEXTURE_CHUNK: usize = 1 << 12;
const TEXTURE_CHUNKS_PER_STEP: usize = 4;
const ZIP_VERSION: u16 = 20;
const ZIP_UTF8_NAMES: u16 = 0x0800;
const ZIP_DATE: u16 = 0x0021;
const USDZ_ALIGNMENT: usize = 64;
const USDZ_EXTRA_ID: u16 = 0x1986;
const LAS_HEADER_BYTES: u16 = 227;
const LAS_POINT_BYTES: u16 = 26;
const LAS_STEP_METRES: f64 = 0.001;

const CONTENT_TYPES: &str = concat!(
    "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n",
    "<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">",
    "<Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>",
    "<Default Extension=\"model\" ContentType=\"application/vnd.ms-package.3dmanufacturing-3dmodel+xml\"/>",
    "</Types>\n"
);
const RELATIONSHIPS: &str = concat!(
    "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n",
    "<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">",
    "<Relationship Target=\"/3D/3dmodel.model\" Id=\"rel0\" Type=\"http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel\"/>",
    "</Relationships>\n"
);

/// 🗂️ The file kind to write.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeshFileFormat {
    ObjZip,
    StlBinary,
    PlyBinary,
    PlyCloud,
    ThreeMf,
    Glb,
    Usdz,
    Las,
    ColmapZip,
}

impl MeshFileFormat {
    /// 🖼️ Whether the file carries the texture image.
    pub fn is_textured(self) -> bool {
        matches!(self, Self::ObjZip | Self::Glb | Self::Usdz)
    }
}

/// 📏️ The length unit of the written coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeshFileUnit {
    Metre,
    Centimetre,
    Millimetre,
}

/// 🧭️ The up axis of the written coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeshFileUp {
    Z,
    Y,
}

/// 🖼️ The encoding of a mesh texture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeshTextureMime {
    Png,
    Jpeg,
}

/// 🎨️ An already encoded texture image.
#[derive(Clone, Debug, PartialEq)]
pub struct MeshTexture {
    pub bytes: Vec<u8>,
    pub mime: MeshTextureMime,
}

/// 🕸️ The mesh to write; `normals`, `uvs` and `colors` are either empty or one per position.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshFileMesh {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub colors: Vec<[u8; 3]>,
    pub indices: Vec<[u32; 3]>,
    pub texture: Option<MeshTexture>,
}

/// 🌍️ A world similarity transform with a positive scale and an `xyzw` quaternion.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeshFileTransform {
    pub scale: f32,
    pub rotation: [f32; 4],
    pub translation: [f32; 3],
}

impl Default for MeshFileTransform {
    fn default() -> Self {
        Self { scale: 1.0, rotation: [0.0, 0.0, 0.0, 1.0], translation: [0.0; 3] }
    }
}

/// 🎚️ What to write and in which coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeshFileOptions {
    pub format: MeshFileFormat,
    pub unit: MeshFileUnit,
    pub up: MeshFileUp,
    pub transform: MeshFileTransform,
}

/// 🏷️ A per-vertex attribute named by an error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeshAttribute {
    Positions,
    Normals,
    Uvs,
    Colors,
}

/// 🚫️ Why a mesh cannot be written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeshFileError {
    EmptyMesh,
    IndexOutOfRange { triangle: usize, index: u32 },
    AttributeCount { attribute: MeshAttribute, expected: usize, found: usize },
    NonFinite { attribute: MeshAttribute, index: usize },
    InvalidTransform,
    TooLarge,
}

impl std::fmt::Display for MeshFileError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyMesh => write!(formatter, "the mesh is empty"),
            Self::IndexOutOfRange { triangle, index } => write!(formatter, "triangle {triangle} refers to the missing vertex {index}"),
            Self::AttributeCount { attribute, expected, found } => write!(formatter, "{attribute:?} has {found} entries for {expected} vertices"),
            Self::NonFinite { attribute, index } => write!(formatter, "{attribute:?} entry {index} is not finite"),
            Self::InvalidTransform => write!(formatter, "the world transform is not a similarity"),
            Self::TooLarge => write!(formatter, "the mesh is too large for one file"),
        }
    }
}

impl std::error::Error for MeshFileError {}

/// 🔁️ The prepared coordinate change of one file.
#[derive(Clone, Copy)]
struct Frame {
    rows: [[f64; 3]; 3],
    scale: f64,
    translation: [f64; 3],
    factor: f64,
    y_up: bool,
}

impl Frame {
    fn new(options: &MeshFileOptions) -> Result<Self, MeshFileError> {
        let transform = options.transform;
        let [x, y, z, w] = transform.rotation.map(f64::from);
        let length = (x * x + y * y + z * z + w * w).sqrt();
        let scale = f64::from(transform.scale);
        if !(length.is_finite() && length > 1e-6 && scale.is_finite() && scale > 0.0 && transform.translation.iter().all(|value| value.is_finite())) {
            return Err(MeshFileError::InvalidTransform);
        }
        let [x, y, z, w] = [x / length, y / length, z / length, w / length];
        let rows = [
            [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - z * w), 2.0 * (x * z + y * w)],
            [2.0 * (x * y + z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - x * w)],
            [2.0 * (x * z - y * w), 2.0 * (y * z + x * w), 1.0 - 2.0 * (x * x + y * y)],
        ];
        let factor = match options.unit {
            MeshFileUnit::Metre => 1.0,
            MeshFileUnit::Centimetre => 100.0,
            MeshFileUnit::Millimetre => 1000.0,
        };
        Ok(Self { rows, scale, translation: transform.translation.map(f64::from), factor, y_up: options.up == MeshFileUp::Y })
    }

    fn rotate(&self, value: [f64; 3]) -> [f64; 3] {
        self.rows.map(|row| row[0] * value[0] + row[1] * value[1] + row[2] * value[2])
    }

    fn up(&self, [x, y, z]: [f64; 3]) -> [f32; 3] {
        let turned = if self.y_up { [x, z, -y] } else { [x, y, z] };
        turned.map(|value| value as f32 + 0.0)
    }

    fn position(&self, position: [f32; 3]) -> [f32; 3] {
        let turned = self.rotate(position.map(|value| f64::from(value) * self.scale));
        self.up([0, 1, 2].map(|axis| (turned[axis] + self.translation[axis]) * self.factor))
    }

    fn normal(&self, normal: [f32; 3]) -> [f32; 3] {
        self.up(unit(self.rotate(normal.map(f64::from))))
    }
}

fn unit([x, y, z]: [f64; 3]) -> [f64; 3] {
    let length = (x * x + y * y + z * z).sqrt();
    if length > 0.0 {
        [x / length, y / length, z / length]
    } else {
        [0.0; 3]
    }
}

fn quaternion_product([a, b, c, d]: [f64; 4], [e, f, g, h]: [f64; 4]) -> [f64; 4] {
    [a * e - b * f - c * g - d * h, a * f + b * e + c * h - d * g, a * g - b * h + c * e + d * f, a * h + b * g - c * f + d * e]
}

/// 🎥️ A camera-to-world pose (position, `wxyz` rotation) in the coordinates of the file `options` describes.
pub fn mesh_file_pose(options: &MeshFileOptions, position: [f64; 3], rotation_wxyz: [f64; 4]) -> Result<([f64; 3], [f64; 4]), MeshFileError> {
    let frame = Frame::new(options)?;
    let turned = frame.rotate(position.map(|value| value * frame.scale));
    let [x, y, z] = [0, 1, 2].map(|axis| (turned[axis] + frame.translation[axis]) * frame.factor);
    let [i, j, k, w] = options.transform.rotation.map(f64::from);
    let half = std::f64::consts::FRAC_1_SQRT_2;
    let (position, up) = if frame.y_up { ([x, z, -y], [half, -half, 0.0, 0.0]) } else { ([x, y, z], [1.0, 0.0, 0.0, 0.0]) };
    Ok((position, quaternion_product(up, quaternion_product([w, i, j, k], rotation_wxyz))))
}

/// 🧩️ One resumable stretch of the output; every item of a stretch writes a bounded number of bytes.
enum Part {
    Bytes(Vec<u8>),
    Open(&'static str),
    Close,
    Directory,
    Texture,
    ObjPositions,
    ObjUvs,
    ObjNormals,
    ObjFaces,
    StlFacets,
    PlyVertices,
    PlyFaces,
    ModelColors,
    ModelVertices,
    ModelTriangles,
    GlbPositions,
    GlbNormals,
    GlbUvs,
    GlbColors,
    GlbIndices,
    LasPoints,
    UsdCounts,
    UsdIndices,
    UsdPoints,
    UsdNormals,
    UsdUvs,
    UsdColors,
    ColmapPoints,
}

struct ZipEntry {
    name: &'static str,
    offset: usize,
    crc: u32,
    size: usize,
}

const fn crc_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut index = 0;
    while index < 256 {
        let mut value = index as u32;
        let mut bit = 0;
        while bit < 8 {
            value = if value & 1 == 1 { 0xEDB8_8320 ^ (value >> 1) } else { value >> 1 };
            bit += 1;
        }
        table[index] = value;
        index += 1;
    }
    table
}

const CRC_TABLE: [u32; 256] = crc_table();

fn crc_update(crc: u32, bytes: &[u8]) -> u32 {
    bytes.iter().fold(crc, |crc, byte| CRC_TABLE[((crc ^ u32::from(*byte)) & 0xFF) as usize] ^ (crc >> 8))
}

fn put_u16(out: &mut Vec<u8>, value: u16) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn put_u32(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn put_f32s(out: &mut Vec<u8>, values: &[f32]) {
    for value in values {
        out.extend_from_slice(&value.to_le_bytes());
    }
}

/// ✍️ Writes one mesh file in bounded steps.
pub struct MeshFileWriter {
    mesh: MeshFileMesh,
    format: MeshFileFormat,
    frame: Frame,
    parts: Vec<Part>,
    part: usize,
    item: usize,
    done: usize,
    total: usize,
    out: Vec<u8>,
    entries: Vec<ZipEntry>,
    documents: [Vec<u8>; 2],
    open: bool,
    las: LasFrame,
}

/// 🧮️ The integer grid of one LAS file.
#[derive(Clone, Copy, Default)]
struct LasFrame {
    step: f64,
    low: [f64; 3],
    high: [f64; 3],
}

impl MeshFileWriter {
    /// 🆕️ Validates the mesh in one linear pass and plans the file.
    pub fn new(mesh: MeshFileMesh, options: MeshFileOptions) -> Result<Self, MeshFileError> {
        Self::new_retaining_mesh(mesh, options).map_err(|(error, _mesh)| error)
    }

    /// 🫴️ Returns the original mesh unchanged if writer validation refuses it.
    pub fn new_retaining_mesh(mesh: MeshFileMesh, options: MeshFileOptions) -> Result<Self, (MeshFileError, MeshFileMesh)> {
        let frame = match Frame::new(&options) { Ok(frame) => frame, Err(error) => return Err((error, mesh)) };
        let las = match validate(&mesh, options.format, &frame, options.unit) { Ok(las) => las, Err(error) => return Err((error, mesh)) };
        let mut writer = Self { mesh, format: options.format, frame, parts: Vec::new(), part: 0, item: 0, done: 0, total: 0, out: Vec::new(), entries: Vec::new(), documents: Default::default(), open: false, las };
        writer.parts = writer.plan(options.unit);
        writer.total = writer.parts.iter().map(|part| writer.count(part)).sum();
        writer.out = Vec::with_capacity(writer.capacity());
        Ok(writer)
    }

    /// 📍️ The `cameras.txt` and `images.txt` of a [`MeshFileFormat::ColmapZip`] file, given before the first step.
    pub fn with_poses(mut self, cameras: &str, images: &str) -> Self {
        self.documents = [cameras.as_bytes().to_vec(), images.as_bytes().to_vec()];
        self.parts = self.plan_colmap();
        self.total = self.parts.iter().map(|part| self.count(part)).sum();
        self.out.reserve(self.capacity());
        self
    }

    /// ⏭️ Writes at most `max_items` items (at least one) and returns whether the file is complete.
    pub fn step(&mut self, max_items: usize) -> bool {
        let mut budget = max_items.max(1);
        let mut texture_chunks = 0;
        while self.part < self.parts.len() {
            if self.item >= self.count(&self.parts[self.part]) {
                self.part += 1;
                self.item = 0;
                continue;
            }
            if budget == 0 {
                return false;
            }
            if matches!(self.parts[self.part], Part::Texture) {
                if texture_chunks == TEXTURE_CHUNKS_PER_STEP { return false; }
                texture_chunks += 1;
            }
            self.write_item();
            self.item += 1;
            self.done += 1;
            budget -= 1;
        }
        true
    }

    /// 📊️ Written and planned items.
    pub fn progress(&self) -> (usize, usize) {
        (self.done, self.total)
    }

    /// 🏁️ The file bytes once `step` returned `true`, otherwise nothing.
    pub fn finish(self) -> Vec<u8> {
        if self.done == self.total {
            self.out
        } else {
            Vec::new()
        }
    }

    /// 📛️ The suggested file name.
    pub fn file_name(&self) -> &'static str {
        match self.format {
            MeshFileFormat::ObjZip => "remodeling-obj.zip",
            MeshFileFormat::StlBinary => "remodeling.stl",
            MeshFileFormat::PlyBinary => "remodeling.ply",
            MeshFileFormat::PlyCloud => "remodeling-points.ply",
            MeshFileFormat::ThreeMf => "remodeling.3mf",
            MeshFileFormat::Glb => "remodeling.glb",
            MeshFileFormat::Las => "remodeling-points.las",
            MeshFileFormat::Usdz => "remodeling.usdz",
            MeshFileFormat::ColmapZip => "remodeling-colmap.zip",
        }
    }

    /// 🔤️ The file extension without a dot.
    pub fn extension(&self) -> &'static str {
        match self.format {
            MeshFileFormat::ObjZip => "zip",
            MeshFileFormat::StlBinary => "stl",
            MeshFileFormat::PlyBinary | MeshFileFormat::PlyCloud => "ply",
            MeshFileFormat::ThreeMf => "3mf",
            MeshFileFormat::Glb => "glb",
            MeshFileFormat::Las => "las",
            MeshFileFormat::Usdz => "usdz",
            MeshFileFormat::ColmapZip => "zip",
        }
    }

    /// 🪪️ The media type.
    pub fn mime(&self) -> &'static str {
        match self.format {
            MeshFileFormat::ObjZip => "application/zip",
            MeshFileFormat::StlBinary => "model/stl",
            MeshFileFormat::PlyBinary | MeshFileFormat::PlyCloud => "application/octet-stream",
            MeshFileFormat::ThreeMf => "model/3mf",
            MeshFileFormat::Glb => "model/gltf-binary",
            MeshFileFormat::Las => "application/vnd.las",
            MeshFileFormat::Usdz => "model/vnd.usdz+zip",
            MeshFileFormat::ColmapZip => "application/zip",
        }
    }

    fn texture(&self) -> Option<&MeshTexture> {
        self.mesh.texture.as_ref().filter(|texture| !self.mesh.uvs.is_empty() && !texture.bytes.is_empty())
    }

    /// 🧾️ What a file without a unit of its own states in its head, so that reading it back restores the size.
    fn note(&self, unit: MeshFileUnit) -> String {
        let unit = MESH_FILE_UNITS.iter().find(|(_, value)| *value == unit).map_or("m", |(id, _)| *id);
        format!("semio remodel unit={unit} up={}", if self.frame.y_up { "y" } else { "z" })
    }

    fn plan(&self, unit: MeshFileUnit) -> Vec<Part> {
        let text = |value: &str| Part::Bytes(value.as_bytes().to_vec());
        match self.format {
            MeshFileFormat::ObjZip => {
                let map = self.texture().map(|texture| match texture.mime {
                    MeshTextureMime::Png => "texture.png",
                    MeshTextureMime::Jpeg => "texture.jpg",
                });
                let mut material = String::from("newmtl material\nKa 1 1 1\nKd 1 1 1\nillum 1\n");
                if let Some(name) = map {
                    material.push_str("map_Kd ");
                    material.push_str(name);
                    material.push('\n');
                }
                let mut parts = vec![
                    Part::Open("model.obj"),
                    Part::Bytes(format!("# {}\nmtllib model.mtl\n", self.note(unit)).into_bytes()),
                    Part::ObjPositions,
                    Part::ObjUvs,
                    Part::ObjNormals,
                    text("usemtl material\n"),
                    Part::ObjFaces,
                    Part::Close,
                    Part::Open("model.mtl"),
                    Part::Bytes(material.into_bytes()),
                    Part::Close,
                ];
                if let Some(name) = map {
                    parts.extend([Part::Open(name), Part::Texture, Part::Close]);
                }
                parts.push(Part::Directory);
                parts
            }
            MeshFileFormat::StlBinary => {
                let mut header = format!("{} binary STL", self.note(unit)).into_bytes();
                header.resize(80, 0);
                put_u32(&mut header, self.mesh.indices.len() as u32);
                vec![Part::Bytes(header), Part::StlFacets]
            }
            MeshFileFormat::PlyBinary | MeshFileFormat::PlyCloud => {
                let surface = self.format == MeshFileFormat::PlyBinary;
                let mut header = format!("ply\nformat binary_little_endian 1.0\ncomment {}\nelement vertex {}\nproperty float x\nproperty float y\nproperty float z\n", self.note(unit), self.mesh.positions.len());
                if !self.mesh.normals.is_empty() {
                    header.push_str("property float nx\nproperty float ny\nproperty float nz\n");
                }
                if !self.mesh.colors.is_empty() {
                    header.push_str("property uchar red\nproperty uchar green\nproperty uchar blue\n");
                }
                if surface {
                    if !self.mesh.uvs.is_empty() {
                        header.push_str("property float s\nproperty float t\n");
                    }
                    header.push_str(&format!("element face {}\nproperty list uchar int vertex_indices\n", self.mesh.indices.len()));
                }
                header.push_str("end_header\n");
                let mut parts = vec![Part::Bytes(header.into_bytes()), Part::PlyVertices];
                if surface {
                    parts.push(Part::PlyFaces);
                }
                parts
            }
            MeshFileFormat::ThreeMf => {
                let unit = match unit {
                    MeshFileUnit::Metre => "meter",
                    MeshFileUnit::Centimetre => "centimeter",
                    MeshFileUnit::Millimetre => "millimeter",
                };
                let head = format!(
                    "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<model unit=\"{unit}\" xmlns=\"http://schemas.microsoft.com/3dmanufacturing/core/2015/02\" xmlns:m=\"http://schemas.microsoft.com/3dmanufacturing/material/2015/02\">\n<resources>\n"
                );
                let colored = !self.mesh.colors.is_empty();
                let mut parts = vec![Part::Open("[Content_Types].xml"), text(CONTENT_TYPES), Part::Close, Part::Open("_rels/.rels"), text(RELATIONSHIPS), Part::Close, Part::Open("3D/3dmodel.model"), Part::Bytes(head.into_bytes())];
                if colored {
                    parts.extend([text("<m:colorgroup id=\"1\">\n"), Part::ModelColors, text("</m:colorgroup>\n<object id=\"2\" type=\"model\" pid=\"1\" pindex=\"0\">\n")]);
                } else {
                    parts.push(text("<object id=\"2\" type=\"model\">\n"));
                }
                parts.extend([
                    text("<mesh>\n<vertices>\n"),
                    Part::ModelVertices,
                    text("</vertices>\n<triangles>\n"),
                    Part::ModelTriangles,
                    text("</triangles>\n</mesh>\n</object>\n</resources>\n<build>\n<item objectid=\"2\"/>\n</build>\n</model>\n"),
                    Part::Close,
                    Part::Directory,
                ]);
                parts
            }
            MeshFileFormat::Glb => self.plan_glb(),
            MeshFileFormat::Las => vec![Part::Bytes(self.las_header()), Part::LasPoints],
            MeshFileFormat::Usdz => self.plan_usdz(unit),
            MeshFileFormat::ColmapZip => self.plan_colmap(),
        }
    }

    /// 📦️ The lowest and highest written coordinates.
    fn bounds(&self) -> ([f32; 3], [f32; 3]) {
        let (mut low, mut high) = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]);
        for position in &self.mesh.positions {
            let position = self.frame.position(*position);
            for axis in 0..3 {
                low[axis] = low[axis].min(position[axis]);
                high[axis] = high[axis].max(position[axis]);
            }
        }
        (low, high)
    }

    fn plan_colmap(&self) -> Vec<Part> {
        let mut parts = Vec::new();
        for (name, document) in ["cameras.txt", "images.txt"].into_iter().zip(&self.documents) {
            parts.push(Part::Open(name));
            parts.extend(document.chunks(TEXTURE_CHUNK).map(|chunk| Part::Bytes(chunk.to_vec())));
            parts.push(Part::Close);
        }
        parts.extend([Part::Open("points3D.txt"), Part::Bytes(b"# POINT3D_ID X Y Z R G B ERROR TRACK[]\n".to_vec()), Part::ColmapPoints, Part::Close, Part::Directory]);
        parts
    }

    fn plan_usdz(&self, unit: MeshFileUnit) -> Vec<Part> {
        let text = |value: &str| Part::Bytes(value.as_bytes().to_vec());
        let metres = match unit {
            MeshFileUnit::Metre => "1",
            MeshFileUnit::Centimetre => "0.01",
            MeshFileUnit::Millimetre => "0.001",
        };
        let up = if self.frame.y_up { "Y" } else { "Z" };
        let (low, high) = self.bounds();
        let list = |[x, y, z]: [f32; 3]| format!("({x}, {y}, {z})");
        let head = format!(
            "#usda 1.0\n(\n    defaultPrim = \"model\"\n    metersPerUnit = {metres}\n    upAxis = \"{up}\"\n)\n\ndef Xform \"model\" (\n    kind = \"component\"\n)\n{{\n    def Mesh \"mesh\" (\n        prepend apiSchemas = [\"MaterialBindingAPI\"]\n    )\n    {{\n        uniform token subdivisionScheme = \"none\"\n        uniform bool doubleSided = 1\n        rel material:binding = </model/material>\n        float3[] extent = [{}, {}]\n",
            list(low),
            list(high)
        );
        let vertex = "] (\n            interpolation = \"vertex\"\n        )\n";
        let mut parts = vec![Part::Open("model.usda"), Part::Bytes(head.into_bytes()), text("        int[] faceVertexCounts = ["), Part::UsdCounts, text("]\n        int[] faceVertexIndices = ["), Part::UsdIndices, text("]\n        point3f[] points = ["), Part::UsdPoints, text("]\n")];
        if !self.mesh.normals.is_empty() {
            parts.extend([text("        normal3f[] normals = ["), Part::UsdNormals, text(vertex)]);
        }
        if !self.mesh.uvs.is_empty() {
            parts.extend([text("        texCoord2f[] primvars:st = ["), Part::UsdUvs, text(vertex)]);
        }
        if !self.mesh.colors.is_empty() {
            parts.extend([text("        color3f[] primvars:displayColor = ["), Part::UsdColors, text(vertex)]);
        }
        let image = self.texture().map(|texture| match texture.mime {
            MeshTextureMime::Png => "texture.png",
            MeshTextureMime::Jpeg => "texture.jpg",
        });
        let reader = |name: &str, kind: &str, variable: &str| format!("\n        def Shader \"{name}\"\n        {{\n            uniform token info:id = \"UsdPrimvarReader_{kind}\"\n            string inputs:varname = \"{variable}\"\n            {kind} outputs:result\n        }}\n");
        let (diffuse, shaders) = match image {
            Some(name) => (
                "color3f inputs:diffuseColor.connect = </model/material/texture.outputs:rgb>",
                reader("st", "float2", "st") + &format!("\n        def Shader \"texture\"\n        {{\n            uniform token info:id = \"UsdUVTexture\"\n            asset inputs:file = @{name}@\n            float2 inputs:st.connect = </model/material/st.outputs:result>\n            token inputs:sourceColorSpace = \"sRGB\"\n            float3 outputs:rgb\n        }}\n"),
            ),
            None if !self.mesh.colors.is_empty() => ("color3f inputs:diffuseColor.connect = </model/material/colour.outputs:result>", reader("colour", "float3", "displayColor")),
            None => ("color3f inputs:diffuseColor = (0.7, 0.7, 0.7)", String::new()),
        };
        let material = format!(
            "    }}\n\n    def Material \"material\"\n    {{\n        token outputs:surface.connect = </model/material/surface.outputs:surface>\n\n        def Shader \"surface\"\n        {{\n            uniform token info:id = \"UsdPreviewSurface\"\n            {diffuse}\n            float inputs:roughness = 1\n            float inputs:metallic = 0\n            token outputs:surface\n        }}\n{shaders}    }}\n}}\n"
        );
        parts.extend([Part::Bytes(material.into_bytes()), Part::Close]);
        if let Some(name) = image {
            parts.extend([Part::Open(name), Part::Texture, Part::Close]);
        }
        parts.push(Part::Directory);
        parts
    }

    fn plan_glb(&self) -> Vec<Part> {
        let (vertices, indices) = (self.mesh.positions.len(), self.mesh.indices.len() * 3);
        let texture = self.texture();
        let (low, high) = self.bounds();
        let list = |[x, y, z]: [f32; 3]| format!("[{x},{y},{z}]");
        let (mut attributes, mut accessors, mut views, mut length) = (Vec::new(), Vec::new(), Vec::new(), 0);
        let mut view = |bytes: usize, target: Option<u32>| {
            let target = target.map_or_else(String::new, |target| format!(",\"target\":{target}"));
            views.push(format!("{{\"buffer\":0,\"byteOffset\":{length},\"byteLength\":{bytes}{target}}}"));
            length += bytes.next_multiple_of(4);
            views.len() - 1
        };
        let mut parts = Vec::new();
        let mut attribute = |name: &str, view: usize, component: u32, kind: &str, extra: String| {
            attributes.push(format!("\"{name}\":{}", accessors.len()));
            accessors.push(format!("{{\"bufferView\":{view},\"componentType\":{component},\"count\":{vertices},\"type\":\"{kind}\"{extra}}}"));
        };
        attribute("POSITION", view(vertices * 12, Some(34962)), 5126, "VEC3", format!(",\"min\":{},\"max\":{}", list(low), list(high)));
        parts.push(Part::GlbPositions);
        if !self.mesh.normals.is_empty() {
            attribute("NORMAL", view(vertices * 12, Some(34962)), 5126, "VEC3", String::new());
            parts.push(Part::GlbNormals);
        }
        if !self.mesh.uvs.is_empty() {
            attribute("TEXCOORD_0", view(vertices * 8, Some(34962)), 5126, "VEC2", String::new());
            parts.push(Part::GlbUvs);
        }
        if !self.mesh.colors.is_empty() && texture.is_none() {
            attribute("COLOR_0", view(vertices * 8, Some(34962)), 5123, "VEC4", ",\"normalized\":true".to_string());
            parts.push(Part::GlbColors);
        }
        let index_accessor = accessors.len();
        accessors.push(format!("{{\"bufferView\":{},\"componentType\":5125,\"count\":{indices},\"type\":\"SCALAR\"}}", view(indices * 4, Some(34963))));
        parts.push(Part::GlbIndices);
        let mut images = String::new();
        let mut base = "\"baseColorFactor\":[1,1,1,1]".to_string();
        if let Some(texture) = texture {
            let mime = match texture.mime {
                MeshTextureMime::Png => "image/png",
                MeshTextureMime::Jpeg => "image/jpeg",
            };
            images = format!("\"textures\":[{{\"source\":0}}],\"images\":[{{\"bufferView\":{},\"mimeType\":\"{mime}\"}}],", view(texture.bytes.len(), None));
            base = "\"baseColorTexture\":{\"index\":0}".to_string();
            parts.push(Part::Texture);
            parts.push(Part::Bytes(vec![0; texture.bytes.len().next_multiple_of(4) - texture.bytes.len()]));
        }
        let mut json = format!(
            "{{\"asset\":{{\"version\":\"2.0\",\"generator\":\"semio remodel\"}},\"scene\":0,\"scenes\":[{{\"nodes\":[0]}}],\"nodes\":[{{\"mesh\":0}}],\"meshes\":[{{\"primitives\":[{{\"attributes\":{{{}}},\"indices\":{index_accessor},\"material\":0}}]}}],\"materials\":[{{\"pbrMetallicRoughness\":{{{base},\"metallicFactor\":0}}}}],{images}\"accessors\":[{}],\"bufferViews\":[{}],\"buffers\":[{{\"byteLength\":{length}}}]}}",
            attributes.join(","),
            accessors.join(","),
            views.join(",")
        );
        while json.len() % 4 != 0 {
            json.push(' ');
        }
        let mut head = b"glTF".to_vec();
        put_u32(&mut head, 2);
        put_u32(&mut head, (12 + 8 + json.len() + 8 + length) as u32);
        put_u32(&mut head, json.len() as u32);
        head.extend_from_slice(b"JSON");
        head.extend_from_slice(json.as_bytes());
        put_u32(&mut head, length as u32);
        head.extend_from_slice(b"BIN\0");
        parts.insert(0, Part::Bytes(head));
        parts
    }

    fn las_header(&self) -> Vec<u8> {
        let points = self.mesh.positions.len() as u32;
        let mut header = b"LASF".to_vec();
        header.resize(24, 0);
        header.extend_from_slice(&[1, 2]);
        for name in ["semio remodel", "semio remodel"] {
            let mut field = name.as_bytes().to_vec();
            field.resize(32, 0);
            header.extend_from_slice(&field);
        }
        put_u32(&mut header, 0);
        put_u16(&mut header, LAS_HEADER_BYTES);
        put_u32(&mut header, u32::from(LAS_HEADER_BYTES));
        put_u32(&mut header, 0);
        header.push(2);
        put_u16(&mut header, LAS_POINT_BYTES);
        for count in [points, points, 0, 0, 0, 0] {
            put_u32(&mut header, count);
        }
        let LasFrame { step, low, high } = self.las;
        for value in [step, step, step, low[0], low[1], low[2], high[0], low[0], high[1], low[1], high[2], low[2]] {
            header.extend_from_slice(&value.to_le_bytes());
        }
        header
    }

    fn count(&self, part: &Part) -> usize {
        match part {
            Part::Bytes(_) | Part::Open(_) | Part::Close | Part::Directory => 1,
            Part::GlbPositions | Part::GlbNormals | Part::GlbUvs | Part::GlbColors | Part::LasPoints => self.mesh.positions.len(),
            Part::GlbIndices => self.mesh.indices.len(),
            Part::UsdPoints | Part::ColmapPoints => self.mesh.positions.len(),
            Part::UsdNormals => self.mesh.normals.len(),
            Part::UsdUvs => self.mesh.uvs.len(),
            Part::UsdColors => self.mesh.colors.len(),
            Part::UsdCounts | Part::UsdIndices => self.mesh.indices.len(),
            Part::Texture => self.texture().map_or(0, |texture| texture.bytes.len().div_ceil(TEXTURE_CHUNK)),
            Part::ObjPositions | Part::PlyVertices | Part::ModelVertices => self.mesh.positions.len(),
            Part::ObjUvs => self.mesh.uvs.len(),
            Part::ObjNormals => self.mesh.normals.len(),
            Part::ModelColors => self.mesh.colors.len(),
            Part::ObjFaces | Part::StlFacets | Part::PlyFaces | Part::ModelTriangles => self.mesh.indices.len(),
        }
    }

    fn capacity(&self) -> usize {
        let (vertices, triangles) = (self.mesh.positions.len(), self.mesh.indices.len());
        let texture = self.texture().map_or(0, |texture| texture.bytes.len());
        2048 + match self.format {
            MeshFileFormat::ObjZip => vertices * 176 + triangles * 96 + texture,
            MeshFileFormat::StlBinary => triangles * 50,
            MeshFileFormat::PlyBinary => vertices * 35 + triangles * 13,
            MeshFileFormat::PlyCloud => vertices * 27,
            MeshFileFormat::ThreeMf => vertices * 112 + triangles * 112,
            MeshFileFormat::Glb => vertices * 40 + triangles * 12 + texture,
            MeshFileFormat::Las => vertices * usize::from(LAS_POINT_BYTES),
            MeshFileFormat::Usdz => vertices * 144 + triangles * 40 + texture,
            MeshFileFormat::ColmapZip => self.documents.iter().map(Vec::len).sum::<usize>() + vertices * 72,
        }
    }

    fn write_item(&mut self) {
        let index = self.item;
        let start = self.out.len();
        match &self.parts[self.part] {
            Part::Bytes(bytes) => self.out.extend_from_slice(bytes),
            Part::Open(name) => {
                let name = *name;
                self.open_entry(name);
                return;
            }
            Part::Close => {
                self.close_entry();
                return;
            }
            Part::Directory => {
                self.write_directory();
                return;
            }
            Part::Texture => {
                if let Some(texture) = self.mesh.texture.as_ref() {
                    let from = index * TEXTURE_CHUNK;
                    let to = texture.bytes.len().min(from + TEXTURE_CHUNK);
                    self.out.extend_from_slice(&texture.bytes[from..to]);
                }
            }
            Part::ObjPositions => {
                let [x, y, z] = self.frame.position(self.mesh.positions[index]);
                let _ = write!(self.out, "v {x} {y} {z}");
                if let Some(color) = self.mesh.colors.get(index) {
                    let [r, g, b] = color.map(|channel| f32::from(channel) / 255.0);
                    let _ = write!(self.out, " {r} {g} {b}");
                }
                self.out.push(b'\n');
            }
            Part::ObjUvs => {
                let [u, v] = self.mesh.uvs[index].map(|value| value + 0.0);
                let _ = writeln!(self.out, "vt {u} {v}");
            }
            Part::ObjNormals => {
                let [x, y, z] = self.frame.normal(self.mesh.normals[index]);
                let _ = writeln!(self.out, "vn {x} {y} {z}");
            }
            Part::ObjFaces => {
                let (uvs, normals) = (!self.mesh.uvs.is_empty(), !self.mesh.normals.is_empty());
                self.out.push(b'f');
                for vertex in self.mesh.indices[index] {
                    let n = vertex + 1;
                    let _ = match (uvs, normals) {
                        (false, false) => write!(self.out, " {n}"),
                        (true, false) => write!(self.out, " {n}/{n}"),
                        (false, true) => write!(self.out, " {n}//{n}"),
                        (true, true) => write!(self.out, " {n}/{n}/{n}"),
                    };
                }
                self.out.push(b'\n');
            }
            Part::StlFacets => {
                let [a, b, c] = self.mesh.indices[index].map(|vertex| self.frame.position(self.mesh.positions[vertex as usize]));
                let edge = |to: [f32; 3]| [0, 1, 2].map(|axis| f64::from(to[axis]) - f64::from(a[axis]));
                let (p, q) = (edge(b), edge(c));
                let normal = unit([p[1] * q[2] - p[2] * q[1], p[2] * q[0] - p[0] * q[2], p[0] * q[1] - p[1] * q[0]]).map(|value| value as f32 + 0.0);
                for triple in [normal, a, b, c] {
                    put_f32s(&mut self.out, &triple);
                }
                put_u16(&mut self.out, 0);
            }
            Part::PlyVertices => {
                let position = self.frame.position(self.mesh.positions[index]);
                put_f32s(&mut self.out, &position);
                if let Some(normal) = self.mesh.normals.get(index) {
                    let normal = self.frame.normal(*normal);
                    put_f32s(&mut self.out, &normal);
                }
                if let Some(color) = self.mesh.colors.get(index) {
                    self.out.extend_from_slice(color);
                }
                if let Some(uv) = self.mesh.uvs.get(index).filter(|_| self.format == MeshFileFormat::PlyBinary) {
                    put_f32s(&mut self.out, &uv.map(|value| value + 0.0));
                }
            }
            Part::PlyFaces => {
                self.out.push(3);
                for vertex in self.mesh.indices[index] {
                    put_u32(&mut self.out, vertex);
                }
            }
            Part::ModelColors => {
                let [r, g, b] = self.mesh.colors[index];
                let _ = writeln!(self.out, "<m:color color=\"#{r:02X}{g:02X}{b:02X}\"/>");
            }
            Part::ModelVertices => {
                let [x, y, z] = self.frame.position(self.mesh.positions[index]);
                let _ = writeln!(self.out, "<vertex x=\"{x}\" y=\"{y}\" z=\"{z}\"/>");
            }
            Part::ModelTriangles => {
                let [a, b, c] = self.mesh.indices[index];
                if distinct([a, b, c]) {
                    let _ = write!(self.out, "<triangle v1=\"{a}\" v2=\"{b}\" v3=\"{c}\"");
                    if !self.mesh.colors.is_empty() {
                        let _ = write!(self.out, " pid=\"1\" p1=\"{a}\" p2=\"{b}\" p3=\"{c}\"");
                    }
                    let _ = writeln!(self.out, "/>");
                }
            }
            Part::GlbPositions => {
                let position = self.frame.position(self.mesh.positions[index]);
                put_f32s(&mut self.out, &position);
            }
            Part::GlbNormals => {
                let normal = self.frame.normal(self.mesh.normals[index]);
                put_f32s(&mut self.out, &normal);
            }
            Part::GlbUvs => {
                let [u, v] = self.mesh.uvs[index];
                put_f32s(&mut self.out, &[u + 0.0, 1.0 - v]);
            }
            Part::GlbColors => {
                for channel in self.mesh.colors[index] {
                    put_u16(&mut self.out, linear(channel));
                }
                put_u16(&mut self.out, u16::MAX);
            }
            Part::GlbIndices => {
                for vertex in self.mesh.indices[index] {
                    put_u32(&mut self.out, vertex);
                }
            }
            Part::UsdCounts => {
                let _ = write!(self.out, "{}3", separator(index));
            }
            Part::UsdIndices => {
                let [a, b, c] = self.mesh.indices[index];
                let _ = write!(self.out, "{}{a}, {b}, {c}", separator(index));
            }
            Part::UsdPoints => {
                let [x, y, z] = self.frame.position(self.mesh.positions[index]);
                let _ = write!(self.out, "{}({x}, {y}, {z})", separator(index));
            }
            Part::UsdNormals => {
                let [x, y, z] = self.frame.normal(self.mesh.normals[index]);
                let _ = write!(self.out, "{}({x}, {y}, {z})", separator(index));
            }
            Part::UsdUvs => {
                let [u, v] = self.mesh.uvs[index].map(|value| value + 0.0);
                let _ = write!(self.out, "{}({u}, {v})", separator(index));
            }
            Part::UsdColors => {
                let [r, g, b] = self.mesh.colors[index].map(|channel| f32::from(linear(channel)) / f32::from(u16::MAX));
                let _ = write!(self.out, "{}({r}, {g}, {b})", separator(index));
            }
            Part::ColmapPoints => {
                let [x, y, z] = self.frame.position(self.mesh.positions[index]);
                let [r, g, b] = self.mesh.colors.get(index).copied().unwrap_or([128; 3]);
                let _ = writeln!(self.out, "{} {x} {y} {z} {r} {g} {b} 0", index + 1);
            }
            Part::LasPoints => {
                let position = self.frame.position(self.mesh.positions[index]);
                for axis in 0..3 {
                    let grid = ((f64::from(position[axis]) - self.las.low[axis]) / self.las.step).round() as i32;
                    self.out.extend_from_slice(&grid.to_le_bytes());
                }
                self.out.extend_from_slice(&[0, 0, 0b0000_1001, 0, 0, 0, 0, 0]);
                for channel in self.mesh.colors.get(index).copied().unwrap_or_default() {
                    put_u16(&mut self.out, u16::from(channel) * 257);
                }
            }
        }
        if self.open {
            if let Some(entry) = self.entries.last_mut() {
                entry.crc = crc_update(entry.crc, &self.out[start..]);
                entry.size += self.out.len() - start;
            }
        }
    }

    fn open_entry(&mut self, name: &'static str) {
        self.entries.push(ZipEntry { name, offset: self.out.len(), crc: u32::MAX, size: 0 });
        put_u32(&mut self.out, 0x0403_4B50);
        for value in [ZIP_VERSION, ZIP_UTF8_NAMES, 0, 0, ZIP_DATE] {
            put_u16(&mut self.out, value);
        }
        for _ in 0..3 {
            put_u32(&mut self.out, 0);
        }
        let padding = if self.format == MeshFileFormat::Usdz { usdz_padding(self.out.len() + 4 + name.len()) } else { 0 };
        put_u16(&mut self.out, name.len() as u16);
        put_u16(&mut self.out, padding as u16);
        self.out.extend_from_slice(name.as_bytes());
        if padding > 0 {
            put_u16(&mut self.out, USDZ_EXTRA_ID);
            put_u16(&mut self.out, (padding - 4) as u16);
            self.out.resize(self.out.len() + padding - 4, 0);
        }
        self.open = true;
    }

    fn close_entry(&mut self) {
        self.open = false;
        let Some(entry) = self.entries.last_mut() else { return };
        entry.crc = !entry.crc;
        let at = entry.offset + 14;
        for (slot, value) in [entry.crc, entry.size as u32, entry.size as u32].into_iter().enumerate() {
            self.out[at + slot * 4..at + slot * 4 + 4].copy_from_slice(&value.to_le_bytes());
        }
    }

    fn write_directory(&mut self) {
        let start = self.out.len();
        for entry in &self.entries {
            put_u32(&mut self.out, 0x0201_4B50);
            for value in [ZIP_VERSION, ZIP_VERSION, ZIP_UTF8_NAMES, 0, 0, ZIP_DATE] {
                put_u16(&mut self.out, value);
            }
            for value in [entry.crc, entry.size as u32, entry.size as u32] {
                put_u32(&mut self.out, value);
            }
            for value in [entry.name.len() as u16, 0, 0, 0, 0] {
                put_u16(&mut self.out, value);
            }
            put_u32(&mut self.out, 0);
            put_u32(&mut self.out, entry.offset as u32);
            self.out.extend_from_slice(entry.name.as_bytes());
        }
        let size = self.out.len() - start;
        put_u32(&mut self.out, 0x0605_4B50);
        for value in [0, 0, self.entries.len() as u16, self.entries.len() as u16] {
            put_u16(&mut self.out, value);
        }
        put_u32(&mut self.out, size as u32);
        put_u32(&mut self.out, start as u32);
        put_u16(&mut self.out, 0);
    }
}

/// 📐️ The extra bytes of a local zip header that make the data starting at `data_at` begin on a multiple of 64, as USDZ
/// requires; an extra field cannot be shorter than its own four-byte head.
fn usdz_padding(data_at: usize) -> usize {
    match data_at.next_multiple_of(USDZ_ALIGNMENT) - data_at {
        padding @ 1..=3 => padding + USDZ_ALIGNMENT,
        padding => padding,
    }
}

fn separator(index: usize) -> &'static str {
    if index == 0 {
        ""
    } else {
        ", "
    }
}

/// 🎨️ An sRGB byte as a normalized linear channel, as glTF vertex colours are read.
fn linear(channel: u8) -> u16 {
    let value = f64::from(channel) / 255.0;
    let linear = if value <= 0.04045 { value / 12.92 } else { ((value + 0.055) / 1.055).powf(2.4) };
    (linear * f64::from(u16::MAX)).round() as u16
}

fn distinct([a, b, c]: [u32; 3]) -> bool {
    a != b && b != c && a != c
}

fn validate(mesh: &MeshFileMesh, format: MeshFileFormat, frame: &Frame, unit: MeshFileUnit) -> Result<LasFrame, MeshFileError> {
    let vertices = mesh.positions.len();
    if vertices == 0 || (!matches!(format, MeshFileFormat::PlyCloud | MeshFileFormat::Las | MeshFileFormat::ColmapZip) && mesh.indices.is_empty()) {
        return Err(MeshFileError::EmptyMesh);
    }
    if vertices > VERTEX_LIMIT || mesh.indices.len() > TRIANGLE_LIMIT || mesh.texture.as_ref().is_some_and(|texture| texture.bytes.len() > TEXTURE_LIMIT) {
        return Err(MeshFileError::TooLarge);
    }
    for (attribute, found) in [(MeshAttribute::Normals, mesh.normals.len()), (MeshAttribute::Uvs, mesh.uvs.len()), (MeshAttribute::Colors, mesh.colors.len())] {
        if found != 0 && found != vertices {
            return Err(MeshFileError::AttributeCount { attribute, expected: vertices, found });
        }
    }
    let finite = |values: &[f32]| values.iter().all(|value| value.is_finite());
    let (mut low, mut high) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for (index, position) in mesh.positions.iter().enumerate() {
        if !finite(position) { return Err(MeshFileError::NonFinite { attribute: MeshAttribute::Positions, index }); }
        let position = frame.position(*position);
        if !finite(&position) { return Err(MeshFileError::NonFinite { attribute: MeshAttribute::Positions, index }); }
        if format == MeshFileFormat::Las {
            for axis in 0..3 {
                low[axis] = low[axis].min(f64::from(position[axis]));
                high[axis] = high[axis].max(f64::from(position[axis]));
            }
        }
    }
    if let Some(index) = mesh.normals.iter().position(|normal| !finite(normal)) {
        return Err(MeshFileError::NonFinite { attribute: MeshAttribute::Normals, index });
    }
    if let Some(index) = mesh.uvs.iter().position(|uv| !finite(uv)) {
        return Err(MeshFileError::NonFinite { attribute: MeshAttribute::Uvs, index });
    }
    for (triangle, corners) in mesh.indices.iter().enumerate() {
        if let Some(&index) = corners.iter().find(|&&index| index as usize >= vertices) {
            return Err(MeshFileError::IndexOutOfRange { triangle, index });
        }
    }
    if format == MeshFileFormat::ThreeMf && !mesh.indices.iter().any(|corners| distinct(*corners)) {
        return Err(MeshFileError::EmptyMesh);
    }
    if format == MeshFileFormat::Las {
        let step = LAS_STEP_METRES * match unit {
            MeshFileUnit::Metre => 1.0,
            MeshFileUnit::Centimetre => 100.0,
            MeshFileUnit::Millimetre => 1000.0,
        };
        if (0..3).any(|axis| (high[axis] - low[axis]) / step > f64::from(i32::MAX)) {
            return Err(MeshFileError::TooLarge);
        }
        return Ok(LasFrame { step, low, high });
    }
    Ok(LasFrame::default())
}

//#region 🔖️Catalog
/// 🗃️ One offered file kind: its action value, its names and the coordinates it takes unless others are asked for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeshFileKind {
    pub id: &'static str,
    pub format: MeshFileFormat,
    pub unit: MeshFileUnit,
    pub up: MeshFileUp,
    pub en: &'static str,
    pub de: &'static str,
}

/// 🗂️ Every offered file kind, in the order shown.
pub const MESH_FILE_KINDS: [MeshFileKind; 9] = [
    MeshFileKind { id: "obj", format: MeshFileFormat::ObjZip, unit: MeshFileUnit::Metre, up: MeshFileUp::Y, en: "OBJ with material and texture (zip)", de: "OBJ mit Material und Textur (zip)" },
    MeshFileKind { id: "stl", format: MeshFileFormat::StlBinary, unit: MeshFileUnit::Millimetre, up: MeshFileUp::Z, en: "STL (binary)", de: "STL (binär)" },
    MeshFileKind { id: "ply", format: MeshFileFormat::PlyBinary, unit: MeshFileUnit::Metre, up: MeshFileUp::Z, en: "PLY mesh", de: "PLY-Netz" },
    MeshFileKind { id: "ply-cloud", format: MeshFileFormat::PlyCloud, unit: MeshFileUnit::Metre, up: MeshFileUp::Z, en: "PLY coloured point cloud", de: "Farbige PLY-Punktwolke" },
    MeshFileKind { id: "3mf", format: MeshFileFormat::ThreeMf, unit: MeshFileUnit::Millimetre, up: MeshFileUp::Z, en: "3MF", de: "3MF" },
    MeshFileKind { id: "glb", format: MeshFileFormat::Glb, unit: MeshFileUnit::Metre, up: MeshFileUp::Y, en: "GLB with texture (binary glTF)", de: "GLB mit Textur (binäres glTF)" },
    MeshFileKind { id: "usdz", format: MeshFileFormat::Usdz, unit: MeshFileUnit::Metre, up: MeshFileUp::Y, en: "USDZ with texture (view on phones)", de: "USDZ mit Textur (Ansicht auf Telefonen)" },
    MeshFileKind { id: "las", format: MeshFileFormat::Las, unit: MeshFileUnit::Metre, up: MeshFileUp::Z, en: "LAS coloured point cloud (Z up only)", de: "Farbige LAS-Punktwolke (nur Z oben)" },
    MeshFileKind { id: "colmap", format: MeshFileFormat::ColmapZip, unit: MeshFileUnit::Metre, up: MeshFileUp::Z, en: "Camera positions and sparse points, COLMAP (zip)", de: "Kamerapositionen und dünne Punkte, COLMAP (zip)" },
];

impl MeshFileKind {
    /// ☁️ Whether the file holds the reconstructed point cloud instead of the mesh.
    pub fn is_cloud(&self) -> bool {
        matches!(self.format, MeshFileFormat::PlyCloud | MeshFileFormat::Las | MeshFileFormat::ColmapZip)
    }

    /// 🖼️ Whether the file carries the texture image.
    pub fn is_textured(&self) -> bool {
        self.format.is_textured()
    }

    /// 🧭️ Whether the file can be written with `up`.
    pub fn allows(&self, up: MeshFileUp) -> bool {
        self.format != MeshFileFormat::Las || up == MeshFileUp::Z
    }
}

/// ⚖️ The expected bytes of a file, to refuse an oversized export before writing it; a cloud has its points as `vertices`.
pub fn mesh_file_size_estimate(format: MeshFileFormat, vertices: usize, triangles: usize, texture_bytes: usize) -> usize {
    match format {
        MeshFileFormat::ObjZip => vertices * 112 + triangles * 44 + texture_bytes,
        MeshFileFormat::StlBinary => triangles * 50,
        MeshFileFormat::PlyBinary => vertices * 35 + triangles * 13,
        MeshFileFormat::PlyCloud => vertices * 15,
        MeshFileFormat::ThreeMf => vertices * 70 + triangles * 56,
        MeshFileFormat::Glb => vertices * 32 + triangles * 12 + texture_bytes,
        MeshFileFormat::Las => vertices * usize::from(LAS_POINT_BYTES),
        MeshFileFormat::Usdz => vertices * 112 + triangles * 24 + texture_bytes,
        MeshFileFormat::ColmapZip => vertices * 64,
    }
}

/// 🔘️ The action value that keeps the file kind's own unit or up axis.
pub const MESH_FILE_AUTO: &str = "auto";

/// 📏️ The unit choices: action value and unit.
pub const MESH_FILE_UNITS: [(&str, MeshFileUnit); 3] = [("m", MeshFileUnit::Metre), ("cm", MeshFileUnit::Centimetre), ("mm", MeshFileUnit::Millimetre)];

/// 🧭️ The up axis choices: action value and axis.
pub const MESH_FILE_UPS: [(&str, MeshFileUp); 2] = [("z", MeshFileUp::Z), ("y", MeshFileUp::Y)];

/// 🎚️ The options an export action names, or nothing for an unknown value.
pub fn mesh_file_options(format: &str, unit: &str, up: &str) -> Option<MeshFileOptions> {
    let kind = MESH_FILE_KINDS.iter().find(|kind| kind.id == format)?;
    let unit = match unit {
        MESH_FILE_AUTO => kind.unit,
        unit => MESH_FILE_UNITS.iter().find(|(id, _)| *id == unit)?.1,
    };
    let up = match up {
        MESH_FILE_AUTO => kind.up,
        up => MESH_FILE_UPS.iter().find(|(id, _)| *id == up)?.1,
    };
    if !kind.allows(up) {
        return None;
    }
    Some(MeshFileOptions { format: kind.format, unit, up, transform: MeshFileTransform::default() })
}
//#endregion 🔖️Catalog

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
