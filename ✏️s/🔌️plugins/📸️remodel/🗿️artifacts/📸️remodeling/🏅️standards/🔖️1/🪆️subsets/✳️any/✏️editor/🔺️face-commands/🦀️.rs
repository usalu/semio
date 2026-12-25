//! 🔺️ The face selection of the Model window. The pointer gesture arrives from the World3d host and the covered faces are
//! computed here; the selection is ephemeral local state (the editor transient), never sent as ids. Deleting writes its
//! bitset into the window's mesh-edit settings and starts the mesh-editing tool run.

use super::*;
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::face_selection::{self, FaceCamera, FaceMerge, FaceStroke};
use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::{remodeling_result_faces, RemodelingDisplay};

/// 🖱️ Points one lasso keeps; a longer one is thinned to half.
const LASSO_POINTS_MAX: usize = 1_024;

/// 🔢️ Request id of the tool run start.
const FACE_REQUEST: u64 = 16;

/// 🧰️ Whether the window's armed utility picks faces, and then whether it draws a lasso.
pub(super) fn face_utility(view: &semio_plugin::ViewModel) -> Option<bool> {
    let utility = view.active_utility_id.as_deref().or_else(|| view.active_utility_by_window_id.get(view.window_id.as_deref()?)?.as_deref())?;
    match utility {
        "selectMarquee" => Some(false),
        "selectLasso" => Some(true),
        _ => None,
    }
}

fn refused(code: &'static str, message: &'static str) -> Fault {
    Fault::new(FaultOrigin::App, FaultCode::new(code), message)
}

/// 🧺️ The key of the current mesh and the faces the editor holds selected on it.
fn selected(scene: &RemodelingSnapshot, current: &transient::RemodelingTransient) -> (String, Vec<u32>) {
    let key = face_selection::mesh_key(&scene.results.mesh.mesh.child_id);
    let faces = (current.face_mesh == key).then(|| face_selection::decode_faces(&current.faces)).flatten().unwrap_or_default();
    (key, faces)
}

fn with_faces(current: &transient::RemodelingTransient, key: String, faces: &[u32]) -> Result<transient::RemodelingTransient, Fault> {
    let mut next = current.clone();
    next.faces = face_selection::encode_faces(faces).ok_or_else(|| refused("remodeling.faces.too-many", "the selection names more faces than one edit holds"))?;
    next.face_mesh = key;
    Ok(next)
}

fn changes(current: &transient::RemodelingTransient, next: transient::RemodelingTransient) -> Vec<transient::RemodelingTransientMutation> {
    match next == *current {
        true => Vec::new(),
        false => vec![transient::RemodelingTransientMutation::Snapshot { transient: next }],
    }
}

/// 📷️ The camera the gesture was drawn with: the host's when it sends one, else the view the window declares.
fn gesture_camera(sent: &[f64], scene: &RemodelingSnapshot, config: &model::windows::model::config::RemodelingModelWindowConfig, current: &transient::RemodelingTransient) -> FaceCamera {
    if let &[ex, ey, ez, tx, ty, tz, ux, uy, uz, orthographic] = sent {
        return FaceCamera { eye: [ex, ey, ez], target: [tx, ty, tz], up: [ux, uy, uz], orthographic: orthographic != 0.0 };
    }
    model::windows::model::face_camera(scene, config, current)
}

/// 🖱️ One step of the pointer session: the press opens a gesture, moves extend it and the release selects what it covers.
/// Moves without an open gesture, and every step while no face utility is armed, change nothing.
pub(super) fn pointer(
    command: &RemodelingCommand,
    scene: &RemodelingSnapshot,
    current: &transient::RemodelingTransient,
    snapshot: Option<&semio_plugin::WindowConfigSnapshot>,
    view: &semio_plugin::ViewModel,
) -> Result<Vec<transient::RemodelingTransientMutation>, Fault> {
    let Some(lasso) = face_utility(view) else { return Ok(Vec::new()) };
    let (position, units_per_pixel, shift, ctrl, camera, phase) = match command {
        RemodelingCommand::WorldPointerDown(step) => (&step.position, step.units_per_pixel, step.shift_key, step.ctrl_key, &step.camera, 0),
        RemodelingCommand::WorldPointerMove(step) => (&step.position, step.units_per_pixel, step.shift_key, step.ctrl_key, &step.camera, 1),
        RemodelingCommand::WorldPointerUp(step) => (&step.position, step.units_per_pixel, step.shift_key, step.ctrl_key, &step.camera, 2),
        _ => return Ok(Vec::new()),
    };
    let Ok(point) = <[f64; 3]>::try_from(position.as_slice()) else { return Ok(Vec::new()) };
    let mut next = current.clone();
    if phase == 0 {
        next.face_stroke = point.to_vec();
        return Ok(changes(current, next));
    }
    if next.face_stroke.len() < 3 {
        return Ok(Vec::new());
    }
    if !lasso {
        next.face_stroke.truncate(3);
    } else if next.face_stroke.len() >= LASSO_POINTS_MAX * 3 {
        next.face_stroke = next.face_stroke.as_chunks::<3>().0.iter().step_by(2).flatten().copied().collect();
    }
    next.face_stroke.extend(point);
    if phase == 1 {
        return Ok(changes(current, next));
    }
    let points = next.face_stroke.as_chunks::<3>().0.to_vec();
    next.face_stroke = Vec::new();
    let Some(display) = remodeling_result_faces(scene) else { return Ok(changes(current, next)) };
    let config = model::windows::model::config::from_snapshot(snapshot);
    let positions: Vec<[f64; 3]> = display.positions.as_chunks::<3>().0.iter().map(|point| scene.placement.world(point.map(f64::from))).collect();
    let stroke = FaceStroke { points: &points, lasso, units_per_pixel };
    let through = config.view.display() == RemodelingDisplay::Wireframe;
    let hits = face_selection::covered(&gesture_camera(camera, scene, &config, current), &positions, &display.indices, &stroke, through);
    let (key, held) = selected(scene, current);
    next = with_faces(&next, key, &FaceMerge::of(shift, ctrl).apply(&held, &hits))?;
    Ok(changes(current, next))
}

/// 🗑️ The window settings of the deletion and the start of its run.
fn delete(key: String, faces: &[u32], window_id: &str, snapshot: Option<&semio_plugin::WindowConfigSnapshot>, view: &semio_plugin::ViewModel) -> Result<Emit<RemodelingMutation, NoConfigMutation>, Fault> {
    let mut settings = model::windows::model::config::from_snapshot(snapshot).mesh_edit;
    settings.operation = model::windows::model::config::REMODELING_MESH_EDIT_DELETE_FACES.into();
    settings.faces = face_selection::encode_faces(faces).ok_or_else(|| refused("remodeling.faces.too-many", "the selection names more faces than one edit holds"))?;
    settings.face_mesh = key;
    let mut emit = Emit::default();
    emit.window_config_mutations.push(model::windows::model::config::addressed_mesh_edit(view, settings)?);
    let args = semio_framework_value::DslValue::object([("toolId".to_string(), semio_framework_value::DslValue::String(model::tools::mesh_edit::TOOL_ID.into())), ("windowId".to_string(), semio_framework_value::DslValue::String(window_id.into()))]);
    emit.effects.push(semio_plugin::Effect::DispatchAction { req: semio_plugin::RequestId(FACE_REQUEST), action: "toolRunStart".into(), args: Some(args), delay_ms: 0 });
    Ok(emit)
}

/// 🔺️ Runs one `faceSelection` verb over the faces held selected.
pub(super) fn run(
    verb: &str,
    scene: &RemodelingSnapshot,
    current: &transient::RemodelingTransient,
    window_id: &str,
    snapshot: Option<&semio_plugin::WindowConfigSnapshot>,
    view: &semio_plugin::ViewModel,
) -> Result<(Emit<RemodelingMutation, NoConfigMutation>, Vec<transient::RemodelingTransientMutation>), Fault> {
    if face_utility(view).is_none() {
        return Err(refused("remodeling.faces.utility", "face verbs need a face selection utility"));
    }
    let (key, held) = selected(scene, current);
    let display = remodeling_result_faces(scene).ok_or_else(|| refused("remodeling.mesh-file.empty", "there is no mesh"))?;
    let every = || (0..(display.indices.len() / 3) as u32).collect::<Vec<_>>();
    if held.is_empty() && matches!(verb, "grow" | "connected" | "delete") {
        return Err(refused("remodeling.faces.none", "no face is selected"));
    }
    let faces = match verb {
        "all" => every(),
        "clear" => Vec::new(),
        "invert" => FaceMerge::Toggle.apply(&held, &every()),
        "grow" => FaceMerge::Add.apply(&held, &face_selection::grown(&display.positions, &display.indices, &held)),
        "connected" => FaceMerge::Add.apply(&held, &face_selection::connected(&display.positions, &display.indices, &held)),
        "delete" => return Ok((delete(key, &held, window_id, snapshot, view)?, Vec::new())),
        _ => return Err(refused("remodeling.faces.verb", "unknown face selection verb")),
    };
    Ok((Emit::default(), changes(current, with_faces(current, key, &faces)?)))
}
