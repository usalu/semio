//! 🧭️ The drawing tiled map's chrome accessibility: the tile status live region, the Retry button, the readout, measure and focused handle names and the attribution links. See [`super`].

use super::*;
use semio_renderer_wgpu_scene_feeds::{MapChromeNode, MapChromeRole};

pub struct MapChromeAccessibilityEntry {
    pub host_id: String,
    pub depth: usize,
    pub key: String,
    pub node: MapChromeNode,
}

fn collect_map_chrome_entries(tree: &semio_ui_retained_tree::tree::UiTree, node: NodeId, depth: usize, entries: &mut Vec<MapChromeAccessibilityEntry>) {
    let Some(retained) = tree.node(node) else { return };
    if let UiNode::ComponentScene(scene) = &retained.spec.0 {
        if scene.component_kind == semio_ui_declaration::ui::SurfaceKind::TiledMap && scene.presence.visible() && !semio_renderer_wgpu_scene_state::scene_host_retiring(&scene.host_id) {
            for chrome in semio_renderer_wgpu_scene_feeds::map_chrome_nodes(&scene.host_id) {
                entries.push(MapChromeAccessibilityEntry { host_id: scene.host_id.clone(), depth: depth.saturating_add(1), key: format!("{}.map.{}", scene.host_id, chrome.part), node: chrome });
            }
        }
    }
    if depth >= semio_ui_wgpu_hosting::accessibility::UI_ACCESSIBILITY_PROJECTION_DEPTH {
        return;
    }
    for child in tree.children(node) {
        collect_map_chrome_entries(tree, child, depth.saturating_add(1), entries);
    }
}

pub fn map_chrome_accessibility_entries(tree: &semio_ui_retained_tree::tree::UiTree) -> Vec<MapChromeAccessibilityEntry> {
    let mut entries = Vec::new();
    if let Some(root) = tree.root {
        collect_map_chrome_entries(tree, root, 0, &mut entries);
    }
    entries
}

pub(super) fn append_map_chrome_accessibility_nodes(tree: &semio_ui_retained_tree::tree::UiTree, nodes: &mut Vec<ui_contract::AccessibilityProjectionNode>) {
    for entry in map_chrome_accessibility_entries(tree) {
        if nodes.len() >= ui_contract::UI_DOCUMENT_NODES {
            break;
        }
        let (role, live) = match entry.node.role {
            MapChromeRole::Status => ("status", ui_contract::Liveness::Polite),
            MapChromeRole::Text => ("paragraph", ui_contract::Liveness::Off),
            MapChromeRole::Button => ("button", ui_contract::Liveness::Off),
            MapChromeRole::Link => ("link", ui_contract::Liveness::Off),
        };
        let activatable = matches!(entry.node.role, MapChromeRole::Button | MapChromeRole::Link);
        let rect = entry.node.rect;
        nodes.push(ui_contract::AccessibilityProjectionNode {
            language: None,
            value_step: None,
            invalid: false,
            set_size: None,
            pos_in_set: None,
            tone: None,
            node_id: scene_virtual_accessibility_node_id(&entry.key),
            key: entry.key,
            role: role.into(),
            depth: entry.depth,
            label: Some(entry.node.label),
            description: None,
            live: ui_contract::liveness_name(live).into(),
            shortcut: None,
            hidden: false,
            disabled: false,
            focusable: activatable,
            tabbable: activatable,
            actionable: activatable,
            focused: false,
            checked: None,
            pressed: None,
            selected: None,
            expanded: None,
            editable: false,
            multiline: false,
            controls: None,
            active_descendant: None,
            level: None, multiselectable: false,
            rect: Some([rect.x, rect.y, rect.w, rect.h]),
            value_min: None,
            value_max: None,
            value_now: None,
            value_text: None,
            busy: false, sort: None,
        });
    }
}
