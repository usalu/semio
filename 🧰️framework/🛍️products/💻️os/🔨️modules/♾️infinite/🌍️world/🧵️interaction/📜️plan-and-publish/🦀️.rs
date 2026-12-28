//! 📜️ World3d interaction plans: camera settle, wheel, drag and paint plans, plan publication and the active census.

use super::*;

//#region 🧵️WorldInteractionTransaction
//#region 🧵️WorldInteractionTransaction
/** 🧭️ The plan a settled gesture owes: the classified `noteWorldNavigation` when a navigation
 * actually started AND moved the camera, then the one `setCamera` every pointer-up owes — in that
 * order, because React's `onNavigationGestures` is immediate and its `reportCamera` is debounced.
 * See [`WorldCameraSync`] for the reference's own two conditions; `None` when nothing is owed. */
/** 👻️ Whether this surface has a hover PUBLISHED to the guest — the only thing a pointer leave has
 * to answer. The renderer asks before it enqueues one, so a pointer travelling over chrome costs the
 * bounded intent queue nothing once the hover is clear (React's canvas receives no move at all while
 * the pointer is over a DOM layer above it). */
pub fn world3d_hover_is_published(selection_state: &WorldSelectionState) -> bool {
    selection_state.has_published_pointer_instance_hover() || selection_state.hovered_vortex_id.is_some() || selection_state.hovered_component_id.is_some() || selection_state.hovered_component_object_id.is_some() || selection_state.hovered_component_mode.is_some()
}

/** 🚪️ Whether this surface owes a pointer leave for its published or queued hover.
 *
 * 🩸️ Without the queued term, a frame-driven clear re-enqueues one leave per frame: the published
 * hover only goes clear when the leave is ANSWERED, and while the leave sits behind the rest of the
 * queue the predicate stays true. Measured live at `context-menu` — `queued=64 blocked=true` on
 * `puzzle3d-main-perspective`, the bounded intent queue full of identical leaves, then
 * `bounded frame input action authority faulted` and a dead page
 * (ticket 26/09/17/WGPU-RENDERER-REACT-PARITY, `🗑️generated/w13c-parity-run-20`). */
pub fn world3d_hover_clear_is_owed(selection_state: &WorldSelectionState, authority_state: &WorldAuthorityState) -> bool {
    let Some(authority) = authority_state.interaction_authority.as_ref() else { return false };
    let queued = authority.blocked.filter(|intent| matches!(intent.phase, WorldInteractionPhase::PointerMove | WorldInteractionPhase::PointerLeave))
        .map(|intent| intent.phase).or_else(|| authority.queue.latest_hover_boundary());
    match queued {
        Some(WorldInteractionPhase::PointerLeave) => false,
        Some(WorldInteractionPhase::PointerMove) => true,
        _ => selection_state.local_instance_hover || selection_state.tool_pick.hover.is_some() || authority.tool_hover.is_some() || world3d_hover_is_published(selection_state),
    }
}

/** 🚪️ The clear a [`WorldInteractionPhase::PointerLeave`] owes, in whichever hover lane this
 * surface currently publishes: `interactionHover` with empty targets in component mode, `worldVortexHover` with a
 * null `fullId` under the brush/vertex utilities, and `interactionHover` with empty `targets`
 * otherwise — the same three clears a hover pick that MISSES produces, which is what React gets from
 * r3f's `onPointerOut` (`🌍️world/🎨️r3f/🟦️.tsx`'s `dispatchInstanceHover`).
 *
 * ⚖️ `None` when nothing is published, so a leave over an already-clear surface is retired without a
 * journal entry — React's canvas does not re-clear a hover it never had. */
/// 🧲️ A leave clears whichever hover channel is live — the instance one OR the sub-object pick
/// target one; the `Hover` publish arm with no target clears both.
pub(super) fn plan_world3d_pointer_leave(session_state: &WorldSessionState, selection_state: &WorldSelectionState, generation: u64) -> Option<WorldInteractionPlan> {
    let mut plan = WorldInteractionPlan::new(session_state.interaction_revision, generation);
    let controller = plan.push_string(&session_state.controller_id)?;
    let surface = plan.push_string(&session_state.surface_id)?;
    if let Some(mode) = selection_state.hovered_component_mode.as_deref() {
        let mode = plan.push_string(mode)?;
        let domain = plan.push_string(resolved_domain_id(session_state))?;
        let action = WorldFlatAction { kind: WorldFlatActionKind::Hover, strings: [Some(controller), Some(surface), None, Some(domain), Some(mode), None, None, None], numbers: [0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0] };
        return plan.push_action(action).then_some(plan);
    }
    if selection_state.hovered_vortex_id.is_some() {
        let action = WorldFlatAction { kind: WorldFlatActionKind::VortexHover, strings: [Some(controller), Some(surface), None, None, None, None, None, None], numbers: [0.0; 10] };
        return plan.push_action(action).then_some(plan);
    }
    if !selection_state.has_published_pointer_instance_hover() && selection_state.pick_hover_key.is_none() {
        return None;
    }
    let domain = plan.push_string(resolved_domain_id(session_state))?;
    let mut action = WorldFlatAction { kind: WorldFlatActionKind::Hover, strings: [Some(controller), None, None, Some(domain), None, None, None, None], numbers: [0.0; 10] };
    action.numbers[WORLD_HOVER_LEAVE] = 1.0;
    plan.push_action(action).then_some(plan)
}

const WORLD_HOVER_LEAVE: usize = 4;

pub fn plan_world3d_camera_settle(session_state: &WorldSessionState, camera_state: &WorldCameraState, generation: u64) -> Option<WorldInteractionPlan> {
    if !camera_state.camera_sync.owed {
        return None;
    }
    let camera = camera_state.orbit.to_camera();
    let mut plan = WorldInteractionPlan::new(session_state.interaction_revision, generation);
    let controller = plan.push_string(&session_state.controller_id)?;
    let surface = plan.push_string(&session_state.surface_id)?;
    let gestures = camera_state.camera_sync.start.map(|start| classify_world_navigation_gestures(start, world_navigation_snapshot(camera_state))).unwrap_or([false; 3]);
    if gestures.iter().any(|moved| *moved) {
        let mut numbers = [0.0; 10];
        for (index, moved) in gestures.iter().enumerate() {
            numbers[index] = if *moved { 1.0 } else { 0.0 };
        }
        let navigation = WorldFlatAction { kind: WorldFlatActionKind::Navigation, strings: [Some(controller), Some(surface), None, None, None, None, None, None], numbers };
        if !plan.push_action(navigation) {
            return None;
        }
    }
    let sync = WorldFlatAction {
        kind: WorldFlatActionKind::Camera,
        strings: [Some(controller), Some(surface), None, None, None, None, None, None],
        numbers: [camera.position.x as f64, camera.position.y as f64, camera.position.z as f64, camera.target.x as f64, camera.target.y as f64, camera.target.z as f64, world3d_camera_zoom(&camera), 0.0, 0.0, 0.0],
    };
    plan.push_action(sync).then_some(plan)
}

pub fn plan_world3d_wheel(session_state: &WorldSessionState, camera_state: &WorldCameraState, generation: u64, delta: f32) -> Option<WorldInteractionPlan> {
    let mut next = camera_state.orbit.clone();
    next.zoom(delta);
    let camera = next.to_camera();
    let mut plan = WorldInteractionPlan::new(session_state.interaction_revision, generation);
    let controller = plan.push_string(&session_state.controller_id)?;
    let surface = plan.push_string(&session_state.surface_id)?;
    let action = WorldFlatAction {
        kind: WorldFlatActionKind::CameraLocal,
        strings: [Some(controller), Some(surface), None, None, None, None, None, None],
        numbers: [camera.position.x as f64, camera.position.y as f64, camera.position.z as f64, camera.target.x as f64, camera.target.y as f64, camera.target.z as f64, world3d_camera_zoom(&camera), delta as f64, 0.0, 0.0],
    };
    plan.push_action(action).then_some(plan)
}

/** 🖱️🎯️ The selection a NON-primary press publishes — the twin of React's own "a press selects,
 * whatever the button".
 *
 * React reaches it through R3F, not through a handler of its own: `🌐️World3dHost/🟦️.tsx`'s
 * `handlePointerDown` returns immediately for `event.button !== 0`, but the `<Canvas>`'s
 * `onPointerMissed={handleEmptyClick}` is raised by R3F on a `pointerdown` that resolved no
 * event-handling object — for ANY button — and `handleEmptyClick` publishes `interactionSelect` over
 * the target the pane is hovering (or an empty selection when it hovers nothing). A primary press
 * arms the marquee instead, and its own drag flag (`wasMarqueeDragRef`) then swallows the first of
 * the two calls; a middle or right press arms nothing, so both land. That is exactly the measured
 * shape: `orbit-drag` journals ONE `interactionSelect` on React, `pan-drag` and `context-menu` TWO,
 * and the wgpu pane journalled NONE for the latter two
 * (`🗑️generated/w12c-parity-run-19/steps.json`, ticket 26/09/17 packet W13c §1).
 *
 * 🧭️ The pick is the SAME one a primary click runs — [`WorldRayPickPurpose::Instance`], whose miss
 * arm publishes the empty selection React's own miss publishes — so the two buttons answer with one
 * verb in one lane rather than with a second, hand-rolled selection route. `None` outside that lane
 * (component mode and the brush/vertex utilities own their own press verbs) and for a point this
 * surface no longer covers, which retires the press as before. */
pub(super) fn plan_world3d_non_primary_press_pick(session_state: &WorldSessionState, camera_state: &WorldCameraState, selection_state: &WorldSelectionState, generation: u64, intent: &WorldInteractionIntent) -> Option<WorldInteractionActive> {
    if selection_state.tool_pick.request.is_some() || session_state.active_utility != "select" || component_mode_active(selection_state) || selection_state.granularity == "vertex" {
        return None;
    }
    WorldRayPickCursor::new(session_state, camera_state, generation, WorldRayPickPurpose::Instance, intent.x, intent.y).map(|mut cursor| {
        cursor.merge = world_merge_code(intent.shift, intent.ctrl, intent.meta);
        WorldInteractionActive::Pick { cursor, retirement: None }
    })
}

/// 🖱️ Whether a plain left press on empty space orbits: no merge modifier and no utility, paint gesture or engagement session that owns the left button (an armed `select` keeps its marquee, the unarmed `select` fallback does not).
pub fn world3d_left_press_orbits(session_state: &WorldSessionState, selection_state: &WorldSelectionState, modifiers: &PointerModifiers) -> bool {
    if selection_state.engaged_everywhere() {
        return modifiers.alt && !(modifiers.shift || modifiers.ctrl || modifiers.meta);
    }
    !(modifiers.shift || modifiers.ctrl || modifiers.meta || selection_state.interaction_mode == "paint")
        && !session_state.select_utility_armed
        && !matches!(session_state.active_utility.as_str(), "fill" | "worldRelocate" | "brush" | "volumeBrush" | "surfaceBrush")
}

pub fn plan_world3d_drag(session_state: &WorldSessionState, camera_state: &WorldCameraState, generation: u64, dx: f32, dy: f32, button: i16, modifiers: &PointerModifiers) -> Option<WorldInteractionPlan> {
    let operation = match button {
        0 if !(modifiers.shift || modifiers.ctrl || modifiers.meta) => 2.0,
        1 if modifiers.shift => 1.0,
        1 => 2.0,
        2 if (modifiers.alt || modifiers.meta) && !modifiers.shift => 2.0,
        2 => 1.0,
        _ => return None,
    };
    let mut next = camera_state.orbit.clone();
    if operation == 1.0 {
        next.pan(-dx, -dy);
    } else {
        next.orbit(dx, dy);
    }
    let camera = next.to_camera();
    let mut plan = WorldInteractionPlan::new(session_state.interaction_revision, generation);
    let controller = plan.push_string(&session_state.controller_id)?;
    let surface = plan.push_string(&session_state.surface_id)?;
    let action = WorldFlatAction {
        kind: WorldFlatActionKind::CameraLocal,
        strings: [Some(controller), Some(surface), None, None, None, None, None, None],
        numbers: [camera.position.x as f64, camera.position.y as f64, camera.position.z as f64, camera.target.x as f64, camera.target.y as f64, camera.target.z as f64, world3d_camera_zoom(&camera), dx as f64, operation, dy as f64],
    };
    plan.push_action(action).then_some(plan)
}

/// 🖌️ The release of a paint gesture: ONE `paintAt` with `phase: "commit"` that commits the app's open paint transaction,
/// clearing `paint_stroke_active` only once the action is reserved. `None` outside an open left-button paint gesture.
pub fn plan_world3d_paint_release(session_state: &WorldSessionState, selection_state: &WorldSelectionState, generation: u64, button: i16) -> Option<WorldInteractionPlan> {
    if selection_state.interaction_mode != "paint" || button != 0 || !selection_state.paint_stroke_active {
        return None;
    }
    let mut plan = WorldInteractionPlan::new(session_state.interaction_revision, generation);
    let controller = plan.push_string(&session_state.controller_id)?;
    let surface = plan.push_string(&session_state.surface_id)?;
    let action = WorldFlatAction { kind: WorldFlatActionKind::PaintCommit, strings: [Some(controller), Some(surface), None, None, None, None, None, None], numbers: [0.0; 10] };
    plan.push_action(action).then_some(plan)
}

/// 🧯️ Whether a host cancel of this surface would abort anything — a live gumball gesture that streamed into the guest's
/// open tool transaction, a handle drag in flight, or an open paint stroke — so a closing shell defers retirement only when a cancel is owed.
pub fn world3d_cancel_owed(selection_state: &WorldSelectionState, authority_state: &WorldAuthorityState) -> bool {
    let gumball = authority_state.interaction_authority.as_ref().and_then(|authority| authority.gumball.as_ref()).is_some_and(|gesture| gesture.live && gesture.streamed);
    let handle = authority_state.interaction_authority.as_ref().is_some_and(|authority| authority.handles.is_armed());
    let measure = authority_state.interaction_authority.as_ref().is_some_and(|authority| authority.terrain_measure.from.is_some());
    gumball || handle || measure || (selection_state.interaction_mode == "paint" && selection_state.paint_stroke_active)
}

/// 🧯️ A host cancel of an open paint stroke: ONE `paintAt` with `phase: "abort"` and the `reason`, clearing
/// `paint_stroke_active` only once the action is reserved. `None` outside an open paint stroke.
pub fn plan_world3d_paint_abort(session_state: &WorldSessionState, selection_state: &WorldSelectionState, generation: u64, reason: WorldCancelReason) -> Option<WorldInteractionPlan> {
    if selection_state.interaction_mode != "paint" || !selection_state.paint_stroke_active {
        return None;
    }
    let mut plan = WorldInteractionPlan::new(session_state.interaction_revision, generation);
    let controller = plan.push_string(&session_state.controller_id)?;
    let surface = plan.push_string(&session_state.surface_id)?;
    let action = WorldFlatAction { kind: WorldFlatActionKind::PaintAbort, strings: [Some(controller), Some(surface), None, None, None, None, None, None], numbers: [f64::from(reason as i16), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0] };
    plan.push_action(action).then_some(plan)
}

pub const INTERACTION_TARGETS_EMPTY: &str = "[]";

pub(super) fn plan_world3d_terrain_edit(session: &WorldSessionState, generation: u64, brush: &semio_os_infinite_world_scene::TerrainBrushAction, stroke: semio_os_infinite_world_model::WorldTerrainStroke) -> Option<WorldInteractionPlan> {
    let [column, row] = *stroke.samples().first()?;
    let mut plan = WorldInteractionPlan::new(session.interaction_revision, generation);
    let controller = plan.push_string(&session.controller_id)?;
    let action_id = plan.push_string(&brush.action)?;
    let operation = plan.push_string(&brush.arguments.operation)?;
    let window = plan.push_string(session.window_instance_id.as_deref().unwrap_or(&session.surface_id))?;
    let surface = plan.push_string(&session.surface_id)?;
    plan.terrain_stroke = Some(stroke);
    let action = WorldFlatAction {
        kind: WorldFlatActionKind::TerrainEdit,
        strings: [Some(controller), Some(action_id), Some(operation), Some(window), Some(surface), None, None, None],
        numbers: [f64::from(column), f64::from(row), f64::from(brush.arguments.radius), brush.arguments.value, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
    };
    plan.push_action(action).then_some(plan)
}

pub(super) fn plan_world3d_terrain_position_move(session: &WorldSessionState, generation: u64, action: &str, id: &str, [longitude, latitude]: [f64; 2], revision: [u64; 3]) -> Option<WorldInteractionPlan> {
    let mut plan = WorldInteractionPlan::new(session.interaction_revision, generation);
    let controller = plan.push_string(&session.controller_id)?;
    let action_id = plan.push_string(action)?;
    let id = plan.push_string(id)?;
    let window = plan.push_string(session.window_instance_id.as_deref().unwrap_or(&session.surface_id))?;
    let surface = plan.push_string(&session.surface_id)?;
    plan.terrain_position_revision = Some(revision);
    let action = WorldFlatAction {
        kind: WorldFlatActionKind::TerrainMovePosition,
        strings: [Some(controller), Some(action_id), Some(id), Some(window), Some(surface), None, None, None],
        numbers: [longitude, latitude, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
    };
    plan.push_action(action).then_some(plan)
}

pub(crate) fn world_interaction_targets(surface: Option<&str>, object: Option<&str>, granularity: Option<&str>, bare_id: bool) -> Result<WorldInteractionText, semio_ui_action::BoundedActionFault> {
    use std::fmt::Write;
    let mut text = WorldInteractionText::default();
    text.write_char('[').map_err(|_| semio_ui_action::BoundedActionFault::StringCredits)?;
    if let (Some(surface), Some(object), Some(granularity)) = (surface, object, granularity) {
        let id = if bare_id { ["", "", object] } else { [surface, WORLD_ITEM_PATH_DELIMITER, object] };
        world_write_interaction_target(&mut text, granularity, &id).map_err(|_| semio_ui_action::BoundedActionFault::StringCredits)?;
    }
    text.write_char(']').map_err(|_| semio_ui_action::BoundedActionFault::StringCredits)?;
    Ok(text)
}

/// 🪟️ `windowId`, not `surfaceId`. `setCamera` is a WINDOW-OWNED action: the app declares
/// it on its preview window kinds only, and the shell resolves
/// `ActionAddress::window_instance_id` from this very argument
/// (`🐚️Shell/🎯️targets/🧊️wgpu/🦀️.rs`'s `dispatch_action`). Without it the address fell back
/// to the focused window and the guest refused, measured verbatim on 6118 as
/// `handle_action promise failed: window kind procedural-main does not own action
/// setCamera` — the same defect class as the retained row's `addGeneration`
/// (`📓️wgpu-input-hit-runtime-2026-09-13.md` §10.3). A World3d surface IS keyed by its
/// window instance id (`ShellState::world3d_states`), so its own id is that address, and
/// React's `worldCameraSetCameraDispatchArgs` sends exactly `{windowId, camera}`.
///
/// 📷️ `zoom`/`up`, never `fov`: `buildWorldCameraDispatchArgs` sends exactly
/// `{position, target, zoom, up?}`, and the guest camera value has no `fov` member — a
/// `fov` key makes the whole `camera` object fail deserialization and silently drops the
/// dispatch, the same trap React's own docstring records for a bare `projection` string.
///
/// 🚚️ React sends `{objectId, position}` and nothing else (`dispatch("worldRelocate", args)`
/// with `world3dRelocateDispatchArgsV1`'s own return); `surfaceId` rides along the way every
/// other verb on this surface carries it.
///
/// 🧲️ `numbers[1]` marks a SUB-OBJECT hover (`WorldRayPickCursor::pick_target_plan`): the
/// published target is a pick target's `kind:id`, so the dedupe key it updates is
/// `pick_hover_key`, not the instance-level `local_hover_id`. A CLEAR (no object) clears
/// both, because a move off the model leaves neither channel hovered.
pub fn publish_world3d_plan_step(
    session_state: &mut WorldSessionState, camera_state: &mut WorldCameraState, selection_state: &mut WorldSelectionState, scene_state: &mut WorldSceneState,
    plan: &mut WorldInteractionPlan,
    generation: u64,
    input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>,
    context: &mut semio_framework_job::StepContext<'_>,
) -> Result<WorldInteractionStep, semio_ui_action::BoundedActionFault> {
    if context.should_yield() {
        return Ok(WorldInteractionStep::Pending);
    }
    if plan.faulted {
        return Ok(WorldInteractionStep::Fault);
    }
    if plan.generation != generation || plan.revision != session_state.interaction_revision {
        return Ok(WorldInteractionStep::Stale);
    }
    if plan.cursor == plan.action_len {
        plan.byte_len = 0;
        plan.terrain_stroke = None;
        plan.terrain_position_revision = None;
        return Ok(WorldInteractionStep::Complete);
    }
    let action = plan.actions[usize::from(plan.cursor)].expect("world interaction action cursor remains admitted");
    match action.kind {
        WorldFlatActionKind::Camera => {
            let controller = plan.string(action.strings[0].expect("camera controller span"));
            let surface = plan.string(action.strings[1].expect("camera surface span"));
            let action_id = "setCamera";
            let bytes = semio_ui_action::checked_action_string_bytes(&[controller, action_id, "windowId", surface, "camera", "position", "target", "zoom", "up"])?;
            let mut reservation = input.reserve_action(controller, action_id, bytes)?;
            let builder = reservation.builder();
            builder.begin_object(None)?;
            builder.string(Some("windowId"), surface)?;
            builder.begin_object(Some("camera"))?;
            builder.begin_array(Some("position"))?;
            for value in &action.numbers[..3] {
                builder.number(None, *value)?;
            }
            builder.end_container()?;
            builder.begin_array(Some("target"))?;
            for value in &action.numbers[3..6] {
                builder.number(None, *value)?;
            }
            builder.end_container()?;
            builder.number(Some("zoom"), action.numbers[6])?;
            builder.begin_array(Some("up"))?;
            for value in [camera_state.orbit.up.x, camera_state.orbit.up.y, camera_state.orbit.up.z] {
                builder.number(None, f64::from(value))?;
            }
            builder.end_container()?;
            builder.end_container()?;
            builder.end_container()?;
            reservation.publish_with(|| {
                camera_state.camera_sync = WorldCameraSync { hover_owed: true, at: camera_state.camera_sync.at, ..WorldCameraSync::default() };
                advance_world3d_view_revision(session_state, scene_state);
            })?;
        }
        WorldFlatActionKind::CameraLocal => {
            if !camera_state.camera_sync.navigating {
                camera_state.camera_sync.start = Some(world_navigation_snapshot(camera_state));
                camera_state.camera_sync.navigating = true;
            }
            let first = action.numbers[7] as f32;
            let operation = action.numbers[8] as u8;
            let second = action.numbers[9] as f32;
            match operation {
                0 => camera_state.orbit.zoom(first),
                1 => camera_state.orbit.pan(-first, -second),
                2 => camera_state.orbit.orbit(first, second),
                _ => unreachable!("world camera plan operation is schema-bounded"),
            }
            camera_state.camera_user_moved = true;
            camera_state.camera_sync.owed = true;
            advance_world3d_view_revision(session_state, scene_state);
        }
        WorldFlatActionKind::Navigation => {
            let controller = plan.string(action.strings[0].expect("navigation controller span"));
            let surface = plan.string(action.strings[1].expect("navigation surface span"));
            let action_id = "noteWorldNavigation";
            let bytes = semio_ui_action::checked_action_string_bytes(&[controller, action_id, "windowId", surface, "gestures", WORLD_NAVIGATION_GESTURE_IDS[0], WORLD_NAVIGATION_GESTURE_IDS[1], WORLD_NAVIGATION_GESTURE_IDS[2]])?;
            let mut reservation = input.reserve_action(controller, action_id, bytes)?;
            let builder = reservation.builder();
            builder.begin_object(None)?;
            builder.string(Some("windowId"), surface)?;
            builder.begin_array(Some("gestures"))?;
            for (index, name) in WORLD_NAVIGATION_GESTURE_IDS.iter().enumerate() {
                if action.numbers[index] != 0.0 {
                    builder.string(None, name)?;
                }
            }
            builder.end_container()?;
            builder.end_container()?;
            reservation.publish()?;
        }
        WorldFlatActionKind::PaintCommit => {
            let controller = plan.string(action.strings[0].expect("paint controller span"));
            let surface = plan.string(action.strings[1].expect("paint surface span"));
            let action_id = "paintAt";
            let bytes = semio_ui_action::checked_action_string_bytes(&[controller, action_id, "surfaceId", surface, "phase", "commit"])?;
            let mut reservation = input.reserve_action(controller, action_id, bytes)?;
            let builder = reservation.builder();
            builder.begin_object(None)?;
            builder.string(Some("surfaceId"), surface)?;
            builder.string(Some("phase"), "commit")?;
            builder.end_container()?;
            reservation.publish_with(|| {
                selection_state.paint_stroke_active = false;
                session_state.interaction_revision = session_state.interaction_revision.wrapping_add(1);
            })?;
        }
        WorldFlatActionKind::PaintAbort => {
            let controller = plan.string(action.strings[0].expect("paint controller span"));
            let surface = plan.string(action.strings[1].expect("paint surface span"));
            let reason = WorldCancelReason::from_button(action.numbers[0] as i16).code();
            let action_id = "paintAt";
            let bytes = semio_ui_action::checked_action_string_bytes(&[controller, action_id, "surfaceId", surface, "phase", "abort", "reason", reason])?;
            let mut reservation = input.reserve_action(controller, action_id, bytes)?;
            let builder = reservation.builder();
            builder.begin_object(None)?;
            builder.string(Some("surfaceId"), surface)?;
            builder.string(Some("phase"), "abort")?;
            builder.string(Some("reason"), reason)?;
            builder.end_container()?;
            reservation.publish_with(|| {
                selection_state.paint_stroke_active = false;
                session_state.interaction_revision = session_state.interaction_revision.wrapping_add(1);
            })?;
        }
        WorldFlatActionKind::PaintAt => {
            let controller = plan.string(action.strings[0].expect("paint controller span"));
            let surface = plan.string(action.strings[1].expect("paint surface span"));
            let object = plan.string(action.strings[2].expect("paint object span"));
            let action_id = "paintAt";
            let bytes = semio_ui_action::checked_action_string_bytes(&[controller, action_id, "surfaceId", surface, "objectId", object, "u", "v", "phase", "stream"])?;
            let mut reservation = input.reserve_action(controller, action_id, bytes)?;
            let builder = reservation.builder();
            builder.begin_object(None)?;
            builder.string(Some("surfaceId"), surface)?;
            builder.string(Some("objectId"), object)?;
            builder.number(Some("u"), action.numbers[0])?;
            builder.number(Some("v"), action.numbers[1])?;
            builder.string(Some("phase"), "stream")?;
            builder.end_container()?;
            reservation.publish()?;
        }
        WorldFlatActionKind::TerrainEdit => semio_os_infinite_world_cursors::publish_world3d_terrain_edit(plan, action, input)?,
        WorldFlatActionKind::TerrainMovePosition => {
            let [controller, action_id, id, window, surface] = std::array::from_fn(|index| plan.string(action.strings[index].expect("terrain position action span")));
            let bytes = semio_ui_action::checked_action_string_bytes(&[controller, action_id, "id", id, "windowId", window, "surfaceId", surface, "longitude", "latitude"])?;
            let mut reservation = input.reserve_action(controller, action_id, bytes)?;
            let builder = reservation.builder();
            builder.begin_object(None)?;
            builder.string(Some("windowId"), window)?;
            builder.string(Some("surfaceId"), surface)?;
            builder.string(Some("id"), id)?;
            builder.number(Some("longitude"), action.numbers[0])?;
            builder.number(Some("latitude"), action.numbers[1])?;
            builder.end_container()?;
            reservation.publish()?;
        }
        WorldFlatActionKind::EngagementPointerCancel => {
            let controller = plan.string(action.strings[0].expect("engagement controller span"));
            let surface = plan.string(action.strings[1].expect("engagement surface span"));
            let window = plan.string(action.strings[2].expect("engagement window span"));
            if session_state.window_instance_id.as_deref() != Some(window) || session_state.surface_id != surface || session_state.controller_id != controller || !world3d_declares_action(session_state, "worldPointerCancel") {
                return Ok(WorldInteractionStep::Stale);
            }
            let pane = surface.rsplit('/').next().expect("engagement pane suffix");
            let bytes = semio_ui_action::checked_action_string_bytes(&[controller, "worldPointerCancel", "pane", pane])?;
            let mut reservation = input.reserve_action(controller, "worldPointerCancel", bytes)?;
            let builder = reservation.builder();
            builder.begin_object(None)?;
            builder.string(Some("pane"), pane)?;
            builder.end_container()?;
            reservation.publish()?;
        }
        WorldFlatActionKind::EngagementPointerDown | WorldFlatActionKind::EngagementPointerMove | WorldFlatActionKind::EngagementPointerUp => {
            if !publish_world3d_engagement_pointer(session_state, selection_state, plan, action, input)? {
                return Ok(WorldInteractionStep::Stale);
            }
        }
        WorldFlatActionKind::ToolPick => {
            if !publish_world3d_tool_pick(selection_state, plan, action, input)? {
                return Ok(WorldInteractionStep::Stale);
            }
        }
        WorldFlatActionKind::SurfacePlace => {
            let controller = plan.string(action.strings[0].expect("surface controller span"));
            let surface = plan.string(action.strings[1].expect("surface span"));
            let object = plan.string(action.strings[2].expect("surface object span"));
            let action_id = "worldSurfacePlace";
            let bytes = semio_ui_action::checked_action_string_bytes(&[controller, action_id, "surfaceId", surface, "pane", surface, "objectId", object, "position", "normal"])?;
            let mut reservation = input.reserve_action(controller, action_id, bytes)?;
            let builder = reservation.builder();
            builder.begin_object(None)?;
            builder.string(Some("surfaceId"), surface)?;
            builder.string(Some("pane"), surface)?;
            builder.string(Some("objectId"), object)?;
            builder.begin_array(Some("position"))?;
            for value in &action.numbers[..3] {
                builder.number(None, *value)?;
            }
            builder.end_container()?;
            builder.begin_array(Some("normal"))?;
            for value in &action.numbers[3..6] {
                builder.number(None, *value)?;
            }
            builder.end_container()?;
            builder.end_container()?;
            reservation.publish()?;
        }
        WorldFlatActionKind::Relocate => {
            let controller = plan.string(action.strings[0].expect("relocate controller span"));
            let surface = plan.string(action.strings[1].expect("relocate surface span"));
            let object = plan.string(action.strings[2].expect("relocate object span"));
            let action_id = "worldRelocate";
            let bytes = semio_ui_action::checked_action_string_bytes(&[controller, action_id, "surfaceId", surface, "objectId", object, "position"])?;
            let mut reservation = input.reserve_action(controller, action_id, bytes)?;
            let builder = reservation.builder();
            builder.begin_object(None)?;
            builder.string(Some("surfaceId"), surface)?;
            builder.string(Some("objectId"), object)?;
            builder.begin_array(Some("position"))?;
            for value in &action.numbers[..3] {
                builder.number(None, *value)?;
            }
            builder.end_container()?;
            builder.end_container()?;
            reservation.publish()?;
        }
        WorldFlatActionKind::Select => {
            let controller = plan.string(action.strings[0].expect("selection controller span"));
            let surface = action.strings[1].map(|span| plan.string(span));
            let object = action.strings[2].map(|span| plan.string(span));
            let domain = plan.string(action.strings[3].expect("selection domain span"));
            let granularity = action.strings[4].map(|span| plan.string(span));
            let merge = plan.string(action.strings[5].expect("selection merge span"));
            let method = plan.string(action.strings[6].expect("selection method span"));
            let action_id = "interactionSelect";
            let targets = world_interaction_targets(surface, object, granularity, action.numbers[0] != 0.0)?;
            let bytes = semio_ui_action::checked_action_string_bytes(&[controller, action_id, "domainId", domain, "targets", targets.as_str(), "merge", merge, "method", method])?;
            let mut reservation = input.reserve_action(controller, action_id, bytes)?;
            let builder = reservation.builder();
            builder.begin_object(None)?;
            builder.string(Some("domainId"), domain)?;
            builder.string(Some("targets"), targets.as_str())?;
            builder.string(Some("merge"), merge)?;
            builder.string(Some("method"), method)?;
            builder.end_container()?;
            reservation.publish()?;
        }
        WorldFlatActionKind::Hover => {
            let controller = plan.string(action.strings[0].expect("hover controller span"));
            let domain = plan.string(action.strings[3].expect("hover domain span"));
            let object = action.strings[2].map(|span| plan.string(span));
            let surface = action.strings[1].map(|span| plan.string(span));
            let granularity = action.strings[4].map(|span| plan.string(span));
            let action_id = "interactionHover";
            let window = session_state.window_instance_id.as_deref();
            let group = action.strings[5].map(|span| plan.string(span)).and_then(|targets| {
                world_hover_action_string_bytes(controller, domain, targets, window).ok().map(|bytes| (targets, bytes))
            });
            let singleton;
            let (targets, bytes) = match group {
                Some(group) => group,
                None => {
                    singleton = world_interaction_targets(surface, object, granularity, action.numbers[0] != 0.0)?;
                    let targets = singleton.as_str();
                    (targets, world_hover_action_string_bytes(controller, domain, targets, window)?)
                }
            };
            let mut reservation = input.reserve_action(controller, action_id, bytes)?;
            let builder = reservation.builder();
            builder.begin_object(None)?;
            builder.string(Some("domainId"), domain)?;
            builder.string(Some("channel"), "pointer")?;
            builder.string(Some("targets"), targets)?;
            if let Some(window) = window { builder.string(Some("windowId"), window)?; }
            builder.end_container()?;
            let sub_object = action.numbers[1] != 0.0;
            let pick_key = match (sub_object, granularity, object) {
                (true, Some(granularity), Some(object)) => Some(format!("{granularity}:{object}")),
                _ => None,
            };
            let component = action.numbers[2] != 0.0;
            let component_object = action.strings[7].map(|span| plan.string(span));
            reservation.publish_with(|| {
                selection_state.local_hover_targets = group.map(|(targets, _)| targets.to_owned());
                if component {
                    selection_state.hovered_component_id = component_object.map(|_| (action.numbers[3] as u32).to_string());
                    selection_state.hovered_component_object_id = component_object.map(str::to_owned);
                    selection_state.hovered_component_mode = component_object.and(granularity).map(str::to_owned);
                    selection_state.pick_hover_key = pick_key;
                    selection_state.pointer_instance_hover_published = false;
                    if component_object.is_none() { selection_state.local_hover_id = None; selection_state.local_hover_granularity_id = None; }
                } else if action.numbers[WORLD_HOVER_LEAVE] != 0.0 {
                    selection_state.release_instance_pointer_hover();
                } else { match (sub_object, object) {
                    (true, Some(_)) => selection_state.pick_hover_key = pick_key,
                    (true, None) => {
                        selection_state.local_instance_hover = true;
                        selection_state.pointer_instance_hover_published = false;
                        selection_state.pick_hover_key = None;
                        selection_state.local_hover_id = None;
                        selection_state.local_hover_granularity_id = None;
                    }
                    (false, _) => {
                        selection_state.local_instance_hover = true;
                        selection_state.pointer_instance_hover_published = object.is_some();
                        selection_state.local_hover_id = object.map(str::to_owned);
                        selection_state.local_hover_granularity_id = granularity.map(str::to_owned);
                        if object.is_none() {
                            selection_state.pick_hover_key = None;
                        }
                    }
                } }
                session_state.interaction_revision = session_state.interaction_revision.wrapping_add(1);
            })?;
        }
        WorldFlatActionKind::VortexHover => {
            let controller = plan.string(action.strings[0].expect("vortex hover controller span"));
            let surface = plan.string(action.strings[1].expect("vortex hover surface span"));
            let hit = action.strings[2].map(|span| plan.string(span));
            let action_id = "worldVortexHover";
            let bytes = match hit {
                Some(hit) => semio_ui_action::checked_action_string_bytes(&[controller, action_id, "surfaceId", surface, "fullId", hit])?,
                None => semio_ui_action::checked_action_string_bytes(&[controller, action_id, "surfaceId", surface, "fullId"])?,
            };
            let mut reservation = input.reserve_action(controller, action_id, bytes)?;
            let builder = reservation.builder();
            builder.begin_object(None)?;
            builder.string(Some("surfaceId"), surface)?;
            match hit {
                Some(hit) => builder.string(Some("fullId"), hit)?,
                None => builder.null(Some("fullId"))?,
            }
            builder.end_container()?;
            reservation.publish_with(|| {
                selection_state.hovered_vortex_id = hit.map(str::to_owned);
                session_state.interaction_revision = session_state.interaction_revision.wrapping_add(1);
            })?;
        }
        WorldFlatActionKind::VortexSelect => {
            let controller = plan.string(action.strings[0].expect("vortex selection controller span"));
            let surface = plan.string(action.strings[1].expect("vortex selection surface span"));
            let hit = plan.string(action.strings[2].expect("vortex selection id span"));
            let merge = plan.string(action.strings[3].expect("vortex selection merge span"));
            let action_id = "worldVortexSelect";
            let bytes = semio_ui_action::checked_action_string_bytes(&[controller, action_id, "surfaceId", surface, "fullId", hit, "merge", merge])?;
            let mut reservation = input.reserve_action(controller, action_id, bytes)?;
            let builder = reservation.builder();
            builder.begin_object(None)?;
            builder.string(Some("surfaceId"), surface)?;
            builder.string(Some("fullId"), hit)?;
            builder.string(Some("merge"), merge)?;
            builder.end_container()?;
            reservation.publish()?;
        }

    }
    plan.actions[usize::from(plan.cursor)] = None;
    plan.cursor += 1;
    plan.revision = session_state.interaction_revision;
    context.consume_fuel(1);
    Ok(WorldInteractionStep::Pending)
}
//#endregion 🧵️WorldInteractionTransaction

/// 🔎️ The active transition named together with the one fact that decides whether it will produce a
/// guest action — a pick's purpose and whether it found anything, a plan's pending action kind.
/// Used by {@link World3dState::interaction_census}.
pub fn world_interaction_active_census(active: &WorldInteractionActive) -> String {
    match active {
        WorldInteractionActive::Plan { plan, .. } => format!("Plan[{}/{} {:?}]", plan.cursor, plan.action_len, plan.actions.get(usize::from(plan.cursor)).copied().flatten().map(|action| action.kind)),
        WorldInteractionActive::Pick { cursor, .. } => format!("Pick[{:?} hit={} done={}]", cursor.purpose, cursor.best.is_some(), cursor.complete),
        WorldInteractionActive::ObjectPick { cursor, .. } => format!("ObjectPick[{:?} hit={} done={}]", cursor.purpose, cursor.best.is_some(), cursor.complete),
        WorldInteractionActive::ComponentPick { cursor, .. } => format!("ComponentPick[{:?} hit={} done={}]", cursor.purpose, cursor.best.is_some(), cursor.complete),
        WorldInteractionActive::MarqueePick { .. } => "MarqueePick".to_string(),
        WorldInteractionActive::MarqueePublish { job, .. } => format!("MarqueePublish[page={} stage={} targets={}b]", job.page, job.stage, job.targets_len),
        WorldInteractionActive::ComponentMarqueePublish { .. } => "ComponentMarqueePublish".to_string(),
        WorldInteractionActive::GumballPick { .. } => "GumballPick".to_string(),
        WorldInteractionActive::GumballCommit { .. } => "GumballCommit".to_string(),
        WorldInteractionActive::BrushCommit { .. } => "BrushCommit".to_string(),
        WorldInteractionActive::ToolPick { cursor } => format!("ToolPick[{:?}]", cursor.purpose),
    }
}

pub(crate) struct TerrainPositionPress {
    pub(super) id: String,
    pub(super) point: [f32; 2],
    pub(super) revision: [u64; 3],
}

pub struct WorldInteractionAuthority {
    pub queue: WorldInteractionIntentQueue,
    pub blocked: Option<WorldInteractionIntent>,
    pub(crate) pending_cancel: Option<WorldInteractionIntent>,
    pub registry: Option<WorldInteractionRegistryBuildCursor>,
    pub active: Option<WorldInteractionActive>,
    pub right_press: Option<[f32; 2]>,
    pub(crate) right_dragged: bool,
    pub(crate) terrain_press: Option<semio_os_infinite_world_model::WorldTerrainStroke>,
    /// 🚧️ Whether the last terrain stroke was cut at the sample limit.
    pub terrain_stroke_limited: bool,
    pub(crate) terrain_position_press: Option<TerrainPositionPress>,
    /// 📏️ The ephemeral picks of the terrain measure utility.
    pub terrain_measure: TerrainMeasureState,
    pub(crate) terrain_measure_press: Option<[f32; 2]>,
    pub(crate) terrain_button_press: bool,
    /// 🚦️ A retry or cancel press the host has not applied yet.
    pub terrain_load_request: Option<TerrainOverlayAction>,
    pub(crate) engagement_press: bool,
    pub(crate) engagement_cancel_followup: bool,
    /// 👆️ The press the tool pick claimed; it owns the release.
    pub(crate) tool_press: Option<WorldToolPress>,
    /// 👻️ The point whose tool hover is still to be found.
    pub(crate) tool_hover: Option<[f32; 2]>,
    /// ⏭️ The press that hit nothing pickable and goes on to the other arms.
    pub(crate) tool_passed: Option<u64>,
    pub(crate) left_orbit: bool,
    pub(crate) left_orbit_origin: [f32; 2],
    pub(crate) left_orbit_moved: bool,
    pub marquee: Option<WorldMarqueeGesture>,
    pub gumball: Option<WorldGumballGesture>,
    pub(super) released_component: Option<ReleasedComponentPreview>,
    /// 🧲️ The handle drag of this surface: its pickable handles, the bindings of its node and the drag in flight.
    pub handles: WorldHandleDrag,
    /// 🧯️ A cancelled live gumball drag: its remaining moves and its release are swallowed.
    pub(crate) gumball_swallow: bool,
    pub next_generation: u64,
    pub faulted: bool,
    pub closing: bool,
}

impl Default for WorldInteractionAuthority {
    fn default() -> Self {
        Self { queue: WorldInteractionIntentQueue::default(), blocked: None, pending_cancel: None, registry: None, active: None, right_press: None, right_dragged: false, terrain_press: None, terrain_stroke_limited: false, terrain_position_press: None, terrain_measure: TerrainMeasureState::default(), terrain_measure_press: None, terrain_button_press: false, terrain_load_request: None, engagement_press: false, engagement_cancel_followup: false, tool_press: None, tool_hover: None, tool_passed: None, left_orbit: false, left_orbit_origin: [0.0, 0.0], left_orbit_moved: false, marquee: None, gumball: None, released_component: None, handles: WorldHandleDrag::default(), gumball_swallow: false, next_generation: 1, faulted: false, closing: false }
    }
}
//#endregion 🧵️WorldInteractionTransaction
