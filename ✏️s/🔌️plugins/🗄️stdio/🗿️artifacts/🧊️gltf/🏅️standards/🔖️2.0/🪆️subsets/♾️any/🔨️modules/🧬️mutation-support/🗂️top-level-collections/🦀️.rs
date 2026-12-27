//! 🔒 Read-only typed-reference scan and sparse row mechanics private to the top-level collection leaves. Nothing here writes
//! into a snapshot: every function reads `base` and answers the sparse rows the owning leaf declares.
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::diff::*;
use protocol::list_delta::{ByKeyed, KeyOf, Keyed};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot;
pub use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::top_level::{reject, GltfTopLevelMutationRejection};

/// 🧭️ The 13 top-level glTF collections other entities address by index.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GltfTopLevelFamily {
    Scenes,
    Nodes,
    Meshes,
    Accessors,
    BufferViews,
    Buffers,
    Materials,
    Textures,
    Images,
    Samplers,
    Skins,
    Animations,
    Cameras,
}

//#region 🔖️PositionalMoves
/// 📋️ The moves that rebuild a keyed list as `order` (`order[new] = old`): only entries that change position are named, each by key
/// with its base and its after position.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn moves_to_order<R: Keyed>(items: &[R], order: &[usize]) -> Vec<(R::Key, usize, usize)> {
    moves_to_order_by::<ByKeyed, R>(items, order)
}
/// 📋️ [`moves_to_order`] for rows keyed by a local [`KeyOf`] marker.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn moves_to_order_by<K: KeyOf<R>, R>(items: &[R], order: &[usize]) -> Vec<(K::Key, usize, usize)> {
    order.iter().enumerate().filter(|(new, old)| new != *old).map(|(new, old)| (K::key_of(&items[*old]), *old, new)).collect()
}
/// 📋️ The moves that rebuild a keyed list in the order `order` names by key; an unnamed key keeps the entry where it is.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn moves_to_keys<R: Keyed>(items: &[R], order: &[R::Key]) -> Vec<(R::Key, usize, usize)> {
    let positions: Vec<usize> = order.iter().map(|wanted| items.iter().position(|item| item.key() == *wanted).unwrap_or(0)).collect();
    moves_to_order(items, &positions)
}
/// 📋️ Where each entry of a list of `len` entries sits once the entry at `from` moves to `to` (`result[new] = old`).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn order_after_move(len: usize, from: usize, to: usize) -> Vec<usize> {
    let rest: Vec<usize> = (0..len).filter(|index| *index != from).collect();
    rest.iter().take(to).copied().chain(std::iter::once(from)).chain(rest.iter().skip(to).copied()).collect()
}
/// 📋️ The target with `pair` appended.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn target_with_pair(target: &GltfMorphTarget, pair: (String, usize)) -> GltfMorphTarget {
    GltfMorphTarget(target.0.iter().cloned().chain(std::iter::once(pair)).collect())
}
/// 📋️ The target without the pair at `index`.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn target_without_pair(target: &GltfMorphTarget, index: usize) -> GltfMorphTarget {
    GltfMorphTarget(target.0.iter().enumerate().filter(|(at, _)| *at != index).map(|(_, pair)| pair.clone()).collect())
}
/// 📋️ The target whose pairs follow `order` (`order[new] = old`).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn target_in_order(target: &GltfMorphTarget, order: &[usize]) -> GltfMorphTarget {
    GltfMorphTarget(order.iter().map(|old| target.0[*old].clone()).collect())
}
/// 📋️ `targets` with the one at `index` replaced by `next`.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn targets_with(targets: &[GltfMorphTarget], index: usize, next: GltfMorphTarget) -> Vec<GltfMorphTarget> {
    let mut targets = targets.to_vec();
    targets[index] = next;
    targets
}
/// 📋️ The delta that replaces the target at `index` by `next`: its removal and the insertion of the new value at the same position.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn target_replacement(targets: &[GltfMorphTarget], index: usize, next: GltfMorphTarget) -> GltfTargetsDelta {
    GltfTargetsDelta::rows(vec![(GltfMorphTargetKeys::key_of(&targets[index]), index)], vec![(index, next)], Vec::new())
}
//#endregion 🔖️PositionalMoves//#endregion 🔖️PositionalRows

//#region 🔖️RowBuilders
/// 🩹 `diff` unless it names nothing.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn changed<D: Default + PartialEq>(diff: D) -> Option<D> {
    (diff != D::default()).then_some(diff)
}
/// 🩹 One modified primitive row of `mesh`, or nothing when the row names no field.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn primitive_patch(mesh: usize, primitive: usize, diff: GltfPrimitiveDiff) -> Option<GltfMeshesDiff> {
    patch(mesh, GltfMeshDiff { primitives: patch(primitive, diff), ..Default::default() })
}
/// 🩹 Keyed rows of the primitive collection of `mesh`, or nothing when they name no change.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn primitives_rows(mesh: usize, rows: GltfPrimitivesDiff) -> Option<GltfMeshesDiff> {
    patch(mesh, GltfMeshDiff { primitives: (!rows.is_empty()).then_some(rows), ..Default::default() })
}
/// 🩹 One modified row at base `index`, or nothing when the row names no field.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn patch<T, D: Default + PartialEq>(index: usize, diff: D) -> Option<GltfCollectionDiff<T, D>> {
    changed(diff).map(|diff| GltfCollectionDiff { removed: Vec::new(), modified: vec![GltfModified { index, diff }], added: Vec::new(), amended: Vec::new() })
}
/// ♻️ The row at base `index` replaced as a whole by `item`: a list that holds the same row twice cannot be written as rows named by their own value.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn replacement<T, D>(index: usize, item: T) -> Option<GltfCollectionDiff<T, D>> {
    Some(GltfCollectionDiff { removed: vec![index], modified: Vec::new(), added: vec![GltfAdded { index, item }], amended: Vec::new() })
}
/// ♊️ Whether a row occurs more than once.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn repeats<R: PartialEq>(rows: &[R]) -> bool {
    rows.iter().enumerate().any(|(at, row)| rows[..at].contains(row))
}
/// 🧬️ The morph targets of a primitive become `next`: `rows` while every target differs, the whole primitive once two are equal.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn targets_diff(base: &GltfSnapshot, mesh: usize, primitive: usize, next: Vec<GltfMorphTarget>, rows: GltfTargetsDelta) -> GltfDiff {
    let meshes = if repeats(&next) {
        let item = GltfPrimitive { targets: next, ..base.document.meshes[mesh].primitives[primitive].clone() };
        patch(mesh, GltfMeshDiff { primitives: replacement(primitive, item), ..Default::default() })
    } else {
        primitive_patch(mesh, primitive, GltfPrimitiveDiff { targets: Some(rows), ..Default::default() })
    };
    GltfDiff { meshes, ..Default::default() }
}
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn row<T, D: Default>(slot: &mut Option<GltfCollectionDiff<T, D>>, index: usize) -> &mut D {
    let collection = slot.get_or_insert_with(GltfCollectionDiff::default);
    let at = collection.modified.iter().position(|entry| entry.index == index).unwrap_or_else(|| {
        collection.modified.push(GltfModified { index, diff: D::default() });
        collection.modified.len() - 1
    });
    &mut collection.modified[at].diff
}
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn primitive_row(diff: &mut GltfDiff, mesh: usize, primitive: usize) -> &mut GltfPrimitiveDiff {
    let mesh_row = row(&mut diff.meshes, mesh);
    row(&mut mesh_row.primitives, primitive)
}
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn sorted<T, D>(slot: &mut Option<GltfCollectionDiff<T, D>>) {
    if let Some(collection) = slot {
        collection.modified.sort_by_key(|entry| entry.index);
    }
}
//#endregion 🔖️RowBuilders

//#region 🔖️IndexRemaps
/// 🔢️ Where a reference lands after a collection insert at `position`.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn after_insert(position: usize) -> impl FnMut(usize) -> Option<usize> {
    move |value| Some(if value >= position { value + 1 } else { value })
}
/// 🔢️ Where a reference lands after the entry at `index` is deleted; a reference to it is dropped.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn after_delete(index: usize) -> impl FnMut(usize) -> Option<usize> {
    move |value| (value != index).then_some(if value > index { value - 1 } else { value })
}
/// 🔢️ Where a reference lands after the entry at `from` moves to `to`.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn after_move(from: usize, to: usize) -> impl FnMut(usize) -> Option<usize> {
    move |value| Some(moved_index(value, from, to))
}
/// 🔢️ The index `value` takes when the entry at `from` moves to `to`.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn moved_index(value: usize, from: usize, to: usize) -> usize {
    if value == from {
        to
    } else if from < to && value > from && value <= to {
        value - 1
    } else if to < from && value >= to && value < from {
        value + 1
    } else {
        value
    }
}
/// 🔢️ Where a reference lands after the collection is rebuilt as `order` (`order[new] = old`).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn after_reorder(order: &[usize]) -> impl FnMut(usize) -> Option<usize> + '_ {
    move |value| Some(order.iter().position(|candidate| *candidate == value).unwrap_or(value))
}
/// 🔁️ The permutation that undoes `order`.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn inverse_order(order: &[usize]) -> Vec<usize> {
    let mut inverse = vec![0; order.len()];
    for (new, old) in order.iter().enumerate() {
        inverse[*old] = new;
    }
    inverse
}
//#endregion 🔖️IndexRemaps

//#region 🔖️ReferenceScan
type Remap<'a> = &'a mut dyn FnMut(usize) -> Option<usize>;
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn optional(value: Option<usize>, remap: Remap<'_>) -> Option<usize> {
    value.and_then(|index| remap(index))
}
/// 🧵️ The rows that rewrite every entry of a keyed list through `rewrite`: an entry it drops leaves, one it changes is removed at its base
/// position and reinserted at its after position, one it keeps stays.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn rewritten<R: Keyed + Clone + PartialEq>(rows: &[R], rewrite: impl FnMut(&R) -> Option<R>) -> (Vec<(R::Key, usize)>, Vec<(usize, R)>) {
    rewritten_by::<ByKeyed, R>(rows, rewrite)
}
/// 🧵️ [`rewritten`] for rows keyed by a local [`KeyOf`] marker.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn rewritten_by<K: KeyOf<R>, R: Clone + PartialEq>(rows: &[R], mut rewrite: impl FnMut(&R) -> Option<R>) -> (Vec<(K::Key, usize)>, Vec<(usize, R)>) {
    let (mut removed, mut inserted, mut after) = (Vec::new(), Vec::new(), 0);
    for (at, row) in rows.iter().enumerate() {
        match rewrite(row) {
            None => removed.push((K::key_of(row), at)),
            Some(next) => {
                if &next != row {
                    removed.push((K::key_of(row), at));
                    inserted.push((after, next));
                }
                after += 1;
            }
        }
    }
    (removed, inserted)
}
/// 🧵️ The delta that rebinds each reference of a list through the remap.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn refs_through(values: &[usize], remap: Remap<'_>) -> Option<GltfRefsDelta> {
    let (removed, inserted) = rewritten(&refs(values), |reference| remap(reference.0).map(GltfRef));
    (!removed.is_empty() || !inserted.is_empty()).then(|| GltfRefsDelta::rows(removed, inserted, Vec::new()))
}
/// 🧵️ The delta that rebinds each attribute accessor of a primitive or morph target through the remap.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn attributes_through(values: &[(String, usize)], remap: Remap<'_>) -> Option<GltfAttributesDelta> {
    let (removed, inserted) = rewritten(&attribute_rows(values), |attribute| remap(attribute.accessor).map(|accessor| GltfAttribute { semantic: attribute.semantic.clone(), accessor }));
    (!removed.is_empty() || !inserted.is_empty()).then(|| GltfAttributesDelta::rows(removed, inserted, Vec::new()))
}

/// 🧵️ The texture reference rebound through the remap; dropped when its texture is dropped.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn texture_info(info: &Option<GltfTextureInfo>, remap: Remap<'_>) -> Option<GltfTextureInfo> {
    info.as_ref().and_then(|info| remap(info.index).map(|index| GltfTextureInfo { index, ..info.clone() }))
}

/// 🧵️ Every texture index an `extensions` value binds: the `index` of each object under a key ending in `Texture`.
/// https://github.com/KhronosGroup/glTF/tree/main/extensions/2.0/Khronos
pub fn texture_references(extensions: &GltfJson) -> Vec<usize> {
    let mut found = Vec::new();
    remap_texture_references(extensions, &mut |index| {
        found.push(index);
        Some(index)
    });
    found
}

/// 🧵️ `extensions` with every texture index rebound through `remap`; an index `remap` answers `None` for is kept.
pub fn remap_texture_references(extensions: &GltfJson, remap: &mut dyn FnMut(usize) -> Option<usize>) -> GltfJson {
    fn walk(value: &GltfJson, texture: bool, remap: &mut dyn FnMut(usize) -> Option<usize>) -> GltfJson {
        match value {
            GltfJson::Object(members) => GltfJson::Object(members.iter().map(|(key, member)| match member {
                GltfJson::Number(index) if texture && key == "index" && *index >= 0.0 && index.fract() == 0.0 => (key.clone(), GltfJson::Number(remap(*index as usize).map_or(*index, |mapped| mapped as f64))),
                _ => (key.clone(), walk(member, key.ends_with("Texture"), remap)),
            }).collect()),
            GltfJson::Array(items) => GltfJson::Array(items.iter().map(|item| walk(item, false, remap)).collect()),
            other => other.clone(),
        }
    }
    walk(extensions, false, remap)
}

/// 🧩️ A record kind whose `extensions` hold indices into another top-level collection.
#[derive(Clone, Copy)]
enum ExtensionSite {
    Node,
    Primitive,
    Texture,
    BufferView,
}

/// 🧩️ Where `extensions` hold indices into `family`: the record kind and the member path, `*` standing for every member or item.
/// Material texture references are found by [`texture_references`].
/// https://github.com/KhronosGroup/glTF/tree/main/extensions
fn extension_paths(family: GltfTopLevelFamily) -> &'static [(ExtensionSite, &'static [&'static str])] {
    use ExtensionSite::{BufferView, Node, Primitive, Texture};
    match family {
        GltfTopLevelFamily::Nodes => &[(Node, &["MSFT_lod", "ids"])],
        GltfTopLevelFamily::Accessors => &[(Node, &["EXT_mesh_gpu_instancing", "attributes", "*"])],
        GltfTopLevelFamily::BufferViews => &[(Primitive, &["KHR_draco_mesh_compression", "bufferView"])],
        GltfTopLevelFamily::Buffers => &[(BufferView, &["EXT_meshopt_compression", "buffer"]), (BufferView, &["KHR_meshopt_compression", "buffer"])],
        GltfTopLevelFamily::Materials => &[(Primitive, &["KHR_materials_variants", "mappings", "*", "material"])],
        GltfTopLevelFamily::Images => &[(Texture, &["EXT_texture_webp", "source"]), (Texture, &["EXT_texture_avif", "source"]), (Texture, &["KHR_texture_basisu", "source"]), (Texture, &["MSFT_texture_dds", "source"])],
        _ => &[],
    }
}

fn pointer_segment(family: GltfTopLevelFamily) -> &'static str {
    match family {
        GltfTopLevelFamily::Scenes => "/scenes/",
        GltfTopLevelFamily::Nodes => "/nodes/",
        GltfTopLevelFamily::Meshes => "/meshes/",
        GltfTopLevelFamily::Accessors => "/accessors/",
        GltfTopLevelFamily::BufferViews => "/bufferViews/",
        GltfTopLevelFamily::Buffers => "/buffers/",
        GltfTopLevelFamily::Materials => "/materials/",
        GltfTopLevelFamily::Textures => "/textures/",
        GltfTopLevelFamily::Images => "/images/",
        GltfTopLevelFamily::Samplers => "/samplers/",
        GltfTopLevelFamily::Skins => "/skins/",
        GltfTopLevelFamily::Animations => "/animations/",
        GltfTopLevelFamily::Cameras => "/cameras/",
    }
}

/// 🔢️ `value` with every index found at `path` rebound through `remap`; an index `remap` answers `None` for is kept.
pub fn remap_path(value: &GltfJson, path: &[&str], remap: &mut dyn FnMut(usize) -> Option<usize>) -> GltfJson {
    let Some((step, rest)) = path.split_first() else {
        return match value {
            GltfJson::Number(index) if *index >= 0.0 && index.fract() == 0.0 => GltfJson::Number(remap(*index as usize).map_or(*index, |mapped| mapped as f64)),
            GltfJson::Array(items) => GltfJson::Array(items.iter().map(|item| remap_path(item, path, remap)).collect()),
            other => other.clone(),
        };
    };
    match value {
        GltfJson::Object(members) => GltfJson::Object(members.iter().map(|(key, member)| (key.clone(), if *step == "*" || *step == key.as_str() { remap_path(member, rest, remap) } else { member.clone() })).collect()),
        GltfJson::Array(items) if *step == "*" => GltfJson::Array(items.iter().map(|item| remap_path(item, rest, remap)).collect()),
        other => other.clone(),
    }
}

fn animation_pointer(channel: &GltfAnimationChannel) -> Option<&str> {
    let GltfJson::Object(members) = channel.target.extensions.as_ref()? else { return None };
    let GltfJson::Object(pointer) = &members.iter().find(|(key, _)| key == "KHR_animation_pointer")?.1 else { return None };
    match &pointer.iter().find(|(key, _)| key == "pointer")?.1 {
        GltfJson::String(pointer) => Some(pointer),
        _ => None,
    }
}

/// 📌️ The index of `family` an animation pointer addresses, and the text behind it.
/// https://github.com/KhronosGroup/glTF/tree/main/extensions/2.0/Khronos/KHR_animation_pointer
fn pointed(channel: &GltfAnimationChannel, family: GltfTopLevelFamily) -> Option<(usize, &str)> {
    let rest = animation_pointer(channel)?.strip_prefix(pointer_segment(family))?;
    let end = rest.find('/').unwrap_or(rest.len());
    Some((rest[..end].parse().ok()?, &rest[end..]))
}

/// 🔎️ Every index of `family` that an animation pointer addresses.
pub fn pointer_references(document: &GltfDocument, family: GltfTopLevelFamily) -> Vec<usize> {
    document.animations.iter().flat_map(|animation| &animation.channels).filter_map(|channel| pointed(channel, family).map(|(index, _)| index)).collect()
}

/// 🔎️ Every index of `family` that `extensions` or an animation pointer hold.
pub fn extension_references(document: &GltfDocument, family: GltfTopLevelFamily) -> Vec<usize> {
    let mut found = pointer_references(document, family);
    for (site, path) in extension_paths(family) {
        let mut visit = |extensions: &Option<GltfJson>| {
            if let Some(value) = extensions {
                remap_path(value, path, &mut |index| {
                    found.push(index);
                    None
                });
            }
        };
        match site {
            ExtensionSite::Node => document.nodes.iter().for_each(|node| visit(&node.extensions)),
            ExtensionSite::Primitive => document.meshes.iter().flat_map(|mesh| &mesh.primitives).for_each(|primitive| visit(&primitive.extensions)),
            ExtensionSite::Texture => document.textures.iter().for_each(|texture| visit(&texture.extensions)),
            ExtensionSite::BufferView => document.buffer_views.iter().for_each(|view| visit(&view.extensions)),
        }
    }
    found
}

/// 🎞️ `channel` with its node target and pointer rebound through `remap`.
fn rewired_channel(channel: &GltfAnimationChannel, family: GltfTopLevelFamily, remap: Remap<'_>) -> GltfAnimationChannel {
    let mut next = channel.clone();
    if family == GltfTopLevelFamily::Nodes {
        next.target.node = optional(channel.target.node, remap);
    }
    if let Some((at, rest)) = pointed(channel, family) {
        let pointer = format!("{}{}{rest}", pointer_segment(family), remap(at).unwrap_or(at));
        next.target.extensions = channel.target.extensions.as_ref().map(|extensions| set_pointer(extensions, &pointer));
    }
    next
}

/// 🎞️ Rebinds the node target and the pointer of every animation channel.
fn rewire_channels(document: &GltfDocument, family: GltfTopLevelFamily, remap: Remap<'_>, diff: &mut GltfDiff) {
    for (index, animation) in document.animations.iter().enumerate() {
        let (removed, inserted) = rewritten_by::<GltfAnimationChannelKeys, _>(&animation.channels, |channel| Some(rewired_channel(channel, family, remap)));
        if !removed.is_empty() || !inserted.is_empty() {
            row(&mut diff.animations, index).channels = Some(GltfChannelsDelta::rows(removed, inserted, Vec::new()));
        }
    }
}

fn set_pointer(extensions: &GltfJson, pointer: &str) -> GltfJson {
    let replace = |value: &GltfJson, key: &str, next: &dyn Fn(&GltfJson) -> GltfJson| match value {
        GltfJson::Object(members) => GltfJson::Object(members.iter().map(|(name, member)| (name.clone(), if name == key { next(member) } else { member.clone() })).collect()),
        other => other.clone(),
    };
    replace(extensions, "KHR_animation_pointer", &|extension| replace(extension, "pointer", &|_| GltfJson::String(pointer.to_string())))
}

/// 🧩️ Rebinds the indices into `family` that `extensions` hold.
fn rewire_extensions(document: &GltfDocument, family: GltfTopLevelFamily, remap: Remap<'_>, diff: &mut GltfDiff) {
    let paths = extension_paths(family);
    let mut rebound = |site: ExtensionSite, extensions: &Option<GltfJson>| -> Option<Option<GltfJson>> {
        let current = extensions.as_ref()?;
        let next = paths.iter().filter(|(at, _)| *at as u8 == site as u8).fold(current.clone(), |value, (_, path)| remap_path(&value, path, remap));
        (next != *current).then_some(Some(next))
    };
    for (index, node) in document.nodes.iter().enumerate() {
        if let Some(next) = rebound(ExtensionSite::Node, &node.extensions) {
            row(&mut diff.nodes, index).extensions = Some(next);
        }
    }
    for (mesh, record) in document.meshes.iter().enumerate() {
        for (position, primitive) in record.primitives.iter().enumerate() {
            if let Some(next) = rebound(ExtensionSite::Primitive, &primitive.extensions) {
                primitive_row(diff, mesh, position).extensions = Some(next);
            }
        }
    }
    for (index, texture) in document.textures.iter().enumerate() {
        if let Some(next) = rebound(ExtensionSite::Texture, &texture.extensions) {
            row(&mut diff.textures, index).extensions = Some(next);
        }
    }
    for (index, view) in document.buffer_views.iter().enumerate() {
        if let Some(next) = rebound(ExtensionSite::BufferView, &view.extensions) {
            row(&mut diff.buffer_views, index).extensions = Some(next);
        }
    }
}

/// 🌳️ The node at `index` with its children and levels of detail rebound through `remap`, a remap of the node collection.
pub fn rewired_node(base: &GltfSnapshot, index: usize, remap: Remap<'_>) -> GltfNode {
    let node = &base.document.nodes[index];
    let extensions = node.extensions.as_ref().map(|value| extension_paths(GltfTopLevelFamily::Nodes).iter().fold(value.clone(), |value, (_, path)| remap_path(&value, path, remap)));
    GltfNode { children: node.children.iter().filter_map(|child| remap(*child)).collect(), extensions, ..node.clone() }
}

fn references_through(values: &[usize], remap: Remap<'_>) -> Vec<usize> {
    values.iter().filter_map(|value| remap(*value)).collect()
}

/// ♻️ Exchanges any row for the entry at base position `at` with `item` at its after position.
fn exchange<T, D>(slot: &mut Option<GltfCollectionDiff<T, D>>, at: usize, after: usize, item: T) {
    let collection = slot.get_or_insert_with(GltfCollectionDiff::default);
    collection.modified.retain(|entry| entry.index != at);
    collection.removed.push(at);
    collection.added.push(GltfAdded { index: after, item });
}

/// ♊️ A list whose rows are named by their own value cannot take keyed rows once two of its entries are equal, whether they
/// were so before or become so through `remap`: every changed list of that kind replaces the record that holds it.
fn fold_repeats(base: &GltfSnapshot, family: GltfTopLevelFamily, remap: Remap<'_>, diff: &mut GltfDiff) {
    let document = &base.document;
    if family == GltfTopLevelFamily::Nodes {
        for (index, scene) in document.scenes.iter().enumerate() {
            let nodes = references_through(&scene.nodes, remap);
            if nodes != scene.nodes && repeats(&nodes) {
                exchange(&mut diff.scenes, index, index, GltfScene { nodes, ..scene.clone() });
            }
        }
        for (index, node) in document.nodes.iter().enumerate() {
            let children = references_through(&node.children, remap);
            if children != node.children && repeats(&children) {
                if let Some(after) = remap(index) {
                    exchange(&mut diff.nodes, index, after, rewired_node(base, index, remap));
                }
            }
        }
        for (index, skin) in document.skins.iter().enumerate() {
            let joints = references_through(&skin.joints, remap);
            if joints != skin.joints && repeats(&joints) {
                let skeleton = optional(skin.skeleton, remap);
                exchange(&mut diff.skins, index, index, GltfSkin { joints, skeleton, ..skin.clone() });
            }
        }
    }
    if family == GltfTopLevelFamily::Accessors {
        for (mesh, record) in document.meshes.iter().enumerate() {
            for (position, primitive) in record.primitives.iter().enumerate() {
                let targets: Vec<GltfMorphTarget> = primitive.targets.iter().map(|target| GltfMorphTarget(target.0.iter().filter_map(|(semantic, accessor)| remap(*accessor).map(|mapped| (semantic.clone(), mapped))).collect())).collect();
                if targets != primitive.targets && repeats(&targets) {
                    let attributes = primitive.attributes.iter().filter_map(|(semantic, accessor)| remap(*accessor).map(|mapped| (semantic.clone(), mapped))).collect();
                    let indices = optional(primitive.indices, remap);
                    let mesh_row = row(&mut diff.meshes, mesh);
                    exchange(&mut mesh_row.primitives, position, position, GltfPrimitive { attributes, indices, targets, ..primitive.clone() });
                }
            }
        }
    }
    if family == GltfTopLevelFamily::Animations {
        return;
    }
    for (index, animation) in document.animations.iter().enumerate() {
        let channels: Vec<GltfAnimationChannel> = animation.channels.iter().map(|channel| rewired_channel(channel, family, remap)).collect();
        let mut samplers = animation.samplers.clone();
        if family == GltfTopLevelFamily::Accessors {
            for sampler in &mut samplers {
                sampler.input = remap(sampler.input).unwrap_or(sampler.input);
                sampler.output = remap(sampler.output).unwrap_or(sampler.output);
            }
        }
        if (channels != animation.channels && repeats(&channels)) || (samplers != animation.samplers && repeats(&samplers)) {
            exchange(&mut diff.animations, index, index, GltfAnimation { channels, samplers, ..animation.clone() });
        }
    }
}

/// 🧵️ The sparse rows that rebind every typed reference to `family` through `remap`: a referrer is named only when one of its
/// references lands elsewhere (or is dropped, when `remap` answers `None`). Entries of `family` itself that refer to `family`
/// (node children) are named like any other referrer; the owning leaf folds or drops them.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn rewire(base: &GltfSnapshot, family: GltfTopLevelFamily, remap: Remap<'_>) -> GltfDiff {
    let document = &base.document;
    let mut diff = GltfDiff::default();
    match family {
        GltfTopLevelFamily::Scenes => {
            let scene = optional(document.scene, remap);
            if scene != document.scene {
                diff.scene = Some(scene);
            }
        }
        GltfTopLevelFamily::Nodes => {
            for (index, scene) in document.scenes.iter().enumerate() {
                if let Some(rows) = refs_through(&scene.nodes, remap) {
                    row(&mut diff.scenes, index).nodes = Some(rows);
                }
            }
            for (index, node) in document.nodes.iter().enumerate() {
                if let Some(rows) = refs_through(&node.children, remap) {
                    row(&mut diff.nodes, index).children = Some(rows);
                }
            }
            for (index, skin) in document.skins.iter().enumerate() {
                let skeleton = optional(skin.skeleton, remap);
                if skeleton != skin.skeleton {
                    row(&mut diff.skins, index).skeleton = Some(skeleton);
                }
                if let Some(rows) = refs_through(&skin.joints, remap) {
                    row(&mut diff.skins, index).joints = Some(rows);
                }
            }
        }
        GltfTopLevelFamily::Meshes => {
            for (index, node) in document.nodes.iter().enumerate() {
                let mesh = optional(node.mesh, remap);
                if mesh != node.mesh {
                    row(&mut diff.nodes, index).mesh = Some(mesh);
                }
            }
        }
        GltfTopLevelFamily::Accessors => {
            for (index, mesh) in document.meshes.iter().enumerate() {
                for (position, primitive) in mesh.primitives.iter().enumerate() {
                    if let Some(rows) = attributes_through(&primitive.attributes, remap) {
                        primitive_row(&mut diff, index, position).attributes = Some(rows);
                    }
                    let indices = optional(primitive.indices, remap);
                    if indices != primitive.indices {
                        primitive_row(&mut diff, index, position).indices = Some(indices);
                    }
                    let (removed, inserted) = rewritten_by::<GltfMorphTargetKeys, _>(&primitive.targets, |target| Some(GltfMorphTarget(target.0.iter().filter_map(|(semantic, accessor)| remap(*accessor).map(|mapped| (semantic.clone(), mapped))).collect())));
                    if !removed.is_empty() || !inserted.is_empty() {
                        primitive_row(&mut diff, index, position).targets = Some(GltfTargetsDelta::rows(removed, inserted, Vec::new()));
                    }
                }
            }
            for (index, skin) in document.skins.iter().enumerate() {
                let inverse_bind_matrices = optional(skin.inverse_bind_matrices, remap);
                if inverse_bind_matrices != skin.inverse_bind_matrices {
                    row(&mut diff.skins, index).inverse_bind_matrices = Some(inverse_bind_matrices);
                }
            }
            for (index, animation) in document.animations.iter().enumerate() {
                let (removed, inserted) = rewritten_by::<GltfAnimationSamplerKeys, _>(&animation.samplers, |sampler| Some(GltfAnimationSampler { input: remap(sampler.input).unwrap_or(sampler.input), output: remap(sampler.output).unwrap_or(sampler.output), ..sampler.clone() }));
                if !removed.is_empty() || !inserted.is_empty() {
                    row(&mut diff.animations, index).samplers = Some(GltfAnimationSamplersDelta::rows(removed, inserted, Vec::new()));
                }
            }
        }
        GltfTopLevelFamily::BufferViews => {
            for (index, accessor) in document.accessors.iter().enumerate() {
                let buffer_view = optional(accessor.buffer_view, remap);
                if buffer_view != accessor.buffer_view {
                    row(&mut diff.accessors, index).buffer_view = Some(buffer_view);
                }
                if let Some(sparse) = &accessor.sparse {
                    let next = GltfSparseAccessor {
                        indices: GltfSparseIndices { buffer_view: remap(sparse.indices.buffer_view).unwrap_or(sparse.indices.buffer_view), ..sparse.indices.clone() },
                        values: GltfSparseValues { buffer_view: remap(sparse.values.buffer_view).unwrap_or(sparse.values.buffer_view), ..sparse.values.clone() },
                        ..sparse.clone()
                    };
                    if &next != sparse {
                        row(&mut diff.accessors, index).sparse = Some(Some(next));
                    }
                }
            }
            for (index, image) in document.images.iter().enumerate() {
                let buffer_view = optional(image.buffer_view, remap);
                if buffer_view != image.buffer_view {
                    row(&mut diff.images, index).buffer_view = Some(buffer_view);
                }
            }
        }
        GltfTopLevelFamily::Buffers => {
            for (index, view) in document.buffer_views.iter().enumerate() {
                let buffer = remap(view.buffer).unwrap_or(view.buffer);
                if buffer != view.buffer {
                    row(&mut diff.buffer_views, index).buffer = Some(buffer);
                }
            }
        }
        GltfTopLevelFamily::Materials => {
            for (index, mesh) in document.meshes.iter().enumerate() {
                for (position, primitive) in mesh.primitives.iter().enumerate() {
                    let material = optional(primitive.material, remap);
                    if material != primitive.material {
                        primitive_row(&mut diff, index, position).material = Some(material);
                    }
                }
            }
        }
        GltfTopLevelFamily::Textures => {
            for (index, material) in document.materials.iter().enumerate() {
                let pbr = material.pbr_metallic_roughness.as_ref().map(|pbr| GltfPbrMetallicRoughness { base_color_texture: texture_info(&pbr.base_color_texture, remap), metallic_roughness_texture: texture_info(&pbr.metallic_roughness_texture, remap), ..pbr.clone() });
                let normal = material.normal_texture.as_ref().and_then(|info| remap(info.index).map(|mapped| GltfNormalTextureInfo { index: mapped, ..info.clone() }));
                let occlusion = material.occlusion_texture.as_ref().and_then(|info| remap(info.index).map(|mapped| GltfOcclusionTextureInfo { index: mapped, ..info.clone() }));
                let emissive = texture_info(&material.emissive_texture, remap);
                if pbr != material.pbr_metallic_roughness {
                    row(&mut diff.materials, index).pbr_metallic_roughness = Some(pbr);
                }
                if normal != material.normal_texture {
                    row(&mut diff.materials, index).normal_texture = Some(normal);
                }
                if occlusion != material.occlusion_texture {
                    row(&mut diff.materials, index).occlusion_texture = Some(occlusion);
                }
                if emissive != material.emissive_texture {
                    row(&mut diff.materials, index).emissive_texture = Some(emissive);
                }
                let extensions = material.extensions.as_ref().map(|value| remap_texture_references(value, remap));
                if extensions != material.extensions {
                    row(&mut diff.materials, index).extensions = Some(extensions);
                }
            }
        }
        GltfTopLevelFamily::Images => {
            for (index, texture) in document.textures.iter().enumerate() {
                let source = optional(texture.source, remap);
                if source != texture.source {
                    row(&mut diff.textures, index).source = Some(source);
                }
            }
        }
        GltfTopLevelFamily::Samplers => {
            for (index, texture) in document.textures.iter().enumerate() {
                let sampler = optional(texture.sampler, remap);
                if sampler != texture.sampler {
                    row(&mut diff.textures, index).sampler = Some(sampler);
                }
            }
        }
        GltfTopLevelFamily::Skins => {
            for (index, node) in document.nodes.iter().enumerate() {
                let skin = optional(node.skin, remap);
                if skin != node.skin {
                    row(&mut diff.nodes, index).skin = Some(skin);
                }
            }
        }
        GltfTopLevelFamily::Animations => {}
        GltfTopLevelFamily::Cameras => {
            for (index, node) in document.nodes.iter().enumerate() {
                let camera = optional(node.camera, remap);
                if camera != node.camera {
                    row(&mut diff.nodes, index).camera = Some(camera);
                }
            }
        }
    }
    rewire_channels(document, family, remap, &mut diff);
    rewire_extensions(document, family, remap, &mut diff);
    fold_repeats(base, family, remap, &mut diff);
    if let Some(meshes) = &mut diff.meshes {
        for entry in &mut meshes.modified {
            sorted(&mut entry.diff.primitives);
        }
    }
    sorted(&mut diff.scenes);
    sorted(&mut diff.nodes);
    sorted(&mut diff.meshes);
    sorted(&mut diff.accessors);
    sorted(&mut diff.buffer_views);
    sorted(&mut diff.materials);
    sorted(&mut diff.textures);
    sorted(&mut diff.images);
    sorted(&mut diff.skins);
    sorted(&mut diff.animations);
    diff
}

/// 🛑️ Refuses to delete `index` of `family` while a typed reference to it exists that no mutation can bind back, so the deletion
/// stays exactly invertible: the references the document lets a bind mutation restore (node mesh/camera/skin, primitive
/// material/indices/attributes, scene roots, node children, the default scene) are dropped with the entry and restored by the
/// inverse; every other reference must be removed first.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn require_unreferenced(base: &GltfSnapshot, family: GltfTopLevelFamily, index: usize) -> Result<(), GltfTopLevelMutationRejection> {
    let document = &base.document;
    let in_use = |path: &str| Err(reject("gltf.reference.in-use", path, "deletion would drop a typed reference no mutation can restore"));
    if extension_references(document, family).contains(&index) {
        return in_use("document/extensions");
    }
    match family {
        GltfTopLevelFamily::Nodes => {
            if document.skins.iter().any(|skin| skin.skeleton == Some(index) || skin.joints.contains(&index)) {
                return in_use("document/skins");
            }
            if document.animations.iter().any(|animation| animation.channels.iter().any(|channel| channel.target.node == Some(index))) {
                return in_use("document/animations");
            }
        }
        GltfTopLevelFamily::Accessors => {
            if document.skins.iter().any(|skin| skin.inverse_bind_matrices == Some(index)) {
                return in_use("document/skins");
            }
            if document.animations.iter().any(|animation| animation.samplers.iter().any(|sampler| sampler.input == index || sampler.output == index)) {
                return in_use("document/animations");
            }
        }
        GltfTopLevelFamily::BufferViews => {
            if document.accessors.iter().any(|accessor| accessor.buffer_view == Some(index) || accessor.sparse.as_ref().is_some_and(|sparse| sparse.indices.buffer_view == index || sparse.values.buffer_view == index)) {
                return in_use("document/accessors");
            }
            if document.images.iter().any(|image| image.buffer_view == Some(index)) {
                return in_use("document/images");
            }
        }
        GltfTopLevelFamily::Buffers => {
            if document.buffer_views.iter().any(|view| view.buffer == index) {
                return in_use("document/bufferViews");
            }
        }
        GltfTopLevelFamily::Textures => {
            let refers = |info: &Option<GltfTextureInfo>| info.as_ref().is_some_and(|info| info.index == index);
            if document.materials.iter().any(|material| {
                material.pbr_metallic_roughness.as_ref().is_some_and(|pbr| refers(&pbr.base_color_texture) || refers(&pbr.metallic_roughness_texture))
                    || material.normal_texture.as_ref().is_some_and(|info| info.index == index)
                    || material.occlusion_texture.as_ref().is_some_and(|info| info.index == index)
                    || refers(&material.emissive_texture)
                    || material.extensions.as_ref().is_some_and(|value| texture_references(value).contains(&index))
            }) {
                return in_use("document/materials");
            }
        }
        GltfTopLevelFamily::Images => {
            if document.textures.iter().any(|texture| texture.source == Some(index)) {
                return in_use("document/textures");
            }
        }
        GltfTopLevelFamily::Samplers => {
            if document.textures.iter().any(|texture| texture.sampler == Some(index)) {
                return in_use("document/textures");
            }
        }
        GltfTopLevelFamily::Scenes | GltfTopLevelFamily::Meshes | GltfTopLevelFamily::Materials | GltfTopLevelFamily::Skins | GltfTopLevelFamily::Animations | GltfTopLevelFamily::Cameras => {}
    }
    Ok(())
}
//#endregion 🔖️ReferenceScan

//#region 🔖️RecordReferences
/// 📏️ How many entries each top-level collection holds once the record under validation is in place.
#[derive(Clone, Copy, Debug)]
pub struct GltfLengths {
    pub scenes: usize,
    pub nodes: usize,
    pub meshes: usize,
    pub accessors: usize,
    pub buffer_views: usize,
    pub buffers: usize,
    pub materials: usize,
    pub textures: usize,
    pub images: usize,
    pub samplers: usize,
    pub skins: usize,
    pub animations: usize,
    pub cameras: usize,
}
impl GltfLengths {
    /// 📏️ The collection lengths of `base`.
    pub fn of(base: &GltfSnapshot) -> Self {
        let document = &base.document;
        Self {
            scenes: document.scenes.len(),
            nodes: document.nodes.len(),
            meshes: document.meshes.len(),
            accessors: document.accessors.len(),
            buffer_views: document.buffer_views.len(),
            buffers: document.buffers.len(),
            materials: document.materials.len(),
            textures: document.textures.len(),
            images: document.images.len(),
            samplers: document.samplers.len(),
            skins: document.skins.len(),
            animations: document.animations.len(),
            cameras: document.cameras.len(),
        }
    }
    /// 📏️ The collection lengths of `base` after `family` gained one entry.
    pub fn after_insert(base: &GltfSnapshot, family: GltfTopLevelFamily) -> Self {
        let mut lengths = Self::of(base);
        match family {
            GltfTopLevelFamily::Scenes => lengths.scenes += 1,
            GltfTopLevelFamily::Nodes => lengths.nodes += 1,
            GltfTopLevelFamily::Meshes => lengths.meshes += 1,
            GltfTopLevelFamily::Accessors => lengths.accessors += 1,
            GltfTopLevelFamily::BufferViews => lengths.buffer_views += 1,
            GltfTopLevelFamily::Buffers => lengths.buffers += 1,
            GltfTopLevelFamily::Materials => lengths.materials += 1,
            GltfTopLevelFamily::Textures => lengths.textures += 1,
            GltfTopLevelFamily::Images => lengths.images += 1,
            GltfTopLevelFamily::Samplers => lengths.samplers += 1,
            GltfTopLevelFamily::Skins => lengths.skins += 1,
            GltfTopLevelFamily::Animations => lengths.animations += 1,
            GltfTopLevelFamily::Cameras => lengths.cameras += 1,
        }
        lengths
    }
}
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn within(values: impl IntoIterator<Item = usize>, length: usize, path: &str) -> Result<(), GltfTopLevelMutationRejection> {
    match values.into_iter().find(|value| *value >= length) {
        Some(value) => Err(reject("gltf.mutation.reference-out-of-range", path, format!("reference {value} does not address an entry (length {length})"))),
        None => Ok(()),
    }
}
/// 🔎️ A created scene's roots address existing nodes.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn check_scene(scene: &GltfScene, lengths: &GltfLengths) -> Result<(), GltfTopLevelMutationRejection> {
    within(scene.nodes.iter().copied(), lengths.nodes, "document/scenes/nodes")
}
/// 🔎️ A created node at `at` addresses existing nodes (never itself), meshes, cameras and skins.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn check_node(node: &GltfNode, at: usize, lengths: &GltfLengths) -> Result<(), GltfTopLevelMutationRejection> {
    within(node.children.iter().copied(), lengths.nodes, "document/nodes/children")?;
    if node.children.contains(&at) {
        return Err(reject("gltf.mutation.node-cycle", "document/nodes/children", "a node cannot parent itself"));
    }
    within(node.mesh, lengths.meshes, "document/nodes/mesh")?;
    within(node.camera, lengths.cameras, "document/nodes/camera")?;
    within(node.skin, lengths.skins, "document/nodes/skin")
}
/// 🔎️ A created primitive addresses existing accessors and materials.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn check_primitive(primitive: &GltfPrimitive, lengths: &GltfLengths) -> Result<(), GltfTopLevelMutationRejection> {
    within(primitive.attributes.iter().map(|(_, accessor)| *accessor), lengths.accessors, "document/meshes/primitives/attributes")?;
    within(primitive.indices, lengths.accessors, "document/meshes/primitives/indices")?;
    within(primitive.material, lengths.materials, "document/meshes/primitives/material")?;
    primitive.targets.iter().try_for_each(|target| check_target(target, lengths))
}
/// 🔎️ A created morph target addresses existing accessors.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn check_target(target: &GltfMorphTarget, lengths: &GltfLengths) -> Result<(), GltfTopLevelMutationRejection> {
    within(target.0.iter().map(|(_, accessor)| *accessor), lengths.accessors, "document/meshes/primitives/targets")
}
/// 🔎️ A created mesh addresses existing accessors and materials and carries finite weights.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn check_mesh(mesh: &GltfMesh, lengths: &GltfLengths) -> Result<(), GltfTopLevelMutationRejection> {
    if !mesh.weights.iter().all(|weight| weight.is_finite()) {
        return Err(reject("gltf.mutation.invalid-morph-weights", "document/meshes/weights", "weights must be finite"));
    }
    mesh.primitives.iter().try_for_each(|primitive| check_primitive(primitive, lengths))
}
/// 🔎️ A created accessor addresses existing buffer views.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn check_accessor(accessor: &GltfAccessor, lengths: &GltfLengths) -> Result<(), GltfTopLevelMutationRejection> {
    within(accessor.buffer_view, lengths.buffer_views, "document/accessors/bufferView")?;
    within(accessor.sparse.iter().flat_map(|sparse| [sparse.indices.buffer_view, sparse.values.buffer_view]), lengths.buffer_views, "document/accessors/sparse")
}
/// 🔎️ A created buffer view addresses an existing buffer.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn check_buffer_view(view: &GltfBufferView, lengths: &GltfLengths) -> Result<(), GltfTopLevelMutationRejection> {
    within([view.buffer], lengths.buffers, "document/bufferViews/buffer")
}
/// 🔎️ A created material addresses existing textures.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn check_material(material: &GltfMaterial, lengths: &GltfLengths) -> Result<(), GltfTopLevelMutationRejection> {
    let pbr = material.pbr_metallic_roughness.iter().flat_map(|pbr| [&pbr.base_color_texture, &pbr.metallic_roughness_texture]).flatten().map(|info| info.index);
    let others = material.normal_texture.iter().map(|info| info.index).chain(material.occlusion_texture.iter().map(|info| info.index)).chain(material.emissive_texture.iter().map(|info| info.index));
    within(pbr.chain(others), lengths.textures, "document/materials/textures")
}
/// 🔎️ A created texture addresses an existing sampler and image.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn check_texture(texture: &GltfTexture, lengths: &GltfLengths) -> Result<(), GltfTopLevelMutationRejection> {
    within(texture.sampler, lengths.samplers, "document/textures/sampler")?;
    within(texture.source, lengths.images, "document/textures/source")
}
/// 🔎️ A created image addresses an existing buffer view.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn check_image(image: &GltfImage, lengths: &GltfLengths) -> Result<(), GltfTopLevelMutationRejection> {
    within(image.buffer_view, lengths.buffer_views, "document/images/bufferView")
}
/// 🔎️ A created skin addresses existing accessors and nodes.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn check_skin(skin: &GltfSkin, lengths: &GltfLengths) -> Result<(), GltfTopLevelMutationRejection> {
    within(skin.inverse_bind_matrices, lengths.accessors, "document/skins/inverseBindMatrices")?;
    within(skin.skeleton.into_iter().chain(skin.joints.iter().copied()), lengths.nodes, "document/skins/joints")
}
/// 🔎️ A created animation addresses its own samplers and existing accessors and nodes.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn check_animation(animation: &GltfAnimation, lengths: &GltfLengths) -> Result<(), GltfTopLevelMutationRejection> {
    within(animation.channels.iter().map(|channel| channel.sampler), animation.samplers.len(), "document/animations/channels/sampler")?;
    within(animation.channels.iter().filter_map(|channel| channel.target.node), lengths.nodes, "document/animations/channels/target")?;
    within(animation.samplers.iter().flat_map(|sampler| [sampler.input, sampler.output]), lengths.accessors, "document/animations/samplers")
}
//#endregion 🔖️RecordReferences
