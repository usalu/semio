//! 📋️ Copying nodes between documents: the self-contained document of some subtrees, and the step that adds it to another.

use super::*;
use crate::standards::v2_0::subsets::any::io::text::mutations::apply_gltf_mutation;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::view_bytes;

const MESHOPT: [&str; 2] = ["EXT_meshopt_compression", "KHR_meshopt_compression"];

fn apply(snapshot: GltfSnapshot, mutations: &[GltfMutation]) -> Result<GltfSnapshot, GltfCompositeError> {
    mutations.iter().try_fold(snapshot, |state, mutation| apply_gltf_mutation(&state, mutation).map_err(|_| broken()))
}

fn broken() -> GltfCompositeError {
    refuse("gltf.composite.invalid-source", "/", "The added file has broken references.", "Die hinzugefügte Datei enthält fehlerhafte Verweise.")
}

/// 🗜️ Rebuilds the data as one buffer that holds exactly the bytes of the remaining views.
fn compact(snapshot: &mut GltfSnapshot) -> Result<(), GltfCompositeError> {
    let mut bytes = Vec::new();
    let mut views = Vec::with_capacity(snapshot.document.buffer_views.len());
    for (index, view) in snapshot.document.buffer_views.iter().enumerate() {
        let data = view_bytes(&snapshot.document, &snapshot.buffers, index).map_err(|_| broken())?;
        bytes.resize(bytes.len().next_multiple_of(4), 0);
        let mut record = view.clone();
        record.buffer = 0;
        record.byte_offset = bytes.len();
        record.byte_length = data.len();
        record.extensions = MESHOPT.iter().fold(record.extensions, |extensions, name| extensions.and_then(|value| with_member(Some(&value), name, None)));
        bytes.extend_from_slice(&data);
        views.push(record);
    }
    let document = &mut snapshot.document;
    document.buffer_views = views;
    document.extensions_used.retain(|name| !MESHOPT.contains(&name.as_str()));
    document.extensions_required.retain(|name| !MESHOPT.contains(&name.as_str()));
    document.buffers = if bytes.is_empty() { Vec::new() } else { vec![GltfBuffer { uri: None, byte_length: bytes.len(), name: None, extensions: None, extras: None }] };
    snapshot.buffers = if bytes.is_empty() { Vec::new() } else { vec![bytes] };
    Ok(())
}

/// 📤️ A document that holds only the subtrees of `nodes`, each where it stands in the scene, with everything they use.
pub fn extract_nodes(snapshot: &GltfSnapshot, nodes: &[usize]) -> Result<GltfSnapshot, GltfCompositeError> {
    let document = &snapshot.document;
    let parents = hierarchy(document)?;
    let chosen: BTreeSet<usize> = nodes.iter().copied().collect();
    if let Some(index) = chosen.iter().find(|index| **index >= document.nodes.len()) {
        return Err(missing(format!("/nodes/{index}")));
    }
    let roots: Vec<usize> = chosen.iter().copied().filter(|index| std::iter::successors(parents[*index], |at| parents[*at]).all(|ancestor| !chosen.contains(&ancestor))).collect();
    let kept: BTreeSet<usize> = nodes::post_order(document, &roots).into_iter().collect();
    let mut placing = Vec::new();
    for root in &roots {
        if parents[*root].is_some() {
            matrix::keep(&mut placing, document, *root, &matrix::world(document, &parents, *root))?;
        }
    }
    let mut state = apply(snapshot.clone(), &placing)?;
    for root in &roots {
        if let Some(parent) = parents[*root] {
            state.document.nodes[parent].children.retain(|child| child != root);
        }
    }
    state.document.scenes = vec![GltfScene { nodes: roots, ..GltfScene::default() }];
    state.document.scene = Some(0);
    let others: Vec<usize> = (0..state.document.nodes.len()).filter(|index| !kept.contains(index)).collect();
    let deletions = delete_nodes(&state, &others, true)?;
    state = apply(state, &deletions)?;
    let unused = remove_unused(&state)?;
    state = apply(state, &unused)?;
    compact(&mut state)?;
    Ok(state)
}

/// 📥️ Adds the copied document `source` to the shown scene, numbering every node name the open document already uses.
pub fn paste_nodes(snapshot: &GltfSnapshot, source: &GltfSnapshot) -> GltfCompositeResult {
    let mut names = node_names(&snapshot.document);
    let mut renamed = source.clone();
    for node in &mut renamed.document.nodes {
        node.name = node.name.take().map(|name| unique_name(&mut names, &name));
    }
    append_snapshot(snapshot, &renamed)
}
