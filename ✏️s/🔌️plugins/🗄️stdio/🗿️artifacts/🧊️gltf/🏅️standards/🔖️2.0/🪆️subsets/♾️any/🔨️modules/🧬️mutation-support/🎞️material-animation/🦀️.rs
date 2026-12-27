//! 🔒 Shared finite-value, index, permutation, and rebasing mechanics for material/animation leaves.
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::top_level::{reject, GltfTopLevelMutationRejection};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::diff::GltfDiff;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::{GltfPbrMetallicRoughness, GltfSnapshot};

/// 🎨️ The `pbrMetallicRoughness` block after `edit`. An absent block stays absent while nothing differs from the defaults;
/// `prune` also drops a block the edit leaves at the defaults, which is how an inverse restores an absent one.
pub fn pbr_block(current: &Option<GltfPbrMetallicRoughness>, prune: bool, edit: impl FnOnce(&mut GltfPbrMetallicRoughness)) -> Option<GltfPbrMetallicRoughness> {
    let mut next = current.clone().unwrap_or_default();
    edit(&mut next);
    (!(next == GltfPbrMetallicRoughness::default() && (prune || current.is_none()))).then_some(next)
}

/// 🫥️ Whether `diff` drops a `pbrMetallicRoughness` block the document spelled out with default values only.
pub fn erases_default_block(base: &GltfSnapshot, material: usize, diff: &GltfDiff) -> bool {
    base.document.materials.get(material).is_some_and(|record| record.pbr_metallic_roughness == Some(GltfPbrMetallicRoughness::default()))
        && diff.materials.as_ref().is_some_and(|materials| materials.modified.iter().any(|row| row.diff.pbr_metallic_roughness == Some(None)))
}

/// 🌓️ Refuses a factor no document can hold; a value out of the glTF range is stored as it is, so that every undo applies.
pub fn finite_factors(values: &[f64], path: &str) -> Result<(), GltfTopLevelMutationRejection> {
    values.iter().all(|value| value.is_finite()).then_some(()).ok_or_else(|| reject("gltf.mutation.invalid-value", path, "factors are finite numbers"))
}

/// 💾️ The resident bytes of `buffer`, which must be exactly as long as its descriptor declares.
pub fn resident_buffer(base: &GltfSnapshot, buffer: usize) -> Result<&[u8], GltfTopLevelMutationRejection> {
    let descriptor = base.document.buffers.get(buffer).ok_or_else(|| reject("gltf.mutation.index-out-of-range", "document/buffers", "the addressed index must exist"))?;
    let bytes = base.buffers.get(buffer).filter(|bytes| bytes.len() == descriptor.byte_length);
    bytes.map(Vec::as_slice).ok_or_else(|| reject("gltf.mutation.buffer-alignment", "buffers", "descriptor and bytes must align"))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GltfMaterialAnimationFailure {
    pub code: &'static str,
    pub path: String,
    pub detail: &'static str,
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn index<T>(items: &[T], value: usize, path: impl Into<String>) -> Result<(), GltfMaterialAnimationFailure> {
    (value < items.len()).then_some(()).ok_or(GltfMaterialAnimationFailure { code: "gltf.mutation.index-out-of-range", path: path.into(), detail: "the addressed index must exist" })
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn position(length: usize, value: usize, path: impl Into<String>) -> Result<(), GltfMaterialAnimationFailure> {
    (value <= length).then_some(()).ok_or(GltfMaterialAnimationFailure { code: "gltf.mutation.position-out-of-range", path: path.into(), detail: "the insertion position must be within the relation" })
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn finite(value: f64, path: impl Into<String>) -> Result<(), GltfMaterialAnimationFailure> {
    value.is_finite().then_some(()).ok_or(GltfMaterialAnimationFailure { code: "gltf.mutation.non-finite-value", path: path.into(), detail: "the numeric value must be finite" })
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn permutation(order: &[usize], length: usize, path: impl Into<String>) -> Result<(), GltfMaterialAnimationFailure> {
    let path = path.into();
    if order.len() != length {
        return Err(GltfMaterialAnimationFailure { code: "gltf.mutation.invalid-permutation", path, detail: "the order must cover every current member exactly once" });
    }
    let mut seen = vec![false; length];
    for &value in order {
        if value >= length || std::mem::replace(&mut seen[value], true) {
            return Err(GltfMaterialAnimationFailure { code: "gltf.mutation.invalid-permutation", path, detail: "the order must cover every current member exactly once" });
        }
    }
    Ok(())
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn rebase_move(reference: usize, from: usize, to: usize) -> usize {
    if reference == from {
        to
    } else if from < to && (from < reference && reference <= to) {
        reference - 1
    } else if to < from && (to <= reference && reference < from) {
        reference + 1
    } else {
        reference
    }
}
