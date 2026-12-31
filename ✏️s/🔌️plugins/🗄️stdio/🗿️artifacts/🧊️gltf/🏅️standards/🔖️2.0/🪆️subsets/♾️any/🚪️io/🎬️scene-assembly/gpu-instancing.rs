//! 🪴️ Decodes bounded per-node transforms defined by EXT_mesh_gpu_instancing.
use super::{MAX_INSTANCES, transform::{self, Matrix4}};
use crate::standards::v2_0::subsets::any::{
    io::{GltfReadContext, decode_accessor_with, json_index, json_member},
    schema::snapshot::{GltfAccessorType, GltfComponentType, GltfDecodedAccessor, GltfJson, GltfNode},
};

pub(super) const EXTENSION: &str = "EXT_mesh_gpu_instancing";

pub(super) enum Problem {
    Invalid,
    TooMany,
}

pub(super) struct Transforms {
    pub count: usize,
    translation: Option<GltfDecodedAccessor>,
    rotation: Option<GltfDecodedAccessor>,
    scale: Option<GltfDecodedAccessor>,
}

pub(super) fn read(reader: &GltfReadContext<'_>, buffers: &[Vec<u8>], node: &GltfNode) -> Result<Option<Transforms>, Problem> {
    let Some(extension) = json_member(node.extensions.as_ref(), EXTENSION) else { return Ok(None) };
    let document = reader.document();
    if node.mesh.and_then(|mesh| document.meshes.get(mesh)).is_none_or(|mesh| mesh.primitives.is_empty()) {
        return Err(Problem::Invalid);
    }
    let Some(GltfJson::Object(attributes)) = json_member(Some(extension), "attributes") else { return Err(Problem::Invalid) };
    let index = |value| json_index(Some(value)).filter(|index| *index < document.accessors.len()).ok_or(Problem::Invalid);
    let first = index(&attributes.first().ok_or(Problem::Invalid)?.1)?;
    let count = document.accessors[first].count;
    if count == 0 {
        return Err(Problem::Invalid);
    }
    if count > MAX_INSTANCES {
        return Err(Problem::TooMany);
    }
    let mut transforms = Transforms { count, translation: None, rotation: None, scale: None };
    for (name, value) in attributes {
        let index = index(value)?;
        let accessor = &document.accessors[index];
        if accessor.count != count {
            return Err(Problem::Invalid);
        }
        let (slot, kind) = match name.as_str() {
            "TRANSLATION" => (&mut transforms.translation, GltfAccessorType::Vec3),
            "ROTATION" => (&mut transforms.rotation, GltfAccessorType::Vec4),
            "SCALE" => (&mut transforms.scale, GltfAccessorType::Vec3),
            name if name.starts_with('_') => continue,
            _ => return Err(Problem::Invalid),
        };
        let valid_type = match accessor.component_type {
            GltfComponentType::Float => !accessor.normalized,
            GltfComponentType::Byte | GltfComponentType::Short => name == "ROTATION" && accessor.normalized,
            _ => false,
        };
        if !valid_type || accessor.kind != kind || slot.is_some() {
            return Err(Problem::Invalid);
        }
        let decoded = decode_accessor_with(reader, buffers, index).map_err(|_| Problem::Invalid)?;
        if decoded.components.len() != count * kind.components() || decoded.components.iter().any(|value| !value.is_finite()) {
            return Err(Problem::Invalid);
        }
        if name == "ROTATION" && decoded.components.chunks_exact(4).any(|quaternion| quaternion.iter().all(|value| *value == 0.0)) {
            return Err(Problem::Invalid);
        }
        *slot = Some(decoded);
    }
    Ok(Some(transforms))
}

fn at<const N: usize>(source: &Option<GltfDecodedAccessor>, index: usize, default: [f64; N]) -> [f64; N] {
    source.as_ref().map_or(default, |source| {
        std::array::from_fn(|component| source.components[index * N + component])
    })
}

impl Transforms {
    pub(super) fn matrix(&self, index: usize) -> Matrix4 {
        let translation = at(&self.translation, index, [0.0; 3]);
        let rotation = at(&self.rotation, index, [0.0, 0.0, 0.0, 1.0]);
        let length = rotation.iter().map(|value| value * value).sum::<f64>().sqrt();
        let scale = at(&self.scale, index, [1.0; 3]);
        transform::compose(translation, rotation.map(|value| value / length), scale)
    }
}
