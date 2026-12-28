//! 🔺️ lowpoly <- gltf
//!
//! glTF 2.0, binary or self-contained JSON: every mesh node of the default scene becomes an object with the node's world transform (baked only when it shears),
//! names, normals, UVs, vertex colours and the base colour texture or factor. Triangles, strips and fans; sparse, normalized and quantized accessors. A mesh
//! using several materials becomes one object per material.
use semio_s_artifact_lowpoly_lowpoly_model::faults::LowpolyFaultKind;
use semio_s_artifact_lowpoly_lowpoly_model::axes::intrinsic_xyz_degrees;
use crate::scene::{ infer_smoothing, snapshot_from_scene, solid_texture, text_error, weld, Corner, Face, Scene, SceneError, SceneObject, Texture};
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::{LowpolySnapshot, LowpolyTransform};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::decode_accessor;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::decode_data_uri;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::{decode_glb, parse_gltf_document};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::{GltfDocument, GltfNode, GltfPrimitive, GltfSnapshot};

type Matrix = [f64; 16];
const IDENTITY: Matrix = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
const MAXIMUM_ELEMENTS: usize = 2_000_000;
const READABLE_EXTENSIONS: [&str; 2] = ["KHR_mesh_quantization", "KHR_materials_unlit"];

fn broken(detail: impl Into<String>) -> SceneError {
    SceneError::unreadable(detail)
}

fn node_matrix(node: &GltfNode) -> Result<Matrix, SceneError> {
    if let Some(matrix) = node.matrix {
        if node.translation.is_some() || node.rotation.is_some() || node.scale.is_some() {
            return Err(broken("node matrix and TRS are mutually exclusive"));
        }
        if matrix.iter().any(|value| !value.is_finite()) || [matrix[3], matrix[7], matrix[11], matrix[15]] != [0.0, 0.0, 0.0, 1.0] {
            return Err(broken("node matrix must be finite and affine"));
        }
        return Ok(matrix);
    }
    let [x, y, z, w] = node.rotation.unwrap_or([0.0, 0.0, 0.0, 1.0]);
    let scale = node.scale.unwrap_or([1.0; 3]);
    let t = node.translation.unwrap_or([0.0; 3]);
    if [x, y, z, w].iter().chain(scale.iter()).chain(t.iter()).any(|value| !value.is_finite()) || (x * x + y * y + z * z + w * w - 1.0).abs() > 1e-4 {
        return Err(broken("node TRS must be finite with a unit quaternion"));
    }
    Ok([
        (1.0 - 2.0 * (y * y + z * z)) * scale[0], 2.0 * (x * y + z * w) * scale[0], 2.0 * (x * z - y * w) * scale[0], 0.0,
        2.0 * (x * y - z * w) * scale[1], (1.0 - 2.0 * (x * x + z * z)) * scale[1], 2.0 * (y * z + x * w) * scale[1], 0.0,
        2.0 * (x * z + y * w) * scale[2], 2.0 * (y * z - x * w) * scale[2], (1.0 - 2.0 * (x * x + y * y)) * scale[2], 0.0,
        t[0], t[1], t[2], 1.0,
    ])
}

fn product(left: &Matrix, right: &Matrix) -> Matrix {
    std::array::from_fn(|index| (0..4).map(|k| left[k * 4 + index % 4] * right[(index / 4) * 4 + k]).sum())
}

/// 🧭️ The transform of a world matrix, or `None` when it shears or collapses an axis.
fn decompose(m: &Matrix) -> Option<LowpolyTransform> {
    let mut columns: [[f64; 3]; 3] = std::array::from_fn(|c| [m[c * 4], m[c * 4 + 1], m[c * 4 + 2]]);
    let mut scale = columns.map(|c| c.iter().map(|v| v * v).sum::<f64>().sqrt());
    if scale.iter().any(|s| *s < 1e-9) {
        return None;
    }
    let [a, b, c] = columns;
    if a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0]) < 0.0 {
        scale[0] = -scale[0];
    }
    for (column, s) in columns.iter_mut().zip(scale) {
        column.iter_mut().for_each(|v| *v /= s);
    }
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    if dot(columns[0], columns[1]).abs() > 1e-4 || dot(columns[0], columns[2]).abs() > 1e-4 || dot(columns[1], columns[2]).abs() > 1e-4 {
        return None;
    }
    let rows = std::array::from_fn(|row| std::array::from_fn(|column| columns[column][row]));
    Some(LowpolyTransform { position: [m[12] as f32, m[13] as f32, m[14] as f32], rotation: intrinsic_xyz_degrees(rows), scale: scale.map(|s| s as f32) })
}

fn accessor<const N: usize>(from: &GltfSnapshot, index: usize) -> Result<Vec<[f32; N]>, SceneError> {
    let declared = from.document.accessors.get(index).ok_or_else(|| broken("accessor index out of range"))?;
    if declared.count > MAXIMUM_ELEMENTS || declared.sparse.as_ref().is_some_and(|sparse| sparse.count > declared.count) {
        return Err(SceneError::new(LowpolyFaultKind::MediaTooLarge, format!("accessor of {} elements", declared.count)));
    }
    let decoded = decode_accessor(&from.document, &from.buffers, index).map_err(broken)?;
    let width = decoded.components.len().checked_div(decoded.count).unwrap_or(N);
    if width != N && !(N == 4 && width == 3) {
        return Err(broken(format!("accessor of {width} components where {N} are needed")));
    }
    Ok(decoded.components.chunks_exact(width.max(1)).map(|chunk| std::array::from_fn(|i| chunk.get(i).map_or(1.0, |v| *v as f32))).collect())
}

fn triangles(mode: u64, indices: &[u32]) -> Result<Vec<[u32; 3]>, SceneError> {
    Ok(match mode {
        4 => {
            if indices.len() % 3 != 0 {
                return Err(broken("triangle indices are incomplete"));
            }
            indices.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).collect()
        }
        5 => indices.windows(3).enumerate().map(|(i, t)| if i % 2 == 0 { [t[0], t[1], t[2]] } else { [t[1], t[0], t[2]] }).filter(|t| t[0] != t[1] && t[1] != t[2] && t[0] != t[2]).collect(),
        6 => indices.windows(2).skip(1).map(|t| [indices[0], t[0], t[1]]).collect(),
        other => return Err(SceneError::new(LowpolyFaultKind::MediaUnsupported, format!("primitive mode {other} (points or lines)"))),
    })
}

fn primitive(from: &GltfSnapshot, primitive: &GltfPrimitive, object: &mut SceneObject) -> Result<(), SceneError> {
    let attribute = |name: &str| primitive.attributes.iter().find_map(|(key, index)| (key == name).then_some(*index));
    let positions = accessor::<3>(from, attribute("POSITION").ok_or_else(|| broken("primitive without POSITION"))?)?;
    let normals = attribute("NORMAL").map(|i| accessor::<3>(from, i)).transpose()?;
    let uvs = attribute("TEXCOORD_0").map(|i| accessor::<2>(from, i)).transpose()?;
    let colors = attribute("COLOR_0").map(|i| accessor::<4>(from, i)).transpose()?;
    let count = positions.len() as u32;
    let indices: Vec<u32> = match primitive.indices {
        Some(index) => accessor::<1>(from, index)?.into_iter().map(|v| v[0] as u32).collect(),
        None => (0..count).collect(),
    };
    if indices.iter().any(|index| *index >= count) {
        return Err(broken("an index names a vertex that does not exist"));
    }
    let base = object.positions.len() as u32;
    object.positions.extend(positions);
    for triple in triangles(primitive.mode.unwrap_or(4), &indices)? {
        let corners = triple
            .iter()
            .map(|&i| {
                let i = i as usize;
                Corner { vertex: base + i as u32, uv: uvs.as_ref().and_then(|v| v.get(i)).map(|uv| [uv[0], 1.0 - uv[1]]), normal: normals.as_ref().and_then(|v| v.get(i)).copied(), color: colors.as_ref().and_then(|v| v.get(i)).copied() }
            })
            .collect();
        object.faces.push(Face { corners, smooth: false });
    }
    Ok(())
}

fn srgb(linear: f64) -> u8 {
    let v = linear.clamp(0.0, 1.0);
    let encoded = if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
    (encoded * 255.0).round() as u8
}

fn material_texture(from: &GltfSnapshot, material: usize) -> Result<Option<Texture>, SceneError> {
    let material = from.document.materials.get(material).ok_or_else(|| broken("material index out of range"))?;
    let Some(pbr) = &material.pbr_metallic_roughness else { return Ok(None) };
    let [r, g, b, a] = pbr.base_color_factor;
    let Some(info) = &pbr.base_color_texture else {
        return Ok(Some(solid_texture([srgb(r), srgb(g), srgb(b), (a.clamp(0.0, 1.0) * 255.0).round() as u8])));
    };
    let source = from.document.textures.get(info.index).and_then(|texture| texture.source).ok_or_else(|| SceneError::new(LowpolyFaultKind::MediaUnsupported, "texture without a PNG or JPEG source"))?;
    let image = from.document.images.get(source).ok_or_else(|| broken("image index out of range"))?;
    let bytes = match (&image.uri, image.buffer_view) {
        (_, Some(view)) => {
            let view = from.document.buffer_views.get(view).ok_or_else(|| broken("image bufferView out of range"))?;
            let buffer = from.buffers.get(view.buffer).ok_or_else(|| broken("image buffer out of range"))?;
            view.byte_offset.checked_add(view.byte_length).and_then(|end| buffer.get(view.byte_offset..end)).ok_or_else(|| broken("image bytes out of range"))?.to_vec()
        }
        (Some(uri), None) if uri.starts_with("data:") => decode_data_uri(uri).map_err(broken)?,
        _ => return Err(SceneError::new(LowpolyFaultKind::MediaUnsupported, "image stored outside the file")),
    };
    crate::import::deserializers::artifacts::obj::v3_0::any::decode_texture(bytes).map(Some)
}

/// 🌲️ The whole node graph must be a forest with valid references, whether or not a scene reaches a node.
fn validate_forest(document: &GltfDocument) -> Result<Vec<bool>, SceneError> {
    let mut parents = vec![false; document.nodes.len()];
    for node in &document.nodes {
        if node.mesh.is_some_and(|mesh| mesh >= document.meshes.len()) {
            return Err(broken("mesh index out of range"));
        }
        for child in &node.children {
            let parent = parents.get_mut(*child).ok_or_else(|| broken("node index out of range"))?;
            if std::mem::replace(parent, true) {
                return Err(broken("node has multiple parents or duplicate child edges"));
            }
        }
    }
    let mut stack: Vec<usize> = (0..document.nodes.len()).filter(|i| !parents[*i]).collect();
    let mut reached = 0;
    while let Some(index) = stack.pop() {
        reached += 1;
        stack.extend(&document.nodes[index].children);
    }
    if reached != document.nodes.len() {
        return Err(broken("the node graph has a cycle"));
    }
    for scene in &document.scenes {
        let mut roots = std::collections::HashSet::new();
        for root in &scene.nodes {
            let parent = parents.get(*root).ok_or_else(|| broken("scene root index out of range"))?;
            if *parent || !roots.insert(*root) {
                return Err(broken("scene root must be unique and have no parent"));
            }
        }
    }
    if document.scene.is_some_and(|index| index >= document.scenes.len()) {
        return Err(broken("default scene index out of range"));
    }
    Ok(parents)
}

/// 🌳️ Mesh instances of the default scene (else every root) with their world matrices.
fn instances(document: &GltfDocument) -> Result<Vec<(usize, Matrix)>, SceneError> {
    let parents = validate_forest(document)?;
    let scene = document.scene.or((!document.scenes.is_empty()).then_some(0));
    let roots: Vec<usize> = match scene {
        Some(index) => document.scenes[index].nodes.clone(),
        None => (0..document.nodes.len()).filter(|i| !parents[*i]).collect(),
    };
    let mut stack: Vec<(usize, Matrix)> = roots.into_iter().rev().map(|root| (root, IDENTITY)).collect();
    let mut out = Vec::new();
    while let Some((index, parent)) = stack.pop() {
        let node = &document.nodes[index];
        let world = product(&parent, &node_matrix(node)?);
        if node.mesh.is_some() {
            out.push((index, world));
        }
        stack.extend(node.children.iter().rev().map(|child| (*child, world)));
    }
    Ok(out)
}

fn scene_of(from: &GltfSnapshot) -> Result<Scene, SceneError> {
    let document = &from.document;
    if let Some(extension) = document.extensions_required.iter().find(|name| !READABLE_EXTENSIONS.contains(&name.as_str())) {
        return Err(SceneError::new(LowpolyFaultKind::MediaUnsupported, format!("required extension {extension}")));
    }
    let mut objects = Vec::new();
    let mut placed: Vec<(Option<&String>, usize, Matrix)> = instances(document)?.into_iter().filter_map(|(index, world)| document.nodes[index].mesh.map(|mesh| (document.nodes[index].name.as_ref(), mesh, world))).collect();
    if document.scenes.is_empty() {
        let referenced: std::collections::HashSet<usize> = document.nodes.iter().filter_map(|node| node.mesh).collect();
        placed.extend((0..document.meshes.len()).filter(|mesh| !referenced.contains(mesh)).map(|mesh| (None, mesh, IDENTITY)));
    }
    for (instance, (node_name, mesh_index, world)) in placed.into_iter().enumerate() {
        let mesh = &document.meshes[mesh_index];
        let name = node_name.or(mesh.name.as_ref()).cloned().unwrap_or_else(|| format!("Mesh {}", instance + 1));
        let mut materials: Vec<Option<usize>> = Vec::new();
        for primitive in &mesh.primitives {
            if !materials.contains(&primitive.material) {
                materials.push(primitive.material);
            }
        }
        for material in &materials {
            let mut object = SceneObject { name: name.clone(), ..SceneObject::default() };
            if materials.len() > 1 {
                let suffix = material.and_then(|i| document.materials.get(i)).and_then(|m| m.name.clone()).unwrap_or_default();
                object.name = format!("{name} {suffix}").trim().to_string();
            }
            for part in mesh.primitives.iter().filter(|p| p.material == *material) {
                primitive(from, part, &mut object)?;
            }
            object.texture = material.map(|i| material_texture(from, i)).transpose()?.flatten();
            weld(&mut object);
            match decompose(&world) {
                Some(transform) => {
                    infer_smoothing(&mut object);
                    object.transform = transform;
                }
                None => {
                    for p in &mut object.positions {
                        let v = p.map(f64::from);
                        *p = std::array::from_fn(|r| (world[r] * v[0] + world[4 + r] * v[1] + world[8 + r] * v[2] + world[12 + r]) as f32);
                    }
                    object.faces.iter_mut().flat_map(|face| face.corners.iter_mut()).for_each(|corner| corner.normal = None);
                }
            }
            objects.push(object);
        }
    }
    Ok(Scene { objects })
}

/// 📥️ The scene of a `.glb` or `.gltf` file.
pub fn scene(bytes: &[u8]) -> Result<Scene, SceneError> {
    let snapshot = if bytes.starts_with(b"glTF") { decode_glb(bytes) } else { parse_gltf_document(bytes) };
    scene_of(&snapshot.map_err(broken)?)
}

/// 🕳️ The parts of a glTF asset a polygon document has no place for.
pub fn skipped(bytes: &[u8]) -> Result<Vec<(String, usize)>, SceneError> {
    let snapshot = if bytes.starts_with(b"glTF") { decode_glb(bytes) } else { parse_gltf_document(bytes) }.map_err(broken)?;
    let document = &snapshot.document;
    Ok([("animations", document.animations.len()), ("skins", document.skins.len()), ("cameras", document.cameras.len())].into_iter().filter(|(_, count)| *count > 0).map(|(kind, count)| (kind.to_string(), count)).collect())
}

pub fn deserialize(from: &GltfSnapshot) -> Result<LowpolySnapshot, semio_framework_diagnostic::TextError> {
    snapshot_from_scene(scene_of(from).map_err(text_error)?).map_err(text_error)
}

pub fn deserialize_bytes(bytes: &[u8]) -> Result<LowpolySnapshot, semio_framework_diagnostic::TextError> {
    snapshot_from_scene(scene(bytes).map_err(text_error)?).map_err(text_error)
}
