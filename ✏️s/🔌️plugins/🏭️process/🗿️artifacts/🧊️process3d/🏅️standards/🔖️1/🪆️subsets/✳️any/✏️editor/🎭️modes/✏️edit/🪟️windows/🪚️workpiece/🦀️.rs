//! 🪚️ Process 3d play app — the workpiece window: the 3D world view of the processed stock, plus the
//! process-timeline engagement (cursor stepper + command-line input).
use semio_framework::kernel::Effect;

use semio_s_artifact_process_process3d_config::{Process3dConfig, Process3dConfigMutation, Process3dConfigSetUtilityRequest};
use crate::windows::workpiece::options;
use semio_s_artifact_process_process3d_model::{snapshot::Process3dSnapshot, snapshot::ProcessWorkingScene, snapshot::WorkingSolid};
use semio_framework_pack_json as json;
use semio_s_artifact_process_process3d_kit::{PROCESS3D_GRANULARITY_OBJECT, PROCESS3D_INTERACTION_DOMAIN};
use semio_plugin::{scene_surface, world3d_scene};
use semio_plugin::world3d_camera_json;
use semio_plugin::world3d_selection_json;
use semio_plugin::ActionDescriptor;
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::SurfaceKind;
use semio_plugin::UiAssemblyResult;
use semio_plugin::WindowEngagement;
use semio_plugin::WindowEngagementControl;
use semio_plugin::WindowEngagementInput;
use semio_plugin::WindowEngagementStatus;
use semio_plugin::WindowEngagementUtilityRequest;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowMeasure;
use semio_plugin::WindowOptions;
use semio_plugin::WorldSunConfig;

/// 👆️ Placement assessment and ghost previews, owned by the workpiece-placement crate.
pub use semio_s_artifact_process_process3d_workpiece_placement as placement;

//#region 🔖️Constants
pub const PROCESS_3D_PLAY_WINDOW_MAIN: &str = "process-workpiece";
pub const PROCESS_3D_PLAY_BODY_MAIN: &str = "process.play.main";
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the app manifest by `crate::editor::process3d::create_process3d_app`. `options.measures`
/// stays empty here on purpose: this window's measures are config-derived and rebuilt per frame by
/// `window_measures`, never frozen into the manifest.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: PROCESS_3D_PLAY_WINDOW_MAIN.into(),
        label: LocalizedLabel::native("Workpiece", "Werkstück"),
        body_key: PROCESS_3D_PLAY_BODY_MAIN.into(),
        surface_kind: SurfaceKind::World3d,
        icon_id: "hammer".into(),
        options: WindowOptions::default(),
        actions: Vec::new(),
        utilities: Vec::new(),
        interactions: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
    }
}

/// 🎚️ The live chrome measures for this window, collected from its `☑️options/*` components.
pub fn window_measures(config: &Process3dConfig, is_de: bool) -> Vec<WindowMeasure> {
    vec![options::sun::measure(&config_sun(config), is_de)]
}
//#endregion 🔖️Definition

//#region 🔖️Sun
/// 🌞️ Reconstructs the shared framework `WorldSunConfig` shape from `Process3dConfig`'s flattened sun
/// fields — `world3d_scene`/`world3d_sun_measures` are shared SDK primitives that still take the
/// nested struct.
pub fn config_sun(cfg: &Process3dConfig) -> WorldSunConfig {
    WorldSunConfig { enabled: cfg.sun_enabled, azimuth: cfg.sun_azimuth, elevation: cfg.sun_elevation, intensity: cfg.sun_intensity, color: cfg.sun_color.clone() }
}
//#endregion 🔖️Sun

//#region 🔖️Selection
/// 🖱️ The placement session gates ground clicks; unaddressed face drags are disabled.
fn process3d_selection_json(placement_active: bool, touch_preview: bool, selected: &[String], hovered: Option<&str>) -> String {
    let mut value: semio_framework::DslValue = json::from_json_str(&world3d_selection_json("rectangle", selected, hovered), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap_or_else(|_| semio_framework::DslValue::Object(Vec::new()));
    if let semio_framework::DslValue::Object(entries) = &mut value {
        entries.retain(|(key, _)| key != "engagementSessionActive" && key != "engagementTouchPreview" && key != "faceDragActive");
        entries.push(("engagementSessionActive".to_string(), semio_framework::DslValue::Bool(placement_active)));
        entries.push(("engagementTouchPreview".to_string(), semio_framework::DslValue::Bool(placement_active && touch_preview)));
        entries.push(("faceDragActive".to_string(), semio_framework::DslValue::Bool(false)));
    }
    json::to_json_string(&value)
}

/// 🎯️ The selected ids that name a shown piece, attachment or face of one.
fn workpiece_selected_ids(shown: &[String], selected: &[String]) -> Vec<String> {
    selected.iter().filter(|id| semio_s_artifact_process_process3d_kit::workpiece_target(shown, id)).cloned().collect()
}

/// 🪞️ The shown piece a step row stands for: its input while that is still shown, else its attachment, else the first shown piece derived from its outputs.
fn shown_piece_of_step<'a>(snapshot: &'a Process3dSnapshot, shown: &'a [String], step: &'a semio_s_artifact_process_process3d_model::snapshot::ProcessStep, depth: usize) -> Option<&'a str> {
    use semio_s_artifact_process_process3d_model::snapshot::{attachment_id, piece_producer};
    let is_shown = |id: &str| shown.iter().find(|piece| piece.as_str() == id).map(String::as_str);
    if let Some(input) = is_shown(&step.input) {
        return Some(input);
    }
    if depth == 0 {
        return None;
    }
    let attachment = attachment_id(&step.id);
    if let Some(found) = is_shown(&attachment) {
        return Some(found);
    }
    snapshot.step_payloads.iter().filter(|next| piece_producer(&next.input).is_some_and(|(producer, _)| producer == step.id)).find_map(|next| shown_piece_of_step(snapshot, shown, next, depth - 1)).or_else(|| {
        shown.iter().filter_map(|piece| piece_producer(piece).filter(|(producer, _)| *producer == step.id).map(|(_, index)| (index, piece.as_str()))).min_by_key(|(index, _)| *index).map(|(_, piece)| piece)
    })
}

/// 🪞️ The piece a hover lands on: the piece itself, or for a step row the shown piece it stands for.
fn hovered_piece<'a>(snapshot: &'a Process3dSnapshot, shown: &'a [String], hovered: &'a [String]) -> Option<&'a str> {
    hovered.iter().find_map(|id| {
        let object = semio_s_artifact_process_process3d_kit::piece_actions::target_object(id);
        match snapshot.step_payloads.iter().find(|step| step.id == object) {
            Some(step) => shown_piece_of_step(snapshot, shown, step, snapshot.step_payloads.len()),
            None => semio_s_artifact_process_process3d_kit::workpiece_target(shown, id).then_some(id.as_str()),
        }
    })
}

fn process3d_window_action(action: &str, args: Option<semio_framework::DslValue>) -> ActionDescriptor {
    ActionDescriptor { controller_id: semio_s_artifact_process_process3d_kit::PROCESS_3D_PLAY_CONTROLLER_ID.into(), action: action.into(), args }
}
//#endregion 🔖️Selection

//#region 🔖️PreviewCache
/// 🧩️ One shown piece or attachment: its mesh and instance, both keyed by the piece id so a viewport pick names the piece.
struct ShownPiece {
    id: String,
    mesh: json::Value,
    instance: json::Value,
    vibration: Option<semio_s_artifact_process_process3d_inferences::vibration::VibrationProgress>,
}

fn shown_piece(snapshot: &Process3dSnapshot, id: &str, mesh: semio_plugin::MeshData, display_only: bool) -> ShownPiece {
    let floats = |values: [f64; 3]| json::Value::Array(values.into_iter().map(json::Value::from).collect());
    let position = if display_only { snapshot.stock_pose.position } else { [0.0; 3] };
    let rotation = if display_only { display_rotation(&snapshot.stock_pose) } else { [0.0, 0.0, 0.0, 1.0] };
    let label = if id == snapshot.stock_id { snapshot.stock_label.clone() } else { id.to_owned() };
    ShownPiece {
        id: id.to_owned(),
        vibration: None,
        mesh: json::object([("id".to_string(), json::Value::String(id.to_owned())), ("data".to_string(), json::Value::from(mesh))]),
        instance: json::object([
            ("id".to_string(), json::Value::String(id.to_owned())),
            ("meshId".to_string(), json::Value::String(id.to_owned())),
            ("position".to_string(), floats(position)),
            ("rotation".to_string(), json::Value::Array(rotation.into_iter().map(json::Value::from).collect())),
            ("scale".to_string(), floats([1.0, 1.0, 1.0])),
            ("label".to_string(), json::Value::String(label)),
            ("selected".to_string(), json::Value::Bool(false)),
            ("hovered".to_string(), json::Value::Bool(false)),
        ]),
    }
}

/// 🖼️ The wire payload of the shown pieces, without the ones an isolate hides; empty after a fully subtractive step.
fn pieces_payload(pieces: &[ShownPiece], isolated: Option<&str>) -> (String, String) {
    let visible = || pieces.iter().filter(move |piece| isolated.is_none_or(|id| piece.id == id));
    (json::to_string_array(visible().map(|piece| &piece.mesh)), json::to_string_array(visible().map(|piece| &piece.instance)))
}

/// 🗃️ Shares one kernel evaluation between the workpiece surface and the engagement readout.
struct Process3dPreviewCache {
    scene: ProcessWorkingScene,
    resolved_up_to: Option<usize>,
    pieces: Vec<ShownPiece>,
    volume: Option<f64>,
    display_only: bool,
    failure: Option<String>,
}

fn with_preview_cache<T>(snapshot: &Process3dSnapshot, resolved_up_to: Option<usize>, read: impl FnOnce(&Process3dPreviewCache) -> T) -> T {
    use std::sync::{Arc, Mutex};

    static CACHE: Mutex<Option<Arc<Process3dPreviewCache>>> = Mutex::new(None);
    let cached = CACHE.lock().ok().and_then(|slot| slot.clone());
    if let Some(entry) = cached.filter(|entry| {
        let stock = &entry.scene.stock;
        entry.resolved_up_to == resolved_up_to
            && stock.id == snapshot.stock_id
            && stock.label == snapshot.stock_label
            && stock.pose == snapshot.stock_pose
            && stock.solid == snapshot.stock_payload.solid
            && stock.material == snapshot.stock_payload.material
            && entry.scene.steps == snapshot.step_payloads
    }) {
        return read(&entry);
    }

    let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
    let entry = Arc::new(build_preview_cache(snapshot, scene, resolved_up_to));
    let retired = CACHE.lock().ok().and_then(|mut slot| slot.replace(Arc::clone(&entry)));
    drop(retired);
    read(&entry)
}

fn imported_mesh_preview(url: &str) -> Option<semio_plugin::MeshData> {
    use semio_framework::mesh_io::{GlbImporter, MeshImporter};
    let bytes = semio_s_artifact_process_process3d_model::snapshot::decode_process3d_model_data_url(url)?;
    GlbImporter.import(&bytes).ok()
}

fn display_rotation(pose: &semio_s_artifact_process_process3d_model::snapshot::Pose) -> [f64; 4] {
    let [x, y, z] = pose.axis;
    let length = x.hypot(y).hypot(z);
    if length == 0.0 || !length.is_finite() || !pose.angle.is_finite() {
        return [0.0, 0.0, 0.0, 1.0];
    }
    let (sine, cosine) = (pose.angle * 0.5).sin_cos();
    let scale = sine / length;
    [x * scale, y * scale, z * scale, cosine]
}

fn build_preview_cache(snapshot: &Process3dSnapshot, scene: ProcessWorkingScene, resolved_up_to: Option<usize>) -> Process3dPreviewCache {
    let (pieces, volume, display_only, failure) = match &scene.stock.solid {
        WorkingSolid::ImportedMesh { mesh_url } => {
            let mesh = imported_mesh_preview(mesh_url);
            let shown = mesh.is_some();
            (mesh.map(|mesh| vec![shown_piece(snapshot, &snapshot.stock_id, mesh, true)]).unwrap_or_default(), None, shown, None)
        }
        _ => {
            let evaluated = semio_s_artifact_process_process3d_inferences::processed_pieces(&scene, resolved_up_to).and_then(|pieces| {
                semio_s_artifact_process_process3d_inferences::processed_volume(&scene, resolved_up_to).map(|volume| (pieces, volume))
            });
            match evaluated {
                Ok((pieces, volume)) => (pieces.into_iter().map(|piece| { let mut shown = shown_piece(snapshot, &piece.id, piece.mesh, false); shown.vibration = piece.vibration; shown }).collect(), Some(volume), false, None),
                Err(error) => (Vec::new(), None, false, Some(error.to_string())),
            }
        }
    };
    Process3dPreviewCache { scene, resolved_up_to, pieces, volume, display_only, failure }
}

fn shown_piece_payload(snapshot: &Process3dSnapshot, resolved_up_to: Option<usize>, isolated: Option<&str>) -> (String, String, Vec<String>) {
    with_preview_cache(snapshot, resolved_up_to, |entry| {
        let (meshes, instances) = pieces_payload(&entry.pieces, isolated);
        let shown = entry.pieces.iter().filter(|piece| isolated.is_none_or(|id| piece.id == id)).map(|piece| piece.id.clone()).collect();
        (meshes, instances, shown)
    })
}

/// 📐️ The replayed solid's volume, served from the same memo as the mesh.
fn preview_readout(snapshot: &Process3dSnapshot, resolved_up_to: Option<usize>) -> (Option<f64>, bool, Option<String>) {
    with_preview_cache(snapshot, resolved_up_to, |entry| (entry.volume, entry.display_only, entry.failure.clone()))
}
//#endregion 🔖️PreviewCache

//#region 🔖️Render
pub fn render(snapshot: &Process3dSnapshot, config: &Process3dConfig, active_utility: &str, selected_ids: &[String], locale: semio_plugin::Locale) -> UiAssemblyResult<BuiltNode> {
    render_with_placement(snapshot, config, active_utility, selected_ids, &[], PROCESS3D_GRANULARITY_OBJECT, None, None, locale)
}

/// 👆️ Renders the armed tool and announces its identity and any placement constraint.
pub fn render_with_placement(snapshot: &Process3dSnapshot, config: &Process3dConfig, active_utility: &str, selected_ids: &[String], hovered_ids: &[String], granularity: &str, position: Option<[f64; 3]>, chosen: Option<(&str, &str)>, locale: semio_plugin::Locale) -> UiAssemblyResult<BuiltNode> {
    render_with_route_placement(snapshot, config, active_utility, selected_ids, hovered_ids, granularity, position, chosen, None, None, None, None, None, None, false, None, None, false, None, None, None, None, None, locale)
}

/// 🪚️ Projects the placement session and pending request separately for each workpiece.
pub fn window_engagements(snapshot: &Process3dSnapshot, config: &Process3dConfig, view: &semio_plugin::ViewModel) -> std::collections::HashMap<String, WindowEngagement> {
    use semio_s_artifact_process_process3d_config::PROCESS3D_DEFAULT_UTILITY;
    use semio_s_artifact_process_process3d_kit::editor::process3d::terminology::process3d_labels;

    let main = PROCESS_3D_PLAY_WINDOW_MAIN;
    let labels = process3d_labels(view);
    std::iter::once(main).chain(view.window_instances.iter().filter(|window| window.window_kind_id == main).map(|window| window.id.as_str()))
        .map(|id| {
            let utility = view.window_utility(Some(id)).unwrap_or(PROCESS3D_DEFAULT_UTILITY);
            (id.to_owned(), WindowEngagement { requested_utility: requested_utility(config, id), ..engagement(snapshot, config, utility, labels) })
        })
        .collect()
}

/// 🛤️ Renders the live swept footprint of the captured routed-pass anchor and cursor.
pub fn render_with_route_placement(snapshot: &Process3dSnapshot, config: &Process3dConfig, active_utility: &str, selected_ids: &[String], hovered_ids: &[String], granularity: &str, position: Option<[f64; 3]>, chosen: Option<(&str, &str)>, anchor: Option<[f64; 3]>, curve_point: Option<[f64; 3]>, orbital_hold: Option<&semio_s_artifact_process_process3d_model::snapshot::AssumedVacuumHold>, wall_saw_fixture: Option<&semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure>, diamond_power_fixture: Option<&[[[f64;3];2];2]>, palletizer_fixture: Option<&semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure>, grinder_confirmed: bool, floor_saw_supports: Option<&[[[f64;2];2];2]>, cnc_fixture: Option<&semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure>, spray_ready: bool, counterbore_fixture: Option<&[[[f64;3];2];2]>, mortiser_fixture: Option<&[[[f64;3];2];3]>, screw_gun_fixture: Option<&[[[f64;3];2];2]>, nail_fixture: Option<(&str,&[[[f64;3];2];2])>, rotary_fixture: Option<&[[[f64;3];2];2]>, locale: semio_plugin::Locale) -> UiAssemblyResult<BuiltNode> {
    let active_capability = chosen.filter(|_| placement::is_placement_utility(active_utility))
        .and_then(|(machine, capability)| semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop, machine, capability));
    let routed = active_capability.is_some_and(|(_, capability)| matches!(capability.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::RoutedPass { .. }));
    let band_saw = active_capability.is_some_and(|(_, capability)| matches!(capability.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::BandSawCurve { .. }));
    let plunge = active_capability.is_some_and(|(_, capability)| matches!(capability.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::PlungeGroove { .. }));
    let profile = active_capability.and_then(|(_, capability)| match &capability.recipe {
        semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::ThroughProfile { process, .. } => Some(*process),
        _ => None,
    });
    let mut assessment = position.filter(|_| !routed && !band_saw && !plunge && profile.is_none()).and_then(|position| placement::assess_placement(snapshot, active_utility, chosen, position));
    if let Some(assessment) = assessment.as_mut().filter(|assessment| matches!(assessment.measure, semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ToolChange { .. })) {
        let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
        let input = semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot, selected_ids);
        let after_producer = semio_s_artifact_process_process3d_model::snapshot::piece_producer(&input).and_then(|(producer, _)| snapshot.step_payloads.iter().position(|step| step.id == producer)).map_or(0, |index| index + 1);
        let cursor = config.resolved_up_to.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(after_producer);
        if semio_s_artifact_process_process3d_inferences::validate_tool_change_at(&scene, cursor, &input, &assessment.measure).is_err() {
            use semio_s_artifact_process_process3d_model::snapshot::{CatalogText, Comparison, ParameterUnit, RuleSeverity};
            assessment.preview.state = semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;
            assessment.preview.outcomes.push(semio_s_artifact_process_process3d_inferences::RuleOutcome { rule_id: "probe-contact".into(), severity: RuleSeverity::Error, passed: false, has_comparison: false, actual: 0.0, required: 0.0, comparison: Comparison::AtLeast, unit: ParameterUnit::Length, message: CatalogText::new("The probe cannot contact this face or the changer cannot reach it.", "Die Tastkugel kann diese Fläche nicht berühren oder der Wechsler erreicht sie nicht.") });
        }
    }
    if let Some(assessment) = assessment.as_mut().filter(|assessment| matches!(assessment.measure, semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::Countersink { .. })) {
        let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
        let input = semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot, selected_ids);
        let after_producer = semio_s_artifact_process_process3d_model::snapshot::piece_producer(&input).and_then(|(producer, _)| snapshot.step_payloads.iter().position(|step| step.id == producer)).map_or(0, |index| index + 1);
        let cursor = config.resolved_up_to.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(after_producer);
        if semio_s_artifact_process_process3d_inferences::validate_countersink_at(&scene, cursor, &input, &assessment.measure).is_ok() {
            assessment.preview.outcomes.retain(|outcome| outcome.rule_id != "countersinkBoreProof");
            assessment.preview.state = semio_s_artifact_process_process3d_panels::preview::state_of(&assessment.preview.outcomes);
        }
    }
    if let Some(assessment) = assessment.as_mut().filter(|assessment| matches!(assessment.measure, semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::VibrateConcrete { .. })) {
        let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
        let input = semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot, selected_ids);
        let after_producer = semio_s_artifact_process_process3d_model::snapshot::piece_producer(&input).and_then(|(producer, _)| snapshot.step_payloads.iter().position(|step| step.id == producer)).map_or(0, |index| index + 1);
        let cursor = config.resolved_up_to.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(after_producer);
        if semio_s_artifact_process_process3d_inferences::validate_vibration_at(&scene, cursor, &input, &assessment.measure).is_err() {
            use semio_s_artifact_process_process3d_model::snapshot::{CatalogText, Comparison, ParameterUnit, RuleSeverity};
            assessment.preview.state = semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;
            assessment.preview.outcomes.push(semio_s_artifact_process_process3d_inferences::RuleOutcome { rule_id: "vibration-contact".into(), severity: RuleSeverity::Error, passed: false, has_comparison: false, actual: 0.0, required: 0.0, comparison: Comparison::AtLeast, unit: ParameterUnit::Length, message: CatalogText::new("The needle must fit fresh concrete and overlap the previous insertion.", "Die Flasche muss in Frischbeton passen und den vorherigen Einstich überlappen.") });
        }
    }
    let mut shear_plan = None;
    if let Some(assessment) = assessment.as_mut().filter(|assessment| matches!(assessment.measure, semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ShearSheet { .. })) {
        let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
        let input = semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot, selected_ids);
        let after_producer = semio_s_artifact_process_process3d_model::snapshot::piece_producer(&input).and_then(|(producer, _)| snapshot.step_payloads.iter().position(|step| step.id == producer)).map_or(0, |index| index + 1);
        let cursor = config.resolved_up_to.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(after_producer);
        match semio_s_artifact_process_process3d_inferences::shear_plan_at(&scene, cursor, &input, &assessment.measure) {
            Ok(plan) => shear_plan = Some(plan),
            Err(_) => {
                use semio_s_artifact_process_process3d_model::snapshot::{CatalogText, Comparison, ParameterUnit, RuleSeverity};
                assessment.preview.state = semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;
                assessment.preview.outcomes.push(semio_s_artifact_process_process3d_inferences::RuleOutcome { rule_id: "shear-contact".into(), severity: RuleSeverity::Error, passed: false, has_comparison: false, actual: 0.0, required: 0.0, comparison: Comparison::AtLeast, unit: ParameterUnit::Length, message: CatalogText::new("The sheet or blade placement is outside the shear limits.", "Blech oder Messerposition liegen außerhalb der Grenzen der Tafelschere.") });
            }
        }
    }
    let weld_ghost = assessment.as_mut().filter(|assessment| matches!(assessment.measure, semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::SpotWeld { .. })).and_then(|assessment| {
        if assessment.preview.state == semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked { return None; }
        match placement::selected_spot_weld(snapshot, config.resolved_up_to, selected_ids, assessment.measure.clone()) {
            Some((_, _, joint)) => Some(placement::spot_weld_ghost_json(&joint, assessment.preview.state.slug())),
            None => {
                use semio_s_artifact_process_process3d_model::snapshot::{CatalogText, Comparison, ParameterUnit, RuleSeverity};
                assessment.preview.state = semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;
                assessment.preview.outcomes.push(semio_s_artifact_process_process3d_inferences::RuleOutcome {
                    rule_id: "spot-weld-contact".into(), severity: RuleSeverity::Error, passed: false, has_comparison: false,
                    actual: 0.0, required: 0.0, comparison: Comparison::AtLeast, unit: ParameterUnit::Length,
                    message: CatalogText::new("Select two contacting mild-steel sheets and choose a point within electrode reach.", "Zwei anliegende Baustahlbleche und einen Punkt in Reichweite der Elektroden wählen."),
                });
                None
            }
        }
    });
    let rivet_ghost = assessment.as_mut().filter(|assessment| matches!(assessment.measure, semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::BlindRivet { .. })).and_then(|assessment| {
        if assessment.preview.state == semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked { return None; }
        match placement::selected_blind_rivet(snapshot, config.resolved_up_to, selected_ids, assessment.measure.clone()) {
            Some((_, _, plan)) => Some(placement::blind_rivet_ghost_json(&plan, assessment.preview.state.slug())),
            None => {
                use semio_s_artifact_process_process3d_model::snapshot::{CatalogText, Comparison, ParameterUnit, RuleSeverity};
                assessment.preview.state = semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;
                assessment.preview.outcomes.push(semio_s_artifact_process_process3d_inferences::RuleOutcome {
                    rule_id: "blind-rivet-access".into(), severity: RuleSeverity::Error, passed: false, has_comparison: false,
                    actual: 0.0, required: 0.0, comparison: Comparison::AtLeast, unit: ParameterUnit::Length,
                    message: CatalogText::new("Select two contacting sheets with coaxial through-bores and clear setting travel.", "Zwei anliegende Bleche mit fluchtenden Durchgangsbohrungen und freiem Setzweg wählen."),
                });
                None
            }
        }
    });
    let rip_ghost=assessment.as_mut().filter(|a|matches!(a.measure,semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::TableRip { .. })).and_then(|assessment| {
        match placement::selected_table_rip(snapshot,config.resolved_up_to,selected_ids,assessment.measure.clone(),position?) {
            Some((measure,plan)) => {
                assessment.preview=semio_s_artifact_process_process3d_panels::preview::assess(&assessment.capability,Some(&semio_s_artifact_process_process3d_inferences::table_rip_rule_context(&plan)));
                let duration=&assessment.capability.duration;assessment.preview.duration_seconds=duration.setup_seconds+duration.seconds_per_cubic_meter*plan.removed_volume;
                assessment.measure=measure;placement::table_rip_ghost_json(&plan,&assessment.measure,assessment.preview.state.slug())
            }
            None => {
                use semio_s_artifact_process_process3d_model::snapshot::{CatalogText,Comparison,ParameterUnit,RuleSeverity};
                assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;
                assessment.preview.outcomes.push(semio_s_artifact_process_process3d_inferences::RuleOutcome {
                    rule_id:"table-rip".into(),severity:RuleSeverity::Error,passed:false,has_comparison:false,
                    actual:0.0,required:0.0,comparison:Comparison::AtLeast,unit:ParameterUnit::Length,
                    message:CatalogText::new("Choose a clear rip on certified timber.","Einen freien Längsschnitt auf geprüftem Holz wählen."),
                });None
            }
        }
    });
    let wire_ghost=assessment.as_mut().filter(|a|matches!(a.measure,semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::DiamondWireCrosscut { .. })).and_then(|assessment| {
        match placement::selected_diamond_wire(snapshot,config.resolved_up_to,selected_ids,assessment.measure.clone(),position?) {
            Some((measure,plan)) => {
                assessment.preview=semio_s_artifact_process_process3d_panels::preview::assess(&assessment.capability,Some(&semio_s_artifact_process_process3d_inferences::diamond_wire_rule_context(&plan)));
                let duration=&assessment.capability.duration;assessment.preview.duration_seconds=duration.setup_seconds+duration.seconds_per_cubic_meter*plan.removed_volume;
                assessment.measure=measure;placement::diamond_wire_ghost_json(&plan,assessment.preview.state.slug())
            }
            None => {
                use semio_s_artifact_process_process3d_model::snapshot::{CatalogText,Comparison,ParameterUnit,RuleSeverity};
                assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;
                assessment.preview.outcomes.push(semio_s_artifact_process_process3d_inferences::RuleOutcome {
                    rule_id:"diamond-wire-crosscut".into(),severity:RuleSeverity::Error,passed:false,has_comparison:false,
                    actual:0.0,required:0.0,comparison:Comparison::AtLeast,unit:ParameterUnit::Length,
                    message:CatalogText::new("Choose a clear wire crosscut on certified concrete.","Eine freie Seiltrennstelle auf geprüftem Beton wählen."),
                });
                None
            }
        }
    });
    let cold_saw_ghost=assessment.as_mut().filter(|a|matches!(a.measure,semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ColdSawCrosscut { .. })).and_then(|assessment| {
        match placement::selected_cold_saw(snapshot,config.resolved_up_to,selected_ids,assessment.measure.clone(),position?) {
            Some((measure,plan)) => {
                assessment.preview=semio_s_artifact_process_process3d_panels::preview::assess(&assessment.capability,Some(&semio_s_artifact_process_process3d_inferences::cold_saw_rule_context(&plan)));
                let duration=&assessment.capability.duration;assessment.preview.duration_seconds=duration.setup_seconds+duration.seconds_per_cubic_meter*plan.removed_volume;
                assessment.measure=measure;placement::cold_saw_ghost_json(&plan,&assessment.measure,assessment.preview.state.slug())
            }
            None => {
                use semio_s_artifact_process_process3d_model::snapshot::{CatalogText,Comparison,ParameterUnit,RuleSeverity};
                assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;
                assessment.preview.outcomes.push(semio_s_artifact_process_process3d_inferences::RuleOutcome {
                    rule_id:"cold-saw-crosscut".into(),severity:RuleSeverity::Error,passed:false,has_comparison:false,
                    actual:0.0,required:0.0,comparison:Comparison::AtLeast,unit:ParameterUnit::Length,
                    message:CatalogText::new("Choose a clear square cut on a clamped mild-steel bar.","Eine freie rechtwinklige Trennstelle auf einem gespannten Baustahlprofil wählen."),
                });
                None
            }
        }
    });
    let miter_ghost=assessment.as_mut().filter(|a|matches!(a.measure,semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::SlidingMiter { .. })).and_then(|assessment| {
        let angle=assessment.capability.parameters.iter().find(|p|p.id=="miterAngle").map(|p|p.value)?;
        match placement::selected_sliding_miter(snapshot,config.resolved_up_to,selected_ids,assessment.measure.clone(),position?,angle) {
            Some((measure,plan)) => {assessment.preview=semio_s_artifact_process_process3d_panels::preview::assess(&assessment.capability,Some(&semio_s_artifact_process_process3d_inferences::sliding_miter_rule_context(&plan)));let duration=&assessment.capability.duration;assessment.preview.duration_seconds=duration.setup_seconds+duration.seconds_per_cubic_meter*plan.removed_volume;assessment.measure=measure;placement::sliding_miter_ghost_json(&plan,&assessment.measure,assessment.preview.state.slug())}
            None => {use semio_s_artifact_process_process3d_model::snapshot::{CatalogText,Comparison,ParameterUnit,RuleSeverity};assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;assessment.preview.outcomes.push(semio_s_artifact_process_process3d_inferences::RuleOutcome {rule_id:"sliding-miter".into(),severity:RuleSeverity::Error,passed:false,has_comparison:false,actual:0.0,required:0.0,comparison:Comparison::AtLeast,unit:ParameterUnit::Length,message:CatalogText::new("Choose a clear miter on certified timber.","Einen freien Gehrungsschnitt auf geprüftem Holz wählen.")});None}
        }
    });
    let pocket_jig_ghost=assessment.as_mut().filter(|assessment| {
        use semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure;
        matches!(assessment.measure, ProcessMeasure::PocketJigDrill { .. })
    }).and_then(|assessment| {
        match placement::selected_pocket_jig(snapshot, config.resolved_up_to, selected_ids, assessment.measure.clone(), position?) {
            Some((measure, plan)) => {
                assessment.preview = semio_s_artifact_process_process3d_panels::preview::assess(&assessment.capability,
                    Some(&semio_s_artifact_process_process3d_inferences::pocket_jig_rule_context(&plan)));
                assessment.measure = measure;
                Some(placement::pocket_jig_ghost_json(&plan, assessment.preview.state.slug()))
            }
            None => {
                use semio_s_artifact_process_process3d_model::snapshot::{CatalogText, Comparison, ParameterUnit, RuleSeverity};
                assessment.preview.state = semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;
                assessment.preview.outcomes.push(semio_s_artifact_process_process3d_inferences::RuleOutcome {
                    rule_id: "pocket-jig".into(), severity: RuleSeverity::Error, passed: false, has_comparison: false,
                    actual: 0.0, required: 0.0, comparison: Comparison::AtLeast, unit: ParameterUnit::Length,
                    message: CatalogText::new("Select supported timber with a clear jig and through pilot.",
                        "Aufliegendes Holz mit freier Bohrlehre und durchgehendem Pilotloch wählen."),
                });
                None
            }
        }
    });
    let planer_ghost=assessment.as_mut().filter(|assessment| {
        use semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure;
        matches!(assessment.measure, ProcessMeasure::ThicknesserPass { .. } | ProcessMeasure::JointerPass { .. })
    }).and_then(|assessment| {
        match placement::selected_drum_planer(snapshot, config.resolved_up_to, selected_ids, assessment.measure.clone(), position?) {
            Some((measure, plan)) => {
                assessment.preview = semio_s_artifact_process_process3d_panels::preview::assess(&assessment.capability,
                    Some(&semio_s_artifact_process_process3d_inferences::drum_planer_rule_context(&plan)));
                let duration = &assessment.capability.duration;
                assessment.preview.duration_seconds = duration.setup_seconds + duration.seconds_per_cubic_meter * plan.removed_volume;
                assessment.measure = measure;
                placement::drum_planer_ghost_json(&plan, &assessment.measure, assessment.preview.state.slug())
            }
            None => {
                use semio_s_artifact_process_process3d_model::snapshot::{CatalogText, Comparison, ParameterUnit, RuleSeverity};
                assessment.preview.state = semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;
                assessment.preview.outcomes.push(semio_s_artifact_process_process3d_inferences::RuleOutcome {
                    rule_id: "drum-planer".into(), severity: RuleSeverity::Error, passed: false, has_comparison: false,
                    actual: 0.0, required: 0.0, comparison: Comparison::AtLeast, unit: ParameterUnit::Length,
                    message: CatalogText::new("The selected timber needs continuous support and a clear planer feed.",
                        "Das gewählte Holz braucht durchgehende Auflage und einen freien Hobelvorschub."),
                });
                None
            }
        }
    });
    let orbital_ghost=assessment.as_mut().filter(|a|matches!(a.measure,semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::OrbitalSand { .. })).and_then(|assessment| {
        let assumed=orbital_hold?;let semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::OrbitalSand {hold,..}=&mut assessment.measure else{return None};*hold=assumed.clone();
        match placement::selected_orbital_sand(snapshot,config.resolved_up_to,selected_ids,assessment.measure.clone(),position?) {
            Some((measure,plan))=>{assessment.preview=semio_s_artifact_process_process3d_panels::preview::assess(&assessment.capability,Some(&semio_s_artifact_process_process3d_inferences::orbital_sand_rule_context(plan.stock_bounds)));assessment.measure=measure;placement::orbital_sand_ghost_json(&plan,assessment.preview.state.slug())}
            None=>{assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;None}
        }
    });
    let wall_saw_ghost=assessment.as_mut().filter(|a|matches!(a.measure,semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::WallSawPanel { .. })).and_then(|assessment| {
        let assumed=wall_saw_fixture?;let semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::WallSawPanel {feed,rail,anchors,left_support_min,left_support_max,right_support_min,right_support_max,..}=&mut assessment.measure else{return None};let semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::WallSawPanel {feed:f,rail:r,anchors:a,left_support_min:lm,left_support_max:lx,right_support_min:rm,right_support_max:rx,..}=assumed else{return None};*feed=*f;*rail=*r;*anchors=*a;*left_support_min=*lm;*left_support_max=*lx;*right_support_min=*rm;*right_support_max=*rx;
        match placement::selected_wall_saw_panel(snapshot,config.resolved_up_to,selected_ids,assessment.measure.clone(),position?) {
            Some((measure,plan))=>{assessment.preview=semio_s_artifact_process_process3d_panels::preview::assess(&assessment.capability,Some(&semio_s_artifact_process_process3d_inferences::wall_saw_panel_rule_context(&plan)));assessment.measure=measure;Some(placement::wall_saw_ghost_json(&plan,assessment.preview.state.slug()))}
            None=>{assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;None}
        }
    });
    let counterbore_ghost=assessment.as_mut().filter(|a|matches!(a.measure,semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::PillarCounterbore { .. })).and_then(|assessment| {
        let Some(fixture)=counterbore_fixture else {assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;return None};
        match placement::selected_pillar_counterbore(snapshot,config.resolved_up_to,selected_ids,assessment.measure.clone(),position?,fixture) {
            Some((measure,plan))=>{let semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::PillarCounterbore {station,..}=&measure else{return None};assessment.preview=semio_s_artifact_process_process3d_panels::preview::assess(&assessment.capability,Some(&semio_s_artifact_process_process3d_inferences::pillar_counterbore_rule_context(&plan,*station)));let ghost=placement::pillar_counterbore_ghost_json(&plan,&measure,assessment.preview.state.slug());assessment.measure=measure;Some(ghost)}
            None=>{assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;None}
        }
    });
    let mortiser_ghost=assessment.as_mut().filter(|a|matches!(a.measure,semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::HollowChiselMortise { .. })).and_then(|assessment| {
        let Some(fixture)=mortiser_fixture else {assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;return None};
        match placement::selected_hollow_chisel_mortise(snapshot,config.resolved_up_to,selected_ids,assessment.measure.clone(),position?,fixture) {
            Some((measure,plan))=>{let semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::HollowChiselMortise {datum,..}=&measure else{return None};assessment.preview=semio_s_artifact_process_process3d_panels::preview::assess(&assessment.capability,Some(&semio_s_artifact_process_process3d_inferences::hollow_chisel_mortise_rule_context(&plan,*datum)));let ghost=placement::hollow_chisel_mortise_ghost_json(&plan,&measure,assessment.preview.state.slug());assessment.measure=measure;Some(ghost)}
            None=>{assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;None}
        }
    });
    let spray_ghost=assessment.as_mut().filter(|assessment|matches!(assessment.measure,semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::CuringCompoundSpray{..})).and_then(|assessment|{
        if !spray_ready {assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;return None;}
        let scene=semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,selected_ids);let producer=semio_s_artifact_process_process3d_model::snapshot::piece_producer(&input).and_then(|(id,_)|snapshot.step_payloads.iter().position(|step|step.id==id)).map_or(0,|i|i+1);let cursor=config.resolved_up_to.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
        let mut measure=assessment.measure.clone();let semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::CuringCompoundSpray{surface_ready,..}=&mut measure else{return None};*surface_ready=true;
        match semio_s_artifact_process_process3d_inferences::curing_compound_placement_at(&scene,cursor,&input,measure,position?) {Ok((measure,plan))=>{assessment.preview=semio_s_artifact_process_process3d_panels::preview::assess(&assessment.capability,Some(&semio_s_artifact_process_process3d_inferences::curing_compound_rule_context(&plan)));assessment.measure=measure;Some(placement::curing_compound_ghost_json(&plan,assessment.preview.state.slug()))},Err(_)=>{assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;None}}
    });
    let cnc_ghost=assessment.as_mut().filter(|a|matches!(a.measure,semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::CncRouterSlotRoute{..})).and_then(|assessment|{let Some(fixture)=cnc_fixture else{assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;return None};let scene=semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,selected_ids);let producer=semio_s_artifact_process_process3d_model::snapshot::piece_producer(&input).and_then(|(id,_)|snapshot.step_payloads.iter().position(|step|step.id==id)).map_or(0,|i|i+1);let cursor=config.resolved_up_to.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);match semio_s_artifact_process_process3d_inferences::cnc_router_slot_placement_at(&scene,cursor,&input,fixture.clone(),position?){Ok((measure,plan))=>{assessment.preview=semio_s_artifact_process_process3d_panels::preview::assess(&assessment.capability,Some(&semio_s_artifact_process_process3d_inferences::cnc_router_slot_rule_context(&plan)));let ghost=placement::cnc_router_slot_ghost_json(&plan,&measure,assessment.preview.state.slug());assessment.measure=measure;ghost},Err(_)=>{assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;None}}});
    let floor_saw_ghost=assessment.as_mut().filter(|a|matches!(a.measure,semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::FloorSawCrosscut{..})).and_then(|assessment|{let supports=floor_saw_supports?;let scene=semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,selected_ids);let producer=semio_s_artifact_process_process3d_model::snapshot::piece_producer(&input).and_then(|(id,_)|snapshot.step_payloads.iter().position(|step|step.id==id)).map_or(0,|i|i+1);let cursor=config.resolved_up_to.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);let mut measure=assessment.measure.clone();let semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::FloorSawCrosscut{support_left_min,support_left_max,support_right_min,support_right_max,..}=&mut measure else{return None};[*support_left_min,*support_left_max]=supports[0];[*support_right_min,*support_right_max]=supports[1];match semio_s_artifact_process_process3d_inferences::floor_saw_placement_at(&scene,cursor,&input,measure,position?){Ok((measure,plan))=>{assessment.preview=semio_s_artifact_process_process3d_panels::preview::assess(&assessment.capability,Some(&semio_s_artifact_process_process3d_inferences::floor_saw_rule_context(&plan)));let semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::FloorSawCrosscut{radius,wheel_radius,..}=&measure else{return None};let ghost=placement::floor_saw_ghost_json(&plan,*radius,*wheel_radius,assessment.preview.state.slug());assessment.measure=measure;Some(ghost)},Err(_)=>{assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;None}}});

    let nail_gun_ghost=assessment.as_mut().filter(|a|matches!(a.measure,semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::NailGunContact { .. })).and_then(|assessment| {
        let Some((backing,fixture))=nail_fixture else {assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;return None};
        if selected_ids.len()!=1 {assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;return None}
        let mut measure=assessment.measure.clone();
        let semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::NailGunContact {backing_input,table_min,table_max,clamp_min,clamp_max,contact_depressed,trigger_intent,..}=&mut measure else{return None};
        *backing_input=backing.into();*table_min=fixture[0][0];*table_max=fixture[0][1];*clamp_min=fixture[1][0];*clamp_max=fixture[1][1];*contact_depressed=true;*trigger_intent=true;
        let scene=semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
        let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,selected_ids);
        let producer=semio_s_artifact_process_process3d_model::snapshot::piece_producer(&input).and_then(|(id,_)|scene.steps.iter().position(|step|step.id==id)).map_or(0,|i|i+1);
        let cursor=config.resolved_up_to.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
        match semio_s_artifact_process_process3d_inferences::nail_gun_placement_at(&scene,cursor,&input,measure,position?) {
            Ok((measure,plan))=>{let ghost=placement::nail_gun_ghost_json(&plan,&measure,assessment.preview.state.slug());assessment.measure=measure;Some(ghost)}
            Err(_)=>{assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;None}
        }
    });

    let rotary_ghost=assessment.as_mut().filter(|a|matches!(a.measure,semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::RotaryHammerAnchorBore{..})).and_then(|assessment|{
       let Some(fixture)=rotary_fixture else{assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;return None};
       if selected_ids.len()!=1{assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;return None}
       let mut measure=assessment.measure.clone();
       let semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::RotaryHammerAnchorBore{table_min,table_max,clamp_min,clamp_max,dust_extraction_confirmed,..}=&mut measure else{return None};
       (*table_min,*table_max,*clamp_min,*clamp_max,*dust_extraction_confirmed)=(fixture[0][0],fixture[0][1],fixture[1][0],fixture[1][1],true);
       let scene=semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
       let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,selected_ids);
       let producer=semio_s_artifact_process_process3d_model::snapshot::piece_producer(&input).and_then(|(id,_)|scene.steps.iter().position(|step|step.id==id)).map_or(0,|i|i+1);
       let cursor=config.resolved_up_to.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
       match semio_s_artifact_process_process3d_inferences::rotary_hammer_placement_at(&scene,cursor,&input,measure,position?){
        Ok((measure,plan))=>{assessment.preview=semio_s_artifact_process_process3d_panels::preview::assess(&assessment.capability,Some(&semio_s_artifact_process_process3d_inferences::rotary_hammer_rule_context(&plan)));let ghost=placement::rotary_hammer_ghost_json(&plan,&measure,assessment.preview.state.slug());assessment.measure=measure;Some(ghost)},
        Err(_)=>{assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;None}
       }
    });
    let screw_gun_ghost=assessment.as_mut().filter(|a|matches!(a.measure,semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ScrewGunDrive { .. })).and_then(|assessment| {
        let Some(fixture)=screw_gun_fixture else {assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;return None};
        match placement::selected_wood_screw_gun(snapshot,config.resolved_up_to,selected_ids,assessment.measure.clone(),position?,fixture) {
            Some((measure,plan))=>{let semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ScrewGunDrive {datum,..}=&measure else{return None};assessment.preview=semio_s_artifact_process_process3d_panels::preview::assess(&assessment.capability,Some(&semio_s_artifact_process_process3d_inferences::wood_screw_gun_rule_context(&plan,*datum)));let ghost=placement::wood_screw_gun_ghost_json(&plan,&measure,assessment.preview.state.slug());assessment.measure=measure;Some(ghost)}
            None=>{assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;None}
        }
    });
    let grinder_ghost=assessment.as_mut().filter(|a|matches!(a.measure,semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::AngleGrinderParting { .. })).and_then(|assessment| {
        if !grinder_confirmed {assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;return None;}
        match placement::selected_angle_grinder(snapshot,config.resolved_up_to,selected_ids,assessment.measure.clone(),position?) {
            Some((measure,plan))=>{assessment.preview=semio_s_artifact_process_process3d_panels::preview::assess(&assessment.capability,Some(&semio_s_artifact_process_process3d_inferences::angle_grinder_rule_context(&plan)));let semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::AngleGrinderParting {wheel_radius,..}=&measure else{return None};let ghost=placement::angle_grinder_ghost_json(&plan,*wheel_radius,assessment.preview.state.slug());assessment.measure=measure;Some(ghost)}
            None=>{assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;None}
        }
    });
    let diamond_power_ghost=assessment.as_mut().filter(|a|matches!(a.measure,semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::DiamondPowerCrosscut { .. })).and_then(|assessment| {
        let assumed=diamond_power_fixture?;let semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::DiamondPowerCrosscut {supports,..}=&mut assessment.measure else{return None};*supports=*assumed;
        match placement::selected_diamond_power(snapshot,config.resolved_up_to,selected_ids,assessment.measure.clone(),position?) {
            Some((measure,plan))=>{assessment.preview=semio_s_artifact_process_process3d_panels::preview::assess(&assessment.capability,Some(&semio_s_artifact_process_process3d_inferences::diamond_power_rule_context(plan.stock_bounds)));assessment.measure=measure;Some(placement::diamond_power_ghost_json(&plan,assessment.preview.state.slug()))}
            None=>{assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;None}
        }
    });
    let palletizer_ghost=assessment.as_mut().filter(|a|matches!(a.measure,semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::PalletizeLayer { .. })).and_then(|assessment| {
        let Some(authored)=palletizer_fixture else{assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;return None};
        let semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::PalletizeLayer{pickup_bed,destination_pallet,payload_mass,lift_z,workcell_origin,..}=&mut assessment.measure else{return None};let semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::PalletizeLayer{pickup_bed:bed,destination_pallet:pallet,payload_mass:mass,lift_z:lift,workcell_origin:origin,..}=authored else{return None};*pickup_bed=bed.clone();*destination_pallet=pallet.clone();*payload_mass=*mass;*lift_z=*lift;*workcell_origin=*origin;
        let scene=semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,selected_ids);let producer=semio_s_artifact_process_process3d_model::snapshot::piece_producer(&input).and_then(|(id,_)|scene.steps.iter().position(|s|s.id==id)).map_or(0,|i|i+1);let cursor=config.resolved_up_to.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
        match semio_s_artifact_process_process3d_inferences::palletizer_target_at(&scene,cursor,&input,assessment.measure.clone(),position?) {Ok((measure,plan))=>{assessment.preview=semio_s_artifact_process_process3d_panels::preview::assess(&assessment.capability,None);assessment.measure=measure;Some(placement::palletizer_ghost_json(&plan,assessment.preview.state.slug()))},Err(_)=>{assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;None}}
    });
    let circular_ghost=assessment.as_mut().filter(|a|matches!(a.measure,semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::CircularCrosscut { .. })).and_then(|assessment| {
        match placement::selected_circular(snapshot,config.resolved_up_to,selected_ids,assessment.measure.clone(),position?) {
            Some((measure,plan)) => {
                assessment.preview=semio_s_artifact_process_process3d_panels::preview::assess(&assessment.capability,Some(&semio_s_artifact_process_process3d_inferences::circular_crosscut_rule_context(&plan)));
                let duration=&assessment.capability.duration;assessment.preview.duration_seconds=duration.setup_seconds+duration.seconds_per_cubic_meter*plan.removed_volume;
                assessment.measure=measure;placement::circular_ghost_json(&plan,&assessment.measure,assessment.preview.state.slug())
            }
            None => {
                use semio_s_artifact_process_process3d_model::snapshot::{CatalogText,Comparison,ParameterUnit,RuleSeverity};
                assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;
                assessment.preview.outcomes.push(semio_s_artifact_process_process3d_inferences::RuleOutcome {
                    rule_id:"circular-crosscut".into(),severity:RuleSeverity::Error,passed:false,has_comparison:false,
                    actual:0.0,required:0.0,comparison:Comparison::AtLeast,unit:ParameterUnit::Length,
                    message:CatalogText::new("Choose a clear crosscut on certified timber.","Eine freie Trennstelle auf geprüftem Holz wählen."),
                });
                None
            }
        }
    });
    let chain_ghost=assessment.as_mut().filter(|a|matches!(a.measure,semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ChainBarCrosscut { .. })).and_then(|assessment| {
        match placement::selected_chain_crosscut(snapshot,config.resolved_up_to,selected_ids,assessment.measure.clone(),position?) {
            Some((measure,plan)) => {
                assessment.preview=semio_s_artifact_process_process3d_panels::preview::assess(&assessment.capability,Some(&semio_s_artifact_process_process3d_inferences::chain_crosscut_rule_context(&plan)));
                let duration=&assessment.capability.duration;
                assessment.preview.duration_seconds=duration.setup_seconds+duration.seconds_per_cubic_meter*plan.removed_volume;
                assessment.measure=measure;
                placement::chain_crosscut_ghost_json(&plan,&assessment.measure,assessment.preview.state.slug())
            }
            None => {
                use semio_s_artifact_process_process3d_model::snapshot::{CatalogText,Comparison,ParameterUnit,RuleSeverity};
                assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;
                assessment.preview.outcomes.push(semio_s_artifact_process_process3d_inferences::RuleOutcome {
                    rule_id:"chain-crosscut".into(),severity:RuleSeverity::Error,passed:false,has_comparison:false,
                    actual:0.0,required:0.0,comparison:Comparison::AtLeast,unit:ParameterUnit::Length,
                    message:CatalogText::new("Choose a clear crosscut on stock matching the installed chain.","Eine freie Trennstelle auf dem zur Kette passenden Rohling wählen."),
                });
                None
            }
        }
    });
    let horizontal_band_ghost=assessment.as_mut().and_then(|assessment| {
        let semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::HorizontalBandCrosscut { blade_width, .. }=&assessment.measure else {return None;};
        let blade_width=*blade_width;
        match placement::selected_horizontal_band(snapshot,config.resolved_up_to,selected_ids,assessment.measure.clone(),position?) {
            Some((measure,plan)) => {
                assessment.preview=semio_s_artifact_process_process3d_panels::preview::assess(&assessment.capability,Some(&semio_s_artifact_process_process3d_inferences::horizontal_band_rule_context(&plan)));
                let duration=&assessment.capability.duration;
                assessment.preview.duration_seconds=duration.setup_seconds+duration.seconds_per_cubic_meter*plan.removed_volume;
                assessment.measure=measure;
                Some(placement::horizontal_band_ghost_json(&plan,blade_width,assessment.preview.state.slug()))
            }
            None => {
                use semio_s_artifact_process_process3d_model::snapshot::{CatalogText,Comparison,ParameterUnit,RuleSeverity};
                assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;
                assessment.preview.outcomes.push(semio_s_artifact_process_process3d_inferences::RuleOutcome {
                    rule_id:"horizontal-band-station".into(),severity:RuleSeverity::Error,passed:false,has_comparison:false,
                    actual:0.0,required:0.0,comparison:Comparison::AtLeast,unit:ParameterUnit::Length,
                    message:CatalogText::new("Choose a clear crosscut station on a clamped mild-steel bar.","Eine freie Trennstelle auf einem gespannten Baustahlprofil wählen."),
                });
                None
            }
        }
    });
    let dado_ghost = assessment.as_mut().and_then(|assessment| {
        let semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::DadoCut { radius, .. } = &assessment.measure else { return None; };
        let radius = *radius;
        if assessment.preview.state == semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked { return None; }
        match placement::selected_dado(snapshot,config.resolved_up_to,selected_ids,assessment.measure.clone(),position?) {
            Some((measure,plan)) => {
                assessment.preview = semio_s_artifact_process_process3d_panels::preview::assess(
                    &assessment.capability, Some(&semio_s_artifact_process_process3d_inferences::dado_rule_context(&plan)));
                let duration = &assessment.capability.duration;
                assessment.preview.duration_seconds = duration.setup_seconds + duration.seconds_per_cubic_meter * plan.removed_volume;
                assessment.measure = measure;
                (assessment.preview.state != semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked)
                    .then(|| placement::dado_ghost_json(&plan,radius,assessment.preview.state.slug()))
            }
            None => {
                use semio_s_artifact_process_process3d_model::snapshot::{CatalogText,Comparison,ParameterUnit,RuleSeverity};
                assessment.preview.state = semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;
                assessment.preview.outcomes.push(semio_s_artifact_process_process3d_inferences::RuleOutcome {
                    rule_id:"dado-travel".into(),severity:RuleSeverity::Error,passed:false,has_comparison:false,
                    actual:0.0,required:0.0,comparison:Comparison::AtLeast,unit:ParameterUnit::Length,
                    message:CatalogText::new("Choose a clear fence line on timber within the table travel.","Eine freie Anschlaglinie auf Holz im Tischverfahrweg wählen."),
                });
                None
            }
        }
    });
    let wall_chaser_ghost = assessment.as_mut().filter(|assessment| matches!(assessment.measure, semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::WallChaserTwinKerf { .. })).and_then(|assessment| {
        if assessment.preview.state == semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked { return None; }
        let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
        let input = semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot, selected_ids);
        let producer = semio_s_artifact_process_process3d_model::snapshot::piece_producer(&input)
            .and_then(|(id,_)| snapshot.step_payloads.iter().position(|step| step.id==id)).map_or(0,|i|i+1);
        let cursor = config.resolved_up_to.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
        match semio_s_artifact_process_process3d_inferences::wall_chaser_placement_at(&scene,cursor,&input,assessment.measure.clone(),position?) {
            Ok((measure,plan)) => {
                assessment.measure=measure;
                assessment.preview = semio_s_artifact_process_process3d_panels::preview::assess(&assessment.capability, Some(&semio_s_artifact_process_process3d_inferences::wall_chaser_rule_context(&plan)));
                (assessment.preview.state != semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked)
                    .then(|| {let semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::WallChaserTwinKerf {length,radius,kerf,..}=&assessment.measure else {unreachable!()};placement::wall_chaser_ghost_json(&plan,*length,*radius,*kerf,assessment.preview.state.slug())})
            }
            Err(_) => {
                use semio_s_artifact_process_process3d_model::snapshot::{CatalogText,Comparison,ParameterUnit,RuleSeverity};
                assessment.preview.state = semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;
                assessment.preview.outcomes.push(semio_s_artifact_process_process3d_inferences::RuleOutcome {
                    rule_id:"wall-chaser-clearance".into(),severity:RuleSeverity::Error,passed:false,has_comparison:false,
                    actual:0.0,required:0.0,comparison:Comparison::AtLeast,unit:ParameterUnit::Length,
                    message:CatalogText::new("Choose an unobstructed concrete top-face datum.",
                        "Einen freien Bezugspunkt auf der Betonoberseite wählen."),
                });
                None
            }
        }
    });
    let biscuit_ghost = assessment.as_mut().filter(|assessment| matches!(assessment.measure, semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::BiscuitJoinerSlot { .. })).and_then(|assessment| {
        if assessment.preview.state == semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked { return None; }
        let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
        let input = semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot, selected_ids);
        let producer = semio_s_artifact_process_process3d_model::snapshot::piece_producer(&input)
            .and_then(|(id,_)| snapshot.step_payloads.iter().position(|step| step.id==id)).map_or(0,|i|i+1);
        let cursor = config.resolved_up_to.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
        match semio_s_artifact_process_process3d_inferences::biscuit_joiner_plan_at(&scene,cursor,&input,&assessment.measure) {
            Ok(plan) => {
                assessment.preview = semio_s_artifact_process_process3d_panels::preview::assess(&assessment.capability, Some(&semio_s_artifact_process_process3d_inferences::biscuit_joiner_rule_context(&plan)));
                (assessment.preview.state != semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked)
                    .then(|| placement::biscuit_joiner_ghost_json(&plan, assessment.preview.state.slug()))
            }
            Err(_) => {
                use semio_s_artifact_process_process3d_model::snapshot::{CatalogText,Comparison,ParameterUnit,RuleSeverity};
                assessment.preview.state = semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;
                assessment.preview.outcomes.push(semio_s_artifact_process_process3d_inferences::RuleOutcome {
                    rule_id:"biscuit-joiner-clearance".into(),severity:RuleSeverity::Error,passed:false,has_comparison:false,
                    actual:0.0,required:0.0,comparison:Comparison::AtLeast,unit:ParameterUnit::Length,
                    message:CatalogText::new("Choose the timber edge at the blade height.",
                        "Die Holzkante auf Blatthöhe wählen."),
                });
                None
            }
        }
    });
    let forstner_ghost = assessment.as_mut().filter(|assessment| matches!(assessment.measure, semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ForstnerBore { .. })).and_then(|assessment| {
        if assessment.preview.state == semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked { return None; }
        let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
        let input = semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot, selected_ids);
        let producer = semio_s_artifact_process_process3d_model::snapshot::piece_producer(&input)
            .and_then(|(id,_)| snapshot.step_payloads.iter().position(|step| step.id==id)).map_or(0,|i|i+1);
        let cursor = config.resolved_up_to.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
        match semio_s_artifact_process_process3d_inferences::forstner_bore_plan_at(&scene,cursor,&input,&assessment.measure) {
            Ok(plan) => {
                assessment.preview = semio_s_artifact_process_process3d_panels::preview::assess(&assessment.capability, Some(&semio_s_artifact_process_process3d_inferences::forstner_bore_rule_context(&plan)));
                (assessment.preview.state != semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked)
                    .then(|| placement::forstner_bore_ghost_json(&plan, assessment.preview.state.slug()))
            }
            Err(_) => {
                use semio_s_artifact_process_process3d_model::snapshot::{CatalogText,Comparison,ParameterUnit,RuleSeverity};
                assessment.preview.state = semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;
                assessment.preview.outcomes.push(semio_s_artifact_process_process3d_inferences::RuleOutcome {
                    rule_id:"forstner-bore-clearance".into(),severity:RuleSeverity::Error,passed:false,has_comparison:false,
                    actual:0.0,required:0.0,comparison:Comparison::AtLeast,unit:ParameterUnit::Length,
                    message:CatalogText::new("Choose an unobstructed position on the timber top face.",
                        "Eine freie Position auf der Holzoberseite wählen."),
                });
                None
            }
        }
    });
    let twist_ghost = assessment.as_mut().filter(|assessment| matches!(assessment.measure, semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::TwistDrill { .. })).and_then(|assessment| {
        if assessment.preview.state == semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked { return None; }
        let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
        let input = semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot, selected_ids);
        let producer = semio_s_artifact_process_process3d_model::snapshot::piece_producer(&input)
            .and_then(|(id,_)| snapshot.step_payloads.iter().position(|step| step.id==id)).map_or(0,|i|i+1);
        let cursor = config.resolved_up_to.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
        match semio_s_artifact_process_process3d_inferences::twist_drill_plan_at(&scene,cursor,&input,&assessment.measure) {
            Ok(plan) => {
                assessment.preview = semio_s_artifact_process_process3d_panels::preview::assess(&assessment.capability, Some(&plan.validation_context()));
                (assessment.preview.state != semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked)
                    .then(|| placement::twist_drill_ghost_json(&plan, assessment.preview.state.slug()))
            }
            Err(_) => {
                use semio_s_artifact_process_process3d_model::snapshot::{CatalogText,Comparison,ParameterUnit,RuleSeverity};
                assessment.preview.state = semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;
                assessment.preview.outcomes.push(semio_s_artifact_process_process3d_inferences::RuleOutcome {
                    rule_id:"twist-drill-feed".into(),severity:RuleSeverity::Error,passed:false,has_comparison:false,
                    actual:0.0,required:0.0,comparison:Comparison::AtLeast,unit:ParameterUnit::Length,
                    message:CatalogText::new("Choose a clear position on a suitable top face within the drill stroke.",
                        "Eine freie Position auf einer geeigneten Oberseite innerhalb des Bohrhubs wählen."),
                });
                None
            }
        }
    });
    let annular_ghost = assessment.as_mut().filter(|assessment| matches!(assessment.measure, semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::AnnularDrill { .. })).and_then(|assessment| {
        let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
        let input = semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot, selected_ids);
        let after_producer = semio_s_artifact_process_process3d_model::snapshot::piece_producer(&input).and_then(|(producer, _)| snapshot.step_payloads.iter().position(|step| step.id == producer)).map_or(0, |index| index + 1);
        let cursor = config.resolved_up_to.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(after_producer);
        match semio_s_artifact_process_process3d_inferences::annular_drill_plan_at(&scene, cursor, &input, &assessment.measure) {
            Ok(plan) => Some(placement::annular_drill_ghost_json(&plan, assessment.preview.state.slug())),
            Err(_) => {
                use semio_s_artifact_process_process3d_model::snapshot::{CatalogText, Comparison, ParameterUnit, RuleSeverity};
                assessment.preview.state = semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;
                assessment.preview.outcomes.push(semio_s_artifact_process_process3d_inferences::RuleOutcome {
                    rule_id: "annular-drill-contact".into(), severity: RuleSeverity::Error, passed: false, has_comparison: false,
                    actual: 0.0, required: 0.0, comparison: Comparison::AtLeast, unit: ParameterUnit::Length,
                    message: CatalogText::new("The cutter needs an interior through-cut in suitable stock.", "Die Bohrkrone braucht eine durchgehende Bohrung in geeignetem Material."),
                });
                None
            }
        }
    });
    let mut bend_plan = None;
    if let Some(assessment) = assessment.as_mut().filter(|assessment| matches!(assessment.measure, semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::AirBend { .. })) {
        let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
        let input = semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot, selected_ids);
        let after_producer = semio_s_artifact_process_process3d_model::snapshot::piece_producer(&input).and_then(|(producer, _)| snapshot.step_payloads.iter().position(|step| step.id == producer)).map_or(0, |index| index + 1);
        let cursor = config.resolved_up_to.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(after_producer);
        match semio_s_artifact_process_process3d_inferences::air_bend_plan_at(&scene, cursor, &input, &assessment.measure) {
            Ok(plan) => bend_plan = Some(plan),
            Err(_) => {
                use semio_s_artifact_process_process3d_model::snapshot::{CatalogText, Comparison, ParameterUnit, RuleSeverity};
                assessment.preview.state = semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;
                assessment.preview.outcomes.push(semio_s_artifact_process_process3d_inferences::RuleOutcome { rule_id: "air-bend-contact".into(), severity: RuleSeverity::Error, passed: false, has_comparison: false, actual: 0.0, required: 0.0, comparison: Comparison::AtLeast, unit: ParameterUnit::Length, message: CatalogText::new("The sheet or press tooling cannot make this bend.", "Das Blech oder das Presswerkzeug kann diese Biegung nicht ausführen.") });
            }
        }
    }
    let labels = <semio_s_artifact_process_process3d_kit::editor::process3d::terminology::Process3dLabels as semio_ui_locale::AppLabels>::labels(locale, semio_ui_locale::Terminology::Native);
    let notice = assessment.as_ref().and_then(|assessment| placement::notice_of(assessment, labels));
    let active_tool = active_capability.map(|(machine, capability)| format!("{} · {}", machine.label.resolve(locale), capability.label.resolve(locale)));
    let shear_ghost = shear_plan.as_ref().and_then(|plan| assessment.as_ref().map(|assessment| placement::shear_ghost_json(plan, assessment.preview.state.slug())));
    let bend_ghost = bend_plan.as_ref().and_then(|plan| assessment.as_ref().map(|assessment| placement::air_bend_ghost_json(plan, assessment.preview.state.slug())));
    let profile_plan = anchor.zip(position).and_then(|(start, end)| {
        let process = profile?;
        let (_, capability) = active_capability?;
        let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
        let input = semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot, selected_ids);
        let producer = semio_s_artifact_process_process3d_model::snapshot::piece_producer(&input).and_then(|(producer, _)| snapshot.step_payloads.iter().position(|step| step.id == producer)).map_or(0, |index| index + 1);
        let cursor = config.resolved_up_to.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
        let end = semio_s_artifact_process_process3d_inferences::snap_profile_edge_at(&scene, cursor, &input, process, end)?;
        let measure = placement::through_profile_measure(capability, start, end)?;
        semio_s_artifact_process_process3d_inferences::through_profile_plan_at(&scene, cursor, &input, &measure).ok()
    });
    let profile_ghost = profile_plan.as_ref().map(placement::through_profile_ghost_json);
    let plunge_plan = anchor.zip(position).and_then(|(start,end)| {
        let (_, capability)=active_capability.filter(|_| plunge)?;
        let scene=semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
        let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,selected_ids);
        let producer=semio_s_artifact_process_process3d_model::snapshot::piece_producer(&input).and_then(|(id,_)|scene.steps.iter().position(|step|step.id==id)).map_or(0,|i|i+1);
        let cursor=config.resolved_up_to.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
        let measure=semio_s_artifact_process_process3d_inferences::measure_for_capability(capability,Some(start));
        let (measure,tool,plan)=semio_s_artifact_process_process3d_inferences::plunge_placement_at(&scene,cursor,&input,measure,[start,end]).ok()?;
        let mut preview=semio_s_artifact_process_process3d_panels::preview::assess(capability,Some(&semio_s_artifact_process_process3d_inferences::plunge_rule_context(&plan)));
        preview.duration_seconds=capability.duration.setup_seconds+capability.duration.seconds_per_cubic_meter*plan.removed_volume;
        Some((measure,tool,plan,preview))
    });
    let plunge_ghost=plunge_plan.as_ref().map(|(_,tool,plan,preview)|placement::plunge_groove_ghost_json(plan,*tool,preview.state.slug()));
    let plunge_notice=plunge_plan.as_ref().and_then(|(_,_,_,preview)|semio_s_artifact_process_process3d_panels::preview::state_reason(preview.state,&preview.outcomes,labels));
    let band_plan = anchor.zip(curve_point).zip(position).and_then(|((start, mid), end)| {
        let (_, capability) = active_capability.filter(|_| band_saw)?;
        let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
        let input = semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot, selected_ids);
        let after_producer = semio_s_artifact_process_process3d_model::snapshot::piece_producer(&input).and_then(|(producer, _)| snapshot.step_payloads.iter().position(|step| step.id == producer)).map_or(0, |index| index + 1);
        let cursor = config.resolved_up_to.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(after_producer);
        let end = semio_s_artifact_process_process3d_inferences::snap_band_saw_edge_at(&scene,cursor,&input,end)?;
        let mut measure = semio_s_artifact_process_process3d_inferences::measure_for_capability(capability, Some(start));
        let semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::BandSawCurve { path, .. } = &mut measure else { return None; };
        *path = [[0.0,0.0], [mid[0]-start[0],mid[1]-start[1]], [end[0]-start[0],end[1]-start[1]]];
        semio_s_artifact_process_process3d_inferences::band_saw_plan_at(&scene,cursor,&input,&measure).ok()
    });
    let band_ghost = band_plan.as_ref().map(|plan| placement::band_saw_ghost_json(plan,"ok"));
    let ghost = plunge_ghost.or(profile_ghost).or(band_ghost).or(annular_ghost).or(weld_ghost).or(rivet_ghost).or(wall_chaser_ghost).or(biscuit_ghost).or(forstner_ghost).or(twist_ghost).or(rip_ghost).or(wire_ghost).or(cold_saw_ghost).or(miter_ghost).or(orbital_ghost).or(wall_saw_ghost).or(counterbore_ghost).or(mortiser_ghost).or(spray_ghost).or(cnc_ghost).or(floor_saw_ghost).or(nail_gun_ghost).or(rotary_ghost).or(screw_gun_ghost).or(grinder_ghost).or(diamond_power_ghost).or(palletizer_ghost).or(circular_ghost).or(planer_ghost).or(pocket_jig_ghost).or(chain_ghost).or(horizontal_band_ghost).or(dado_ghost).or(bend_ghost).or(shear_ghost).or_else(|| anchor.zip(position).and_then(|(anchor, end)| placement::routed_ghost_json(snapshot, chosen, anchor, end))).or_else(|| assessment.and_then(|assessment| placement::ghost_json(snapshot, assessment)));
    let band_instruction = band_saw.then(|| if anchor.is_none() { if labels.is_de() { "Eintrittskante wählen" } else { "Choose the entry edge" } } else if curve_point.is_none() { if labels.is_de() { "Kurvenpunkt wählen" } else { "Choose the curve point" } } else if band_plan.is_none() { if labels.is_de() { "Austrittskante wählen; ungültige Kontur" } else { "Choose the exit edge; contour is invalid" } } else { if labels.is_de() { "Austrittskante wählen" } else { "Choose the exit edge" } });
    let profile_instruction = profile.map(|_| match (anchor, position, profile_plan.is_some()) {
        (None, _, _) => labels.profile_pick_entry.as_str(),
        (Some(start), Some(end), false) if start != end => labels.profile_invalid.as_str(),
        _ => labels.profile_pick_exit.as_str(),
    });
    let plunge_instruction = plunge.then(|| match (anchor,position,plunge_plan.is_some()) {
        (None,_,_) => labels.plunge_pick_start.as_str(),
        (Some(start),Some(end),false) if start!=end => labels.plunge_invalid.as_str(),
        _ => labels.plunge_pick_end.as_str(),
    });
    let route_instruction = routed.then(|| match anchor.zip(position) {
        Some((start, end)) if start != end && ghost.is_none() => labels.route_invalid.as_str(),
        _ if anchor.is_some() => labels.route_pick_end.as_str(),
        _ => labels.route_pick_start.as_str(),
    });
    let surface = render_scene(snapshot, config, active_utility, selected_ids, hovered_ids, granularity, ghost, chosen, locale)?;
    use semio_plugin::{plugin_app_close_prelude::HasStackLayout, Buildable, HasBase, HasChildren};
    let fixed = |scope: &'static str| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", scope);
    let Some(mut message) = active_tool else { return Ok(surface); };
    if active_capability.is_some_and(|(_,capability)|matches!(capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::RotaryHammerAnchorBore { .. })) { message.push_str(if labels.is_de(){" · Aufspannung und Staubabsaugung bestätigen"}else{" · confirm fixture and dust extraction"}); }
    if active_capability.is_some_and(|(_,capability)|matches!(capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::NailGunContact { .. })) { message.push_str(if labels.is_de(){" · Unterlage, Auflagen und Auslösung bestätigen"}else{" · confirm backing, fixtures and trigger"}); }
    if active_capability.is_some_and(|(_,capability)|matches!(capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::ScrewGunDrive { .. })) { message.push_str(if labels.is_de(){" · Virtuellen Tisch und Spannung setzen, Sackloch wählen"}else{" · set virtual table and clamp, then choose the blind pilot"}); }
    if active_capability.is_some_and(|(_,capability)|matches!(capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::HollowChiselMortise { .. })) { message.push_str(if labels.is_de(){" · Virtuellen Tisch, Anschlag und Spannung setzen, Holzoberseite wählen"}else{" · set virtual table, fence and clamp, then choose the timber top"}); }
    if active_capability.is_some_and(|(_,capability)|matches!(capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::PillarCounterbore { .. })) { message.push_str(if labels.is_de(){" · Tisch und Spannung setzen, Führungsbohrung wählen"}else{" · set table and clamp, then choose the pilot"}); }
    if active_capability.is_some_and(|(_,capability)|matches!(capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::AngleGrinderParting { .. })) { message.push_str(if labels.is_de(){" · virtuelle Spannung bestätigen"}else{" · confirm virtual clamp"}); }
    if active_capability.is_some_and(|(_,capability)|matches!(capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::DiamondPowerCrosscut { .. })) { message.push_str(if labels.is_de(){" · zwei vorhandene Auflagen erforderlich"}else{" · two live supports required"}); }
    if active_capability.is_some_and(|(_,capability)|matches!(capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::WallSawPanel { .. })) { message.push_str(if labels.is_de(){" · Auflagen und Schiene angenommen"}else{" · supports and rail assumed"}); }
    if active_capability.is_some_and(|(_,capability)|matches!(capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::OrbitalSand { .. })) { message.push_str(if labels.is_de(){" · Modellierte Abdeckung · Vakuum angenommen · Rand unbehandelt"}else{" · Modeled coverage · vacuum assumed · perimeter untreated"}); }
    if let Some(plan) = &bend_plan { message.push_str(&format!(" · {} {:.2} mm", if labels.is_de() { "Hub" } else { "Stroke" }, plan.stroke * 1000.0)); }
    if let Some(plan) = &shear_plan {
        let spans = plan.pieces.map(|bounds| (bounds[1][1] - bounds[0][1]) * 1000.0);
        message.push_str(&format!(" · {} {:.1} / {:.1} mm", if labels.is_de() { "Teile" } else { "Pieces" }, spans[0], spans[1]));
    }
    if let Some(reason) = plunge_notice.as_deref().or(plunge_instruction).or(profile_instruction).or(band_instruction).or(route_instruction).or_else(|| notice.as_ref().map(|(_, reason)| reason.as_str())) {
        message = format!("{message} · {reason}");
    }
    let status = semio_plugin::plugin_app_close_prelude::text(semio_s_artifact_process_process3d_kit::ui_label(semio_s_artifact_process_process3d_panels::preview::fit(&message))?)
        .try_id(format!("{PROCESS_3D_PLAY_WINDOW_MAIN}.placement-status")).map_err(|_| fixed("process editor placement status id"))?
        .live(semio_plugin::plugin_app_close_prelude::Liveness::Polite)
        .try_build().map_err(|_| fixed("process editor placement status build"))?;
    let children = vec![surface, status];
    semio_plugin::plugin_app_close_prelude::column().grow(true).try_id(format!("{PROCESS_3D_PLAY_WINDOW_MAIN}.with-status")).map_err(|_| fixed("process editor placement column id"))?
        .try_children(children).map_err(|_| fixed("process editor placement column children"))?
        .try_build().map_err(|_| fixed("process editor placement column build"))
}

fn render_scene(snapshot: &Process3dSnapshot, config: &Process3dConfig, active_utility: &str, selected_ids: &[String], hovered_ids: &[String], granularity: &str, ghost: Option<String>, chosen: Option<(&str, &str)>, locale: semio_plugin::Locale) -> UiAssemblyResult<BuiltNode> {
    let placement_active = placement::is_placement_utility(active_utility) && chosen.is_some();
    let touch_preview = chosen.and_then(|(machine, capability)| semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop, machine, capability)).is_some_and(|(_, capability)| matches!(capability.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::BladeCut { .. } | semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::BoreDrill { .. } | semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::CylinderAttach { .. }));
    let isolated = config.isolated_piece.as_deref();
    let (meshes_json, instances_json, shown) = shown_piece_payload(snapshot, config.resolved_up_to, isolated);
    let selected = workpiece_selected_ids(&shown, selected_ids);
    let hovered = hovered_piece(snapshot, &shown, hovered_ids);
    let mut scene = world3d_scene(
        world3d_camera_json(config.camera_position, config.camera_target, config.camera_fov),
        meshes_json,
        instances_json,
        process3d_selection_json(placement_active, touch_preview, &selected, hovered),
        &config_sun(config),
    );
    scene.engagement_preview_json = ghost;
    scene.domain_id = Some(PROCESS3D_INTERACTION_DOMAIN.into());
    scene.domain_granularity_id = Some(granularity.into());
    scene_surface(PROCESS_3D_PLAY_WINDOW_MAIN, semio_plugin::app::SurfaceKind::World3d, &scene, semio_plugin::surface_name(locale, "Workpiece", "Werkstück"), None)
}
//#endregion 🔖️Render

//#region 🔖️Engagement
pub fn engagement(snapshot: &Process3dSnapshot, config: &Process3dConfig, active_utility: &str, labels: &semio_s_artifact_process_process3d_kit::editor::process3d::terminology::Process3dLabels) -> WindowEngagement {
    let len = snapshot.step_payloads.len();
    let cursor = config.resolved_up_to.unwrap_or(len).min(len);
    let outcome = match preview_readout(snapshot, config.resolved_up_to) {
        (Some(value), _, _) if value == 0.0 => "0.0000 m³".into(),
        (Some(value), _, _) if value > 0.0 && value < 0.00005 => format!("{value:.4e} m³"),
        (Some(value), _, _) => format!("{value:.4} m³"),
        (_, true, _) if labels.is_de() => "Netz nur zur Anzeige".into(),
        (_, true, _) => "Display-only mesh".into(),
        (None, false, reason) if labels.is_de() => reason.map_or_else(|| "Vorschau fehlgeschlagen".into(), |reason| format!("Vorschau fehlgeschlagen: {reason}")),
        (None, false, reason) => reason.map_or_else(|| "Preview failed".into(), |reason| format!("Preview failed: {reason}")),
    };
    let machine_readout = if snapshot.step_payloads.iter().take(cursor).any(|step| matches!(step.measure, semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ToolChange { .. })) {
        let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
        semio_s_artifact_process_process3d_inferences::ProcessPreviewReplay::shared(|replay| replay.machine_tools(&scene, Some(cursor))).ok().and_then(|tools| tools.get("toolChanger").copied()).map(|tool| format!(" · {} #{} · r {:.1} mm · L {:.1} mm", labels.tool_field.as_str(), tool.index, tool.radius * 1000.0, tool.calibrated_length * 1000.0)).unwrap_or_default()
    } else { String::new() };
    let vibration_readout = with_preview_cache(snapshot, config.resolved_up_to, |entry| entry.pieces.iter().find_map(|piece| piece.vibration)).map(|progress| if labels.is_de() { format!(" · {} Einstiche · {:.0} s gerüttelt", progress.passes, progress.dwell_seconds) } else { format!(" · {} immersions · {:.0} s vibrated", progress.passes, progress.dwell_seconds) }).unwrap_or_default();
    WindowEngagement {
        session_active: Some(placement::is_placement_utility(active_utility)),
        options: None,
        input: Some(WindowEngagementInput {
            id: Some("process3d-engagement".into()),
            value: Some(config.engagement_input.clone()),
            placeholder: Some(labels.engagement_hint.into()),
            disabled: None,
            on_change: Some(process3d_window_action("engagementInput", None)),
            on_submit: Some(process3d_window_action("engagementSubmit", None)),
            on_repeat_last: None,
            on_abort: Some(process3d_window_action("engagementAbort", None)),
        }),
        control: Some(WindowEngagementControl::Stepper {
            id: Some("process3d-cursor".into()),
            label: Some(labels.step_control.into()),
            value: cursor as f64,
            min: Some(0.0),
            max: Some(len as f64),
            step: Some(1.0),
            unit: None,
            disabled: None,
            on_change: Some(process3d_window_action("setCursor", None)),
            on_commit: None,
        }),
        controls: None,
        status: Some(vec![WindowEngagementStatus { id: "process3d-status".into(), text: format!("{cursor}/{len} {} · {outcome}{machine_readout}{vibration_readout}", labels.steps.as_str()) }]),
        possible_engagements: None,
        requested_utility: None,
    }
}

/// 🎯️ The committed utility request addressed to `window_id`, as the window's engagement projects it.
pub fn requested_utility(config: &Process3dConfig, window_id: &str) -> Option<WindowEngagementUtilityRequest> {
    (config.utility_request_revision > 0 && config.utility_request_window_id == window_id).then(|| WindowEngagementUtilityRequest { utility: config.utility_request.clone(), revision: config.utility_request_revision })
}
//#endregion 🔖️Engagement

//#region 🧪️Tests
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn touch_preview_requires_active_placement() {
        for (active, capable, expected) in [(true, true, true), (true, false, false), (false, true, false)] {
            let selection: serde_json::Value = serde_json::from_str(&process3d_selection_json(active, capable, &[], None)).unwrap();
            assert_eq!(selection["engagementTouchPreview"], expected);
        }
    }


    #[test]
    fn borrowed_piece_payload_preserves_visible_order_and_exact_json() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/workpiece-borrowed-payload.json")).unwrap();
        let pieces: Vec<ShownPiece> = fixture["pieces"].as_array().unwrap().iter().map(|row| ShownPiece {
            id: row["id"].as_str().unwrap().to_owned(),
            mesh: json::parse(&serde_json::to_string(&row["mesh"]).unwrap(), json::JsonMemberPolicy::Reject).unwrap(),
            instance: json::parse(&serde_json::to_string(&row["instance"]).unwrap(), json::JsonMemberPolicy::Reject).unwrap(),
            vibration: None,
        }).collect();
        for case in fixture["cases"].as_array().unwrap() {
            let isolated = case["isolated"].as_str();
            let (meshes, instances) = pieces_payload(&pieces, isolated);
            let visible: Vec<_> = pieces.iter().filter(|piece| isolated.is_none_or(|id| id == piece.id)).collect();
            let expected_ids: Vec<_> = case["visible"].as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect();
            assert_eq!(visible.iter().map(|piece| piece.id.as_str()).collect::<Vec<_>>(), expected_ids);
            assert_eq!(meshes, json::to_string(&json::Value::Array(visible.iter().map(|piece| piece.mesh.clone()).collect())));
            assert_eq!(instances, json::to_string(&json::Value::Array(visible.iter().map(|piece| piece.instance.clone()).collect())));
            assert_eq!(serde_json::from_str::<serde_json::Value>(&meshes).unwrap().as_array().unwrap().len(), expected_ids.len());
            assert_eq!(serde_json::from_str::<serde_json::Value>(&instances).unwrap().as_array().unwrap().len(), expected_ids.len());
        }
    }

    #[test]
    fn workpiece_projection_preserves_canonical_geometry_ids() {
        let selected = vec!["beam".into(), "beam.face.728".into(), "beam.face.4".into(), "beam2.face.728".into(), "beam.face.01".into(), "beam.face.4294967296".into(), "beam.face.4294967295".into(), "step".into()];
        assert_eq!(workpiece_selected_ids(&["beam".into()], &selected), vec!["beam", "beam.face.728", "beam.face.4", "beam.face.4294967295"]);
        assert!(workpiece_selected_ids(&[], &selected).is_empty());
    }

    #[test]
    fn hovered_step_finds_high_output_without_matching_another_producer() {
        use semio_s_artifact_process_process3d_model::snapshot::{Pose, ProcessMeasure, ProcessStep};
        let case: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/workpiece-hover.json")).unwrap();
        let id = case["step"].as_str().unwrap();
        let mut snapshot = Process3dSnapshot::default();
        snapshot.step_payloads = vec![ProcessStep { id: id.into(), label: id.into(), input: "stock".into(), enabled: true, origin: None, measure: ProcessMeasure::Drill { radius: 1.0, depth: 1.0, pose: Pose::default() } }];
        let shown = case["shown"].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_owned()).collect::<Vec<_>>();
        let independent = shown.iter().filter_map(|piece| piece.rsplit_once('#').and_then(|(producer, index)| (producer == id).then(|| index.parse::<usize>().ok().map(|index| (index, piece.as_str()))).flatten())).min_by_key(|(index, _)| *index).map(|(_, piece)| piece);
        assert_eq!(independent, case["expected"].as_str());
        assert_eq!(hovered_piece(&snapshot, &shown, &[id.into()]), independent);
    }
}
//#endregion 🧪️Tests

//#region 🔖️Constants
/// 🧰️ Switches the utility of the exact Workpiece addressed by the host.
pub fn set_active_utility_effect(view: Option<&semio_plugin::ViewModel>, utility: &str) -> Option<Effect> {
    let view = view?;
    let id = placement_window_id(view, placement::is_placement_utility(utility))?;
    Some(Effect::SetActiveUtility { window_id: id.into(), utility_id: utility.into() })
}

/// 🪟️ Resolves the addressed Workpiece or the sole Workpiece for placement started from a panel.
pub fn placement_window_id(view: &semio_plugin::ViewModel, allow_sole_window: bool) -> Option<&str> {
    let mut windows = view.window_instances.iter().filter(|window| window.window_kind_id == PROCESS_3D_PLAY_WINDOW_MAIN);
    if let Some(id) = view.window_id.as_deref() {
        return windows.any(|window| window.id == id).then_some(id);
    }
    if !allow_sole_window {
        return None;
    }
    let window = windows.next()?;
    windows.next().is_none().then_some(window.id.as_str())
}

/// 🎯️ Commits the request to switch the exact Workpiece addressed by the host to `utility`, in the same emit as the commit that asks for it.
pub fn utility_request_mutation(view: Option<&semio_plugin::ViewModel>, config: &Process3dConfig, utility: &str) -> Option<Process3dConfigMutation> {
    let view = view?;
    let id = view.window_id.as_deref()?;
    view.window_instances.iter().any(|window| window.id == id && window.window_kind_id == PROCESS_3D_PLAY_WINDOW_MAIN)
        .then(|| Process3dConfigMutation::SetUtilityRequest(Process3dConfigSetUtilityRequest { window_id: id.into(), utility: utility.into(), revision: config.utility_request_revision.saturating_add(1) }))
}
//#endregion 🔖️Constants
