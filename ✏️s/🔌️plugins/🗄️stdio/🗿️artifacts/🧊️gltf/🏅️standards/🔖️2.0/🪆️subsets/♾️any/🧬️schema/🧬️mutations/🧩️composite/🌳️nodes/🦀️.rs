//! 🌳️ Node actions: duplicate, delete with subtree, group, ungroup, change the parent without moving, set the transform.

use super::matrix::{self, Matrix};
use super::unused::{self, Items};
use super::*;
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::top_level_collections::{pointer_references, GltfTopLevelFamily};
use std::collections::BTreeMap;

/// 🌳️ The chosen nodes that have no chosen ancestor, ascending.
fn top_level(document: &GltfDocument, parents: &[Option<usize>], nodes: &[usize]) -> Result<Vec<usize>, GltfCompositeError> {
    let chosen: BTreeSet<usize> = nodes.iter().copied().collect();
    if let Some(index) = chosen.iter().find(|index| **index >= document.nodes.len()) {
        return Err(missing(format!("/nodes/{index}")));
    }
    Ok(chosen.iter().copied().filter(|index| std::iter::successors(parents[*index], |at| parents[*at]).all(|ancestor| !chosen.contains(&ancestor))).collect())
}

/// 🍂️ The subtrees of `roots`, every node after all its descendants.
pub(super) fn post_order(document: &GltfDocument, roots: &[usize]) -> Vec<usize> {
    let mut order = Vec::new();
    let mut seen = vec![false; document.nodes.len()];
    let mut pending: Vec<(usize, bool)> = roots.iter().rev().map(|root| (*root, false)).collect();
    while let Some((node, expanded)) = pending.pop() {
        if expanded {
            order.push(node);
        } else if node < seen.len() && !seen[node] {
            seen[node] = true;
            pending.push((node, true));
            pending.extend(document.nodes[node].children.iter().rev().map(|child| (*child, false)));
        }
    }
    order
}

fn scenes_of(document: &GltfDocument, node: usize) -> impl Iterator<Item = usize> + '_ {
    document.scenes.iter().enumerate().filter(move |(_, scene)| scene.nodes.contains(&node)).map(|(index, _)| index)
}

fn detach_scene(mutations: &mut Vec<GltfMutation>, scene: usize, node: usize) {
    mutations.push(kinds::unbind_scene_root_node::mutation(kinds::unbind_scene_root_node::GltfUnbindSceneRootNodePayload { scene, node }));
}

fn detach_child(mutations: &mut Vec<GltfMutation>, parent: usize, child: usize) {
    mutations.push(kinds::unbind_node_child::mutation(kinds::unbind_node_child::GltfUnbindNodeChildPayload { parent, child }));
}

fn move_under(mutations: &mut Vec<GltfMutation>, parent: usize, child: usize, position: usize) {
    mutations.push(kinds::move_node_parent::mutation(kinds::move_node_parent::GltfReparentNodePayload { parent, child, position }));
}

/// 🧷️ The world matrix of `node` expressed under `parent`.
fn under(document: &GltfDocument, parents: &[Option<usize>], node: usize, parent: Option<usize>) -> Result<Matrix, GltfCompositeError> {
    let world = matrix::world(document, parents, node);
    match parent {
        None => Ok(world),
        Some(parent) => matrix::invert(&matrix::world(document, parents, parent)).map(|inverse| matrix::multiply(&inverse, &world)).ok_or_else(|| refuse("gltf.composite.singular-parent", format!("/nodes/{parent}"), "A parent has a scale of zero, so the place in space cannot be kept.", "Ein Elternknoten hat die Skalierung null, daher kann die Lage nicht erhalten bleiben.")),
    }
}

/// 👯️ Copies the subtrees of `nodes` next to their originals: meshes, cameras and lights are shared, skins whose joints are
/// copied and animation channels are copied with them, and every copied name is numbered.
pub fn duplicate_nodes(snapshot: &GltfSnapshot, nodes: &[usize]) -> GltfCompositeResult {
    let document = &snapshot.document;
    let parents = hierarchy(document)?;
    let order = post_order(document, &top_level(document, &parents, nodes)?);
    let first = document.nodes.len();
    let copies: BTreeMap<usize, usize> = order.iter().enumerate().map(|(at, node)| (*node, first + at)).collect();
    let copy = |node: usize| copies.get(&node).copied().unwrap_or(node);
    let mut names = node_names(document);
    let mut mutations = Vec::new();
    for index in &order {
        let mut record = document.nodes[*index].clone();
        record.children = record.children.iter().map(|child| copy(*child)).collect();
        record.skin = None;
        record.name = record.name.map(|name| unique_name(&mut names, &name));
        record.extensions = record.extensions.map(|value| map_indices(&value, &["MSFT_lod", "ids"], &|node| Some(copy(node))));
        create_node(&mut mutations, copy(*index), record);
    }
    let mut skins: BTreeMap<usize, usize> = BTreeMap::new();
    for index in &order {
        let Some(skin) = document.nodes[*index].skin else { continue };
        let original = entry(&document.skins, skin, "skins")?;
        let bound = if let Some(bound) = skins.get(&skin).copied() {
            bound
        } else if original.joints.iter().chain(original.skeleton.iter()).any(|joint| copies.contains_key(joint)) {
            let position = document.skins.len() + skins.values().filter(|bound| **bound >= document.skins.len()).count();
            let mut record = original.clone();
            record.joints = record.joints.iter().map(|joint| copy(*joint)).collect();
            record.skeleton = record.skeleton.map(copy);
            mutations.push(kinds::create_skin::mutation(kinds::create_skin::GltfCreateSkinPayload { restoring: false, position, skin: Some(Box::new(record)) }));
            skins.insert(skin, position);
            position
        } else {
            skins.insert(skin, skin);
            skin
        };
        mutations.push(kinds::bind_node_skin::mutation(kinds::bind_node_skin::GltfBindNodeSkinPayload { restoring: false, node: copy(*index), skin: bound }));
    }
    for (index, animation) in document.animations.iter().enumerate() {
        let added: Vec<GltfAnimationChannel> = animation.channels.iter().filter_map(|channel| {
            let node = copies.get(&channel.target.node?)?;
            Some(GltfAnimationChannel { target: GltfAnimationChannelTarget { node: Some(*node), ..channel.target.clone() }, ..channel.clone() })
        }).collect();
        if !added.is_empty() {
            let mut record = animation.clone();
            record.channels.extend(added);
            replace_animation(&mut mutations, index, Some(record));
        }
    }
    let mut children: BTreeMap<usize, usize> = BTreeMap::new();
    let mut roots: BTreeMap<usize, usize> = BTreeMap::new();
    for root in top_level(document, &parents, nodes)? {
        if let Some(parent) = parents[root] {
            let added = children.entry(parent).or_default();
            bind_child(&mut mutations, parent, copy(root), document.nodes[parent].children.len() + *added);
            *added += 1;
        }
        for scene in scenes_of(document, root) {
            let added = roots.entry(scene).or_default();
            bind_root(&mut mutations, scene, copy(root), document.scenes[scene].nodes.len() + *added);
            *added += 1;
        }
    }
    Ok(mutations)
}

/// 🎞️ Rewrites animation `index` as `next`, or deletes it.
pub(super) fn replace_animation(mutations: &mut Vec<GltfMutation>, index: usize, next: Option<GltfAnimation>) {
    mutations.push(kinds::delete_animation::mutation(kinds::delete_animation::GltfDeleteAnimationPayload { index }));
    if let Some(animation) = next {
        mutations.push(kinds::create_animation::mutation(kinds::create_animation::GltfCreateAnimationPayload { restoring: true, position: index, animation: Some(Box::new(animation)) }));
    }
}

/// 🧩️ `extensions` without the levels of detail that `dead` names.
fn without(extensions: &GltfJson, dead: &BTreeSet<usize>) -> GltfJson {
    map_indices(extensions, &["MSFT_lod", "ids"], &|node| (!dead.contains(&node)).then_some(node))
}

/// ✂️ Removes every level of detail that names a node about to be deleted.
fn release(mutations: &mut Vec<GltfMutation>, document: &GltfDocument, dead: &BTreeSet<usize>) {
    for (node, record) in document.nodes.iter().enumerate() {
        let Some(current) = &record.extensions else { continue };
        let next = without(current, dead);
        if next != *current {
            mutations.push(kinds::change_node_extension_data::mutation(kinds::change_node_extension_data::GltfChangeNodeExtensionDataPayload { node, data: kinds::change_node_extension_data::GltfDataPresence::Present { value: next } }));
        }
    }
}

/// 🗑️ Deletes the subtrees of `nodes`; their animation channels go with them, and a skin that loses a joint is removed from
/// the meshes that used it. With `clean`, data that only the deleted nodes used is deleted as well.
pub fn delete_nodes(snapshot: &GltfSnapshot, nodes: &[usize], clean: bool) -> GltfCompositeResult {
    let document = &snapshot.document;
    let parents = hierarchy(document)?;
    let dead: BTreeSet<usize> = post_order(document, &top_level(document, &parents, nodes)?).into_iter().collect();
    delete_exact(snapshot, &dead, clean)
}

fn delete_exact(snapshot: &GltfSnapshot, dead: &BTreeSet<usize>, clean: bool) -> GltfCompositeResult {
    let document = &snapshot.document;
    let Some(lowest) = dead.first().copied() else { return Ok(Vec::new()) };
    if pointer_references(document, GltfTopLevelFamily::Nodes).iter().any(|node| dead.contains(node)) {
        return Err(refuse("gltf.composite.animation-pointer", format!("/nodes/{lowest}"), "An animation pointer of the file addresses nodes by number, so this node cannot be deleted.", "Ein Animationszeiger der Datei spricht Knoten über ihre Nummer an, daher kann dieser Knoten nicht gelöscht werden."));
    }
    let mut edited = document.clone();
    for node in dead {
        edited.nodes[*node] = GltfNode::default();
    }
    let mut mutations = Vec::new();
    for node in edited.nodes.iter_mut() {
        node.extensions = node.extensions.take().map(|value| without(&value, dead));
    }
    let animations = unused::trimmed_animations(document, &|node| dead.contains(&node), false);
    for (index, next) in animations.iter().rev() {
        replace_animation(&mut mutations, *index, next.clone());
        edited.animations[*index] = next.clone().unwrap_or_else(unused::blank_animation);
    }
    let mut broken = BTreeSet::new();
    for (index, skin) in document.skins.iter().enumerate() {
        if skin.joints.iter().any(|joint| dead.contains(joint)) {
            broken.insert(index);
            edited.skins[index] = unused::blank_skin();
        } else if skin.skeleton.is_some_and(|node| dead.contains(&node)) {
            mutations.push(kinds::change_skin::mutation(kinds::change_skin::GltfChangeSkinPayload { restoring: false, skin: index, name: skin.name.clone(), joints: skin.joints.clone(), skeleton: None, inverse_bind_matrices: skin.inverse_bind_matrices }));
            edited.skins[index].skeleton = None;
        }
    }
    let garbage = if clean { unused::newly_unused(document, &edited) } else { Items::default() };
    broken.extend(garbage.skins.iter().copied());
    release(&mut mutations, document, dead);
    for index in broken.iter().rev() {
        mutations.push(kinds::delete_skin::mutation(kinds::delete_skin::GltfDeleteSkinPayload { index: *index }));
    }
    for index in dead.iter().rev() {
        mutations.push(kinds::delete_node::mutation(kinds::delete_node::GltfDeleteNodePayload { index: *index }));
    }
    unused::delete(&mut mutations, snapshot, &edited, garbage, dead);
    Ok(mutations)
}

/// 🧺️ Puts `nodes` under one new node without moving them.
pub fn group_nodes(snapshot: &GltfSnapshot, nodes: &[usize], name: Option<&str>) -> GltfCompositeResult {
    let document = &snapshot.document;
    let parents = hierarchy(document)?;
    let members = top_level(document, &parents, nodes)?;
    let Some(first) = members.first().copied() else { return Ok(Vec::new()) };
    let parent = parents[first];
    let group = document.nodes.len();
    let name = name.map(|name| unique_name(&mut node_names(document), name));
    let mut mutations = Vec::new();
    create_node(&mut mutations, group, GltfNode { name, ..GltfNode::default() });
    match parent {
        Some(parent) => bind_child(&mut mutations, parent, group, document.nodes[parent].children.len()),
        None => {
            let mut scenes: Vec<usize> = scenes_of(document, first).collect();
            if scenes.is_empty() && !document.scenes.is_empty() {
                scenes.push(joined_scene(document, &mut mutations).0);
            }
            for scene in scenes {
                bind_root(&mut mutations, scene, group, document.scenes[scene].nodes.len());
            }
        }
    }
    for (position, member) in members.iter().copied().enumerate() {
        move_under(&mut mutations, group, member, position);
        if parents[member] != parent {
            matrix::keep(&mut mutations, document, member, &under(document, &parents, member, parent)?)?;
        }
    }
    Ok(mutations)
}

/// 💥️ Moves the children of `nodes` to the parent of each, without moving them in space; a node left without any meaning of
/// its own is deleted.
pub fn ungroup_nodes(snapshot: &GltfSnapshot, nodes: &[usize]) -> GltfCompositeResult {
    let document = &snapshot.document;
    let parents = hierarchy(document)?;
    let mut groups = BTreeSet::new();
    for index in nodes {
        if !entry(&document.nodes, *index, "nodes")?.children.is_empty() {
            groups.insert(*index);
        }
    }
    let joints: BTreeSet<usize> = document.skins.iter().flat_map(|skin| skin.joints.iter().chain(skin.skeleton.iter())).copied().collect();
    let targets: BTreeSet<usize> = document.animations.iter().flat_map(|animation| &animation.channels).filter_map(|channel| channel.target.node).collect();
    let empty: BTreeSet<usize> = groups.iter().copied().filter(|index| {
        let node = &document.nodes[*index];
        node.mesh.is_none() && node.camera.is_none() && node.skin.is_none() && node.extensions.is_none() && !joints.contains(index) && !targets.contains(index)
    }).collect();
    let mut mutations = Vec::new();
    let mut children: BTreeMap<usize, usize> = BTreeMap::new();
    let mut roots: BTreeMap<usize, usize> = BTreeMap::new();
    for group in &groups {
        let target = std::iter::successors(parents[*group], |at| parents[*at]).find(|ancestor| !empty.contains(ancestor));
        let top = std::iter::successors(Some(*group), |at| parents[*at]).last().unwrap_or(*group);
        for child in document.nodes[*group].children.clone() {
            if empty.contains(&child) {
                continue;
            }
            match target {
                Some(target) => {
                    let added = children.entry(target).or_default();
                    move_under(&mut mutations, target, child, document.nodes[target].children.len() + *added);
                    *added += 1;
                }
                None => {
                    detach_child(&mut mutations, *group, child);
                    for scene in scenes_of(document, top) {
                        let added = roots.entry(scene).or_default();
                        bind_root(&mut mutations, scene, child, document.scenes[scene].nodes.len() + *added);
                        *added += 1;
                    }
                }
            }
            matrix::keep(&mut mutations, document, child, &under(document, &parents, child, target)?)?;
        }
    }
    if pointer_references(document, GltfTopLevelFamily::Nodes).iter().any(|node| empty.contains(node)) {
        return Err(refuse("gltf.composite.animation-pointer", "/animations", "An animation pointer of the file addresses one of these groups, so it cannot be removed.", "Ein Animationszeiger der Datei spricht eine dieser Gruppen an, daher kann sie nicht aufgelöst werden."));
    }
    release(&mut mutations, document, &empty);
    for index in empty.iter().rev() {
        mutations.push(kinds::delete_node::mutation(kinds::delete_node::GltfDeleteNodePayload { index: *index }));
    }
    unused::delete(&mut mutations, snapshot, document, Items::default(), &empty);
    Ok(mutations)
}

/// 🌿️ Hangs `node` under `parent` and changes its local transform so that it stays where it is.
pub fn reparent_node(snapshot: &GltfSnapshot, node: usize, parent: GltfNodeParent) -> GltfCompositeResult {
    let document = &snapshot.document;
    let parents = hierarchy(document)?;
    entry(&document.nodes, node, "nodes")?;
    let mut mutations = Vec::new();
    let target = match parent {
        GltfNodeParent::Node(parent) => {
            entry(&document.nodes, parent, "nodes")?;
            if std::iter::successors(Some(parent), |at| parents[*at]).any(|ancestor| ancestor == node) {
                return Err(refuse("gltf.composite.cycle", format!("/nodes/{node}"), "A node cannot move below itself.", "Ein Knoten kann nicht unter sich selbst verschoben werden."));
            }
            if parents[node] == Some(parent) {
                return Ok(mutations);
            }
            move_under(&mut mutations, parent, node, document.nodes[parent].children.len());
            Some(parent)
        }
        GltfNodeParent::Scene(scene) => {
            let roots = &entry(&document.scenes, scene, "scenes")?.nodes;
            if let Some(old) = parents[node] {
                detach_child(&mut mutations, old, node);
            }
            for other in scenes_of(document, node).filter(|other| *other != scene) {
                detach_scene(&mut mutations, other, node);
            }
            if !roots.contains(&node) {
                bind_root(&mut mutations, scene, node, roots.len());
            }
            None
        }
    };
    if parents[node] != target {
        matrix::keep(&mut mutations, document, node, &under(document, &parents, node, target)?)?;
    }
    Ok(mutations)
}

/// 🧭️ Sets the local transform of `node`; an animated node never receives a matrix.
pub fn set_node_transform(snapshot: &GltfSnapshot, node: usize, transform: GltfNodeTransform) -> GltfCompositeResult {
    let document = &snapshot.document;
    let current = entry(&document.nodes, node, "nodes")?;
    let invalid = || refuse("gltf.composite.invalid-transform", format!("/nodes/{node}"), "This transform is not valid for the node.", "Diese Transformation ist für den Knoten ungültig.");
    let transform = match transform {
        GltfNodeTransform::Matrix { matrix } => {
            if !matrix.iter().all(|value| value.is_finite()) || [matrix[3], matrix[7], matrix[11], matrix[15]] != [0.0, 0.0, 0.0, 1.0] {
                return Err(invalid());
            }
            match matrix::animated(document, node) {
                false => GltfNodeTransform::Matrix { matrix },
                true => match matrix::transform(&matrix) {
                    GltfNodeTransform::Matrix { .. } => return Err(invalid()),
                    decomposed => decomposed,
                },
            }
        }
        GltfNodeTransform::Trs { translation, rotation, scale } => {
            if !translation.iter().flatten().chain(rotation.iter().flatten()).chain(scale.iter().flatten()).all(|value| value.is_finite()) {
                return Err(invalid());
            }
            let rotation = match rotation {
                None => None,
                Some(quaternion) => {
                    let length = quaternion.iter().map(|value| value * value).sum::<f64>().sqrt();
                    if !length.is_finite() || length < 1e-12 {
                        return Err(invalid());
                    }
                    Some(if (length - 1.0).abs() < 1e-12 { quaternion } else { quaternion.map(|value| value / length) })
                }
            };
            GltfNodeTransform::Trs { translation, rotation, scale }
        }
    };
    let same = match &transform {
        GltfNodeTransform::Matrix { matrix } => current.matrix == Some(*matrix) && current.translation.is_none() && current.rotation.is_none() && current.scale.is_none(),
        GltfNodeTransform::Trs { translation, rotation, scale } => current.matrix.is_none() && current.translation == *translation && current.rotation == *rotation && current.scale == *scale,
    };
    if current.matrix.is_some() && (current.translation.is_some() || current.rotation.is_some() || current.scale.is_some()) {
        return Err(invalid());
    }
    let mut mutations = Vec::new();
    if !same {
        matrix::set(&mut mutations, node, transform);
    }
    Ok(mutations)
}

/// 🎯️ The new nodes of a step that are not below another new node, for the selection after it.
pub fn created_roots(snapshot: &GltfSnapshot, mutations: &[GltfMutation]) -> Vec<usize> {
    let first = snapshot.document.nodes.len();
    let mut created = BTreeSet::new();
    let mut below = BTreeSet::new();
    for mutation in mutations {
        match mutation {
            GltfMutation::CreateNode(kinds::create_node::CreateNodeMutation::Apply(payload)) if payload.position >= first => {
                created.insert(payload.position);
                below.extend(payload.node.iter().flat_map(|node| node.children.iter().copied()));
            }
            GltfMutation::BindNodeChild(kinds::bind_node_child::BindNodeChildMutation::Apply(payload)) if payload.parent >= first => {
                below.insert(payload.child);
            }
            _ => {}
        }
    }
    created.difference(&below).copied().collect()
}
