//! 📦️ One foreign file read into several CAD objects: a solid, group, node or layer each becomes its own object with the name, layer and colour its format holds. See [`super`].

use crate::{CadImportedLayer, CadImportedObject};
use semio_framework_3d_brep_engine::{Brep, BrepKernel, GeometryHandle, AUTOMATIC_WELD};
use semio_s_artifact_cad_cad_model::geometry::CAD_OBJECT_PSET;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use semio_s_artifact_stdio_semio_mesh::io::SemioMeshFormat;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioMesh, SemioMeshSnapshot, SemioPrimitive, SemioTopology, STDIO_SEMIOMESH_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_semio_model::schema::snapshot::{Property, PropertySet, PsetValue};
use std::collections::BTreeMap;

/// 🔢️ The most objects one file becomes; a file with more parts is read as one object.
pub const CAD_IMPORT_MAXIMUM_OBJECTS: usize = 512;

/// 🏷️ Records what the file says about the `ordinal`-th object: its name, else the typology's numbered name, and its colour.
pub(crate) fn describe(object: &mut CadImportedObject, name: Option<&str>, ordinal: usize, color: Option<&str>) {
    let text = |key: &str, value: &str| Property { key: key.into(), value: PsetValue::Text { value: value.into() } };
    let mut properties = match name.map(str::trim).filter(|name| !name.is_empty()) {
        Some(name) => vec![text("label", name)],
        None => vec![text("nameKind", "typology"), Property { key: "nameOrdinal".into(), value: PsetValue::Number { value: ordinal as f64 } }],
    };
    properties.extend(color.map(|color| text("color", color)));
    object.element.psets = vec![PropertySet { name: CAD_OBJECT_PSET.into(), properties }];
}

/// 🈳️ A name a reader or writer made up because the file names nothing there: a numbered mesh or object id, or the
/// translator's own name Open CASCADE writes as the product name.
pub(crate) fn is_placeholder(name: &str) -> bool {
    name.is_empty() || name.starts_with("Open CASCADE STEP translator") || ["mesh-", "object-"].iter().any(|prefix| name.strip_prefix(prefix).is_some_and(|rest| !rest.is_empty() && rest.bytes().all(|byte| byte.is_ascii_digit())))
}

pub(crate) fn hex_color(channels: [f64; 3]) -> String {
    let [r, g, b] = channels.map(|channel| (channel.clamp(0.0, 1.0) * 255.0).round() as u8);
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// 🎨️ The sRGB channel of a linear channel (IEC 61966-2-1), the inverse of [`crate::cad_linear_channel`].
fn srgb_channel(channel: f64) -> f64 {
    if channel <= 0.003_130_8 { channel * 12.92 } else { 1.055 * channel.powf(1.0 / 2.4) - 0.055 }
}

/// 🎨️ The colour of the first coloured material of `mesh`; glTF's default white says nothing.
fn mesh_color(mesh: &SemioMesh, snapshot: &SemioMeshSnapshot) -> Option<String> {
    let id = mesh.primitives.iter().find_map(|primitive| primitive.material_id.as_ref())?;
    let color = &snapshot.materials.iter().find(|material| &material.id == id)?.base_color;
    let channels = [color.r, color.g, color.b].map(f64::from);
    (channels != [1.0, 1.0, 1.0]).then(|| hex_color(channels.map(srgb_channel)))
}

fn single_mesh(mesh: &SemioMesh) -> SemioMeshSnapshot {
    let mut mesh = mesh.clone();
    mesh.id = "mesh-0".into();
    for primitive in &mut mesh.primitives {
        primitive.material_id = None;
    }
    SemioMeshSnapshot { schema: STDIO_SEMIOMESH_DOCUMENT_SCHEMA.into(), meshes: vec![mesh], materials: Vec::new(), textures: Vec::new() }
}

/// 🧵️ A file read into the parts still to be converted into solids, one part per [`Self::step`], so a job reports how far
/// it is and stops between two parts.
pub struct CadObjectImport {
    source: Parts,
    total: usize,
    objects: Vec<CadImportedObject>,
}

enum Parts {
    Meshes { snapshot: SemioMeshSnapshot, kind: String, layered: bool },
    Step { kernel: Brep, shapes: Vec<GeometryHandle>, labels: Vec<StepSolidLabel> },
    Converted,
}

impl CadObjectImport {
    fn converted(objects: Vec<CadImportedObject>) -> Self {
        Self { source: Parts::Converted, total: objects.len(), objects }
    }

    /// 📈️ Converted parts and all parts of the file.
    pub fn progress(&self) -> (usize, usize) {
        (self.objects.len(), self.total)
    }

    /// 👣️ Converts the next part; `true` once every part is converted, `None` when the kernel refuses one.
    pub fn step(&mut self) -> Option<bool> {
        let at = self.objects.len();
        if at < self.total {
            let object = match &self.source {
                Parts::Meshes { snapshot, kind, layered } => mesh_part(snapshot, at, kind, *layered)?,
                Parts::Step { kernel, shapes, labels } => step_part(kernel, shapes.get(at)?, labels.get(at), at)?,
                Parts::Converted => return None,
            };
            self.objects.push(object);
        }
        Some(self.objects.len() >= self.total)
    }

    /// ♾️ Converts every remaining part.
    pub fn finish(mut self) -> Option<Vec<CadImportedObject>> {
        while !self.step()? {}
        Some(self.objects)
    }

    /// 🎁️ The objects of an import whose [`Self::step`] answered `true`.
    pub fn into_objects(self) -> Vec<CadImportedObject> {
        self.objects
    }
}

/// 🐚️ The closed shells `mesh` lists one after another, as a file of several solids that touch does: a shell ends at the triangle
/// after which every edge has been walked once each way. Empty when the triangles do not come as whole shells. Corners within 0.01 mm are one.
fn closed_shells(mesh: &SemioMesh) -> Vec<SemioMesh> {
    let corner = |point: &SemioPoint3| [point.x, point.y, point.z].map(|value| (f64::from(value) * 1e5).round() as i64);
    let (mut shells, mut triangles) = (Vec::new(), Vec::new());
    let mut edges: BTreeMap<([i64; 3], [i64; 3]), i64> = BTreeMap::new();
    let mut open = 0_usize;
    for primitive in &mesh.primitives {
        if !matches!(primitive.topology, SemioTopology::Triangles) {
            return Vec::new();
        }
        let points: Vec<SemioPoint3> = match primitive.indices.is_empty() {
            true => primitive.positions.clone(),
            false => match primitive.indices.iter().map(|index| primitive.positions.get(*index as usize).cloned()).collect() {
                Some(points) => points,
                None => return Vec::new(),
            },
        };
        for triangle in points.chunks_exact(3) {
            for (from, to) in [(0, 1), (1, 2), (2, 0)] {
                let (a, b) = (corner(&triangle[from]), corner(&triangle[to]));
                if a == b {
                    continue;
                }
                let (key, way) = if a < b { ((a, b), 1) } else { ((b, a), -1) };
                let balance = edges.entry(key).or_default();
                open -= usize::from(*balance != 0);
                *balance += way;
                open += usize::from(*balance != 0);
            }
            triangles.extend_from_slice(triangle);
            if open == 0 {
                edges.clear();
                let mut shell = SemioPrimitive::clone(primitive);
                shell.positions = std::mem::take(&mut triangles);
                shell.indices.clear();
                shell.normals.clear();
                shell.uvs.clear();
                shell.colors.clear();
                shells.push(SemioMesh { id: format!("mesh-{}", shells.len()), primitives: vec![shell] });
            }
        }
    }
    if triangles.is_empty() {
        shells
    } else {
        Vec::new()
    }
}

fn mesh_part(snapshot: &SemioMeshSnapshot, at: usize, kind: &str, layered: bool) -> Option<CadImportedObject> {
    let mesh = snapshot.meshes.get(at)?;
    let mut object = crate::mesh_object(single_mesh(mesh), kind)?;
    let name = Some(mesh.id.as_str()).filter(|name| !is_placeholder(name));
    describe(&mut object, name, at + 1, mesh_color(mesh, snapshot).as_deref());
    object.layer = name.filter(|name| layered && *name != "0").map(|name| CadImportedLayer { name: name.into(), color: None });
    Some(object)
}

/// 🔺️ One object per non-empty mesh of `snapshot`; with `layered` the mesh id is the drawing layer it was read from. `None` when nothing carries geometry or the kernel refuses a part.
fn mesh_plan(mut snapshot: SemioMeshSnapshot, kind: &str, layered: bool) -> Option<CadObjectImport> {
    let parts = snapshot.meshes.iter().filter(|mesh| mesh.primitives.iter().any(|primitive| !primitive.positions.is_empty())).count();
    if parts == 0 {
        return None;
    }
    if parts > CAD_IMPORT_MAXIMUM_OBJECTS {
        let mut whole = crate::mesh_object(snapshot, kind)?;
        describe(&mut whole, None, 1, None);
        return Some(CadObjectImport::converted(vec![whole]));
    }
    snapshot.meshes.retain(|mesh| mesh.primitives.iter().any(|primitive| !primitive.positions.is_empty()));
    let mut parts = parts;
    if parts == 1 {
        let shells = closed_shells(&snapshot.meshes[0]);
        if (2..=CAD_IMPORT_MAXIMUM_OBJECTS).contains(&shells.len()) && crate::mesh_object(single_mesh(&snapshot.meshes[0]), kind).is_none() {
            parts = shells.len();
            snapshot.meshes = shells;
        }
    }
    Some(CadObjectImport { source: Parts::Meshes { snapshot, kind: kind.into(), layered }, total: parts, objects: Vec::new() })
}

/// 🧊️ The parts stdio's mesh reader of `format` finds in `bytes`.
pub(crate) fn mesh_file_plan(bytes: &[u8], format: SemioMeshFormat, kind: &str) -> Option<CadObjectImport> {
    let layered = matches!(format, SemioMeshFormat::Dxf | SemioMeshFormat::Dwg);
    mesh_plan(semio_s_artifact_stdio_semio_mesh_import::decode_mesh(bytes, format).ok()?, kind, layered)
}

/// 🧊️ Reads `bytes` with stdio's mesh reader of `format` into one object per part.
pub(crate) fn mesh_file_objects(bytes: &[u8], format: SemioMeshFormat, kind: &str) -> Option<Vec<CadImportedObject>> {
    mesh_file_plan(bytes, format, kind)?.finish()
}

//#region 🔖️Gltf
type Matrix = [f64; 16];

const IDENTITY: Matrix = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];

fn multiply(a: &Matrix, b: &Matrix) -> Matrix {
    std::array::from_fn(|at| (0..4).map(|k| a[k * 4 + at % 4] * b[at / 4 * 4 + k]).sum())
}

/// 🧭️ The column-major local transform of a glTF node: its matrix, else translation · rotation · scale.
fn local_transform(matrix: Option<Matrix>, translation: Option<[f64; 3]>, rotation: Option<[f64; 4]>, scale: Option<[f64; 3]>) -> Matrix {
    if let Some(matrix) = matrix {
        return matrix;
    }
    let [x, y, z, w] = rotation.unwrap_or([0.0, 0.0, 0.0, 1.0]);
    let [sx, sy, sz] = scale.unwrap_or([1.0, 1.0, 1.0]);
    let [tx, ty, tz] = translation.unwrap_or([0.0, 0.0, 0.0]);
    [
        (1.0 - 2.0 * (y * y + z * z)) * sx, 2.0 * (x * y + z * w) * sx, 2.0 * (x * z - y * w) * sx, 0.0,
        2.0 * (x * y - z * w) * sy, (1.0 - 2.0 * (x * x + z * z)) * sy, 2.0 * (y * z + x * w) * sy, 0.0,
        2.0 * (x * z + y * w) * sz, 2.0 * (y * z - x * w) * sz, (1.0 - 2.0 * (x * x + y * y)) * sz, 0.0,
        tx, ty, tz, 1.0,
    ]
}

/// 🧱️ `mesh` placed by `world`, then turned from glTF's Y-up to the model's Z-up; a mirroring transform keeps outward faces.
fn placed(mut mesh: SemioMesh, world: &Matrix) -> SemioMesh {
    let m = world;
    let mirrored = m[0] * (m[5] * m[10] - m[6] * m[9]) - m[4] * (m[1] * m[10] - m[2] * m[9]) + m[8] * (m[1] * m[6] - m[2] * m[5]) < 0.0;
    for primitive in &mut mesh.primitives {
        primitive.normals.clear();
        for point in &mut primitive.positions {
            let [x, y, z] = [point.x, point.y, point.z];
            let [x, y, z] = std::array::from_fn(|row| m[row] * x + m[4 + row] * y + m[8 + row] * z + m[12 + row]);
            *point = SemioPoint3 { x, y: -z, z: y };
        }
        if mirrored {
            if primitive.indices.is_empty() {
                primitive.indices = (0..primitive.positions.len() as u32).collect();
            }
            for triangle in primitive.indices.chunks_exact_mut(3) {
                triangle.swap(1, 2);
            }
        }
    }
    mesh
}

/// 🌳️ One object per node that draws a mesh in the default scene, placed where the node tree puts it and named after the node.
pub(crate) fn gltf_objects(bytes: &[u8], kind: &str) -> Option<Vec<CadImportedObject>> {
    gltf_plan(bytes, kind)?.finish()
}

/// 🌳️ The drawn nodes of a glTF or GLB file, each placed and named, still to be converted.
pub(crate) fn gltf_plan(bytes: &[u8], kind: &str) -> Option<CadObjectImport> {
    use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::{decode_glb, parse_gltf_document};
    let file = if bytes.starts_with(b"glTF") { decode_glb(bytes) } else { parse_gltf_document(bytes) }.ok()?;
    let snapshot = semio_s_artifact_stdio_semio_mesh_import::deserializers::artifacts::gltf::v2_0::any::SemioMeshFromGltf::local(&file).ok()?;
    let document = file.document;
    let roots: Vec<usize> = match document.scenes.get(document.scene.unwrap_or(0)) {
        Some(scene) => scene.nodes.clone(),
        None => (0..document.nodes.len()).filter(|index| document.nodes.iter().all(|node| !node.children.contains(index))).collect(),
    };
    let mut stack: Vec<(usize, Matrix)> = roots.into_iter().rev().map(|index| (index, IDENTITY)).collect();
    let mut visited = vec![false; document.nodes.len()];
    let mut meshes = Vec::new();
    while let Some((index, parent)) = stack.pop() {
        let node = document.nodes.get(index)?;
        if std::mem::replace(visited.get_mut(index)?, true) {
            continue;
        }
        let world = multiply(&parent, &local_transform(node.matrix, node.translation, node.rotation, node.scale));
        if let Some(mesh) = node.mesh.and_then(|mesh| snapshot.meshes.get(mesh)) {
            let mut mesh = mesh.clone();
            if let Some(name) = &node.name {
                mesh.id = name.clone();
            }
            meshes.push(placed(mesh, &world));
        }
        stack.extend(node.children.iter().rev().map(|child| (*child, world)));
    }
    if meshes.is_empty() {
        meshes = snapshot.meshes.iter().map(|mesh| placed(mesh.clone(), &IDENTITY)).collect();
    }
    mesh_plan(SemioMeshSnapshot { meshes, ..snapshot }, kind, false)
}
//#endregion 🔖️Gltf

//#region 🔖️Step
/// 🏷️ What a STEP file says about one of its solids.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct StepSolidLabel {
    pub name: Option<String>,
    pub layer: Option<String>,
    pub color: Option<String>,
}

/// ✂️ The statements of a Part 21 exchange, split at `;` outside strings.
fn step_statements(text: &str) -> impl Iterator<Item = &str> {
    let mut quoted = false;
    text.split(move |character| {
        quoted ^= character == '\'';
        !quoted && character == ';'
    })
}

fn step_string(body: &str) -> Option<String> {
    let mut rest = body.split_once('\'')?.1;
    let mut value = String::new();
    loop {
        let (head, tail) = rest.split_once('\'')?;
        value.push_str(head);
        match tail.strip_prefix('\'') {
            Some(tail) => {
                value.push('\'');
                rest = tail;
            }
            None => return Some(value),
        }
    }
}

fn step_references(body: &str) -> Vec<u64> {
    let mut quoted = false;
    let bare: String = body.chars().filter(|character| {
        quoted ^= *character == '\'';
        !quoted && *character != '\''
    }).collect();
    bare.split('#').skip(1).filter_map(|tail| tail.split(|character: char| !character.is_ascii_digit()).next()?.parse().ok()).collect()
}

fn step_colour(entities: &BTreeMap<u64, &str>, id: u64, depth: usize) -> Option<String> {
    let body = entities.get(&id)?;
    if body.starts_with("COLOUR_RGB") {
        let numbers: Vec<f64> = body.rsplit_once(')')?.0.rsplit(',').take(3).filter_map(|number| number.trim().parse().ok()).collect();
        let [b, g, r] = numbers[..] else { return None };
        return Some(hex_color([r, g, b]));
    }
    (depth > 0).then(|| step_references(body).into_iter().find_map(|next| step_colour(entities, next, depth - 1)))?
}

/// 🏷️ The name, presentation layer and styled colour of every solid of `text`, in ascending entity order — the order the STEP reader answers the solids in.
pub(crate) fn step_solid_labels(text: &str) -> Vec<StepSolidLabel> {
    let entities: BTreeMap<u64, &str> = step_statements(text)
        .filter_map(|statement| {
            let (id, body) = statement.trim_start().strip_prefix('#')?.split_once('=')?;
            Some((id.trim().parse().ok()?, body.trim()))
        })
        .collect();
    let head = |body: &str| body.split('(').next().unwrap_or_default().trim().to_string();
    let mut colors = BTreeMap::new();
    let mut layers = BTreeMap::new();
    for body in entities.values() {
        match head(body).as_str() {
            "STYLED_ITEM" => {
                let references = step_references(body);
                if let Some((item, styles)) = references.split_last() {
                    if let Some(color) = styles.iter().find_map(|style| step_colour(&entities, *style, 8)) {
                        colors.insert(*item, color);
                    }
                }
            }
            "PRESENTATION_LAYER_ASSIGNMENT" => {
                if let Some(name) = step_string(body) {
                    layers.extend(step_references(body).into_iter().map(|item| (item, name.clone())));
                }
            }
            _ => {}
        }
    }
    let products: Vec<String> = entities.values().filter(|body| head(body) == "PRODUCT").filter_map(|body| step_string(body)).filter(|name| !is_placeholder(name)).collect();
    let solids: Vec<(&u64, &&str)> = entities.iter().filter(|(_, body)| matches!(head(body).as_str(), "MANIFOLD_SOLID_BREP" | "BREP_WITH_VOIDS")).collect();
    let only_product = (solids.len() == 1 && products.len() == 1).then(|| products[0].clone());
    solids
        .into_iter()
        .map(|(id, body)| StepSolidLabel { name: step_string(body).filter(|name| !name.is_empty()).or_else(|| only_product.clone()), layer: layers.get(id).cloned().filter(|name: &String| !name.is_empty()), color: colors.get(id).cloned() })
        .collect()
}

fn single_shape(kernel: &Brep, shape: &GeometryHandle) -> Option<CadImportedObject> {
    let mut own = semio_s_artifact_cad_cad_inferences::cad_brep_kernel();
    let handle = own.import_shape(&kernel.export_shape(shape).ok()?).ok()?;
    Some(crate::model_element_from_solid_handle(&own, "object-step", handle))
}

fn step_part(kernel: &Brep, shape: &GeometryHandle, label: Option<&StepSolidLabel>, at: usize) -> Option<CadImportedObject> {
    let mut object = single_shape(kernel, shape)?;
    describe(&mut object, label.and_then(|label| label.name.as_deref()), at + 1, label.and_then(|label| label.color.as_deref()));
    object.layer = label.and_then(|label| label.layer.clone()).map(|name| CadImportedLayer { name, color: None });
    Some(object)
}

/// 📐️ The solids of a STEP exchange, in the model's metres whatever unit the file declares.
pub(crate) fn step_plan(text: &str) -> Option<CadObjectImport> {
    use semio_s_artifact_stdio_step::geometry::{import_step_reported, StepLengthUnit};
    let mut kernel = semio_s_artifact_cad_cad_inferences::cad_brep_kernel();
    let mut shapes = import_step_reported(&mut kernel, text, StepLengthUnit::Metres).ok()?.shapes;
    if shapes.len() > CAD_IMPORT_MAXIMUM_OBJECTS {
        shapes = vec![kernel.compound_sync(&shapes).ok()?];
    }
    let mut labels = step_solid_labels(text);
    if labels.len() != shapes.len() {
        labels = Vec::new();
    }
    let total = shapes.len();
    (total > 0).then(|| CadObjectImport { source: Parts::Step { kernel, shapes, labels }, total, objects: Vec::new() })
}

/// 📐️ One object per STEP solid.
pub(crate) fn step_objects(text: &str) -> Option<Vec<CadImportedObject>> {
    step_plan(text)?.finish()
}
//#endregion 🔖️Step

/// 🧊️ One object per `o`/`g` part of an OBJ file; a file of one part is read by the kernel from its own text, so no vertex is re-written on the way.
pub(crate) fn obj_objects(text: &str) -> Option<Vec<CadImportedObject>> {
    obj_plan(text)?.finish()
}

/// 🧊️ [`obj_objects`] with the parts still to be converted.
pub(crate) fn obj_plan(text: &str) -> Option<CadObjectImport> {
    let snapshot = semio_s_artifact_stdio_semio_mesh_import::decode_mesh(text.as_bytes(), SemioMeshFormat::Obj).ok();
    let parts = snapshot.as_ref().map_or(0, |snapshot| snapshot.meshes.iter().filter(|mesh| mesh.primitives.iter().any(|primitive| !primitive.positions.is_empty())).count());
    if parts > 1 {
        return mesh_plan(snapshot?, "object-obj", false);
    }
    let mut kernel = semio_s_artifact_cad_cad_inferences::cad_brep_kernel();
    let handle = kernel.import_obj(text, AUTOMATIC_WELD).ok()?;
    let open_mesh = !crate::encloses_volume(&kernel, &handle);
    let mut object = crate::model_element_from_solid_handle(&kernel, "object-obj", handle);
    object.open_mesh = open_mesh;
    let name = snapshot.as_ref().and_then(|snapshot| snapshot.meshes.first()).map(|mesh| mesh.id.as_str()).filter(|name| !is_placeholder(name));
    describe(&mut object, name, 1, None);
    Some(CadObjectImport::converted(vec![object]))
}

/// 🏗️ The elements of an IFC file as an import already converted.
pub(crate) fn ifc_plan(text: &str) -> Option<CadObjectImport> {
    crate::import::deserializers::artifacts::ifc::v4::any::deserialize_objects(text).map(CadObjectImport::converted)
}

pub(crate) fn stl_plan(bytes: &[u8]) -> Option<CadObjectImport> {
    stl_objects(bytes).map(CadObjectImport::converted)
}

/// 🔺️ The single object of an STL file, named after its `solid` line when it is ASCII and names one; a file the kernel does not
/// take as one solid (touching solids) is read shell by shell.
pub(crate) fn stl_objects(bytes: &[u8]) -> Option<Vec<CadImportedObject>> {
    let mut kernel = semio_s_artifact_cad_cad_inferences::cad_brep_kernel();
    let Ok(handle) = kernel.import_stl(bytes, AUTOMATIC_WELD) else { return mesh_file_objects(bytes, SemioMeshFormat::Stl, "object-stl") };
    let open_mesh = !crate::encloses_volume(&kernel, &handle);
    let mut object = crate::model_element_from_mesh_handle(&mut kernel, "object-stl", handle);
    object.open_mesh = open_mesh;
    let name = std::str::from_utf8(bytes).ok().and_then(|text| text.trim_start().lines().next()?.strip_prefix("solid "));
    describe(&mut object, name, 1, None);
    Some(vec![object])
}
