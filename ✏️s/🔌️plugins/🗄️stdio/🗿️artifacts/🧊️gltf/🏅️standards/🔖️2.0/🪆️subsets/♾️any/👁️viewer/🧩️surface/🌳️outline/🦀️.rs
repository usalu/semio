//! 🌳️ The outliner rows: scenes, their node trees and the document's other entities, flattened once so that a 10,000 node file pages cheaply.

use super::{entity_id, text};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfDocument;
use semio_ui_locale::Locale;

/// 📄️ One outliner row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutlineRow {
    pub id: String,
    pub depth: usize,
    pub name: String,
    pub kind: &'static str,
    pub hidden: bool,
    pub children: bool,
    pub collapsed: bool,
}

/// 🔤️ The localized kind of a row.
pub fn kind_label(kind: &str, locale: Locale) -> &'static str {
    let (en, de) = match kind {
        "scene" => ("Scene", "Szene"),
        "mesh" => ("Mesh", "Netz"),
        "camera" => ("Camera", "Kamera"),
        "skin" => ("Skinned mesh", "Netz mit Skelett"),
        "material" => ("Material", "Material"),
        "texture" => ("Texture", "Textur"),
        "image" => ("Image", "Bild"),
        "animation" => ("Animation", "Animation"),
        "asset" => ("Asset information", "Datei-Informationen"),
        _ => ("Node", "Knoten"),
    };
    text(locale, en, de)
}

fn named(name: &Option<String>, locale: Locale, kind: &'static str, index: usize) -> String {
    name.clone().filter(|name| !name.is_empty()).unwrap_or_else(|| format!("{} {index}", kind_label(kind, locale)))
}

/// 🎯️ The entity a finding's JSON pointer names: the node that shows it where one does, else the entry itself.
pub fn pointed_entity(document: &GltfDocument, pointer: &str) -> Option<String> {
    let mut parts = pointer.split('/').skip(1);
    let family = parts.next()?;
    let index = parts.next().and_then(|part| part.parse::<usize>().ok());
    let within = |family, index: usize, length| (index < length).then(|| entity_id(family, index));
    let node = |found: Option<usize>| found.map(|index| entity_id("node", index));
    let mesh = |index: usize| node(document.nodes.iter().position(|entry| entry.mesh == Some(index))).or_else(|| within("mesh", index, document.meshes.len()));
    let using = |accessor: usize| document.meshes.iter().position(|entry| entry.primitives.iter().any(|primitive| primitive.indices == Some(accessor) || primitive.attributes.iter().chain(primitive.targets.iter().flat_map(|target| &target.0)).any(|(_, at)| *at == accessor)));
    match (family, index) {
        ("asset" | "extensions" | "extensionsRequired" | "extensionsUsed" | "buffers", _) => Some(entity_id("asset", 0)),
        ("nodes", Some(index)) => within("node", index, document.nodes.len()),
        ("meshes", Some(index)) => mesh(index),
        ("scenes", Some(index)) => within("scene", index, document.scenes.len()),
        ("materials", Some(index)) => within("material", index, document.materials.len()),
        ("textures", Some(index)) => within("texture", index, document.textures.len()),
        ("images", Some(index)) => within("image", index, document.images.len()),
        ("cameras", Some(index)) => within("camera", index, document.cameras.len()),
        ("animations", Some(index)) => within("animation", index, document.animations.len()),
        ("skins", Some(index)) => node(document.nodes.iter().position(|entry| entry.skin == Some(index))),
        ("samplers", Some(index)) => document.textures.iter().position(|texture| texture.sampler == Some(index)).map(|texture| entity_id("texture", texture)),
        ("accessors", Some(index)) => using(index).and_then(mesh),
        ("bufferViews", Some(index)) => document.accessors.iter().position(|accessor| accessor.buffer_view == Some(index)).and_then(using).and_then(mesh).or_else(|| document.images.iter().position(|image| image.buffer_view == Some(index)).map(|image| entity_id("image", image))),
        _ => None,
    }
}

/// 🌲️ Scenes with their node trees depth first, then nodes outside every scene. Each node appears once, so a cycle ends.
pub fn node_rows(document: &GltfDocument, hidden: &[u32], collapsed: &[u32], locale: Locale) -> Vec<OutlineRow> {
    let hidden: std::collections::BTreeSet<usize> = hidden.iter().map(|index| *index as usize).collect();
    let collapsed: std::collections::BTreeSet<usize> = collapsed.iter().map(|index| *index as usize).collect();
    let mut seen = vec![false; document.nodes.len()];
    let mut rows = Vec::with_capacity(document.nodes.len() + document.scenes.len());
    let mut walk = |root: usize, depth: usize, rows: &mut Vec<OutlineRow>| {
        let mut pending = vec![(root, depth, false, false)];
        while let Some((index, depth, concealed, folded)) = pending.pop() {
            let Some(node) = document.nodes.get(index) else { continue };
            if std::mem::replace(&mut seen[index], true) {
                continue;
            }
            let concealed = concealed || hidden.contains(&index);
            let kind = if node.skin.is_some() { "skin" } else if node.mesh.is_some() { "mesh" } else if node.camera.is_some() { "camera" } else { "node" };
            let closed = collapsed.contains(&index);
            if !folded {
                rows.push(OutlineRow { id: entity_id("node", index), depth, name: named(&node.name, locale, "node", index), kind, hidden: concealed, children: !node.children.is_empty(), collapsed: closed });
            }
            pending.extend(node.children.iter().rev().map(|child| (*child, depth + 1, concealed, folded || closed)));
        }
    };
    for (index, scene) in document.scenes.iter().enumerate() {
        rows.push(OutlineRow { id: entity_id("scene", index), depth: 0, name: named(&scene.name, locale, "scene", index), kind: "scene", hidden: false, children: false, collapsed: false });
        scene.nodes.iter().for_each(|node| walk(*node, 1, &mut rows));
    }
    let children: std::collections::BTreeSet<usize> = document.nodes.iter().flat_map(|node| node.children.iter().copied()).collect();
    (0..document.nodes.len()).filter(|index| !children.contains(index)).for_each(|index| walk(index, 0, &mut rows));
    rows
}

/// 🗃️ Materials, textures, images, cameras and animations as rows of their own.
pub fn resource_rows(document: &GltfDocument, locale: Locale) -> Vec<OutlineRow> {
    let row = |family: &'static str, index: usize, name: &Option<String>| OutlineRow { id: entity_id(family, index), depth: 0, name: named(name, locale, family, index), kind: family, hidden: false, children: false, collapsed: false };
    let mut rows = vec![OutlineRow { id: entity_id("asset", 0), depth: 0, name: kind_label("asset", locale).to_string(), kind: "asset", hidden: false, children: false, collapsed: false }];
    rows.extend(document.materials.iter().enumerate().map(|(index, entry)| row("material", index, &entry.name)));
    rows.extend(document.textures.iter().enumerate().map(|(index, entry)| row("texture", index, &entry.name)));
    rows.extend(document.images.iter().enumerate().map(|(index, entry)| row("image", index, &entry.name)));
    rows.extend(document.cameras.iter().enumerate().map(|(index, entry)| row("camera", index, &entry.name)));
    rows.extend(document.animations.iter().enumerate().map(|(index, entry)| row("animation", index, &entry.name)));
    rows
}

/// 🔍️ The rows whose name or id contains the query, ignoring case; an empty query keeps all.
pub fn search(rows: Vec<OutlineRow>, query: &str) -> Vec<OutlineRow> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return rows;
    }
    rows.into_iter().filter(|row| row.name.to_lowercase().contains(&query) || row.id.contains(&query)).collect()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
