//! 🗒️ Comments and frames under the pointer and the keyboard: a preview while the button is held, the edit rows React
//! dispatches on release, the selection a click publishes and the keys of the focused annotation. See [`super`].

use super::*;
use semio_os_node_graph::{annotation_create_row, annotation_follow_rows, annotation_key_intent, annotation_members, annotation_press, clamp_annotation_size, AnnotationIntent, AnnotationPart, AnnotationRect, CanvasAnnotation};
use std::borrow::Cow;

const DRAG_PX: f64 = 3.0;

/// ✋️ The one annotation gesture in flight.
#[derive(Clone)]
pub(super) struct AnnotationGesture {
    surface_id: String,
    part: AnnotationPart,
    id: String,
    frame: bool,
    rect: AnnotationRect,
    members: std::rc::Rc<Vec<String>>,
    ghosts: std::rc::Rc<Vec<AnnotationRect>>,
    start: (f64, f64),
    delta: (f64, f64),
    zoom: f64,
    serial: u64,
}

impl AnnotationGesture {
    /// 👻️ Where the nodes a dragged frame carries will land, so the drag shows them before the edit arrives.
    pub(super) fn ghost_nodes(&self) -> impl Iterator<Item = AnnotationRect> + '_ {
        let (moving, (dx, dy)) = (self.part == AnnotationPart::Move && self.delta != (0.0, 0.0), self.delta);
        self.ghosts.iter().filter(move |_| moving).map(move |rect| AnnotationRect { left: rect.left + dx, top: rect.top + dy, ..*rect })
    }

    /// 👻️ `annotation` as the gesture would leave it.
    pub(super) fn applied<'a>(&self, annotation: &'a CanvasAnnotation) -> Cow<'a, CanvasAnnotation> {
        let resized = self.part == AnnotationPart::Resize;
        if (resized && annotation.id != self.id) || (!resized && !self.members.contains(&annotation.id)) {
            return Cow::Borrowed(annotation);
        }
        let mut moved = annotation.clone();
        if resized {
            moved.rect.width = clamp_annotation_size(self.rect.width + self.delta.0);
            moved.rect.height = clamp_annotation_size(self.rect.height + self.delta.1);
        } else {
            moved.rect.left += self.delta.0;
            moved.rect.top += self.delta.1;
        }
        Cow::Owned(moved)
    }
}

thread_local! {
    static GESTURE: std::cell::RefCell<Option<AnnotationGesture>> = const { std::cell::RefCell::new(None) };
    static SERIAL: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    static FOCUS: std::cell::RefCell<Option<(String, String)>> = const { std::cell::RefCell::new(None) };
}

fn next_serial() -> u64 {
    SERIAL.with(|serial| {
        serial.set(serial.get() + 1);
        serial.get()
    })
}

/// 🎯️ The comment or frame of `surface_id` the keyboard acts on.
pub(super) fn focused_annotation(surface_id: &str) -> Option<String> {
    FOCUS.with(|cell| cell.borrow().as_ref().filter(|(surface, _)| surface == surface_id).map(|(_, id)| id.clone()))
}

fn focus_annotation(surface_id: &str, id: Option<String>) {
    FOCUS.with(|cell| *cell.borrow_mut() = id.map(|id| (surface_id.to_string(), id)));
}

pub(super) fn node_boxes(dag: &flow::dag::DagHost) -> Vec<(String, AnnotationRect)> {
    dag.graph.host_snapshot.nodes.iter().map(|node| (node.id.clone(), AnnotationRect { left: node.x - node.width / 2.0, top: node.y - node.height / 2.0, width: node.width, height: node.height })).collect()
}

/// 👻️ The gesture in flight on `surface_id`.
pub(super) fn annotation_preview(surface_id: &str) -> Option<AnnotationGesture> {
    GESTURE.with(|cell| cell.borrow().as_ref().filter(|gesture| gesture.surface_id == surface_id).cloned())
}

/// ✋️ Takes a press that lands on an annotation and on no node.
pub(super) fn annotation_press_at(surface_id: &str, size: (f64, f64), at: (f64, f64)) -> bool {
    let Some(held) = painted_annotations(surface_id) else { return false };
    let gesture = ENGINE_SURFACES.with(|cell| {
        let map = cell.borrow();
        let entry = map.get(surface_id).filter(|entry| entry.sync_cache.editable)?;
        let (dag, camera) = match entry.node_graph.as_ref()? {
            NodeGraphEngine::Flow(host) => (&host.dag, (host.host_snapshot.camera.x, host.host_snapshot.camera.y, host.host_snapshot.camera.zoom)),
            NodeGraphEngine::Dag(host) => (&host.dag, (host.dag.graph.host_snapshot.camera.x, host.dag.graph.host_snapshot.camera.y, host.dag.graph.host_snapshot.camera.zoom)),
        };
        let point = AnnotationRect { left: (at.0 - size.0 / 2.0) / camera.2 + camera.0, top: (at.1 - size.1 / 2.0) / camera.2 + camera.1, width: 1.0, height: 1.0 };
        if !held.index.near(&point).is_empty() {
            return None;
        }
        let (index, part) = annotation_press(&held.annotations, camera, size, at)?;
        let target = &held.annotations[index];
        let nodes = node_boxes(dag);
        let members = std::rc::Rc::new(annotation_members(target, &nodes, &held.annotations));
        let ghosts = std::rc::Rc::new(nodes.iter().filter(|(id, _)| members.contains(id)).map(|(_, rect)| *rect).collect::<Vec<_>>());
        let serial = next_serial();
        Some(AnnotationGesture { surface_id: surface_id.to_string(), part, id: target.id.clone(), frame: target.frame, rect: target.rect, members, ghosts, start: at, delta: (0.0, 0.0), zoom: camera.2, serial })
    });
    let taken = gesture.is_some();
    let focus = gesture.as_ref().map(|gesture| gesture.id.clone());
    if focused_annotation(surface_id) != focus {
        focus_annotation(surface_id, focus);
        ENGINE_SURFACES.with(|cell| mark_engine_scene_repaint(&mut cell.borrow_mut(), surface_id));
    }
    GESTURE.with(|cell| *cell.borrow_mut() = gesture);
    taken
}

/// 🫳️ Follows the pointer while the gesture holds it.
pub(super) fn annotation_drag(surface_id: &str, at: (f64, f64)) -> bool {
    let dragged = GESTURE.with(|cell| {
        let mut held = cell.borrow_mut();
        let Some(gesture) = held.as_mut().filter(|gesture| gesture.surface_id == surface_id) else { return false };
        let travel = (at.0 - gesture.start.0, at.1 - gesture.start.1);
        let still = gesture.delta == (0.0, 0.0) && travel.0.hypot(travel.1) < DRAG_PX;
        if !still {
            gesture.delta = ((travel.0 / gesture.zoom).round(), (travel.1 / gesture.zoom).round());
        }
        true
    });
    if dragged {
        ENGINE_SURFACES.with(|cell| mark_engine_scene_repaint(&mut cell.borrow_mut(), surface_id));
    }
    dragged
}

/// 🧹️ Drops the gesture without an edit.
pub(super) fn annotation_cancel(surface_id: &str) {
    GESTURE.with(|cell| {
        let mut held = cell.borrow_mut();
        if held.as_ref().is_some_and(|gesture| gesture.surface_id == surface_id) {
            *held = None;
        }
    });
}

/// ✍️ Ends the gesture and dispatches what it did: a click selects the annotation, a drag writes one row, a frame's
/// `moveFrame` however many members it holds, or the new width and height.
pub(super) fn annotation_release_into(surface_id: &str, controller_id: &str, at: (f64, f64), input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) -> Result<bool, semio_ui_action::BoundedActionFault> {
    if !annotation_drag(surface_id, at) {
        return Ok(false);
    }
    let Some(gesture) = annotation_preview(surface_id) else { return Ok(false) };
    annotation_cancel(surface_id);
    if gesture.delta == (0.0, 0.0) {
        if let Some(domain) = node_graph_interaction_domain(surface_id) {
            let targets = node_graph_domain_targets_json(&domain, "node", std::slice::from_ref(&gesture.id))?;
            let parts = [controller_id, "interactionSelect", "domainId", domain.id.as_str(), "targets", targets.as_str(), "merge", "replace", "method", "pick"];
            let mut reservation = input.reserve_actions(1, semio_ui_action::ACTION_ITEM_BYTE_CAPACITY)?;
            reservation.action(controller_id, "interactionSelect", semio_ui_action::checked_action_string_bytes(&parts)?, |builder| {
                builder.begin_object(None)?;
                builder.string(Some("domainId"), &domain.id)?;
                builder.string(Some("targets"), &targets)?;
                builder.string(Some("merge"), "replace")?;
                builder.string(Some("method"), "pick")?;
                builder.end_container()
            })?;
            reservation.publish()?;
        }
        return Ok(true);
    }
    match gesture.part {
        AnnotationPart::Move => {
            let gesture_id = format!("annotation-{}", gesture.serial);
            let operation = if gesture.frame { "moveFrame" } else { "move" };
            let parts = [controller_id, "nodeGraphEdit", "operations", "operation", operation, "gestureId", gesture_id.as_str(), "nodeIds", gesture.id.as_str(), "dx", "dy"];
            let mut reservation = input.reserve_actions(1, semio_ui_action::ACTION_ITEM_BYTE_CAPACITY)?;
            reservation.action(controller_id, "nodeGraphEdit", semio_ui_action::checked_action_string_bytes(&parts)?, |builder| {
                builder.begin_object(None)?;
                builder.begin_array(Some("operations"))?;
                builder.begin_object(None)?;
                builder.string(Some("operation"), operation)?;
                builder.string(Some("gestureId"), &gesture_id)?;
                if gesture.frame {
                    builder.string(Some("nodeId"), &gesture.id)?;
                } else {
                    builder.begin_array(Some("nodeIds"))?;
                    builder.string(None, &gesture.id)?;
                    builder.end_container()?;
                }
                builder.number(Some("dx"), gesture.delta.0)?;
                builder.number(Some("dy"), gesture.delta.1)?;
                builder.end_container()?;
                builder.end_container()?;
                builder.end_container()
            })?;
            reservation.publish()?;
        }
        AnnotationPart::Resize => {
            let sizes = [("width", clamp_annotation_size(gesture.rect.width + gesture.delta.0)), ("height", clamp_annotation_size(gesture.rect.height + gesture.delta.1))];
            let mut reservation = input.reserve_actions(1, semio_ui_action::ACTION_ITEM_BYTE_CAPACITY)?;
            let parts = [controller_id, "nodeGraphEdit", "operations", "operation", "setNodeParam", "nodeId", gesture.id.as_str(), "key", "width", "value", "operation", "setNodeParam", "nodeId", gesture.id.as_str(), "key", "height", "value"];
            let bytes = semio_ui_action::checked_action_string_bytes(&parts)?;
            reservation.action(controller_id, "nodeGraphEdit", bytes, |builder| {
                builder.begin_object(None)?;
                builder.begin_array(Some("operations"))?;
                for (key, value) in sizes {
                    builder.begin_object(None)?;
                    builder.string(Some("operation"), "setNodeParam")?;
                    builder.string(Some("nodeId"), &gesture.id)?;
                    builder.string(Some("key"), key)?;
                    builder.number(Some("value"), value)?;
                    builder.end_container()?;
                }
                builder.end_container()?;
                builder.end_container()
            })?;
            reservation.publish()?;
        }
    }
    Ok(true)
}

/// ⌨️ The actions a key press on a flow canvas means for comments and frames: the focused one's keys, else `c` adds a
/// comment at the view centre and `Shift+C` a frame around the selection. Empty leaves the key to the other chords.
pub fn node_graph_annotation_key(surface_id: &str, controller_id: &str, action: &KeyAction, modifiers: &PointerModifiers, german: bool) -> Vec<ActionDescriptor> {
    let key = match action {
        KeyAction::Char(text) => text.as_str(),
        KeyAction::Backspace => "Backspace",
        KeyAction::Delete => "Delete",
        KeyAction::Enter => "Enter",
        KeyAction::ArrowLeft => "ArrowLeft",
        KeyAction::ArrowRight => "ArrowRight",
        KeyAction::ArrowUp => "ArrowUp",
        KeyAction::ArrowDown => "ArrowDown",
        KeyAction::Function(2) => "F2",
        _ => return Vec::new(),
    };
    let command = modifiers.ctrl || modifiers.meta;
    let held = painted_annotations(surface_id);
    let target = focused_annotation(surface_id).and_then(|id| held.as_ref().and_then(|held| held.annotations.iter().find(|annotation| annotation.id == id)));
    let creates = target.is_none() && !command && !modifiers.alt && key.eq_ignore_ascii_case("c");
    if target.is_none() && !creates {
        return Vec::new();
    }
    let Some((wire, intent)) = ENGINE_SURFACES.with(|cell| {
        let map = cell.borrow();
        let entry = map.get(surface_id).filter(|entry| entry.sync_cache.editable)?;
        let (dag, camera) = match entry.node_graph.as_ref()? {
            NodeGraphEngine::Flow(host) => (&host.dag, (host.host_snapshot.camera.x, host.host_snapshot.camera.y)),
            NodeGraphEngine::Dag(host) => (&host.dag, (host.dag.graph.host_snapshot.camera.x, host.dag.graph.host_snapshot.camera.y)),
        };
        let nodes = node_boxes(dag);
        let selected = dag.graph.selected_node_ids();
        let intent = match (target, held.as_ref()) {
            (Some(target), Some(held)) => {
                let members = annotation_members(target, &nodes, &held.annotations);
                annotation_key_intent(key, modifiers.shift, command, modifiers.alt, target, &members, &selected, &format!("annotation-{}", next_serial()))?
            }
            _ => {
                if !matches!(entry.node_graph.as_ref(), Some(NodeGraphEngine::Flow(_))) {
                    return None;
                }
                let chosen: Vec<AnnotationRect> = nodes.iter().filter(|(id, _)| selected.contains(id)).map(|(_, rect)| *rect).collect();
                let text = match (modifiers.shift, german) {
                    (false, false) => "Comment",
                    (false, true) => "Kommentar",
                    (true, false) => "Frame",
                    (true, true) => "Rahmen",
                };
                AnnotationIntent::Rows(vec![annotation_create_row(modifiers.shift, camera, &chosen, text)])
            }
        };
        Some((entry.surface_id.as_ref()?.as_str().to_string(), intent))
    }) else {
        return Vec::new();
    };
    let domain = node_graph_interaction_domain(surface_id);
    let descriptor = |action: &str, args: Value| ActionDescriptor { controller_id: controller_id.to_string(), action: action.to_string(), args: Some(semio_framework::DslValue::from(args)) };
    let select = |ids: &[String]| {
        let domain = domain.as_ref()?;
        let targets = node_graph_domain_targets_json(domain, "node", ids).ok()?;
        Some(descriptor("interactionSelect", json!({ "domainId": domain.id, "targets": targets, "merge": "replace", "method": "pick" })))
    };
    match intent {
        AnnotationIntent::Edit => target.and_then(|target| select(std::slice::from_ref(&target.id))).into_iter().collect(),
        AnnotationIntent::Copy(ids) => select(&ids).map(|selected| vec![selected, descriptor("copy", json!({}))]).unwrap_or_default(),
        AnnotationIntent::Cut(ids) => select(&ids).map(|selected| vec![selected, descriptor("cut", json!({}))]).unwrap_or_default(),
        AnnotationIntent::Rows(rows) => vec![descriptor("nodeGraphEdit", json!({ "surfaceId": wire, "operations": rows }))],
    }
}

/// 🧹️ Appends to a tidy's `rows` what carries the comments and frames of `surface_id` along; `before` are the node boxes
/// the layout started from.
pub(super) fn annotation_tidy_follow(surface_id: &str, before: &[(String, AnnotationRect)], rows: &mut Value) {
    let (Some(held), Some(rows)) = (painted_annotations(surface_id), rows.as_array_mut()) else { return };
    let Some(gesture_id) = rows.iter().find_map(|row| row["gestureId"].as_str().map(str::to_string)) else { return };
    let follow = annotation_follow_rows(before, &held.annotations, rows, &gesture_id);
    rows.extend(follow);
}
