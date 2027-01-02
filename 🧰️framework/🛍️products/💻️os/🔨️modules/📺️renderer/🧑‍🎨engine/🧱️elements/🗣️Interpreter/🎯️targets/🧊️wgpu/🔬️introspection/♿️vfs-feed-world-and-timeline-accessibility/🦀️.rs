//! ♿️ Vfs, feed, world and timeline accessibility: the vfs, block list, event feed, world3d and graph timeline accessibility entries and nodes. See [`super`].

use super::*;

//#region 🔬️Introspection
//#region 🔬️IntrospectionBuilders
pub struct VfsAccessibilityEntry {
    pub scene_node: NodeId,
    pub host_id: String,
    pub depth: usize,
    pub control: semio_renderer_wgpu_scene_state::VfsAccessibilityControl,
}

fn collect_vfs_accessibility_entries(tree: &semio_ui_retained_tree::tree::UiTree, node: NodeId, depth: usize, entries: &mut Vec<VfsAccessibilityEntry>) {
    let Some(retained) = tree.node(node) else { return };
    if let UiNode::ComponentScene(scene) = &retained.spec.0 {
        if scene.component_kind == semio_ui_declaration::ui::SurfaceKind::VirtualFileSystem && scene.presence.visible() && !semio_renderer_wgpu_scene_state::scene_host_retiring(&scene.host_id) {
            entries.extend(semio_renderer_wgpu_scene_feeds::accepted_vfs_accessibility_controls(&scene.host_id).into_iter().map(|control| VfsAccessibilityEntry { scene_node: node, host_id: scene.host_id.clone(), depth: depth.saturating_add(1), control }));
        }
    }
    if depth >= semio_ui_wgpu_hosting::accessibility::UI_ACCESSIBILITY_PROJECTION_DEPTH {
        return;
    }
    for child in tree.children(node) {
        collect_vfs_accessibility_entries(tree, child, depth.saturating_add(1), entries);
    }
}

pub fn vfs_accessibility_entries(tree: &semio_ui_retained_tree::tree::UiTree) -> Vec<VfsAccessibilityEntry> {
    let mut entries = Vec::new();
    if let Some(root) = tree.root {
        collect_vfs_accessibility_entries(tree, root, 0, &mut entries);
    }
    entries
}

pub(super) fn append_vfs_accessibility_nodes(window_id: &str, tree: &semio_ui_retained_tree::tree::UiTree, nodes: &mut Vec<ui_contract::AccessibilityProjectionNode>) {
    let focus = focused_vfs_control();
    for entry in vfs_accessibility_entries(tree) {
        if nodes.len() >= ui_contract::UI_DOCUMENT_NODES {
            break;
        }
        let focused = focus.as_ref().is_some_and(|focus| focus.0 == window_id && focus.2 == entry.scene_node && focus.3 == entry.host_id && focus.4.row_id == entry.control.row_id && focus.4.kind == entry.control.kind);
        nodes.push(ui_contract::AccessibilityProjectionNode {
            language: None,
            value_step: None,
            invalid: false,
            set_size: None,
            pos_in_set: None,
            tone: None,
            node_id: scene_virtual_accessibility_node_id(&entry.control.key),
            key: entry.control.key,
            role: "button".into(),
            depth: entry.depth,
            label: Some(entry.control.label),
            description: None,
            live: ui_contract::liveness_name(ui_contract::Liveness::Off).into(),
            shortcut: None,
            hidden: false,
            disabled: false,
            focusable: true,
            tabbable: true,
            actionable: true,
            focused,
            checked: None,
            pressed: None,
            selected: None,
            expanded: entry.control.expanded,
            editable: false,
            multiline: false,
            controls: None,
            active_descendant: None,
            level: None, multiselectable: false,
            rect: Some([entry.control.rect.x, entry.control.rect.y, entry.control.rect.w, entry.control.rect.h]),
            value_min: None,
            value_max: None,
            value_now: None,
            value_text: None,
            busy: false, sort: None,
        });
    }
}

pub struct BlockListAccessibilityEntry {
    pub scene_node: NodeId,
    pub host_id: String,
    pub depth: usize,
    pub control: semio_renderer_wgpu_scene_state::BlockListAccessibilityControl,
}

fn collect_block_list_accessibility_entries(tree: &semio_ui_retained_tree::tree::UiTree, node: NodeId, depth: usize, entries: &mut Vec<BlockListAccessibilityEntry>) {
    let Some(retained) = tree.node(node) else { return };
    if let UiNode::ComponentScene(scene) = &retained.spec.0 {
        if scene.component_kind == semio_ui_declaration::ui::SurfaceKind::BlockList && scene.presence.visible() && !semio_renderer_wgpu_scene_state::scene_host_retiring(&scene.host_id) {
            entries.extend(semio_renderer_wgpu_scene_feeds::accepted_block_list_accessibility_controls(&scene.host_id).into_iter().map(|control| BlockListAccessibilityEntry {
                scene_node: node,
                host_id: scene.host_id.clone(),
                depth: depth.saturating_add(1),
                control,
            }));
        }
    }
    if depth >= semio_ui_wgpu_hosting::accessibility::UI_ACCESSIBILITY_PROJECTION_DEPTH {
        return;
    }
    for child in tree.children(node) {
        collect_block_list_accessibility_entries(tree, child, depth.saturating_add(1), entries);
    }
}

pub fn block_list_accessibility_entries(tree: &semio_ui_retained_tree::tree::UiTree) -> Vec<BlockListAccessibilityEntry> {
    let mut entries = Vec::new();
    if let Some(root) = tree.root {
        collect_block_list_accessibility_entries(tree, root, 0, &mut entries);
    }
    entries
}

pub(super) fn append_block_list_accessibility_nodes(tree: &semio_ui_retained_tree::tree::UiTree, nodes: &mut Vec<ui_contract::AccessibilityProjectionNode>) {
    for entry in block_list_accessibility_entries(tree) {
        if nodes.len() >= ui_contract::UI_DOCUMENT_NODES {
            break;
        }
        nodes.push(ui_contract::AccessibilityProjectionNode {
            language: None,
            value_step: None,
            invalid: false,
            set_size: None,
            pos_in_set: None,
            tone: None,
            node_id: scene_virtual_accessibility_node_id(&entry.control.key),
            key: entry.control.key,
            role: "button".into(),
            depth: entry.depth,
            label: Some(entry.control.label),
            description: None,
            live: ui_contract::liveness_name(ui_contract::Liveness::Off).into(),
            shortcut: None,
            hidden: false,
            disabled: false,
            focusable: true,
            tabbable: true,
            actionable: true,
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
            rect: Some([entry.control.rect.x, entry.control.rect.y, entry.control.rect.w, entry.control.rect.h]),
            value_min: None,
            value_max: None,
            value_now: None,
            value_text: None,
            busy: false, sort: None,
        });
    }
}

pub struct EventFeedAccessibilityEntry {
    pub scene_node: NodeId,
    pub host_id: String,
    pub depth: usize,
    pub control: semio_renderer_wgpu_scene_state::EventFeedAccessibilityControl,
}

fn collect_event_feed_accessibility_entries(tree: &semio_ui_retained_tree::tree::UiTree, node: NodeId, depth: usize, entries: &mut Vec<EventFeedAccessibilityEntry>) {
    let Some(retained) = tree.node(node) else { return };
    if let UiNode::ComponentScene(scene) = &retained.spec.0 {
        if scene.component_kind == semio_ui_declaration::ui::SurfaceKind::EventFeed && scene.presence.visible() && !semio_renderer_wgpu_scene_state::scene_host_retiring(&scene.host_id) {
            entries.extend(semio_renderer_wgpu_scene_feeds::accepted_event_feed_accessibility_controls(&scene.host_id).into_iter().map(|control| EventFeedAccessibilityEntry {
                scene_node: node,
                host_id: scene.host_id.clone(),
                depth: depth.saturating_add(1),
                control,
            }));
        }
    }
    if depth >= semio_ui_wgpu_hosting::accessibility::UI_ACCESSIBILITY_PROJECTION_DEPTH {
        return;
    }
    for child in tree.children(node) {
        collect_event_feed_accessibility_entries(tree, child, depth.saturating_add(1), entries);
    }
}

pub fn event_feed_accessibility_entries(tree: &semio_ui_retained_tree::tree::UiTree) -> Vec<EventFeedAccessibilityEntry> {
    let mut entries = Vec::new();
    if let Some(root) = tree.root {
        collect_event_feed_accessibility_entries(tree, root, 0, &mut entries);
    }
    entries
}

fn collect_world3d_accessibility_entries(tree: &semio_ui_retained_tree::tree::UiTree, node: NodeId, depth: usize, entries: &mut Vec<(usize, semio_renderer_wgpu_scene_state::World3dAccessibilityControl)>) {
    let Some(retained) = tree.node(node) else { return };
    if let UiNode::ComponentScene(scene) = &retained.spec.0 {
        if scene.component_kind == semio_ui_declaration::ui::SurfaceKind::World3d && scene.presence.visible() && !semio_renderer_wgpu_scene_state::scene_host_retiring(&scene.host_id) {
            entries.extend(semio_renderer_wgpu_scene_feeds::accepted_world3d_accessibility_controls(&scene.host_id).into_iter().map(|control| (depth.saturating_add(1), control)));
        }
    }
    if depth >= semio_ui_wgpu_hosting::accessibility::UI_ACCESSIBILITY_PROJECTION_DEPTH {
        return;
    }
    for child in tree.children(node) {
        collect_world3d_accessibility_entries(tree, child, depth.saturating_add(1), entries);
    }
}

/// ♿️ Publishes the modelling overlays of every visible world surface (annotation list, scalar-field legend, mismatch status) as read-only nodes of the accessibility mirror;
/// the mismatch status is a polite live region so a screen reader announces it.
pub(super) fn append_world3d_accessibility_nodes(tree: &semio_ui_retained_tree::tree::UiTree, nodes: &mut Vec<ui_contract::AccessibilityProjectionNode>) {
    let mut entries = Vec::new();
    if let Some(root) = tree.root {
        collect_world3d_accessibility_entries(tree, root, 0, &mut entries);
    }
    for (depth, control) in entries {
        if nodes.len() >= ui_contract::UI_DOCUMENT_NODES {
            break;
        }
        nodes.push(ui_contract::AccessibilityProjectionNode {
            language: None,
            value_step: None,
            invalid: false,
            set_size: None,
            pos_in_set: None,
            tone: None,
            node_id: scene_virtual_accessibility_node_id(&control.key),
            key: control.key,
            role: control.role.into(),
            depth: depth.saturating_add(usize::from(control.depth)),
            label: Some(control.label),
            description: None,
            live: ui_contract::liveness_name(if control.polite { ui_contract::Liveness::Polite } else { ui_contract::Liveness::Off }).into(),
            shortcut: None,
            hidden: false,
            disabled: false,
            focusable: false,
            tabbable: false,
            actionable: false,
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
            rect: None,
            value_min: None,
            value_max: None,
            value_now: None,
            value_text: None,
            busy: false, sort: None,
        });
    }
}

pub(super) fn append_event_feed_accessibility_nodes(tree: &semio_ui_retained_tree::tree::UiTree, nodes: &mut Vec<ui_contract::AccessibilityProjectionNode>) {
    for entry in event_feed_accessibility_entries(tree) {
        if nodes.len() >= ui_contract::UI_DOCUMENT_NODES {
            break;
        }
        let actionable = entry.control.action.is_some();
        nodes.push(ui_contract::AccessibilityProjectionNode {
            language: None,
            value_step: None,
            invalid: false,
            set_size: None,
            pos_in_set: None,
            tone: None,
            node_id: scene_virtual_accessibility_node_id(&entry.control.key),
            key: entry.control.key,
            role: if actionable { "button" } else { "paragraph" }.into(),
            depth: entry.depth,
            label: Some(entry.control.label),
            description: None,
            live: ui_contract::liveness_name(ui_contract::Liveness::Off).into(),
            shortcut: None,
            hidden: false,
            disabled: false,
            focusable: actionable,
            tabbable: actionable,
            actionable,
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
            rect: Some([entry.control.rect.x, entry.control.rect.y, entry.control.rect.w, entry.control.rect.h]),
            value_min: None,
            value_max: None,
            value_now: None,
            value_text: None,
            busy: false, sort: None,
        });
    }
}

pub struct GraphTimelineAccessibilityEntry {
    pub scene_node: NodeId,
    pub host_id: String,
    pub depth: usize,
    pub control: semio_renderer_wgpu_scene_state::GraphTimelineAccessibilityControl,
}

fn collect_graph_timeline_accessibility_entries(tree: &semio_ui_retained_tree::tree::UiTree, node: NodeId, depth: usize, entries: &mut Vec<GraphTimelineAccessibilityEntry>) {
    let Some(retained) = tree.node(node) else { return };
    if let UiNode::ComponentScene(scene) = &retained.spec.0 {
        if scene.component_kind == semio_ui_declaration::ui::SurfaceKind::GraphTimeline && scene.presence.visible() && !semio_renderer_wgpu_scene_state::scene_host_retiring(&scene.host_id) {
            entries.extend(semio_renderer_wgpu_scene_feeds::accepted_graph_timeline_accessibility_controls(&scene.host_id).into_iter().map(|control| GraphTimelineAccessibilityEntry {
                scene_node: node,
                host_id: scene.host_id.clone(),
                depth: depth.saturating_add(1),
                control,
            }));
        }
    }
    if depth >= semio_ui_wgpu_hosting::accessibility::UI_ACCESSIBILITY_PROJECTION_DEPTH {
        return;
    }
    for child in tree.children(node) {
        collect_graph_timeline_accessibility_entries(tree, child, depth.saturating_add(1), entries);
    }
}

pub fn graph_timeline_accessibility_entries(tree: &semio_ui_retained_tree::tree::UiTree) -> Vec<GraphTimelineAccessibilityEntry> {
    let mut entries = Vec::new();
    if let Some(root) = tree.root {
        collect_graph_timeline_accessibility_entries(tree, root, 0, &mut entries);
    }
    entries
}

pub(super) fn append_graph_timeline_accessibility_nodes(tree: &semio_ui_retained_tree::tree::UiTree, nodes: &mut Vec<ui_contract::AccessibilityProjectionNode>) {
    for entry in graph_timeline_accessibility_entries(tree) {
        if nodes.len() >= ui_contract::UI_DOCUMENT_NODES {
            break;
        }
        nodes.push(ui_contract::AccessibilityProjectionNode {
            language: None,
            value_step: None,
            invalid: false,
            set_size: None,
            pos_in_set: None,
            tone: None,
            node_id: scene_virtual_accessibility_node_id(&entry.control.key),
            key: entry.control.key,
            role: "button".into(),
            depth: entry.depth,
            label: Some(entry.control.label),
            description: None,
            live: ui_contract::liveness_name(ui_contract::Liveness::Off).into(),
            shortcut: None,
            hidden: false,
            disabled: false,
            focusable: true,
            tabbable: true,
            actionable: true,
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
            rect: Some([entry.control.rect.x, entry.control.rect.y, entry.control.rect.w, entry.control.rect.h]),
            value_min: None,
            value_max: None,
            value_now: None,
            value_text: None,
            busy: false, sort: None,
        });
    }
}
//#endregion 🔬️IntrospectionBuilders
//#endregion 🔬️Introspection

/// 🌳️ One node of a canvas2d outline: a layer or point option that toggles its selection, or the polite selection summary.
pub struct CanvasOutlineAccessibilityEntry {
    pub scene_node: NodeId,
    pub depth: usize,
    pub key: String,
    pub label: String,
    pub selected: Option<bool>,
    pub place: Option<(usize, usize)>,
    pub tabbable: bool,
    pub host_id: String,
    pub action: Option<semio_ui_declaration::layout::ActionDescriptor>,
}

fn canvas_outline_of(scene: &semio_ui_declaration::ui::UiComponentSceneNode, scene_node: NodeId, depth: usize, entries: &mut Vec<CanvasOutlineAccessibilityEntry>) {
    let Some(canvas) = scene.canvas_2d.as_ref() else { return };
    let records = semio_renderer_wgpu_scene_state::canvas_meta_layers(canvas);
    let Some(outline) = records.iter().find(|record| record["outline"].is_object()).map(|record| &record["outline"]) else { return };
    let text = |value: &serde_json::Value| value.as_str().unwrap_or_default().to_string();
    let number = |value: &serde_json::Value| value.as_f64().unwrap_or_default() as usize;
    let (total, offset) = (number(&outline["total"]), number(&outline["offset"]));
    let rows = outline["rows"].as_array().map(Vec::as_slice).unwrap_or_default();
    let entry_point = rows.iter().position(|row| row["selected"] == true).unwrap_or(0);
    entries.push(CanvasOutlineAccessibilityEntry { scene_node, depth, key: format!("{}::outline-list", scene.host_id), label: text(&outline["label"]), selected: None, place: None, tabbable: false, host_id: scene.host_id.clone(), action: None });
    for (index, row) in rows.iter().enumerate() {
        let targets = serde_json::json!([{ "granularity": outline["granularity"], "id": row["id"] }]).to_string();
        let args = semio_framework::dsl_value!({ "surfaceId": scene.surface_id.clone(), "domainId": text(&outline["domainId"]), "targets": targets, "merge": "invertive", "method": "pick" });
        entries.push(CanvasOutlineAccessibilityEntry {
            scene_node,
            depth: depth.saturating_add(1),
            key: format!("{}::outline::{}", scene.host_id, text(&row["id"])),
            label: text(&row["label"]),
            selected: Some(row["selected"] == true),
            place: Some((offset + index + 1, total)),
            tabbable: index == entry_point,
            host_id: scene.host_id.clone(),
            action: Some(semio_ui_declaration::layout::ActionDescriptor { controller_id: scene.controller_id.clone(), action: "interactionSelect".to_string(), args: Some(args) }),
        });
    }
    let page = &outline["page"];
    let step = number(&page["step"]);
    for (way, edge, to, label) in [("earlier", &outline["before"], offset.saturating_sub(step), &page["earlier"]), ("later", &outline["after"], offset.saturating_add(step), &page["later"])] {
        if edge.is_null() {
            continue;
        }
        let kept = page["keep"].as_array().into_iter().flatten().map(text).chain(std::iter::once(format!("outline:{to}:{}", text(&page["anchor"]))));
        let targets = serde_json::Value::Array(kept.map(|id| serde_json::json!({ "granularity": page["granularity"], "id": id })).collect()).to_string();
        let args = semio_framework::dsl_value!({ "surfaceId": scene.surface_id.clone(), "domainId": text(&page["domainId"]), "targets": targets, "merge": "replace", "method": "pick" });
        entries.push(CanvasOutlineAccessibilityEntry {
            scene_node,
            depth: depth.saturating_add(1),
            key: format!("{}::outline::page-{way}", scene.host_id),
            label: text(label),
            selected: Some(false),
            place: None,
            tabbable: false,
            host_id: scene.host_id.clone(),
            action: Some(semio_ui_declaration::layout::ActionDescriptor { controller_id: scene.controller_id.clone(), action: "interactionSelect".to_string(), args: Some(args) }),
        });
    }
    entries.push(CanvasOutlineAccessibilityEntry { scene_node, depth, key: format!("{}::outline-summary", scene.host_id), label: text(&outline["summary"]), selected: None, place: None, tabbable: false, host_id: scene.host_id.clone(), action: None });
}

fn collect_canvas_outline_accessibility_entries(tree: &semio_ui_retained_tree::tree::UiTree, node: NodeId, depth: usize, entries: &mut Vec<CanvasOutlineAccessibilityEntry>) {
    let Some(retained) = tree.node(node) else { return };
    if let UiNode::ComponentScene(scene) = &retained.spec.0 {
        if scene.component_kind == semio_ui_declaration::ui::SurfaceKind::Canvas2d && scene.presence.visible() && !semio_renderer_wgpu_scene_state::scene_host_retiring(&scene.host_id) {
            canvas_outline_of(scene, node, depth.saturating_add(1), entries);
        }
    }
    if depth >= semio_ui_wgpu_hosting::accessibility::UI_ACCESSIBILITY_PROJECTION_DEPTH {
        return;
    }
    for child in tree.children(node) {
        collect_canvas_outline_accessibility_entries(tree, child, depth.saturating_add(1), entries);
    }
}

pub fn canvas_outline_accessibility_entries(tree: &semio_ui_retained_tree::tree::UiTree) -> Vec<CanvasOutlineAccessibilityEntry> {
    let mut entries = Vec::new();
    if let Some(root) = tree.root {
        collect_canvas_outline_accessibility_entries(tree, root, 0, &mut entries);
    }
    entries
}

pub(super) fn append_canvas_outline_accessibility_nodes(tree: &semio_ui_retained_tree::tree::UiTree, nodes: &mut Vec<ui_contract::AccessibilityProjectionNode>) {
    for entry in canvas_outline_accessibility_entries(tree) {
        if nodes.len() >= ui_contract::UI_DOCUMENT_NODES {
            break;
        }
        let actionable = entry.action.is_some();
        let list = entry.key.ends_with("::outline-list");
        nodes.push(ui_contract::AccessibilityProjectionNode {
            language: None,
            value_step: None,
            invalid: false,
            set_size: entry.place.map(|(_, total)| total),
            pos_in_set: entry.place.map(|(index, _)| index),
            tone: None,
            node_id: scene_virtual_accessibility_node_id(&entry.key),
            key: entry.key,
            role: if actionable { "option" } else if list { "listbox" } else { "status" }.into(),
            depth: entry.depth,
            label: Some(entry.label),
            description: None,
            live: ui_contract::liveness_name(if actionable || list { ui_contract::Liveness::Off } else { ui_contract::Liveness::Polite }).into(),
            shortcut: None,
            hidden: false,
            disabled: false,
            focusable: actionable,
            tabbable: entry.tabbable,
            actionable,
            focused: false,
            checked: None,
            pressed: None,
            selected: entry.selected,
            expanded: None,
            editable: false,
            multiline: false,
            controls: None,
            active_descendant: None,
            level: None, multiselectable: list,
            rect: None,
            value_min: None,
            value_max: None,
            value_now: None,
            value_text: None,
            busy: false, sort: None,
        });
    }
}
