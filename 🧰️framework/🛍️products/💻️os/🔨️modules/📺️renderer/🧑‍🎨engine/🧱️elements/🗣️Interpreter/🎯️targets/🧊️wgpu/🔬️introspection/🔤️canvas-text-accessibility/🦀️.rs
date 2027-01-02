//! ♿️ The open canvas text field in the accessibility tree: a focused multiline textbox with its name and typed value.
use super::*;

/// 🔑️ The accessibility key of the field open over the canvas `surface_id`.
pub fn canvas_text_accessibility_key(surface_id: &str) -> String {
    format!("{surface_id}::text-field")
}

fn canvas_depth(tree: &semio_ui_retained_tree::tree::UiTree, node: NodeId, depth: usize, surface_id: &str) -> Option<usize> {
    let retained = tree.node(node)?;
    if let UiNode::ComponentScene(scene) = &retained.spec.0 {
        if scene.component_kind == semio_ui_declaration::ui::SurfaceKind::Canvas2d && scene.surface_id == surface_id && scene.presence.visible() {
            return Some(depth);
        }
    }
    if depth >= semio_ui_wgpu_hosting::accessibility::UI_ACCESSIBILITY_PROJECTION_DEPTH {
        return None;
    }
    tree.children(node).into_iter().find_map(|child| canvas_depth(tree, child, depth.saturating_add(1), surface_id))
}

pub(super) fn append_canvas_text_accessibility_node(tree: &semio_ui_retained_tree::tree::UiTree, nodes: &mut Vec<ui_contract::AccessibilityProjectionNode>) {
    let Some(field) = semio_renderer_wgpu_scene_state::canvas_text_accessibility() else { return };
    let Some(depth) = tree.root.and_then(|root| canvas_depth(tree, root, 0, &field.surface_id)) else { return };
    if nodes.len() >= ui_contract::UI_DOCUMENT_NODES {
        return;
    }
    let key = canvas_text_accessibility_key(&field.surface_id);
    nodes.push(ui_contract::AccessibilityProjectionNode {
        language: None,
        value_step: None,
        invalid: false,
        set_size: None,
        pos_in_set: None,
        tone: None,
        node_id: scene_virtual_accessibility_node_id(&key),
        key,
        role: "textbox".into(),
        depth: depth.saturating_add(1),
        label: Some(field.label),
        description: None,
        live: ui_contract::liveness_name(ui_contract::Liveness::Off).into(),
        shortcut: None,
        hidden: false,
        disabled: false,
        focusable: true,
        tabbable: true,
        actionable: false,
        focused: true,
        checked: None,
        pressed: None,
        selected: None,
        expanded: None,
        editable: true,
        multiline: true,
        controls: None,
        active_descendant: None,
        level: None,
        multiselectable: false,
        rect: field.rect,
        value_min: None,
        value_max: None,
        value_now: None,
        value_text: Some(field.value),
        busy: false,
        sort: None,
    });
}
