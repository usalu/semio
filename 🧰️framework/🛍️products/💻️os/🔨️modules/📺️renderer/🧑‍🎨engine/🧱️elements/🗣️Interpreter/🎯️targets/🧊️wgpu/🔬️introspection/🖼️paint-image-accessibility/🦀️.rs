//! 🖼️ The accessible status, progress and control of a paint surface that still misses a picture. See [`super`].

use super::*;

fn paint_image_node(key: String, role: &str, depth: usize, label: String, rect: [f32; 4]) -> ui_contract::AccessibilityProjectionNode {
    ui_contract::AccessibilityProjectionNode { node_id: scene_virtual_accessibility_node_id(&key), key, role: role.into(), depth, label: Some(label), rect: Some(rect), live: ui_contract::liveness_name(ui_contract::Liveness::Off).into(), ..Default::default() }
}

fn collect_paint_image_nodes(tree: &semio_ui_retained_tree::tree::UiTree, node: NodeId, depth: usize, nodes: &mut Vec<ui_contract::AccessibilityProjectionNode>) {
    if nodes.len() + 3 > ui_contract::UI_DOCUMENT_NODES {
        return;
    }
    let Some(retained) = tree.node(node) else { return };
    if let UiNode::ComponentScene(scene) = &retained.spec.0 {
        if scene.component_kind == semio_ui_declaration::ui::SurfaceKind::Paint2d && scene.presence.visible() && !semio_renderer_wgpu_scene_state::scene_host_retiring(&scene.host_id) {
            if let Some(notice) = semio_renderer_wgpu_scene_state::paint_image_notice(&scene.surface_id, &scene.host_id) {
                let depth = depth.saturating_add(1);
                let mut status = paint_image_node(format!("{}.paint.images", scene.host_id), "status", depth, notice.message.clone(), notice.rect);
                status.live = ui_contract::liveness_name(ui_contract::Liveness::Polite).into();
                nodes.push(status);
                if let Some(percent) = notice.percent {
                    let mut progress = paint_image_node(format!("{}.paint.images.progress", scene.host_id), "progressbar", depth, notice.message.clone(), notice.rect);
                    (progress.value_min, progress.value_max, progress.value_now, progress.busy) = (Some(0.0), Some(100.0), Some(f64::from(percent)), true);
                    nodes.push(progress);
                }
                if let Some((action, rect)) = notice.button {
                    let mut button = paint_image_node(format!("{}.paint.images.toggle", scene.host_id), "button", depth, action.to_owned(), rect);
                    (button.focusable, button.tabbable, button.actionable) = (true, true, true);
                    nodes.push(button);
                }
            }
        }
    }
    if depth >= semio_ui_wgpu_hosting::accessibility::UI_ACCESSIBILITY_PROJECTION_DEPTH {
        return;
    }
    for child in tree.children(node) {
        collect_paint_image_nodes(tree, child, depth.saturating_add(1), nodes);
    }
}

pub(super) fn append_paint_image_accessibility_nodes(tree: &semio_ui_retained_tree::tree::UiTree, nodes: &mut Vec<ui_contract::AccessibilityProjectionNode>) {
    if let Some(root) = tree.root {
        collect_paint_image_nodes(tree, root, 0, nodes);
    }
}
