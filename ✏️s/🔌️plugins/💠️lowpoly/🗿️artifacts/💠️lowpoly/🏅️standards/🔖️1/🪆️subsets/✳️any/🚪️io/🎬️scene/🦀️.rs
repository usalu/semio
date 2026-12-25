//! 🎬️ The one exchange scene every mesh format reads into and writes from: named objects with their own transform, polygon faces with per-corner UVs and normals,
//! smooth shading, vertex colours and a base-colour texture. Importers turn a file into a [`Scene`] and [`objects_from_scene`] turns it into document objects;
//! exporters take [`export_objects`] of a document. Paint textures are square RGBA of the object's own side with row 0 at `v = 1`.

use semio_s_artifact_lowpoly_lowpoly_model::axes::{scale_from_view, to_view, view_rotation};
use semio_framework_3d::mesh::{triangulate_polygon, HalfedgeMesh, MeshAttributeDomain, MeshAttributeInterpolation, MeshAttributeSemantic, Vec3};
use semio_framework_value::DslValue;
use semio_s_artifact_lowpoly_lowpoly_model::faults::LowpolyFaultKind;
use semio_s_artifact_lowpoly_lowpoly_inferences::{apply_transform, euler_degrees_to_quaternion, rotate};
use semio_s_artifact_lowpoly_lowpoly_model::managed_mesh::{LowpolyMeshAttribute, LowpolyMeshState};
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::{managed_mesh_child_handle, new_object_id, LowpolyObject, LowpolyPaintLayer, LowpolySnapshot, LowpolyTransform};
use semio_s_artifact_lowpoly_lowpoly_model::paint_texture::{LOWPOLY_PAINT_DEFAULT_SIDE, LOWPOLY_PAINT_TEXTURE_SIZES};

/// 🧮️ Document object ceiling; more imported parts than this are merged into one object.
pub const MAXIMUM_OBJECTS: usize = 64;
/// 🧮️ Faces one import may carry in total.
pub const MAXIMUM_IMPORT_FACES: usize = 100_000;
/// 🧮️ Corners one face may have; triangulating a larger polygon would stall the editor.
pub const MAXIMUM_FACE_CORNERS: usize = 1_024;
/// 🖼️ Default side of a paint texture in pixels.
pub const PAINT_SIDE: usize = LOWPOLY_PAINT_DEFAULT_SIDE as usize;

//#region 🔖️Error
/// 🚫️ Why a file could not become a scene, or a scene a file; the kind names the localized notice with cause and remedy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SceneError {
    pub problem: LowpolyFaultKind,
    pub detail: String,
}

impl SceneError {
    pub fn new(problem: LowpolyFaultKind, detail: impl Into<String>) -> Self {
        Self { problem, detail: detail.into() }
    }
    pub fn unreadable(detail: impl Into<String>) -> Self {
        Self::new(LowpolyFaultKind::MediaUnreadable, detail)
    }
    pub fn code(&self) -> &'static str {
        self.problem.code()
    }
}

impl std::fmt::Display for SceneError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} ({})", self.problem.text().0, self.detail)
    }
}

impl std::error::Error for SceneError {}

/// 🚫️ A scene refusal in the text-codec error every deserializer leaf answers.
pub fn text_error(message: impl std::fmt::Display) -> semio_framework_diagnostic::TextError {
    semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, message.to_string(), semio_framework_diagnostic::TextSpan::at(1, 1))
}
//#endregion 🔖️Error

//#region 🔖️Model
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Corner {
    pub vertex: u32,
    pub uv: Option<[f32; 2]>,
    pub normal: Option<[f32; 3]>,
    pub color: Option<[f32; 4]>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Face {
    pub corners: Vec<Corner>,
    pub smooth: bool,
}

impl Face {
    /// 🔷️ A flat face over `vertices` without corner data.
    pub fn flat(vertices: impl IntoIterator<Item = u32>) -> Self {
        Self { corners: vertices.into_iter().map(|vertex| Corner { vertex, ..Corner::default() }).collect(), smooth: false }
    }
}

/// 🖼️ Straight RGBA8, row 0 on top (`v = 1`).
#[derive(Clone, Debug, PartialEq)]
pub struct Texture {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SceneObject {
    pub name: String,
    pub transform: LowpolyTransform,
    pub positions: Vec<[f32; 3]>,
    pub faces: Vec<Face>,
    pub texture: Option<Texture>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scene {
    pub objects: Vec<SceneObject>,
}
//#endregion 🔖️Model

//#region 🔖️Geometry
pub fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn normalized(v: [f32; 3]) -> [f32; 3] {
    let length = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if length > 1e-12 && length.is_finite() {
        [v[0] / length, v[1] / length, v[2] / length]
    } else {
        [0.0, 1.0, 0.0]
    }
}

/// 🧭️ Newell normal of a polygon, not normalized: its length is twice the area.
fn area_normal(positions: &[[f32; 3]], face: &Face) -> [f32; 3] {
    let mut n = [0.0f32; 3];
    for (i, corner) in face.corners.iter().enumerate() {
        let a = positions[corner.vertex as usize];
        let b = positions[face.corners[(i + 1) % face.corners.len()].vertex as usize];
        n[0] += (a[1] - b[1]) * (a[2] + b[2]);
        n[1] += (a[2] - b[2]) * (a[0] + b[0]);
        n[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    n
}

pub fn face_normal(positions: &[[f32; 3]], face: &Face) -> [f32; 3] {
    normalized(area_normal(positions, face))
}

/// 🧭️ Area-weighted unit normal of every vertex.
pub fn vertex_normals(positions: &[[f32; 3]], faces: &[Face]) -> Vec<[f32; 3]> {
    let mut sums = vec![[0.0f32; 3]; positions.len()];
    for face in faces {
        let n = area_normal(positions, face);
        for corner in &face.corners {
            for axis in 0..3 {
                sums[corner.vertex as usize][axis] += n[axis];
            }
        }
    }
    sums.into_iter().map(normalized).collect()
}

fn agrees(a: [f32; 3], b: [f32; 3]) -> bool {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2] > 0.996
}

/// 🔺️ The corner triples of one face, concave polygons included.
pub fn triangles_of(positions: &[[f32; 3]], face: &Face) -> Vec<[usize; 3]> {
    let fan = || (1..face.corners.len().saturating_sub(1)).map(|i| [0, i, i + 1]).collect::<Vec<_>>();
    if face.corners.len() <= 3 {
        return fan();
    }
    let points: Vec<Vec3> = face.corners.iter().map(|corner| Vec3(positions[corner.vertex as usize])).collect();
    triangulate_polygon(&points).unwrap_or_else(|_| fan())
}

/// 🧵️ Joins bit-identical positions, so a triangle soup or a split-vertex file becomes connected topology again.
pub fn weld(object: &mut SceneObject) {
    let mut seen = std::collections::HashMap::new();
    let mut positions = Vec::new();
    let remap: Vec<u32> = object
        .positions
        .iter()
        .map(|p| {
            *seen.entry([(p[0] + 0.0).to_bits(), (p[1] + 0.0).to_bits(), (p[2] + 0.0).to_bits()]).or_insert_with(|| {
                positions.push(*p);
                (positions.len() - 1) as u32
            })
        })
        .collect();
    object.positions = positions;
    for corner in object.faces.iter_mut().flat_map(|face| face.corners.iter_mut()) {
        corner.vertex = remap.get(corner.vertex as usize).copied().unwrap_or(corner.vertex);
    }
}

/// 🔢️ Refuses any position, transform or corner value that is not a finite number.
fn finite(object: &SceneObject) -> Result<(), SceneError> {
    let numbers = |values: &[f32]| values.iter().all(|value| value.is_finite());
    let transform = &object.transform;
    let corners = object.faces.iter().flat_map(|face| face.corners.iter()).all(|corner| corner.uv.is_none_or(|v| numbers(&v)) && corner.normal.is_none_or(|v| numbers(&v)) && corner.color.is_none_or(|v| numbers(&v)));
    if corners && object.positions.iter().all(|p| numbers(p)) && numbers(&transform.position) && numbers(&transform.rotation) && numbers(&transform.scale) {
        Ok(())
    } else {
        Err(SceneError::unreadable(format!("object {:?} holds a value that is not a finite number", object.name)))
    }
}

/// 🧹️ Drops unused vertices and faces that repeat a vertex or keep fewer than three; refuses indices and numbers that are not usable.
fn clean(object: &mut SceneObject) -> Result<(), SceneError> {
    let count = object.positions.len();
    finite(object)?;
    if let Some(face) = object.faces.iter().find(|face| face.corners.len() > MAXIMUM_FACE_CORNERS) {
        return Err(SceneError::new(LowpolyFaultKind::MediaFaceTooLarge, format!("object {:?} holds a face with {} corners", object.name, face.corners.len())));
    }
    for face in &mut object.faces {
        if let Some(corner) = face.corners.iter().find(|corner| corner.vertex as usize >= count) {
            return Err(SceneError::unreadable(format!("object {:?} names vertex {} of {count}", object.name, u64::from(corner.vertex) + 1)));
        }
        face.corners.dedup_by_key(|corner| corner.vertex);
        while face.corners.len() > 1 && face.corners.first().map(|c| c.vertex) == face.corners.last().map(|c| c.vertex) {
            face.corners.pop();
        }
    }
    let mut seen = std::collections::HashSet::new();
    object.faces.retain(|face| {
        seen.clear();
        face.corners.len() >= 3 && face.corners.iter().all(|corner| seen.insert(corner.vertex))
    });
    let mut remap = vec![u32::MAX; count];
    let mut positions = Vec::new();
    for corner in object.faces.iter_mut().flat_map(|face| face.corners.iter_mut()) {
        let old = corner.vertex as usize;
        if remap[old] == u32::MAX {
            remap[old] = positions.len() as u32;
            positions.push(object.positions[old]);
        }
        corner.vertex = remap[old];
    }
    object.positions = positions;
    Ok(())
}

/// 🌡️ Marks faces smooth where the file's normals bend away from the face plane.
pub fn infer_smoothing(object: &mut SceneObject) {
    let flat: Vec<[f32; 3]> = object.faces.iter().map(|face| face_normal(&object.positions, face)).collect();
    for (face, flat) in object.faces.iter_mut().zip(flat) {
        if face.corners.iter().any(|corner| corner.normal.is_some()) {
            face.smooth = face.corners.iter().any(|corner| corner.normal.is_some_and(|n| !agrees(normalized(n), flat)));
        }
    }
}

/// 🌐️ Applies `transform` to every position and normal and resets it to identity, reversing the winding of a mirrored object.
fn bake(object: &mut SceneObject) {
    let transform = std::mem::take(&mut object.transform);
    object.positions = object.positions.iter().map(|p| apply_transform(&transform, *p).map(|v| v as f32)).collect();
    let q = euler_degrees_to_quaternion(transform.rotation);
    let mirrored = transform.scale.iter().map(|s| f64::from(*s)).product::<f64>() < 0.0;
    for face in &mut object.faces {
        for corner in &mut face.corners {
            corner.normal = corner.normal.map(|n| {
                let scaled: [f64; 3] = std::array::from_fn(|axis| f64::from(n[axis]) / f64::from(if transform.scale[axis] == 0.0 { 1.0 } else { transform.scale[axis] }));
                normalized(rotate(q, scaled).map(|v| v as f32))
            });
        }
        if mirrored {
            face.corners.reverse();
        }
    }
}
//#endregion 🔖️Geometry

//#region 🔖️Import
/// 📏️ The paint side an image keeps: its own when it is a square of an offered size, else the default.
fn paint_side_of(texture: &Texture) -> u32 {
    if texture.width == texture.height && LOWPOLY_PAINT_TEXTURE_SIZES.contains(&texture.width) { texture.width } else { LOWPOLY_PAINT_DEFAULT_SIDE }
}

/// 🖼️ Resamples any texture to a paint extent.
pub fn paint_pixels(texture: &Texture, side: u32) -> Vec<u8> {
    let image = semio_framework_pixels::RasterImage { width: texture.width, height: texture.height, pixels: texture.pixels.clone() };
    semio_framework_pixels::resize_bilinear(&image, side, side).pixels
}

/// 🎨️ A one-colour texture, the form a material without an image takes.
pub fn solid_texture(color: [u8; 4]) -> Texture {
    Texture { width: 1, height: 1, pixels: color.to_vec() }
}

fn number_row(values: &[f32]) -> DslValue {
    DslValue::Array(values.iter().map(|value| DslValue::float(f64::from(*value))).collect())
}

fn corner_attribute(name: &str, semantic: MeshAttributeSemantic, values: Vec<DslValue>) -> LowpolyMeshAttribute {
    LowpolyMeshAttribute { name: name.into(), domain: MeshAttributeDomain::Corner, semantic, interpolation: MeshAttributeInterpolation::Linear, values, indices: None }
}

/// 🥽️ One cleaned scene object as managed mesh state: topology, corner UVs, per-face smoothing, and normals or colours only where they carry information.
fn mesh_state(object: &SceneObject) -> Result<LowpolyMeshState, SceneError> {
    let loops: Vec<Vec<u32>> = object.faces.iter().map(|face| face.corners.iter().map(|corner| corner.vertex).collect()).collect();
    let mesh = HalfedgeMesh::from_faces(&object.positions, &loops).map_err(|error| SceneError::unreadable(format!("object {:?} is not a polygon mesh: {error:?}", object.name)))?;
    let mut state = LowpolyMeshState::from_mesh(mesh);
    let smooth_normals = vertex_normals(&object.positions, &object.faces);
    let mut halfedge = 0;
    let mut custom = false;
    for (index, face) in object.faces.iter().enumerate() {
        state.faces[index].smooth = face.smooth;
        let flat = face_normal(&object.positions, face);
        for corner in &face.corners {
            state.halfedges[halfedge].uv = corner.uv.unwrap_or([0.0; 2]);
            let expected = if face.smooth { smooth_normals[corner.vertex as usize] } else { flat };
            custom |= corner.normal.is_some_and(|normal| !agrees(normalized(normal), expected));
            halfedge += 1;
        }
    }
    let corners = || object.faces.iter().flat_map(|face| {
        let flat = face_normal(&object.positions, face);
        face.corners.iter().map(move |corner| (face.smooth, flat, corner))
    });
    if custom {
        let values = corners().map(|(smooth, flat, corner)| number_row(&normalized(corner.normal.unwrap_or(if smooth { smooth_normals[corner.vertex as usize] } else { flat })))).collect();
        state.attributes.push(corner_attribute("normal", MeshAttributeSemantic::Normal, values));
    }
    if corners().any(|(_, _, corner)| corner.color.is_some()) {
        let values = corners().map(|(_, _, corner)| number_row(&corner.color.unwrap_or([1.0; 4]))).collect();
        state.attributes.push(corner_attribute("color", MeshAttributeSemantic::Color, values));
    }
    Ok(state)
}

fn unused_name(wanted: &str, used: &mut std::collections::HashSet<String>) -> String {
    let base = if wanted.trim().is_empty() { "Object" } else { wanted.trim() };
    let base: String = base.chars().take(120).collect();
    let mut name = base.clone();
    let mut suffix = 2;
    while !used.insert(name.clone()) {
        name = format!("{base} {suffix}");
        suffix += 1;
    }
    name
}

/// 📥️ Document objects for a scene, with ids and names unused by `existing`. Every id is minted from `seed`, the authoring
/// seed of the import, so two users importing at once never mint the same id; an empty seed is refused. Parts beyond the
/// object ceiling are merged into the last one.
pub fn objects_from_scene(scene: Scene, existing: &[LowpolyObject], seed: &str) -> Result<Vec<LowpolyObject>, SceneError> {
    let mut ids = existing.iter().map(|object| object.id.clone()).collect();
    let mut mint = import_ids(seed)?;
    build_objects(scene, existing, &mut |index| mint(index, &mut ids))
}

/// 🪪️ The id minter of one import: `new_object_id` of the authoring seed and the object's place in the file.
pub(crate) fn import_ids(seed: &str) -> Result<impl FnMut(usize, &mut std::collections::HashSet<String>) -> String + '_, SceneError> {
    if seed.is_empty() {
        return Err(SceneError::new(LowpolyFaultKind::Internal, "an import needs the authoring seed of its operation"));
    }
    let unseeded = LowpolySnapshot::default();
    Ok(move |index: usize, taken: &mut std::collections::HashSet<String>| {
        let id = new_object_id(&format!("{seed}/{index}"), &unseeded);
        let mut unique = id.clone();
        let mut ordinal = 2;
        while !taken.insert(unique.clone()) {
            unique = format!("{id}-{ordinal}");
            ordinal += 1;
        }
        unique
    })
}

fn build_objects(scene: Scene, existing: &[LowpolyObject], mint: &mut dyn FnMut(usize) -> String) -> Result<Vec<LowpolyObject>, SceneError> {
    let mut parts = scene.objects;
    let mut faces = 0usize;
    for part in &mut parts {
        clean(part)?;
        faces = faces.saturating_add(part.faces.len());
    }
    parts.retain(|part| !part.faces.is_empty());
    if parts.is_empty() {
        return Err(SceneError::new(LowpolyFaultKind::MediaEmpty, "no usable face"));
    }
    if faces > MAXIMUM_IMPORT_FACES {
        return Err(SceneError::new(LowpolyFaultKind::MediaTooLarge, format!("{faces} faces")));
    }
    let room = MAXIMUM_OBJECTS.saturating_sub(existing.len());
    if room == 0 {
        return Err(SceneError::new(LowpolyFaultKind::MediaFull, format!("{} objects", existing.len())));
    }
    if parts.len() > room {
        let rest = parts.split_off(room - 1);
        let mut merged = SceneObject { name: rest[0].name.clone(), ..SceneObject::default() };
        for mut part in rest {
            bake(&mut part);
            finite(&part)?;
            let offset = merged.positions.len() as u32;
            merged.positions.append(&mut part.positions);
            for mut face in part.faces {
                face.corners.iter_mut().for_each(|corner| corner.vertex += offset);
                merged.faces.push(face);
            }
        }
        parts.push(merged);
    }
    let mut names: std::collections::HashSet<String> = existing.iter().map(|object| object.name.clone()).collect();
    let mut objects = Vec::with_capacity(parts.len());
    for (index, part) in parts.into_iter().enumerate() {
        let id = mint(index);
        let state = mesh_state(&part)?;
        let mut layer = LowpolyPaintLayer::new("Base");
        let side = part.texture.as_ref().map_or(LOWPOLY_PAINT_DEFAULT_SIDE, paint_side_of);
        if let Some(texture) = &part.texture {
            layer.pixels = paint_pixels(texture, side);
        }
        objects.push(LowpolyObject {
            texture_size: (side != LOWPOLY_PAINT_DEFAULT_SIDE).then_some(side),
            mesh: Some(managed_mesh_child_handle(&id, &state)),
            id,
            name: unused_name(&part.name, &mut names),
            smooth_shading: part.faces.iter().all(|face| face.smooth),
            transform: part.transform,
            paint_layers: vec![layer.compacted()],
            mesh_content: String::new(),
            mesh_state: Some(state),
        });
    }
    Ok(objects)
}

/// 📥️ A whole new document holding the scene, its objects numbered `obj-1`, `obj-2`, … within it: an asset built alone,
/// never an edit beside another author's.
pub fn snapshot_from_scene(scene: Scene) -> Result<LowpolySnapshot, SceneError> {
    Ok(LowpolySnapshot { objects: build_objects(scene, &[], &mut |index| format!("obj-{}", index + 1))?, ..LowpolySnapshot::default() })
}
//#endregion 🔖️Import

//#region 🔖️Export
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UpAxis {
    #[default]
    Y,
    Z,
}

/// 🎛️ What an export takes and how it places it.
#[derive(Clone, Debug, PartialEq)]
pub struct ExportOptions {
    /// 🎯️ Only these object ids; `None` takes everything.
    pub selection: Option<Vec<String>>,
    pub scale: f32,
    pub up_axis: UpAxis,
    pub triangulate: bool,
    /// 🌐️ Writes world positions instead of each object's own transform.
    pub apply_transforms: bool,
}

impl Default for ExportOptions {
    fn default() -> Self {
        Self { selection: None, scale: 1.0, up_axis: UpAxis::Y, triangulate: false, apply_transforms: false }
    }
}

fn attribute_sample(state: &LowpolyMeshState, semantic: MeshAttributeSemantic, halfedge: usize, vertex: usize, face: usize) -> Option<Vec<f32>> {
    let attribute = state.attributes.iter().find(|attribute| attribute.semantic == semantic)?;
    let slot = match attribute.domain {
        MeshAttributeDomain::Vertex => vertex,
        MeshAttributeDomain::Face => face,
        _ => halfedge,
    };
    let index = attribute.indices.as_ref().map_or(Some(slot), |indices| indices.get(slot).map(|i| *i as usize))?;
    attribute.values.get(index)?.as_array()?.iter().map(|value| value.as_f64().map(|v| v as f32)).collect()
}

/// 🧊️ One document object as a local-space scene object: every corner carries its shading normal; UVs, colours and the composited paint where present.
pub fn scene_object(object: &LowpolyObject) -> Result<Option<SceneObject>, SceneError> {
    let Some(mut part) = scene_geometry(object)? else { return Ok(None) };
    part.texture = object_texture(object, &part)?;
    Ok(Some(part))
}

/// 🎨️ Whether [`object_texture`] yields an image for this object and its geometry.
pub fn is_textured(object: &LowpolyObject, part: &SceneObject) -> bool {
    object.paint_layers.iter().any(|layer| layer.visible && !layer.pixels.is_empty()) && part.faces.iter().flat_map(|face| face.corners.iter()).any(|corner| corner.uv.is_some())
}

/// 🖼️ The composited paint of a painted object with UVs.
pub fn object_texture(object: &LowpolyObject, part: &SceneObject) -> Result<Option<Texture>, SceneError> {
    if !is_textured(object, part) {
        return Ok(None);
    }
    let side = object.texture_side();
    let pixels = semio_s_artifact_lowpoly_lowpoly_model::composite_layer_pixels(&object.paint_layers, side).map_err(|error| SceneError::unreadable(error.to_string()))?;
    Ok(Some(Texture { width: side as u32, height: side as u32, pixels }))
}

/// 🥽️ [`scene_object`] without the paint composite.
pub fn scene_geometry(object: &LowpolyObject) -> Result<Option<SceneObject>, SceneError> {
    let owned;
    let state = match &object.mesh_state {
        Some(state) => state,
        None if object.mesh_content.trim().is_empty() => return Ok(None),
        None => {
            let mesh = HalfedgeMesh::from_json(&object.mesh_content).map_err(|error| SceneError::unreadable(format!("object {:?} has unreadable mesh content: {error:?}", object.name)))?;
            owned = LowpolyMeshState::from_mesh(mesh);
            &owned
        }
    };
    let broken = || SceneError::unreadable(format!("object {:?} holds broken topology", object.name));
    let positions: Vec<[f32; 3]> = state.vertices.iter().map(|vertex| vertex.position).collect();
    let mut faces = Vec::with_capacity(state.faces.len());
    let mut halfedges = Vec::with_capacity(state.faces.len());
    for face in &state.faces {
        let mut loop_ids = Vec::new();
        let mut at = face.halfedge;
        loop {
            let edge = state.halfedges.get(at as usize).ok_or_else(broken)?;
            if edge.vertex as usize >= positions.len() || loop_ids.len() > state.halfedges.len() {
                return Err(broken());
            }
            loop_ids.push(at as usize);
            at = edge.next;
            if at == face.halfedge {
                break;
            }
        }
        if face.flipped {
            loop_ids.reverse();
        }
        faces.push(Face { corners: loop_ids.iter().map(|&he| Corner { vertex: state.halfedges[he].vertex, ..Corner::default() }).collect(), smooth: face.smooth || object.smooth_shading });
        halfedges.push(loop_ids);
    }
    let smooth = vertex_normals(&positions, &faces);
    let textured_uv = state.attributes.iter().any(|a| a.semantic == MeshAttributeSemantic::Uv) || state.halfedges.iter().any(|edge| edge.uv != [0.0; 2]);
    for (index, (face, loop_ids)) in faces.iter_mut().zip(halfedges).enumerate() {
        let flat = face_normal(&positions, face);
        for (corner, he) in face.corners.iter_mut().zip(loop_ids) {
            let vertex = corner.vertex as usize;
            let authored = attribute_sample(state, MeshAttributeSemantic::Normal, he, vertex, index).filter(|v| v.len() == 3).map(|v| [v[0], v[1], v[2]]);
            corner.normal = Some(authored.unwrap_or(if face.smooth { smooth[vertex] } else { flat }));
            if textured_uv {
                let authored = attribute_sample(state, MeshAttributeSemantic::Uv, he, vertex, index).filter(|v| v.len() == 2).map(|v| [v[0], v[1]]);
                corner.uv = Some(authored.unwrap_or(state.halfedges[he].uv));
            }
            corner.color = attribute_sample(state, MeshAttributeSemantic::Color, he, vertex, index).filter(|v| v.len() == 4).map(|v| [v[0], v[1], v[2], v[3]]);
        }
    }
    Ok(Some(SceneObject { name: object.name.clone(), transform: object.transform.clone(), positions, faces, texture: None }))
}

fn quaternion_product(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
    [
        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
    ]
}

/// 🧭️ Intrinsic XYZ Euler degrees of a rotation matrix given as three rows.
pub fn euler_degrees_from_rows(rows: [[f64; 3]; 3]) -> [f32; 3] {
    let y = rows[0][2].clamp(-1.0, 1.0).asin();
    let (x, z) = if rows[0][2].abs() < 0.999_999 {
        ((-rows[1][2]).atan2(rows[2][2]), (-rows[0][1]).atan2(rows[0][0]))
    } else {
        (rows[2][1].atan2(rows[1][1]), 0.0)
    };
    [x, y, z].map(|angle| angle.to_degrees() as f32)
}

fn euler_degrees_from_quaternion(q: [f64; 4]) -> [f32; 3] {
    let columns = [rotate(q, [1.0, 0.0, 0.0]), rotate(q, [0.0, 1.0, 0.0]), rotate(q, [0.0, 0.0, 1.0])];
    euler_degrees_from_rows(std::array::from_fn(|row| std::array::from_fn(|column| columns[column][row])))
}

fn place(object: &mut SceneObject, options: &ExportOptions) {
    if options.apply_transforms {
        bake(object);
    }
    if options.up_axis == UpAxis::Z {
        object.positions.iter_mut().for_each(|p| *p = to_view(*p));
        object.faces.iter_mut().flat_map(|face| face.corners.iter_mut()).for_each(|corner| corner.normal = corner.normal.map(to_view));
        let half = std::f64::consts::FRAC_1_SQRT_2;
        if !options.apply_transforms {
            let q = quaternion_product(view_rotation(euler_degrees_to_quaternion(object.transform.rotation)), [-half, 0.0, 0.0, half]);
            object.transform = LowpolyTransform { position: to_view(object.transform.position), rotation: euler_degrees_from_quaternion(q), scale: scale_from_view(object.transform.scale) };
        }
    }
    if options.scale != 1.0 {
        object.positions.iter_mut().for_each(|p| *p = p.map(|v| v * options.scale));
        object.transform.position = object.transform.position.map(|v| v * options.scale);
    }
    if options.triangulate {
        let faces = std::mem::take(&mut object.faces);
        object.faces = faces.iter().flat_map(|face| triangles_of(&object.positions, face).into_iter().map(|triple| Face { corners: triple.map(|i| face.corners[i]).to_vec(), smooth: face.smooth })).collect();
    }
}

/// 📤️ The chosen objects of a document, placed as `options` ask.
pub fn export_objects(snapshot: &LowpolySnapshot, options: &ExportOptions) -> Result<Vec<SceneObject>, SceneError> {
    let mut objects = Vec::new();
    for object in &snapshot.objects {
        if options.selection.as_ref().is_some_and(|ids| !ids.contains(&object.id)) {
            continue;
        }
        let Some(mut part) = scene_object(object)? else { continue };
        if !(options.scale.is_finite() && options.scale > 0.0) {
            return Err(SceneError::new(LowpolyFaultKind::MediaUnsupported, format!("scale {}", options.scale)));
        }
        place(&mut part, options);
        objects.push(part);
    }
    Ok(objects)
}
//#endregion 🔖️Export
