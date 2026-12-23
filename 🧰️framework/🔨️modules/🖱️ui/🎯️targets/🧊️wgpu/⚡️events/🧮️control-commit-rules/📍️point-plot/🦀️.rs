//! 📍️ The presses and keys of a retained point plot (`semio.ui.point-plot@1` in an external slot): every drag is one
//! scrub press on the node's change binding, every editing key one released press. See [`super`].

use super::*;
use semio_ui_point_plot::{PlotRect, Point, POINT_PLOT_EXTENSION_ID};
use semio_ui_wgpu_controls::point_plot::{plot_props, plot_rect, PlotProps};

/// 📍️ Whether `node` is a point plot slot.
pub fn is_point_plot(node: &UiNode) -> bool {
    matches!(node, UiNode::ExternalSlot(slot) if slot.body_key == POINT_PLOT_EXTENSION_ID)
}

fn read(tree: &UiTree, id: NodeId) -> Option<(PlotProps, PlotRect)> {
    let UiNode::ExternalSlot(slot) = &tree.node(id)?.spec.0 else { return None };
    if slot.body_key != POINT_PLOT_EXTENSION_ID || slot.presence.state == UiState::Disabled {
        return None;
    }
    let props = plot_props(&slot.params_json).filter(|props| !props.disabled)?;
    Some((props, plot_rect(absolute_rect(tree, id)?)))
}

fn change(tree: &mut UiTree, window_id: &str, id: NodeId, points: &[Point], release: bool) -> Option<FiredAction> {
    tree.mark_dirty(id, semio_ui_retained_tree::tree::NodeFlags::DIRTY_PAINT);
    let UiNode::ExternalSlot(slot) = &tree.node(id)?.spec.0 else { return None };
    let value = DslValue::Array(points.iter().map(|[x, y]| DslValue::Array(vec![DslValue::json_number(*x), DslValue::json_number(*y)])).collect());
    let fired = fired_action(slot.on_change.as_ref()?, Trigger::Change, value)?;
    Some(pressed(tree, window_id, id, fired, release))
}

/// 👇️ A primary press on the plot; `Some` when it added a point and so opened a press.
pub fn point_plot_press(tree: &mut UiTree, window_id: &str, id: NodeId, x: f32, y: f32) -> Option<FiredAction> {
    let (props, rect) = read(tree, id)?;
    let added = tree.node_mut(id)?.state.plot.press(&props.spec, rect, &props.points, [f64::from(x), f64::from(y)]);
    tree.mark_dirty(id, semio_ui_retained_tree::tree::NodeFlags::DIRTY_PAINT);
    change(tree, window_id, id, &added?, false)
}

/// 🫳️ A move of the pressed pointer: one preview tick when a point moved.
pub fn point_plot_drag(tree: &mut UiTree, window_id: &str, id: NodeId, x: f32, y: f32) -> Option<FiredAction> {
    let (props, rect) = read(tree, id)?;
    let moved = tree.node_mut(id)?.state.plot.drag_to(&props.spec, rect, [f64::from(x), f64::from(y)])?;
    change(tree, window_id, id, &moved, false)
}

/// 👆️ The release of the press: the one commit of a drag that changed the points.
pub fn point_plot_release(tree: &mut UiTree, window_id: &str, id: NodeId) -> Option<FiredAction> {
    let points = tree.node_mut(id)?.state.plot.release()?;
    change(tree, window_id, id, &points, true)
}

/// ⌨️ One key on the focused plot: `None` when the plot does not take it (Tab past its ends, any other key). Escape is
/// taken only while a drag is open, which it drops.
pub fn point_plot_key(tree: &mut UiTree, window_id: &str, id: NodeId, key: &str, shift: bool) -> Option<Option<FiredAction>> {
    let (props, _) = read(tree, id)?;
    let node = tree.node_mut(id)?;
    if key == "Escape" {
        if !node.state.plot.dragging() {
            return None;
        }
        node.state.plot.cancel();
        tree.mark_dirty(id, semio_ui_retained_tree::tree::NodeFlags::DIRTY_PAINT);
        return Some(cancelled_press(tree, id, "blur"));
    }
    let edited = node.state.plot.key(&props.spec, &props.points, key, shift)?;
    tree.mark_dirty(id, semio_ui_retained_tree::tree::NodeFlags::DIRTY_PAINT);
    Some(edited.and_then(|points| change(tree, window_id, id, &points, true)))
}

/// 🚪️ Keyboard focus entering the plot selects the point the walk arrives at: the first forwards, the last backwards.
pub fn point_plot_focus_entered(tree: &mut UiTree, id: NodeId, backwards: bool) {
    let Some((props, _)) = read(tree, id) else { return };
    let Some(node) = tree.node_mut(id) else { return };
    node.state.plot.selected = if backwards { node.state.plot.points(&props.points).len().saturating_sub(1) } else { 0 };
}
