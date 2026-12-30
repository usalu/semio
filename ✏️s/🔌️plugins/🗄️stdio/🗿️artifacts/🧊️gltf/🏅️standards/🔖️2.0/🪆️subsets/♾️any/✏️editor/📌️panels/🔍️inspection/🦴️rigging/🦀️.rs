//! 🦴️ Morph target sliders of a mesh and the skin of a node with its selectable joints.

use super::*;
use crate::editor::gltf::commands::properties::{shown_weights, target_names};
use crate::viewer::gltf::surface::{entity_id, DOMAIN, GRANULARITY};

/// ⚖️ One slider per morph target of mesh `mesh`, on the node's weights when a node shows it.
pub(super) fn morph_rows(document: &GltfDocument, node: Option<usize>, mesh: usize, locale: Locale) -> Vec<Row> {
    let Some(record) = document.meshes.get(mesh) else { return Vec::new() };
    let id = node.map_or_else(|| entity_id("mesh", mesh), |node| entity_id("node", node));
    target_names(record)
        .into_iter()
        .zip(shown_weights(document, node, mesh))
        .enumerate()
        .map(|(at, (name, value))| Row::Slider {
            key: format!("morph.{at}"),
            caption: name.unwrap_or_else(|| format!("{} {at}", text(locale, "Morph target", "Verformungsziel"))),
            value,
            minimum: value.min(0.0),
            maximum: value.max(1.0),
            action: "gltfSetProperty",
            args: vec![("id", id.clone()), ("field", "weight".into()), ("row", at.to_string())],
        })
        .collect()
}

fn select_node(key: String, caption: String, node: usize) -> Row {
    let targets = format!(r#"[{{"granularity":"{GRANULARITY}","id":"{}"}}]"#, entity_id("node", node));
    Row::Button { key, caption, action: "interactionSelect", args: vec![("domainId", DOMAIN.to_string()), ("targets", targets), ("merge", "replace".into()), ("method", "pick".into())] }
}

/// 🩻️ Name, joint count, skeleton root and joints of skin `skin`; a joint selects its node.
pub(super) fn skin_rows(document: &GltfDocument, skin: usize, locale: Locale) -> Vec<Row> {
    let Some(record) = document.skins.get(skin) else { return Vec::new() };
    let name = |node: usize| document.nodes.get(node).and_then(|node| node.name.clone()).unwrap_or_else(|| format!("{} {node}", text(locale, "Node", "Knoten")));
    let mut rows = vec![
        fact(locale, "Skin", "Skin", record.name.clone().unwrap_or_else(|| skin.to_string())),
        fact(locale, "Joint count", "Anzahl Gelenke", record.joints.len()),
    ];
    rows.push(match record.skeleton {
        Some(root) => select_node("skin.skeleton".into(), format!("{}: {}", text(locale, "Skeleton root", "Skelettwurzel"), name(root)), root),
        None => fact(locale, "Skeleton root", "Skelettwurzel", text(locale, "Not set", "Nicht festgelegt")),
    });
    rows.extend(record.joints.iter().enumerate().map(|(at, joint)| select_node(format!("skin.joint.{at}"), format!("{} {at}: {}", text(locale, "Joint", "Gelenk"), name(*joint)), *joint)));
    rows
}
