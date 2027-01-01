//! 🚧️ Retained commands of the remodeling editor: the retained tool ids and publication contracts, the routes and the window-config command work with its job factory. See [`super`].

use semio_s_artifact_remodel_remodeling_mesh_export::editor::remodeling::mesh_files::{MESH_FILE_AUTO, MESH_FILE_UNITS, MESH_FILE_UPS, MESH_TEXTURE_EDGES, MESH_TEXTURE_ORIGINAL};
use super::*;
use semio_s_artifact_remodel_remodeling_cmd_view::editor::remodeling::commands::align;
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::align_edits::{camera_centres, ground_placement, origin_placement, scaled_placement, similarity, ALIGN_PICK_TOOLS, ALIGN_UNITS};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::MeshSource;

//#region 🔖️RemodelingPlayApp
//#region 🧵️RetainedCommands
/// 🧵️ Every `RemodelingCommand` row, in `app_commands!` declaration order. The framework demands set
/// EQUALITY between this list, the `Migrated` classification list in `🔖️Manifest` and the
/// `bounded_first_step_tool_proofs!` rows (`validate_tool_job_rows`: `expected = TOOL_JOB_IDS ∩ migrated`
/// must equal the proof set, else `interactive-job.catalog-incomplete`), so all three are kept in one
/// order and asserted equal by `retained_route_dispositions_are_exact_and_exhaustive`.
pub(super) const REMODELING_RETAINED_TOOL_IDS: &[&str] = &[
    "importFramePayload",
    "importVideoFramePayload",
    "importVideoDone",
    "importVideoBytesPayload",
    "addStream",
    "removeStream",
    "togglePhoto",
    "removePhoto",
    "setStreamSync",
    "editCalibration",
    "calibrateCameras",
    "addGcp",
    "removeGcp",
    "placeGcpObservation",
    "setIngestParams",
    "setFeatureParams",
    "setMatchParams",
    "setSfmParams",
    "setDenseParams",
    "setMeshParams",
    "setMotionParams",
    "setGeoParams",
    "resetPlaceholderMesh",
    "clearSparse",
    "clearDense",
    "clearMeshResult",
    "clearTracks",
    "clearGeoProducts",
    "clearResult",
    "setCamera",
    "setLayerVisibility",
    "setDisplayMode",
    "worldPick",
    "previousCamera",
    "nextCamera",
    "viewCamera",
    "setFrameCursor",
    "setReportTable",
    "importFrames",
    "importVideo",
    "exportQcReport",
    "setActiveExample",
    "importAbort",
    "playFrames",
    "applyPreset",
    "setMeshEdit",
    "alignTool",
    "worldToolPick",
    "alignScale",
    "alignUnit",
    "alignGround",
    "resetPlacement",
    "setPlacement",
    "proposeRegion",
    "clearRegion",
    "setRegion",
    "relocateTargetVolume",
    "setInspection",
    "faceSelection",
    "worldPointerDown",
    "worldPointerMove",
    "worldPointerUp",
    "importModel",
    "importModelFile",
    "exportModel",
    "setExportOption",
    "setCameraPosition",
    "setCameraPoseMode",
];

const REMODELING_RETAINED_PAYLOAD_SCHEMA: &str = "remodeling.scene.tool-command.v1";

/// 📦️ Largest encoded command one retained route admits: a reassembled import carries a whole photo or video as its
/// data URL, plus the command's framing.
pub(super) const REMODELING_RETAINED_RAW_BYTES: usize = super::artifact_editor::REMODELING_IMPORT_MAXIMUM_BYTES + 65_536;

pub(super) const REMODELING_RETAINED_WORK_ITEMS: usize = 4_096;

/// 🛣️ The publication lanes per route, read off each handler's own `Emit` in `🎮️commands/*/🦀️.rs`:
/// every ingestion, calibration, parameter and clear verb builds
/// `Emit::mutations(..)`/`Emit { artifact_mutations, .. }` over `RemodelingMutation`
/// (`Artifact`); the four streamed-import verbs (`importFramePayload`, `importVideoFramePayload`, `importVideoDone`,
/// `importAbort`) also write the importing window's tool state (`WindowTransient`); the four view verbs publish to their
/// exact concrete `WindowConfig` owner; the shell verbs build `Emit::effect(..)` only — `RequestFileOpen`,
/// `RequestMediaFrames`, `DownloadMediaExport` — and never touch a store (`HostOnly`). No remodeling
/// handler emits a draft, a presence or an app transient mutation.
const REMODELING_PUBLICATION_CONTRACTS: &[semio_plugin::ArtifactToolPublicationContract] = &[
    import_route("importFramePayload"),
    import_route("importVideoFramePayload"),
    import_route("importVideoDone"),
    artifact_route("importVideoBytesPayload"),
    artifact_route("addStream"),
    artifact_route("removeStream"),
    artifact_route("togglePhoto"),
    artifact_route("removePhoto"),
    artifact_route("setStreamSync"),
    artifact_route("editCalibration"),
    artifact_route("calibrateCameras"),
    artifact_route("addGcp"),
    artifact_route("removeGcp"),
    artifact_route("placeGcpObservation"),
    artifact_route("setIngestParams"),
    artifact_route("setFeatureParams"),
    artifact_route("setMatchParams"),
    artifact_route("setSfmParams"),
    artifact_route("setDenseParams"),
    artifact_route("setMeshParams"),
    artifact_route("setMotionParams"),
    artifact_route("setGeoParams"),
    artifact_route("resetPlaceholderMesh"),
    artifact_route("clearSparse"),
    artifact_route("clearDense"),
    artifact_route("clearMeshResult"),
    artifact_route("clearTracks"),
    artifact_route("clearGeoProducts"),
    artifact_route("clearResult"),
    window_config_route("setCamera"),
    window_config_route("setLayerVisibility"),
    window_config_route("setDisplayMode"),
    time_cursor_route("worldPick"),
    transient_route("previousCamera"),
    transient_route("nextCamera"),
    time_cursor_route("viewCamera"),
    time_cursor_route("setFrameCursor"),
    time_cursor_route("playFrames"),
    window_config_route("setReportTable"),
    host_route("importFrames"),
    host_route("importVideo"),
    host_route("exportQcReport"),
    artifact_route("setActiveExample"),
    import_route("importAbort"),
    artifact_route("applyPreset"),
    window_config_route("setMeshEdit"),
    transient_route("alignTool"),
    align_route("worldToolPick"),
    align_route("alignScale"),
    transient_route("alignUnit"),
    artifact_route("alignGround"),
    artifact_route("resetPlacement"),
    artifact_route("setPlacement"),
    artifact_route("proposeRegion"),
    artifact_route("clearRegion"),
    artifact_route("setRegion"),
    artifact_route("relocateTargetVolume"),
    transient_route("setInspection"),
    time_cursor_route("faceSelection"),
    transient_route("worldPointerDown"),
    transient_route("worldPointerMove"),
    transient_route("worldPointerUp"),
    host_route("importModel"),
    artifact_route("importModelFile"),
    host_route("exportModel"),
    transient_route("setExportOption"),
    artifact_route("setCameraPosition"),
    artifact_route("setCameraPoseMode"),
];

/// 📥️ One import-lane publication row: the streamed document edit plus the importing window's tool state.
const fn import_route(tool_id: &'static str) -> semio_plugin::ArtifactToolPublicationContract {
    semio_plugin::ArtifactToolPublicationContract { tool_id, lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::WindowTransient] }
}

/// 📄️ One document-lane publication row.
const fn artifact_route(tool_id: &'static str) -> semio_plugin::ArtifactToolPublicationContract {
    semio_plugin::ArtifactToolPublicationContract { tool_id, lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] }
}

/// 👁️ One exact window-config publication row.
const fn window_config_route(tool_id: &'static str) -> semio_plugin::ArtifactToolPublicationContract {
    semio_plugin::ArtifactToolPublicationContract { tool_id, lanes: &[semio_plugin::ArtifactToolPublicationLane::WindowConfig] }
}

/// 🕰️ One row of a route that moves the time cursor: the Frames window's cursor and the cursor every window reads.
const fn time_cursor_route(tool_id: &'static str) -> semio_plugin::ArtifactToolPublicationContract {
    semio_plugin::ArtifactToolPublicationContract { tool_id, lanes: &[semio_plugin::ArtifactToolPublicationLane::WindowConfig, semio_plugin::ArtifactToolPublicationLane::Transient] }
}

/// 🖱️ One row of a route that only selects a recovered camera: the time cursor every window reads.
const fn transient_route(tool_id: &'static str) -> semio_plugin::ArtifactToolPublicationContract {
    semio_plugin::ArtifactToolPublicationContract { tool_id, lanes: &[semio_plugin::ArtifactToolPublicationLane::Transient] }
}

/// 📐️ One row of a picking route that may also place the reconstruction: the document and the picked points.
const fn align_route(tool_id: &'static str) -> semio_plugin::ArtifactToolPublicationContract {
    semio_plugin::ArtifactToolPublicationContract { tool_id, lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Transient] }
}

/// 🐚️ One shell-effect-only publication row.
const fn host_route(tool_id: &'static str) -> semio_plugin::ArtifactToolPublicationContract {
    semio_plugin::ArtifactToolPublicationContract { tool_id, lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] }
}

pub(super) fn remodeling_retained_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(REMODELING_RETAINED_RAW_BYTES, REMODELING_RETAINED_WORK_ITEMS, 1, 262_144, 7_500)
}

/// 📏️ One bounded first step per retained route, admitted only while the WHOLE addressable document
/// (streams and their frames, embedded assets, ground control points and their observations, calibrated
/// cameras) plus this edit fit inside `REMODELING_RETAINED_WORK_ITEMS`. `streams.len()` alone would
/// understate a document whose single stream carries a thousand frames, so the frames are counted too.
pub(super) fn remodeling_retained_extent(command: &RemodelingCommand, snapshot: &RemodelingSnapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    if !REMODELING_RETAINED_TOOL_IDS.contains(&command.command_id()) {
        return None;
    }
    let frames: usize = snapshot.streams.iter().map(|stream| stream.frames.len()).sum();
    let observations: usize = snapshot.gcps.iter().map(|gcp| gcp.observations.len()).sum();
    let items = snapshot.streams.len().checked_add(frames)?.checked_add(snapshot.assets.len())?.checked_add(snapshot.gcps.len())?.checked_add(observations)?.checked_add(snapshot.calibration.cameras.len())?.checked_add(1)?;
    (items <= REMODELING_RETAINED_WORK_ITEMS).then_some(1)
}

/// 📊️ The tables the Report window offers.
const REMODELING_REPORT_TABLES: [&str; 5] = ["frames", "cameras", "tracks", "gcps", "qcStages"];

pub(super) fn remodeling_window_config_mutation(
    command: &RemodelingCommand,
    snapshot: Option<&semio_plugin::WindowConfigSnapshot>,
    view: &semio_plugin::ViewModel,
) -> Result<Option<semio_plugin::WindowConfigMutation>, Fault> {
    match command {
        RemodelingCommand::SetCamera(payload) => {
            let shown = view.window_instances.iter().find(|window| Some(window.id.as_str()) == view.window_id.as_deref()).map(|window| window.window_kind_id.as_str());
            match shown {
                Some(capture::windows::frames::REMODELING_PLAY_WINDOW_FRAMES) => Ok(None),
                _ => model::windows::model::config::addressed_camera(view, payload.camera.clone()).map(Some),
            }
        }
        RemodelingCommand::SetLayerVisibility(payload) => {
            let mut config = model::windows::model::config::from_snapshot(snapshot);
            match payload.layer.as_str() {
                "mesh" => config.layers.mesh = payload.visible,
                "dense" => config.layers.dense = Some(payload.visible),
                "sparse" => config.layers.sparse = Some(payload.visible),
                "cameras" => config.layers.cameras = Some(payload.visible),
                "photos" => config.layers.photos = Some(payload.visible),
                "gcps" => config.layers.gcps = payload.visible,
                "motion" => config.layers.motion = payload.visible,
                layer => return Err(Fault::new(FaultOrigin::App, FaultCode::new("remodeling.view.unknown-layer"), format!("no model layer \"{layer}\""))),
            }
            model::windows::model::config::addressed_layers(view, config.layers).map(Some)
        }
        RemodelingCommand::SetMeshEdit(payload) => {
            let config = model::windows::model::config::from_snapshot(snapshot);
            let settings = config.mesh_edit.with(&payload.field, &payload.value).ok_or_else(|| Fault::new(FaultOrigin::App, FaultCode::new("remodeling.mesh-edit.invalid-setting"), format!("mesh edit setting \"{}\" cannot take \"{}\"", payload.field, payload.value)))?;
            model::windows::model::config::addressed_mesh_edit(view, settings).map(Some)
        }
        RemodelingCommand::SetDisplayMode(payload) => {
            let mut settings = model::windows::model::config::from_snapshot(snapshot).view;
            if let Some(representation) = payload.display.strip_prefix("geometry:").filter(|value| matches!(*value, "components" | "reconstruction")) {
                settings.representation = representation.into();
            } else if RemodelingDisplay::from_word(&payload.display).is_some() {
                settings.display = payload.display.clone();
            } else {
                return Err(Fault::new(FaultOrigin::App, FaultCode::new("remodeling.view.unknown-display"), format!("no display mode \"{}\"", payload.display)));
            }
            Ok(Some(model::windows::model::config::addressed_view(remodeling_model_window(view)?, settings)))
        }
        RemodelingCommand::SetReportTable(payload) => {
            if !REMODELING_REPORT_TABLES.contains(&payload.table.as_str()) {
                return Err(Fault::new(FaultOrigin::App, FaultCode::new("remodeling.view.unknown-table"), format!("no report table \"{}\"", payload.table)));
            }
            let mut config = analyze::windows::report::config::from_snapshot(snapshot);
            config.report_table = payload.table.clone();
            analyze::windows::report::config::addressed(view, config).map(Some)
        }
        _ => Ok(None),
    }
}

/// 📤️ A command's emission with what the presentation context adds to it: the QC export says what it did and words its fault.
pub(super) fn remodeling_dispatch(
    command: &RemodelingCommand,
    doc: &ArtifactView<'_, RemodelingSnapshot>,
    cfg: &ConfigView<'_, NoConfig>,
    view: Option<&semio_plugin::ViewModel>,
) -> Result<Emit<RemodelingMutation, NoConfigMutation>, Fault> {
    match command {
        RemodelingCommand::ImportModelFile(payload) => return import_model_file::handle_viewed(payload, doc, view),
        RemodelingCommand::ExportModel(payload) => return export_model::handle_viewed(payload, doc, view),
        RemodelingCommand::ExportQcReport(_) => {}
        _ => return command.dispatch(doc, cfg),
    }
    let mut emit = command.dispatch(doc, cfg).map_err(|fault| export_qc_report::localized_fault(fault, view))?;
    emit.effects.extend(export_qc_report::notice(doc, view));
    Ok(emit)
}

/// ⏱️ The request id of the playback timer.
const REMODELING_PLAYBACK_REQUEST: u64 = 1;

/// 🕰️ Moves the Frames window's cursor for a hand-picked frame, a press of play or pause, or a due playback
/// timer: the window's cursor, the time cursor and play state the windows read, and the next timer. A timer that no
/// longer counts changes nothing.
fn remodeling_time_cursor(
    command: &RemodelingCommand,
    scene: &RemodelingSnapshot,
    snapshot: Option<&semio_plugin::WindowConfigSnapshot>,
    view: &semio_plugin::ViewModel,
    current: &transient::RemodelingTransient,
) -> Result<(Emit<RemodelingMutation, NoConfigMutation>, Vec<transient::RemodelingTransientMutation>), Fault> {
    let mut emit = Emit::default();
    let mut config = capture::windows::frames::config::from_snapshot(snapshot);
    let mut next = current.clone();
    let (window_id, delay) = match command {
        RemodelingCommand::SetFrameCursor(payload) => {
            let frame_index = if let Some(position) = payload.frame_ordinal {
                let stream = payload.stream_id.as_deref().and_then(|id| scene.streams.iter().find(|stream| stream.id == id)).ok_or_else(|| Fault::from("remodeling-frame-stream-stale"))?;
                capture::windows::frames::frame_index_at(stream, position as usize).ok_or_else(|| Fault::from("remodeling-frame-position-stale"))?
            } else { payload.frame_index };
            config.frame_cursor = capture::windows::frames::config::RemodelingFrameCursor { stream_id: payload.stream_id.clone(), frame_index };
            next.playing_window = None;
            (view.window_id.clone(), None)
        }
        RemodelingCommand::PlayFrames(payload) => {
            let window_id = payload.window_id.clone().or_else(|| view.window_id.clone());
            config.frame_cursor = capture::windows::frames::followed(&config.frame_cursor, current.stream_id.as_deref(), current.frame_index);
            let state = capture::windows::frames::Playback { playing: window_id.is_some() && window_id == current.playing_window, generation: current.playback };
            let Some((cursor, state, delay)) = capture::windows::frames::playback(scene, &config.frame_cursor, state, payload.playback) else { return Ok((emit, Vec::new())) };
            config.frame_cursor = cursor;
            next.playback = state.generation;
            next.playing_window = window_id.clone().filter(|_| state.playing);
            (window_id, delay)
        }
        _ => return Ok((emit, Vec::new())),
    };
    let window_id = window_id.ok_or_else(|| Fault::from("remodeling-frames-window-required"))?;
    if !view.window_instances.iter().any(|window| window.id == window_id && window.window_kind_id == capture::windows::frames::REMODELING_PLAY_WINDOW_FRAMES) {
        return Err(Fault::from("remodeling-frames-window-kind-required"));
    }
    if let Some((stream, frame_index)) = capture::windows::frames::cursored_frame(scene, &config.frame_cursor) {
        next.stream_id = Some(stream.id.clone());
        next.frame_index = frame_index;
        next.selected_camera = None;
    }
    if let (Some(delay_ms), RemodelingCommand::PlayFrames(_)) = (delay, command) {
        let args = semio_framework_value::DslValue::object([
            ("windowId".to_string(), semio_framework_value::DslValue::String(window_id.clone())),
            ("windowKindId".to_string(), semio_framework_value::DslValue::String(capture::windows::frames::REMODELING_PLAY_WINDOW_FRAMES.to_string())),
            ("playback".to_string(), semio_framework_value::DslValue::uint(u64::from(next.playback))),
        ]);
        emit.effects.push(semio_plugin::Effect::DispatchAction { req: semio_plugin::RequestId(REMODELING_PLAYBACK_REQUEST), action: "playFrames".into(), args: Some(args), delay_ms });
    }
    emit.window_config_mutations.push(capture::windows::frames::config::addressed_window(&window_id, config));
    Ok((emit, vec![transient::RemodelingTransientMutation::Snapshot { transient: next }]))
}

/// 🔎️ Chooses what the windows inspect: the point colouring, the frame picture, the matched pair or the match.
fn remodeling_inspection(command: &RemodelingCommand, current: &transient::RemodelingTransient) -> Result<Vec<transient::RemodelingTransientMutation>, Fault> {
    let RemodelingCommand::SetInspection(payload) = command else { return Ok(Vec::new()) };
    let mut choice = model::windows::model::options::point_colours::choice(current);
    if !choice.choose(&payload.field, &payload.value) {
        return Err(Fault::new(FaultOrigin::App, FaultCode::new("remodeling.view.unknown-inspection"), format!("inspection \"{}\" cannot take \"{}\"", payload.field, payload.value)));
    }
    let next = transient::RemodelingTransient { point_colours: choice.point_colours, frame_picture: choice.picture, match_pair: choice.pair, match_number: choice.match_number, ..current.clone() };
    Ok(match next == *current {
        true => Vec::new(),
        false => vec![transient::RemodelingTransientMutation::Snapshot { transient: next }],
    })
}

/// 🪟️ The dispatching Model window.
fn remodeling_model_window(view: &semio_plugin::ViewModel) -> Result<&str, Fault> {
    let id = view.window_id.as_deref().filter(|id| view.window_instances.iter().any(|window| window.id == *id && window.window_kind_id == model::windows::model::REMODELING_PLAY_WINDOW_MAIN));
    id.ok_or_else(|| Fault::from("remodeling-model-window-required"))
}

/// 📷️ Selects a recovered camera by moving the time cursor to its frame — the picked one, or the one before or after
/// the selected one — and, for `viewCamera`, switches the Model window between looking through it and its free view.
/// Picking anything but a camera clears the selection.
fn remodeling_camera_command(
    command: &RemodelingCommand,
    scene: &RemodelingSnapshot,
    snapshot: Option<&semio_plugin::WindowConfigSnapshot>,
    view: Option<&semio_plugin::ViewModel>,
    current: &transient::RemodelingTransient,
) -> Result<(Emit<RemodelingMutation, NoConfigMutation>, Vec<transient::RemodelingTransientMutation>), Fault> {
    let mut emit = Emit::default();
    if let RemodelingCommand::PickCamera(payload) = command {
        let picked = payload.id.as_deref().and_then(|id| scene.component_assembly.as_ref().and_then(|assembly| assembly.picked_occurrence(id)));
        let mut settings = model::windows::model::config::from_snapshot(snapshot).view;
        if picked.is_some() || !settings.selected_occurrence.is_empty() {
            let view = view.ok_or_else(|| Fault::from("remodeling-window-view-required"))?;
            let id = remodeling_model_window(view)?;
            settings.selected_occurrence = picked.unwrap_or_default().into();
            emit.window_config_mutations.push(model::windows::model::config::addressed_view(id, settings));
        }
        if picked.is_some() { return Ok((emit, Vec::new())); }
    }
    let selected = model::windows::model::selected_camera(scene, current);
    let step = |forward| remodeling_step_camera(scene, selected.as_deref().unwrap_or_default(), forward).map(str::to_string);
    let camera = match command {
        RemodelingCommand::PickCamera(payload) => payload.id.as_deref().and_then(|instance| remodeling_picked_camera(scene, instance)).map(str::to_string),
        RemodelingCommand::PreviousCamera(_) => step(false).or_else(|| selected.clone()),
        RemodelingCommand::NextCamera(_) => step(true).or_else(|| selected.clone()),
        RemodelingCommand::ViewCamera(_) => {
            let view = view.ok_or_else(|| Fault::from("remodeling-window-view-required"))?;
            let id = remodeling_model_window(view)?;
            let mut settings = model::windows::model::config::from_snapshot(snapshot).view;
            settings.viewing = !(settings.viewing && selected.is_some());
            let camera = selected.clone().or_else(|| step(true));
            settings.viewing &= camera.is_some();
            emit.window_config_mutations.push(model::windows::model::config::addressed_view(id, settings));
            camera
        }
        _ => return Ok((emit, Vec::new())),
    };
    let mut next = current.clone();
    match camera.as_deref() {
        Some(id) => {
            next.selected_camera = Some(id.to_owned());
            if let Some((stream, frame)) = remodeling_camera_frame(scene, id) { next.stream_id = Some(stream.id.clone()); next.frame_index = frame.index; }
        }
        None => { next.selected_camera = None; next.stream_id = None; }
    }
    if next == *current {
        return Ok((emit, Vec::new()));
    }
    next.playing_window = None;
    Ok((emit, vec![transient::RemodelingTransientMutation::Snapshot { transient: next }]))
}

/// 📤️ One of the Export panel's shared choices, kept in the editor.
fn remodeling_export_option(option: &str, value: &str, current: &transient::RemodelingTransient) -> Result<Vec<transient::RemodelingTransientMutation>, Fault> {
    let unknown = || align::refused("remodeling.export.option", "there is no such export choice");
    let mut next = current.clone();
    let (chosen, known) = match option {
        "unit" => (&mut next.export_unit, value == MESH_FILE_AUTO || MESH_FILE_UNITS.iter().any(|(id, _)| *id == value)),
        "up" => (&mut next.export_up, value == MESH_FILE_AUTO || MESH_FILE_UPS.iter().any(|(id, _)| *id == value)),
        "texture" => (&mut next.export_texture, value == MESH_TEXTURE_ORIGINAL || MESH_TEXTURE_EDGES.iter().any(|(id, _)| *id == value)),
        _ => return Err(unknown()),
    };
    if !known {
        return Err(unknown());
    }
    *chosen = value.to_string();
    Ok(if next == *current { Vec::new() } else { vec![transient::RemodelingTransientMutation::Snapshot { transient: next }] })
}

/// 📐️ The alignment commands that keep their state in the editor: the chosen tool, the picked points and the distance
/// unit. A complete set of points places the reconstruction in one edit; scale waits for its typed distance.
fn remodeling_align_command(
    command: &RemodelingCommand,
    scene: &RemodelingSnapshot,
    current: &transient::RemodelingTransient,
) -> Result<(Emit<RemodelingMutation, NoConfigMutation>, Vec<transient::RemodelingTransientMutation>), Fault> {
    let mut emit = Emit::default();
    let mut next = current.clone();
    match command {
        RemodelingCommand::AlignTool(payload) if payload.tool == "clearMeasure" => next.align_points = Vec::new(),
        RemodelingCommand::AlignTool(payload) if payload.tool == "measureScale" => {
            if current.align_points.len() != 6 {
                return Err(align::refused("remodeling.align.no-points", "measure two points first"));
            }
            next.align_tool = Some("scale".to_string());
        }
        RemodelingCommand::AlignTool(payload) => {
            let tool = Some(payload.tool.as_str()).filter(|tool| !tool.is_empty() && current.align_tool.as_deref() != Some(*tool));
            match tool {
                Some("region") if scene.region.is_none() => return Err(align::refused("remodeling.align.no-region", "propose a region first")),
                Some("region") | None => {}
                Some(tool) if !ALIGN_PICK_TOOLS.iter().any(|(name, _)| *name == tool) => return Err(align::refused("remodeling.align.value", "there is no such alignment tool")),
                Some(_) if scene.results.mesh.source == MeshSource::Placeholder => return Err(align::refused("remodeling.align.no-mesh", "points are picked on the mesh; reconstruct or import one first")),
                Some(_) => {}
            }
            next.align_tool = tool.map(str::to_string);
            next.align_points = Vec::new();
        }
        RemodelingCommand::AlignUnit(payload) => {
            if !ALIGN_UNITS.iter().any(|(unit, _)| *unit == payload.unit) {
                return Err(align::refused("remodeling.align.value", "there is no such distance unit"));
            }
            next.align_unit = Some(payload.unit.clone());
        }
        RemodelingCommand::AlignPick(payload) if current.align_tool.is_none() && payload.id == model::windows::model::REMODELING_MESH_ID => {
            if next.align_points.len() >= 6 {
                next.align_points = Vec::new();
            }
            next.align_points.extend(similarity(&scene.placement).invert([payload.x, payload.y, payload.z]));
        }
        RemodelingCommand::AlignPick(payload) => {
            let wanted = current.align_tool.as_deref().and_then(|tool| ALIGN_PICK_TOOLS.iter().find(|(name, _)| *name == tool));
            let Some((tool, wanted)) = wanted.filter(|_| payload.id == model::windows::model::REMODELING_MESH_ID) else { return Ok((emit, Vec::new())) };
            if next.align_points.len() >= wanted * 3 {
                next.align_points = Vec::new();
            }
            next.align_points.extend(similarity(&scene.placement).invert([payload.x, payload.y, payload.z]));
            if next.align_points.len() == wanted * 3 && *tool != "scale" {
                let points = next.align_points.as_chunks::<3>().0;
                let placement = match *tool {
                    "ground" => ground_placement(&scene.placement, [points[0], points[1], points[2]], &camera_centres(scene)).ok_or_else(|| align::refused("remodeling.align.collinear", "the three points lie on one line; pick them again"))?,
                    _ => origin_placement(&scene.placement, points[0]),
                };
                emit = align::placed(placement);
                next.align_tool = None;
                next.align_points = Vec::new();
            }
        }
        RemodelingCommand::AlignScale(payload) => {
            let points = next.align_points.as_chunks::<3>().0;
            if current.align_tool.as_deref() != Some("scale") || points.len() < 2 {
                return Err(align::refused("remodeling.align.no-points", "pick the two points first"));
            }
            let unit = current.align_unit.as_deref().unwrap_or("m");
            let factor = ALIGN_UNITS.iter().find(|(name, _)| *name == unit).map_or(1.0, |(_, factor)| *factor);
            let distance: f64 = payload.distance.trim().replace(',', ".").parse().map_err(|_| align::refused("remodeling.align.number", "this is not a number"))?;
            let placement = scaled_placement(&scene.placement, points[0], points[1], distance * factor).ok_or_else(|| align::refused("remodeling.align.value", "the distance must be above zero and the two points must differ"))?;
            emit = align::placed(placement);
            next.align_tool = None;
            next.align_points = Vec::new();
        }
        _ => return Ok((emit, Vec::new())),
    }
    let changes = if next == *current { Vec::new() } else { vec![transient::RemodelingTransientMutation::Snapshot { transient: next }] };
    Ok((emit, changes))
}

pub(super) struct RemodelingWindowCommandWork { pub(super) tool_id: &'static str, completed: bool }

impl RemodelingWindowCommandWork {
    pub(super) fn new(tool_id: &'static str) -> Self { Self { tool_id, completed: false } }
}

impl ArtifactCommandWork<EditorApp<RemodelingPlayApp>> for RemodelingWindowCommandWork {
    fn tool_id(&self) -> &'static str { self.tool_id }
    fn terminal_frame_release_bytes(&self) -> Option<usize> { Some(size_of::<Self>()) }
    fn extent(
        &self,
        command: &RemodelingCommand,
        snapshot: &RemodelingSnapshot,
        interaction: &protocol::InteractionState,
        _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<RemodelingPlayApp>>>,
    ) -> Option<usize> {
        (!self.completed && command.command_id() == self.tool_id).then(|| remodeling_retained_extent(command, snapshot, interaction)).flatten()
    }
    fn step(
        &mut self,
        input: &semio_plugin::retained_command::ArtifactCommandInputs<'_, EditorApp<RemodelingPlayApp>>,
    _cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<semio_plugin::retained_command::ArtifactCommandWorkStep<EditorApp<RemodelingPlayApp>>, semio_framework_job::OriginalTurnFailure> {
        let original: Result<_, Fault> = (|| {
        if self.completed || input.command.command_id() != self.tool_id {
            return Err(Fault::new(FaultOrigin::App, FaultCode::new("remodeling.retained.route"), "the bounded Remodeling work rejects an undeclared or completed route"));
        }
        let window = input.context.and_then(|context| context.window_config.as_ref());
        let config_view = ConfigView { snapshot: input.config, window };
        let document = ArtifactView::with_operation(input.snapshot, input.history, input.operation.clone());
        let resting = transient::from_snapshot(input.context.and_then(|context| context.window_transient.as_ref()));
        if let Some(imported) = input.command.import_in_window(&document, &config_view, &resting, input.context.and_then(|context| context.view_state.as_deref())) {
            let (emit, next) = imported?;
            let window_transient = match next == resting {
                true => Vec::new(),
                false => vec![transient::addressed(input.context.and_then(|context| context.view_state.as_deref()).ok_or_else(import_video_frame_payload::import_window_required)?, next)?],
            };
            self.completed = true;
            return Ok(semio_plugin::retained_command::ArtifactCommandWorkStep::CompleteWithEphemeral { emit, ephemeral: EphemeralEmit { window_transient, ..Default::default() } });
        }
        if matches!(input.command, RemodelingCommand::SetFrameCursor(_) | RemodelingCommand::PlayFrames(_)) {
            let view = input.context.and_then(|context| context.view_state.as_deref()).ok_or_else(|| Fault::from("remodeling-window-view-required"))?;
            let current = input.context.map(|context| context.transient.as_ref()).ok_or_else(|| Fault::from("remodeling-window-view-required"))?;
            let (emit, transient) = remodeling_time_cursor(input.command, input.snapshot, window, view, current)?;
            self.completed = true;
            return Ok(semio_plugin::retained_command::ArtifactCommandWorkStep::CompleteWithEphemeral { emit, ephemeral: EphemeralEmit { transient, ..Default::default() } });
        }
        if matches!(input.command, RemodelingCommand::FaceSelection(_) | RemodelingCommand::WorldPointerDown(_) | RemodelingCommand::WorldPointerMove(_) | RemodelingCommand::WorldPointerUp(_)) {
            let view = input.context.and_then(|context| context.view_state.as_deref()).ok_or_else(|| Fault::from("remodeling-window-view-required"))?;
            let current = input.context.map(|context| context.transient.as_ref()).ok_or_else(|| Fault::from("remodeling-window-view-required"))?;
            let (emit, transient) = match input.command {
                RemodelingCommand::FaceSelection(payload) => face_commands::run(&payload.verb, input.snapshot, current, remodeling_model_window(view)?, window, view)?,
                command => (Emit::default(), face_commands::pointer(command, input.snapshot, current, window, view)?),
            };
            self.completed = true;
            return Ok(semio_plugin::retained_command::ArtifactCommandWorkStep::CompleteWithEphemeral { emit, ephemeral: EphemeralEmit { transient, ..Default::default() } });
        }
        if matches!(input.command, RemodelingCommand::SetInspection(_)) {
            let current = input.context.map(|context| context.transient.as_ref()).ok_or_else(|| Fault::from("remodeling-window-view-required"))?;
            let transient = remodeling_inspection(input.command, current)?;
            self.completed = true;
            return Ok(semio_plugin::retained_command::ArtifactCommandWorkStep::CompleteWithEphemeral { emit: Emit::default(), ephemeral: EphemeralEmit { transient, ..Default::default() } });
        }
        if matches!(input.command, RemodelingCommand::PickCamera(_) | RemodelingCommand::PreviousCamera(_) | RemodelingCommand::NextCamera(_) | RemodelingCommand::ViewCamera(_)) {
            let view = input.context.and_then(|context| context.view_state.as_deref());
            let current = input.context.map(|context| context.transient.as_ref()).ok_or_else(|| Fault::from("remodeling-window-view-required"))?;
            let (emit, transient) = remodeling_camera_command(input.command, input.snapshot, window, view, current)?;
            self.completed = true;
            return Ok(semio_plugin::retained_command::ArtifactCommandWorkStep::CompleteWithEphemeral { emit, ephemeral: EphemeralEmit { transient, ..Default::default() } });
        }
        if let RemodelingCommand::SetExportOption(payload) = input.command {
            let current = input.context.map(|context| context.transient.as_ref()).ok_or_else(|| Fault::from("remodeling-window-view-required"))?;
            let transient = remodeling_export_option(&payload.option, &payload.value, current)?;
            self.completed = true;
            return Ok(semio_plugin::retained_command::ArtifactCommandWorkStep::CompleteWithEphemeral { emit: Emit::default(), ephemeral: EphemeralEmit { transient, ..Default::default() } });
        }
        if matches!(input.command, RemodelingCommand::AlignTool(_) | RemodelingCommand::AlignPick(_) | RemodelingCommand::AlignScale(_) | RemodelingCommand::AlignUnit(_)) {
            let current = input.context.map(|context| context.transient.as_ref()).ok_or_else(|| Fault::from("remodeling-window-view-required"))?;
            let (emit, transient) = remodeling_align_command(input.command, input.snapshot, current)?;
            self.completed = true;
            return Ok(semio_plugin::retained_command::ArtifactCommandWorkStep::CompleteWithEphemeral { emit, ephemeral: EphemeralEmit { transient, ..Default::default() } });
        }
        let view = input.context.and_then(|context| context.view_state.as_deref());
        let mut emit = remodeling_dispatch(input.command, &document, &config_view, view)?;
        if matches!(input.command, RemodelingCommand::SetCamera(_) | RemodelingCommand::SetLayerVisibility(_) | RemodelingCommand::SetDisplayMode(_) | RemodelingCommand::SetReportTable(_) | RemodelingCommand::SetMeshEdit(_)) {
            let view = input.context.and_then(|context| context.view_state.as_deref()).ok_or_else(|| Fault::from("remodeling-window-view-required"))?;
            if let Some(mutation) = remodeling_window_config_mutation(input.command, window, view)? { emit.window_config_mutations.push(mutation); }
        }
        self.completed = true;
        Ok(semio_plugin::retained_command::ArtifactCommandWorkStep::Complete(emit))
    
        })();
        original.map_err(semio_framework_job::OriginalTurnFailure::from)
    }
}

/// 🏭️ The app-owned retained command job factory — `factory_type:` in the proof block below binds this
/// exact Rust type to `EditorApp<RemodelingPlayApp>`, which is what turns a bare (and therefore
/// `interactive-job.missing-owned-reducer`) proof into an exact-owner proof.
pub(super) struct RemodelingRetainedCommandJobFactory {
    keys: Vec<ToolFactoryKey>,
}

impl RemodelingRetainedCommandJobFactory {
    pub(super) fn new(controller_id: &str) -> Self {
        Self { keys: REMODELING_RETAINED_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl semio_framework::ToolJobFactory for RemodelingRetainedCommandJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<RemodelingPlayApp>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<RemodelingPlayApp>>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        REMODELING_RETAINED_PAYLOAD_SCHEMA
    }

    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> ToolExecutionContract {
        remodeling_retained_contract()
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: REMODELING_RETAINED_RAW_BYTES, checkpoint_resume: false);

}

impl semio_plugin::ArtifactOwnedToolJobFactory for RemodelingRetainedCommandJobFactory {
    type Owner = EditorApp<RemodelingPlayApp>;
    const TOOL_IDS: &'static [&'static str] = REMODELING_RETAINED_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = REMODELING_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [semio_plugin::ArtifactToolPublicationContract] = REMODELING_PUBLICATION_CONTRACTS;
}
//#endregion 🧵️RetainedCommands
//#endregion 🔖️RemodelingPlayApp

#[cfg(test)]
mod occurrence_tests {
    use super::*;
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{default_remodeling_scene, RemodelingComponentInstance};

    #[test]
    fn occurrence_pick_targets_window_without_changing_camera_cursor() {
        let mesh = semio_plugin::MeshData { positions: vec![0.0,0.0,0.0,1.0,0.0,0.0,0.0,1.0,0.0], indices: vec![0,1,2], ..Default::default() };
        let instances = ["left", "right"].into_iter().map(|id| RemodelingComponentInstance { id: id.into(), component_id: "triangle".into(), translation: [0.0; 3], rotation_wxyz: [1.0,0.0,0.0,0.0], scale: [1.0; 3] }).collect();
        let prepared = semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::prepare_remodeling_component_assembly(&[("triangle".into(),"Triangle".into(),mesh)], instances).unwrap();
        let (assembly, children) = prepared.into_parts();
        let mut scene = default_remodeling_scene();
        scene.component_assembly = Some(assembly);
        scene.durable_artifacts = children;
        let view = semio_plugin::ViewModel { window_id: Some("window-a".into()), window_instances: vec![semio_plugin::ViewWindowInstance { id: "window-a".into(), window_kind_id: model::windows::model::REMODELING_PLAY_WINDOW_MAIN.into() }, semio_plugin::ViewWindowInstance { id: "window-b".into(), window_kind_id: model::windows::model::REMODELING_PLAY_WINDOW_MAIN.into() }], ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
        let cursor = transient::RemodelingTransient { stream_id: Some("camera-stream".into()), frame_index: 3, ..Default::default() };
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🚪️io/🧪️tests/🕸️mesh-content/🧫️occurrence-selection.json")).unwrap();
        for row in fixture["cases"].as_array().unwrap().iter().filter(|row| row["occurrence"].is_string()) {
            let command = RemodelingCommand::PickCamera(pick_camera::PickCamera { id: Some(row["id"].as_str().unwrap().into()) });
            let (emit, changes) = remodeling_camera_command(&command, &scene, None, Some(&view), &cursor).unwrap();
            assert_eq!(emit.window_config_mutations.len(), 1);
            assert!(changes.is_empty());
        }
    }
}


#[cfg(test)]
#[path = "🧪️camera-navigation.rs"]
mod camera_navigation_tests;

#[cfg(test)]
#[test]
fn export_choices_survive_transient_snapshots() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧬️export-options.json")).unwrap();
    let mut current = transient::RemodelingTransient::default();
    for choice in law["choices"].as_array().unwrap() {
        let option = choice["option"].as_str().unwrap();
        let value = choice["value"].as_str().unwrap();
        let changes = remodeling_export_option(option, value, &current).unwrap();
        let [transient::RemodelingTransientMutation::Snapshot { transient }] = changes.as_slice() else { panic!("expected one snapshot") };
        current = transient.clone();
        assert!(remodeling_export_option(option, value, &current).unwrap().is_empty());
    }
    assert_eq!((&*current.export_unit, &*current.export_up, &*current.export_texture), ("cm", "y", "1024"));
    for choice in law["invalid"].as_array().unwrap() {
        assert!(remodeling_export_option(choice["option"].as_str().unwrap(), choice["value"].as_str().unwrap(), &current).is_err());
    }
}
