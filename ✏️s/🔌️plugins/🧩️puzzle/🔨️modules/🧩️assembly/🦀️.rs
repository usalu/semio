//! 🧩️ An assembly is a list of named, posed pieces that reference glTF geometry. [`export_assembly`] writes it as one file, one node per
//! piece; [`import_part`] reads a glTF file back into the geometry of one part. Geometry is in glTF's Y-up frame, poses are in the Z-up
//! world frame (the renderer's own convention, `(x, y, z) -> (x, -z, y)`). glTF, GLB and OBJ files are written Y-up; STL, PLY and PNG Z-up.

use semio_plugin::ArtifactSerializer;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::export::{encode_glb, serialize_gltf_document};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::{decode_glb, encode_gltf_file_set, parse_gltf_document, GltfCompanionFile, GltfFileSetLimits};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::{decode_data_uri, encode_data_uri};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::{GltfNode, GltfScene, GltfSnapshot};
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use semio_s_artifact_stdio_semio_mesh::io::SemioMeshFormat;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioMaterial, SemioMesh, SemioMeshSnapshot, SemioPrimitive, SemioTexture, SemioTopology};
use semio_s_artifact_stdio_semio_mesh_export::serializers::artifacts::gltf::v2_0::any::SemioMeshToGltf;
use semio_s_artifact_stdio_semio_mesh_import::deserializers::artifacts::gltf::v2_0::any::SemioMeshFromGltf;
use std::collections::{HashMap, HashSet};

/// 📦️ Largest part geometry one import accepts, in bytes of the normalised GLB.
pub const MAXIMUM_PART_BYTES: usize = 8 * 1024 * 1024;

#[path = "🧵️glb-stl-pump.rs"]
pub mod glb_stl_pump;

#[path = "🧊️stream-stl.rs"]
pub mod stream_stl;

#[path = "📖️glb-ranges.rs"]
pub mod glb_ranges;

#[path = "🔺️glb-triangles.rs"]
pub mod glb_triangles;

#[path = "🖌️obj-file-set.rs"]
pub mod obj_file_set;

#[path = "🗂️delivery/🦀️.rs"]
pub mod delivery;

//#region 🔖️Model
/// 🧱️ One piece: its name, the glTF or GLB bytes it shows (`None` when they could not be resolved) and its world pose.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece<'a> {
    pub name: String,
    pub geometry: Option<&'a [u8]>,
    pub translation: [f64; 3],
    pub rotation: [f64; 4],
    pub scale: [f64; 3],
}

/// 🗂️ The file formats an assembly is written as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssemblyFormat {
    Glb,
    Gltf,
    Obj,
    Stl,
    Ply,
    Png,
}

impl AssemblyFormat {
    pub const ALL: [Self; 6] = [Self::Glb, Self::Gltf, Self::Obj, Self::Stl, Self::Ply, Self::Png];

    /// 🔤️ The file extension, which is also the format id a command takes.
    pub fn extension(self) -> &'static str {
        match self {
            Self::Glb => "glb",
            Self::Gltf => "gltf",
            Self::Obj => "obj",
            Self::Stl => "stl",
            Self::Ply => "ply",
            Self::Png => "png",
        }
    }

    pub fn media_type(self) -> &'static str {
        match self {
            Self::Glb => "model/gltf-binary",
            Self::Gltf => "model/gltf+json",
            Self::Obj => "model/obj",
            Self::Stl => "model/stl",
            Self::Ply => "application/x-ply",
            Self::Png => "image/png",
        }
    }

    pub fn from_extension(extension: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|format| format.extension().eq_ignore_ascii_case(extension))
    }
}

/// 🌍️ A language a loss notice is written in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    En,
    De,
}

/// ⚠️ What a file could not carry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LossKind {
    MissingGeometry,
    UnreadableGeometry,
    DroppedLines,
    DroppedMaterials,
}

/// 📋️ One loss and the pieces it affects.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Loss {
    pub kind: LossKind,
    pub pieces: Vec<String>,
}

impl Loss {
    pub fn message(&self, language: Language) -> String {
        let count = self.pieces.len();
        let mut names = self.pieces.iter().take(3).cloned().collect::<Vec<_>>().join(", ");
        if count > 3 {
            names.push_str(", …");
        }
        match (language, self.kind) {
            (Language::En, LossKind::MissingGeometry) => format!("No geometry for {count} piece(s), written as unit boxes: {names}"),
            (Language::De, LossKind::MissingGeometry) => format!("Keine Geometrie für {count} Teil(e), als Einheitsquader geschrieben: {names}"),
            (Language::En, LossKind::UnreadableGeometry) => format!("Unreadable geometry for {count} piece(s), written as unit boxes: {names}"),
            (Language::De, LossKind::UnreadableGeometry) => format!("Unlesbare Geometrie für {count} Teil(e), als Einheitsquader geschrieben: {names}"),
            (Language::En, LossKind::DroppedLines) => format!("This format holds no edge lines; dropped for {count} piece(s): {names}"),
            (Language::De, LossKind::DroppedLines) => format!("Dieses Format kennt keine Kantenlinien; für {count} Teil(e) entfernt: {names}"),
            (Language::En, LossKind::DroppedMaterials) => format!("This format holds no materials or textures; dropped for {count} piece(s): {names}"),
            (Language::De, LossKind::DroppedMaterials) => format!("Dieses Format kennt keine Materialien oder Texturen; für {count} Teil(e) entfernt: {names}"),
        }
    }
}

/// 📄️ A written file and what it could not carry.
#[derive(Clone, Debug, PartialEq)]
pub struct Exported {
    pub bytes: Vec<u8>,
    pub losses: Vec<Loss>,
}
//#endregion 🔖️Model

//#region 🔖️Transform
type Matrix = [f64; 16];

const IDENTITY: Matrix = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
const Y_UP_TO_Z_UP: Matrix = [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0];
const Z_UP_TO_Y_UP: Matrix = [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0];

fn multiply(a: &Matrix, b: &Matrix) -> Matrix {
    std::array::from_fn(|index| (0..4).map(|k| a[k * 4 + index % 4] * b[index / 4 * 4 + k]).sum())
}

fn compose(translation: [f64; 3], rotation: [f64; 4], scale: [f64; 3]) -> Matrix {
    let length = rotation.iter().map(|v| v * v).sum::<f64>().sqrt();
    let [x, y, z, w] = if length > 0.0 { rotation.map(|v| v / length) } else { [0.0, 0.0, 0.0, 1.0] };
    let [sx, sy, sz] = scale;
    [
        (1.0 - 2.0 * (y * y + z * z)) * sx, 2.0 * (x * y + z * w) * sx, 2.0 * (x * z - y * w) * sx, 0.0,
        2.0 * (x * y - z * w) * sy, (1.0 - 2.0 * (x * x + z * z)) * sy, 2.0 * (y * z + x * w) * sy, 0.0,
        2.0 * (x * z + y * w) * sz, 2.0 * (y * z - x * w) * sz, (1.0 - 2.0 * (x * x + y * y)) * sz, 0.0,
        translation[0], translation[1], translation[2], 1.0,
    ]
}

fn point(m: &Matrix, p: &SemioPoint3) -> SemioPoint3 {
    SemioPoint3 { x: m[0] * p.x + m[4] * p.y + m[8] * p.z + m[12], y: m[1] * p.x + m[5] * p.y + m[9] * p.z + m[13], z: m[2] * p.x + m[6] * p.y + m[10] * p.z + m[14] }
}

fn cofactors(m: &Matrix) -> [[f64; 3]; 3] {
    let column = |i: usize| [m[i * 4], m[i * 4 + 1], m[i * 4 + 2]];
    let cross = |a: [f64; 3], b: [f64; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    [cross(column(1), column(2)), cross(column(2), column(0)), cross(column(0), column(1))]
}

fn determinant(m: &Matrix) -> f64 {
    let first = cofactors(m)[0];
    m[0] * first[0] + m[1] * first[1] + m[2] * first[2]
}

fn normal(m: &Matrix, n: &SemioPoint3) -> SemioPoint3 {
    let [a, b, c] = cofactors(m);
    let sign = if determinant(m) < 0.0 { -1.0 } else { 1.0 };
    let v: [f64; 3] = std::array::from_fn(|i| sign * (a[i] * n.x + b[i] * n.y + c[i] * n.z));
    let length = v.iter().map(|v| v * v).sum::<f64>().sqrt();
    if length == 0.0 {
        return n.clone();
    }
    SemioPoint3 { x: v[0] / length, y: v[1] / length, z: v[2] / length }
}

fn transformed(primitive: &SemioPrimitive, m: &Matrix) -> SemioPrimitive {
    let mut result = primitive.clone();
    result.positions = primitive.positions.iter().map(|p| point(m, p)).collect();
    result.normals = primitive.normals.iter().map(|n| normal(m, n)).collect();
    if determinant(m) < 0.0 && result.topology == SemioTopology::Triangles {
        if result.indices.is_empty() {
            result.indices = (0..result.positions.len() as u32).collect();
        }
        result.indices.chunks_exact_mut(3).for_each(|triangle| triangle.swap(1, 2));
    }
    result
}
//#endregion 🔖️Transform

//#region 🔖️Geometry
fn read_gltf(bytes: &[u8]) -> Result<GltfSnapshot, String> {
    if bytes.starts_with(b"glTF") {
        decode_glb(bytes)
    } else {
        parse_gltf_document(bytes)
    }
}

/// 🗿️ The primitives of one glTF file with its node transforms applied, plus the materials and textures they use.
struct Geometry {
    primitives: Vec<SemioPrimitive>,
    materials: Vec<SemioMaterial>,
    textures: Vec<SemioTexture>,
}

fn geometry(bytes: &[u8]) -> Result<Geometry, String> {
    let gltf = read_gltf(bytes)?;
    let mesh = SemioMeshFromGltf::local(&gltf).map_err(|error| error.to_string())?;
    let document = &gltf.document;
    let roots: Vec<usize> = match document.scene.or_else(|| (!document.scenes.is_empty()).then_some(0)).and_then(|scene| document.scenes.get(scene)) {
        Some(scene) => scene.nodes.clone(),
        None => {
            let children: HashSet<usize> = document.nodes.iter().flat_map(|node| node.children.iter().copied()).collect();
            (0..document.nodes.len()).filter(|index| !children.contains(index)).collect()
        }
    };
    let mut instances = Vec::new();
    let mut stack: Vec<(usize, Matrix)> = roots.into_iter().rev().map(|index| (index, IDENTITY)).collect();
    let mut visited = HashSet::new();
    while let Some((index, parent)) = stack.pop() {
        if !visited.insert(index) {
            continue;
        }
        let Some(node) = document.nodes.get(index) else { return Err(format!("glTF node {index} does not exist")) };
        let local = node.matrix.unwrap_or_else(|| compose(node.translation.unwrap_or_default(), node.rotation.unwrap_or([0.0, 0.0, 0.0, 1.0]), node.scale.unwrap_or([1.0; 3])));
        let world = multiply(&parent, &local);
        if let Some(mesh) = node.mesh {
            instances.push((mesh, world));
        }
        stack.extend(node.children.iter().rev().map(|child| (*child, world)));
    }
    if document.nodes.is_empty() {
        instances = (0..mesh.meshes.len()).map(|index| (index, IDENTITY)).collect();
    }
    let mut primitives = Vec::new();
    for (index, world) in instances {
        let source = mesh.meshes.get(index).ok_or_else(|| format!("glTF mesh {index} does not exist"))?;
        primitives.extend(source.primitives.iter().filter(|primitive| !primitive.positions.is_empty()).map(|primitive| transformed(primitive, &world)));
    }
    if primitives.is_empty() {
        return Err("the glTF file holds no geometry".into());
    }
    Ok(Geometry { primitives, materials: mesh.materials, textures: mesh.textures })
}

fn placeholder() -> Geometry {
    let corner = |index: u32| SemioPoint3 { x: f64::from(index & 1) - 0.5, y: f64::from((index >> 1) & 1) - 0.5, z: f64::from((index >> 2) & 1) - 0.5 };
    let indices = vec![0, 2, 3, 0, 3, 1, 4, 5, 7, 4, 7, 6, 0, 1, 5, 0, 5, 4, 2, 6, 7, 2, 7, 3, 0, 4, 6, 0, 6, 2, 1, 3, 7, 1, 7, 5];
    let primitive = SemioPrimitive { id: "box".into(), topology: SemioTopology::Triangles, positions: (0..8).map(corner).collect(), normals: Vec::new(), uvs: Vec::new(), colors: Vec::new(), indices, material_id: None };
    Geometry { primitives: vec![primitive], materials: Vec::new(), textures: Vec::new() }
}

/// 🎨️ Materials and textures shared by every geometry, each stored once.
#[derive(Default)]
struct Palette {
    materials: Vec<SemioMaterial>,
    textures: Vec<SemioTexture>,
}

impl Palette {
    fn adopt(&mut self, source: &mut Geometry) {
        let mut textures = HashMap::new();
        for texture in &source.textures {
            let index = self.textures.iter().position(|kept| kept.mime == texture.mime && kept.bytes == texture.bytes).unwrap_or_else(|| {
                self.textures.push(SemioTexture { id: format!("texture-{}", self.textures.len()), ..texture.clone() });
                self.textures.len() - 1
            });
            textures.insert(texture.id.clone(), self.textures[index].id.clone());
        }
        let mut materials = HashMap::new();
        for material in &source.materials {
            let mut candidate = material.clone();
            for slot in [&mut candidate.base_color_texture, &mut candidate.metallic_roughness_texture, &mut candidate.normal_texture, &mut candidate.occlusion_texture, &mut candidate.emissive_texture] {
                *slot = slot.as_ref().and_then(|id| textures.get(id).cloned());
            }
            let index = self.materials.iter().position(|kept| SemioMaterial { id: kept.id.clone(), ..candidate.clone() } == *kept).unwrap_or_else(|| {
                self.materials.push(SemioMaterial { id: format!("material-{}", self.materials.len()), ..candidate.clone() });
                self.materials.len() - 1
            });
            materials.insert(material.id.clone(), self.materials[index].id.clone());
        }
        for primitive in &mut source.primitives {
            primitive.material_id = primitive.material_id.as_ref().and_then(|id| materials.get(id).cloned());
        }
    }
}
//#endregion 🔖️Geometry

//#region 🔖️Export
fn unique_name(name: &str, taken: &mut HashSet<String>) -> String {
    let base: String = name.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    let base = if base.trim().is_empty() { "piece".to_string() } else { base };
    let mut candidate = base.clone();
    let mut number = 2;
    while !taken.insert(candidate.clone()) {
        candidate = format!("{base} ({number})");
        number += 1;
    }
    candidate
}

fn affected(losses: &mut Vec<Loss>, kind: LossKind, name: &str) {
    match losses.iter_mut().find(|loss| loss.kind == kind) {
        Some(loss) => loss.pieces.push(name.to_string()),
        None => losses.push(Loss { kind, pieces: vec![name.to_string()] }),
    }
}

/// 🚀️ Writes `pieces` as one `format` file.
pub fn export_assembly(pieces: &[Piece<'_>], format: AssemblyFormat) -> Result<Exported, String> {
    if pieces.is_empty() {
        return Err("the assembly holds no pieces".into());
    }
    let mut palette = Palette::default();
    let mut geometries: Vec<Geometry> = Vec::new();
    let mut known: HashMap<Option<(*const u8, usize)>, (usize, Option<LossKind>)> = HashMap::new();
    let mut losses = Vec::new();
    let mut taken = HashSet::new();
    let mut placed = Vec::with_capacity(pieces.len());
    for piece in pieces {
        let name = unique_name(&piece.name, &mut taken);
        let key = piece.geometry.map(|bytes| (bytes.as_ptr(), bytes.len()));
        let (index, loss) = match known.get(&key) {
            Some(entry) => *entry,
            None => {
                let (mut source, loss) = match piece.geometry.map(geometry) {
                    Some(Ok(source)) => (source, None),
                    Some(Err(_)) => (placeholder(), Some(LossKind::UnreadableGeometry)),
                    None => (placeholder(), Some(LossKind::MissingGeometry)),
                };
                palette.adopt(&mut source);
                geometries.push(source);
                known.insert(key, (geometries.len() - 1, loss));
                (geometries.len() - 1, loss)
            }
        };
        if let Some(kind) = loss {
            affected(&mut losses, kind, &name);
        }
        placed.push((name, index, piece));
    }
    let bytes = match format {
        AssemblyFormat::Glb | AssemblyFormat::Gltf => scene_file(&placed, &geometries, palette, format)?,
        AssemblyFormat::Obj | AssemblyFormat::Stl | AssemblyFormat::Ply | AssemblyFormat::Png => baked_file(&placed, &geometries, palette, format, &mut losses)?,
    };
    Ok(Exported { bytes, losses })
}

fn scene_file(placed: &[(String, usize, &Piece<'_>)], geometries: &[Geometry], palette: Palette, format: AssemblyFormat) -> Result<Vec<u8>, String> {
    let meshes = geometries.iter().enumerate().map(|(index, source)| SemioMesh { id: format!("mesh-{index}"), primitives: source.primitives.iter().enumerate().map(|(number, primitive)| SemioPrimitive { id: format!("mesh-{index}-{number}"), ..primitive.clone() }).collect() }).collect();
    let snapshot = SemioMeshSnapshot { meshes, materials: palette.materials, textures: palette.textures, ..SemioMeshSnapshot::default() };
    let mut gltf = if format == AssemblyFormat::Glb { SemioMeshToGltf::serialize_with_embedded_images(&snapshot, usize::MAX) } else { semio_framework_async::poll::resolve_ready(SemioMeshToGltf::serialize(&snapshot)) }.map_err(|error| error.to_string())?;
    gltf.document.nodes = placed
        .iter()
        .map(|(name, mesh, piece)| {
            let [x, y, z] = piece.translation;
            let [qx, qy, qz, qw] = piece.rotation;
            let [sx, sy, sz] = piece.scale;
            GltfNode { mesh: Some(*mesh), name: Some(name.clone()), translation: Some([x, z, -y]), rotation: Some([qx, qz, -qy, qw]), scale: Some([sx, sz, sy]), ..GltfNode::default() }
        })
        .collect();
    gltf.document.scenes = vec![GltfScene { nodes: (0..placed.len()).collect(), ..GltfScene::default() }];
    gltf.document.scene = Some(0);
    match format {
        AssemblyFormat::Glb => encode_glb(&gltf),
        _ => Ok(serialize_gltf_document(&gltf)),
    }
}

fn baked_file(placed: &[(String, usize, &Piece<'_>)], geometries: &[Geometry], palette: Palette, format: AssemblyFormat, losses: &mut Vec<Loss>) -> Result<Vec<u8>, String> {
    let mut meshes = Vec::with_capacity(placed.len());
    for (name, index, piece) in placed {
        let world = multiply(&compose(piece.translation, piece.rotation, piece.scale), &Y_UP_TO_Z_UP);
        let world = if format == AssemblyFormat::Obj { multiply(&Z_UP_TO_Y_UP, &world) } else { world };
        let source = &geometries[*index];
        let surfaces = source.primitives.iter().filter(|primitive| matches!(primitive.topology, SemioTopology::Triangles | SemioTopology::TriangleStrip | SemioTopology::TriangleFan));
        let primitives: Vec<SemioPrimitive> = surfaces.enumerate().map(|(number, primitive)| SemioPrimitive { id: format!("{name}-{number}"), material_id: if format == AssemblyFormat::Png { primitive.material_id.clone() } else { None }, ..transformed(primitive, &world) }).collect();
        if primitives.len() < source.primitives.len() {
            affected(losses, LossKind::DroppedLines, name);
        }
        if format != AssemblyFormat::Png && source.primitives.iter().any(|primitive| primitive.material_id.is_some()) {
            affected(losses, LossKind::DroppedMaterials, name);
        }
        if !primitives.is_empty() {
            meshes.push(SemioMesh { id: name.clone(), primitives });
        }
    }
    if meshes.is_empty() {
        return Err("the assembly holds no surfaces".into());
    }
    let (materials, textures) = if format == AssemblyFormat::Png { (palette.materials, palette.textures) } else { (Vec::new(), Vec::new()) };
    let snapshot = SemioMeshSnapshot { meshes, materials, textures, ..SemioMeshSnapshot::default() };
    let codec = match format {
        AssemblyFormat::Obj => SemioMeshFormat::Obj,
        AssemblyFormat::Stl => SemioMeshFormat::Stl,
        AssemblyFormat::Ply => SemioMeshFormat::Ply,
        _ => SemioMeshFormat::Png,
    };
    semio_s_artifact_stdio_semio_mesh_export::encode_mesh(&snapshot, codec)
}
//#endregion 🔖️Export

//#region 🔖️Import
/// 🔗️ The `data:` URL a part stores for geometry it carries itself.
pub fn part_url(glb: &[u8]) -> String {
    encode_data_uri("model/gltf-binary", glb)
}

/// 🔓️ The bytes of a `data:` geometry URL; `None` for any other URL.
pub fn part_bytes(url: &str) -> Option<Vec<u8>> {
    url.starts_with("data:model/gltf").then(|| decode_data_uri(url).ok()).flatten()
}

/// 📥️ One OBJ, STL or PLY surface file as a GLB part in the glTF Y-up frame.
pub fn import_mesh_part(bytes: &[u8], format: AssemblyFormat) -> Result<String, String> {
    if bytes.len() > MAXIMUM_PART_BYTES {
        return Err(format!("the file has {} bytes, a part holds at most {MAXIMUM_PART_BYTES}", bytes.len()));
    }
    let codec = match format {
        AssemblyFormat::Obj => SemioMeshFormat::Obj,
        AssemblyFormat::Stl => SemioMeshFormat::Stl,
        AssemblyFormat::Ply => SemioMeshFormat::Ply,
        _ => return Err("unsupported surface format".into()),
    };
    let rotate = matches!(format, AssemblyFormat::Stl | AssemblyFormat::Ply);
    let mut mesh = semio_s_artifact_stdio_semio_mesh_import::decode_mesh(bytes, codec)?;
    if !mesh.meshes.iter().flat_map(|mesh| &mesh.primitives).any(|primitive| !primitive.positions.is_empty()) {
        return Err("the file holds no geometry".into());
    }
    if rotate {
        for primitive in mesh.meshes.iter_mut().flat_map(|mesh| &mut mesh.primitives) {
            *primitive = transformed(primitive, &Z_UP_TO_Y_UP);
        }
    }
    let gltf = SemioMeshToGltf::serialize_with_embedded_images(&mesh, MAXIMUM_PART_BYTES).map_err(|error| error.to_string())?;
    let glb = encode_glb(&gltf)?;
    if glb.len() > MAXIMUM_PART_BYTES {
        return Err(format!("the normalized part has {} bytes, at most {MAXIMUM_PART_BYTES} are allowed", glb.len()));
    }
    geometry(&glb)?;
    Ok(part_url(&glb))
}

/// 📥️ One GLB or self-contained glTF file as the geometry of one part: validated, normalised to GLB and returned as its `data:` URL.
pub fn import_part(bytes: &[u8]) -> Result<String, String> {
    if bytes.len() > MAXIMUM_PART_BYTES {
        return Err(format!("the file has {} bytes, a part holds at most {MAXIMUM_PART_BYTES}", bytes.len()));
    }
    geometry(bytes)?;
    if bytes.starts_with(b"glTF") {
        Ok(part_url(bytes))
    } else {
        Ok(part_url(&encode_glb(&read_gltf(bytes)?)?))
    }
}

/// 🧺️ A bounded set containing exactly one glTF document and its relative files as a self-contained GLB.
pub fn normalize_gltf_file_set(files: &[(&str, &[u8])]) -> Result<Vec<u8>, String> {
    if files.len() > 64 { return Err("the file set exceeds the file count limit".into()); }
    let total = files.iter().try_fold(0usize, |total, (name, bytes)| total.checked_add(name.len())?.checked_add(bytes.len())).ok_or("the file set byte count overflow")?;
    if total > MAXIMUM_PART_BYTES { return Err("the file set exceeds the size limit".into()); }
    let mut documents = files.iter().filter(|(name, _)| name.to_ascii_lowercase().ends_with(".gltf"));
    let &(name, document) = documents.next().ok_or("the file set needs one glTF document")?;
    if documents.next().is_some() { return Err("the file set needs exactly one glTF document".into()); }
    let normalized = semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::resolve_relative_uri(name)?;
    if normalized != name { return Err("the glTF document path is not normalized".into()); }
    let base = name.rsplit_once('/').map_or("", |(base, _)| base);
    let prefix = if base.is_empty() { String::new() } else { format!("{base}/") };
    let mut companions = Vec::new();
    for &(path, bytes) in files {
        if path == name { continue; }
        let relative = path.strip_prefix(&prefix).ok_or("a companion is outside the document folder")?;
        companions.push(GltfCompanionFile { path: relative, bytes });
    }
    let limits = GltfFileSetLimits { maximum_files: 64, maximum_total_bytes: MAXIMUM_PART_BYTES, maximum_resolved_bytes: MAXIMUM_PART_BYTES };
    let glb = encode_gltf_file_set(document, &companions, limits, MAXIMUM_PART_BYTES)?;
    geometry(&glb)?;
    Ok(glb)
}
//#endregion 🔖️Import

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
