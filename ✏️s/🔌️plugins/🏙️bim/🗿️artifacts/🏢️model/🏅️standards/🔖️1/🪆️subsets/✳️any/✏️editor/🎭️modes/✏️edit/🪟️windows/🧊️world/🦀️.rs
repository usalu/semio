//! 🧊️ BIM world window: the model in 3D on a `World3d` surface. Every element solid of the `element-solids` inference becomes one inline mesh keyed by its element id and one
//! instance that names the framework `elements` interaction domain with the element's kind as granularity, so the host's own raycast pick, hover and marquee select
//! the same ids the outliner and the plan select. Storey isolation and visibility filter the instances, the section plane clips them.

#[path = "🎚️config"]
pub mod config {
    pub use semio_s_artifact_bim_model_window_config::world::*;

    #[cfg(test)]
    #[path = "🧪️tests/🔬️unit/🦀️.rs"]
    mod tests;
}
pub use config::{INITIAL_CAMERA, WINDOW_KIND_ID};

#[path = "🌡️envelope/🦀️.rs"]
pub mod envelope;

use crate::editor::bim::kit::{empty_state, model_starts, element_extent, element_heights, element_storey, levels_of, visible_in_options, Shown};
use semio_s_artifact_bim_model_entities::editor::bim::entities::kind_holding;
use semio_s_artifact_bim_model_storey_levels::editor::bim::marks::{Preview, Shape};
use semio_s_artifact_bim_model_interaction::editor::bim::interaction::BIM_ELEMENT_DOMAIN;
use semio_s_artifact_bim_model_tests::editor::bim::terminology::BimLabels;
use semio_s_artifact_bim_model_tests_5::render::world::{content_entry, meshes_json, overview_orbit, world_bounds, SolidCache};
use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::inferences::element_solids::{placement_of, ElementSolid};
use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::schema::inferences::phase_visibility::ViewPhase;
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_plugin::DslValue;
use semio_plugin::InteractionRef;
use semio_plugin::SceneContent;
use semio_plugin::SurfaceKind;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;

//#region 🔖️Constants
pub const BODY_KEY: &str = "bim.edit.world";
const SURFACE_ID: &str = "bim.edit.world3d/world";
/// 🎥️ The projection kinds of the 3D window, as the host names them: perspective, orthographic, axonometric, one-point and two-point.
pub const PROJECTION_KINDS: [&str; 5] = ["threePoint", "orthographic", "axonometric", "onePoint", "twoPoint"];
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the app manifest by `crate::editor::bim::create_bim_app`.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: crate::editor::bim::utilities::initial(),
        id: WINDOW_KIND_ID.into(),
        label: BimLabels::localized(|labels| labels.window_world),
        body_key: BODY_KEY.into(),
        surface_kind: SurfaceKind::World3d,
        icon_id: "box".into(),
        options: WindowOptions::default(),
        actions: Vec::new(),
        utilities: crate::editor::bim::utilities::for_window(WINDOW_KIND_ID),
        interactions: vec![InteractionRef::new(BIM_ELEMENT_DOMAIN)],
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Visibility
/// 🎭️ The phase filter of the window: its `view_phase` key (`all`, `existing`, `new`, `demolished`, `temporary`), every phase for an empty or unknown key.
pub fn view_phase(config: &config::BimWorldWindowConfig) -> ViewPhase {
    ViewPhase::parse(&config.view_phase).unwrap_or_default()
}

/// 🔭️ Whether the box from `min` to `max` meets the section box of the window (six values: the corner with the smallest coordinates, then the largest; none means no box).
fn meets_box(config: &config::BimWorldWindowConfig, min: [f64; 3], max: [f64; 3]) -> bool {
    let [low_x, low_y, low_z, high_x, high_y, high_z] = config.section_box[..] else { return true };
    min[0] <= high_x && max[0] >= low_x && min[1] <= high_y && max[1] >= low_y && min[2] <= high_z && max[2] >= low_z
}

/// 🔭️ Whether the world box of the solid meets the section box of the window (six values: the corner with the smallest coordinates, then the largest; none means no box).
fn in_box(solid: &ElementSolid, config: &config::BimWorldWindowConfig) -> bool {
    world_bounds([solid]).is_none_or(|(min, max)| meets_box(config, min, max))
}

/// 👁️ Whether everything but the section box lets element `id` of `storey` be drawn: the hide and isolate lists (`shown`), design options and worksets, the hidden and isolated storeys and the phase filter.
pub fn admits(snapshot: &ModelSnapshot, id: &str, storey: &str, config: &config::BimWorldWindowConfig, shown: &Shown<'_>) -> bool {
    shown.element(id)
        && visible_in_options(snapshot, id, &config.selected_options, &config.workset_visibility)
        && (config.isolated_storey.is_empty() || storey == config.isolated_storey)
        && !config.hidden_storeys.iter().any(|hidden| hidden == storey)
        && semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::view_linework::filters::phase_of(snapshot, id).is_none_or(|phase| view_phase(config).shows(phase))
}

/// 👁️ Whether the solid of element `id` is drawn: [`admits`] and the section box.
pub fn visible(snapshot: &ModelSnapshot, id: &str, solid: &ElementSolid, config: &config::BimWorldWindowConfig, shown: &Shown<'_>) -> bool {
    admits(snapshot, id, &solid.storey, config, shown) && in_box(solid, config)
}

/// 🖍️ Whether the window shows element `id`, from the element's own data and without solids: [`admits`] and the section box over its authored extent; grids and rooms have no body here.
pub fn shows<'a>(snapshot: &'a ModelSnapshot, config: &'a config::BimWorldWindowConfig) -> impl Fn(&str) -> bool + 'a {
    let shown = Shown::of(snapshot, &config.hidden_elements, &config.isolated_elements);
    let levels = levels_of(snapshot);
    move |id| {
        let storey = element_storey(snapshot, id).unwrap_or_default();
        !snapshot.grids.contains_key(id)
            && !snapshot.spaces.contains_key(id)
            && admits(snapshot, id, &storey, config, &shown)
            && element_extent(snapshot, &levels, id).zip(element_heights(snapshot, &levels, id)).is_none_or(|([x0, y0, x1, y1], (base, top))| {
                let placement = placement_of(snapshot, &storey, levels.get(&storey));
                let (sin, cos) = placement.rotation.sin_cos();
                let corners = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]].map(|[x, y]| [placement.x + cos * x - sin * y, placement.y + sin * x + cos * y]);
                let low = corners.iter().fold([f64::INFINITY; 2], |low, at| [low[0].min(at[0]), low[1].min(at[1])]);
                let high = corners.iter().fold([f64::NEG_INFINITY; 2], |high, at| [high[0].max(at[0]), high[1].max(at[1])]);
                meets_box(config, [low[0], low[1], placement.z + base], [high[0], high[1], placement.z + top])
            })
    }
}

/// 🧊️ The solids the window draws, in element id order.
pub fn visible_solids<'a>(snapshot: &ModelSnapshot, inference: &'a ModelInference, config: &config::BimWorldWindowConfig) -> Vec<(&'a String, &'a ElementSolid)> {
    let shown = Shown::of(snapshot, &config.hidden_elements, &config.isolated_elements);
    inference.element_solids.iter().filter(|(id, solid)| visible(snapshot, id, solid, config, &shown)).collect()
}
//#endregion 🔖️Visibility

//#region 🔖️Placement
/// 🧭️ The world point `at` in the plan coordinates of the building of `storey`, its height above the datum of the storey's `level`: what a 3D window's ray hits and camera are to the tools.
pub fn to_plan(snapshot: &ModelSnapshot, storey: &str, level: Option<&semio_s_artifact_bim_model_storey_levels::standards::v1::subsets::any::schema::inferences::storey_levels::StoreyLevel>, at: [f64; 3]) -> [f64; 3] {
    let placement = placement_of(snapshot, storey, level);
    let (sin, cos) = placement.rotation.sin_cos();
    let (x, y) = (at[0] - placement.x, at[1] - placement.y);
    [cos * x + sin * y, cos * y - sin * x, at[2] - placement.z]
}

/// 🌐️ The point `at` of the building of `storey`, in its plan coordinates and above the datum of its `level`, in the world: the inverse of [`to_plan`].
pub fn to_world(snapshot: &ModelSnapshot, storey: &str, level: Option<&semio_s_artifact_bim_model_storey_levels::standards::v1::subsets::any::schema::inferences::storey_levels::StoreyLevel>, at: [f64; 3]) -> [f64; 3] {
    let placement = placement_of(snapshot, storey, level);
    let (sin, cos) = placement.rotation.sin_cos();
    [placement.x + cos * at[0] - sin * at[1], placement.y + sin * at[0] + cos * at[1], placement.z + at[2]]
}

/// 🫳️ The plane the host casts its rays on: the floor of the storey the window draws on, where the building stands.
pub fn working_plane(snapshot: &ModelSnapshot, inference: &ModelInference, config: &config::BimWorldWindowConfig) -> semio_plugin::World3dWorkingPlane {
    let storey = world_storey(snapshot, &config.isolated_storey);
    let level = inference.storey_levels.get(&storey);
    semio_plugin::World3dWorkingPlane::horizontal(to_world(snapshot, &storey, level, [0.0, 0.0, level.map_or(0.0, |level| level.elevation)])[2])
}
//#endregion 🔖️Placement

//#region 🔖️Scene
fn array(values: &[f64]) -> DslValue {
    DslValue::Array(values.iter().map(|value| DslValue::float(*value)).collect())
}

/// 🧭️ The instance of one solid: its storey placement as translation plus a rotation about +Z, the element id both as instance and as interaction id. It carries no selection or hover flag: the hosts paint both from the selection lane, so this lane moves only with the geometry.
fn instance_entry(id: &str, snapshot: &ModelSnapshot, solid: &ElementSolid) -> DslValue {
    let placement = solid.placement;
    let (sin, cos) = (placement.rotation * 0.5).sin_cos();
    let holder = kind_holding(snapshot, id);
    let name = holder.and_then(|row| (row.name)(snapshot, id)).unwrap_or_else(|| id.to_string());
    let granularity = holder.map(|row| ("interactionGranularityId".to_string(), DslValue::String(row.kind.to_string())));
    DslValue::object([
        ("id".to_string(), DslValue::String(id.to_string())),
        ("meshId".to_string(), DslValue::String(id.to_string())),
        ("position".to_string(), array(&[placement.x, placement.y, placement.z])),
        ("rotation".to_string(), array(&[0.0, 0.0, sin, cos])),
        ("scale".to_string(), array(&[1.0, 1.0, 1.0])),
        ("label".to_string(), DslValue::String(name)),
        ("interactionId".to_string(), DslValue::String(id.to_string())),
    ].into_iter().chain(granularity))
}

/// 🎥️ The camera pose for a model: the shared overview of the visible bounds, so a window that has not been navigated frames its content.
pub fn framing_camera(solids: &[(&String, &ElementSolid)]) -> store::Viewport3dOrbit {
    if solids.is_empty() {
        return INITIAL_CAMERA;
    }
    overview_orbit(world_bounds(solids.iter().map(|(_, solid)| *solid)))
}

/// 🧭️ Whether a kept camera still looks at what the window draws: its target lies within the bounds of the solids. None while nothing is drawn.
pub fn looks_at(camera: &store::Viewport3dOrbit, solids: &[(&String, &ElementSolid)]) -> Option<bool> {
    world_bounds(solids.iter().map(|(_, solid)| *solid)).map(|(minimum, maximum)| (0..3).all(|axis| (minimum[axis]..=maximum[axis]).contains(&camera.target[axis])))
}

/// ✂️ The section plane of the window: it removes everything beyond `offset` on `axis`, capped so the cut reads solid.
pub fn section_options(config: &config::BimWorldWindowConfig) -> Option<semio_plugin::World3dModellingOptions> {
    if !config.section_enabled {
        return None;
    }
    let (origin, normal) = match config.section_axis.as_str() {
        "x" => ([config.section_offset, 0.0, 0.0], [1.0, 0.0, 0.0]),
        "y" => ([0.0, config.section_offset, 0.0], [0.0, 1.0, 0.0]),
        _ => ([0.0, 0.0, config.section_offset], [0.0, 0.0, 1.0]),
    };
    Some(semio_plugin::World3dModellingOptions { section: Some(semio_plugin::World3dSection::new(origin, normal).capped(semio_plugin::World3dTone::Neutral)), ..Default::default() })
}

/// 🫧️ How far above the storey floor the marks of a gesture float in the 3D window, in metres.
const PREVIEW_LIFT: f64 = 0.02;

fn segment_entry(from: [f64; 3], to: [f64; 3]) -> DslValue {
    DslValue::object([("kind".to_string(), DslValue::String("segment".into())), ("from".to_string(), array(&from)), ("to".to_string(), array(&to))])
}

fn point_entry(at: [f64; 3]) -> DslValue {
    DslValue::object([("kind".to_string(), DslValue::String("point".into())), ("position".to_string(), array(&at))])
}

/// 🫧️ The marks of the gesture in progress as the world's engagement preview: every path becomes the segments between its points (a closed one gets its closing segment), every dot and snap
/// marker a point cross, all at the floor of the storey the gesture draws on. Labels have no 3D form and stay in the plan.
pub fn preview_items(snapshot: &ModelSnapshot, inference: &ModelInference, config: &config::BimWorldWindowConfig, preview: &Preview) -> Vec<DslValue> {
    let storey = world_storey(snapshot, &config.isolated_storey);
    let level = inference.storey_levels.get(&storey);
    let z = level.map_or(0.0, |level| level.elevation) + PREVIEW_LIFT;
    let world = |at: [f64; 2], z: f64| to_world(snapshot, &storey, level, [at[0], at[1], z]);
    let lift = |at: [f64; 2]| world(at, z);
    let mut items = Vec::new();
    for mark in &preview.marks {
        let corners = mark.corners();
        match mark.shape {
            Shape::Path if !corners.is_empty() && mark.heights.len() == corners.len() => items.extend(corners.windows(2).zip(mark.heights.windows(2)).map(|(pair, heights)| segment_entry(world(pair[0], heights[0]), world(pair[1], heights[1])))),
            Shape::Path => {
                items.extend(corners.windows(2).map(|pair| segment_entry(lift(pair[0]), lift(pair[1]))));
                if let (true, Some(first), Some(last)) = (mark.closed && corners.len() > 2, corners.first(), corners.last()) {
                    items.push(segment_entry(lift(*last), lift(*first)));
                }
            }
            Shape::Dot | Shape::Snap => items.extend(corners.first().map(|at| point_entry(lift(*at)))),
            Shape::Label => {}
        }
    }
    items
}

/// 🖱️ Arms the host's 3D pointer work on the floor of the storey the window draws on, the same height the preview floats over: while the utility draws (`armed`) every press and drag goes to the app; under the select utility only a press on an element of the selection does, everything else orbits.
fn engage(scene: &mut semio_plugin::World3dScene, snapshot: &ModelSnapshot, inference: &ModelInference, config: &config::BimWorldWindowConfig, armed: bool, running: bool, cycles: bool, surface: bool, empty: Option<&DslValue>) {
    let plane = working_plane(snapshot, inference, config);
    scene.selection_json = if armed { semio_plugin::world3d_selection_json_engaged(&scene.selection_json, &plane, true) } else { semio_plugin::world3d_selection_json_engaged_on_selection(&scene.selection_json, &plane) };
    for (key, held) in [("engagementGesture", running), ("engagementCycle", cycles), ("engagementSurface", surface)] {
        if let Some(open) = scene.selection_json.strip_suffix('}').filter(|_| held) {
            scene.selection_json = format!("{open},\"{key}\":true}}");
        }
    }
    if let Some((open, empty)) = scene.selection_json.strip_suffix('}').zip(empty) {
        scene.selection_json = format!("{open},\"emptyState\":{}}}", semio_framework_pack_json::to_json_string(empty));
    }
}

/// 🈳️ The empty state of the 3D window: a model without storeys says so and offers its starts.
pub fn empty_world(snapshot: &ModelSnapshot, labels: &BimLabels) -> Option<DslValue> {
    snapshot.storeys.is_empty().then(|| empty_state(labels.empty_model.as_str(), model_starts(snapshot, labels)))
}

/// 🎬️ The world scene of the model: camera, meshes, instances, selection and the interaction domain the host dispatches picks into.
pub fn scene(snapshot: &ModelSnapshot, inference: &ModelInference, config: &config::BimWorldWindowConfig, selection: &[String], hover: &[String], revision: u32) -> semio_plugin::World3dScene {
    scene_over(snapshot, inference, config, selection, hover, revision, &Preview::default())
}

/// 🎬️ [`scene`] with the marks of the gesture in progress painted over the model as the scene's engagement preview.
pub fn scene_over(snapshot: &ModelSnapshot, inference: &ModelInference, config: &config::BimWorldWindowConfig, selection: &[String], hover: &[String], revision: u32, preview: &Preview) -> semio_plugin::World3dScene {
    let overlays = overlays_of(snapshot, inference, config);
    let (mut scene, solids) = framed_scene(snapshot, inference, config, selection, hover, revision, preview, &overlays);
    scene.meshes_json = meshes_json(snapshot, solids, &overlays.meshes);
    scene
}

/// 🧊️ [`scene_over`] with the mesh lane naming each mesh by content key instead of carrying it: the text of a solid and the overlay meshes come from `cache` and are only built when they changed, and the returned content holds them for the pages. `committed` is the revision the inference was computed from, `None` while it has no sound identity.
#[allow(clippy::too_many_arguments)]
pub fn scene_cached(snapshot: &ModelSnapshot, inference: &ModelInference, config: &config::BimWorldWindowConfig, selection: &[String], hover: &[String], revision: u32, preview: &Preview, committed: Option<[u8; 32]>, cache: &mut MeshCache) -> semio_plugin::UiAssemblyResult<(semio_plugin::World3dScene, SceneContent)> {
    let overlays = cache.overlays(snapshot, inference, config, committed)?;
    let (mut scene, solids) = framed_scene(snapshot, inference, config, selection, hover, revision, preview, &overlays.scene);
    cache.solids.retain(&inference.element_solids);
    let mut content = SceneContent::default();
    let mut entries = Vec::with_capacity(solids.len() + overlays.meshes.len());
    for (id, solid) in solids {
        let key = cache.solids.named(snapshot, id, solid, committed, &mut content)?;
        entries.push(content_entry(id, key));
    }
    for mesh in &overlays.meshes {
        content.insert_keyed(mesh.key.clone(), mesh.text.clone())?;
        entries.push(content_entry(&mesh.id, mesh.key.clone()));
    }
    scene.meshes_json = format!("[{}]", entries.join(","));
    Ok((scene, content))
}

/// 🫧️ The structural and envelope overlays of the window: their meshes and instances, the markers and the heatmap.
fn overlays_of(snapshot: &ModelSnapshot, inference: &ModelInference, config: &config::BimWorldWindowConfig) -> envelope::Overlay {
    let mut overlays = envelope::Overlay::default();
    if config.structural_overlay {
        let shown = Shown::of(snapshot, &config.hidden_elements, &config.isolated_elements);
        let (meshes, instances) = semio_s_artifact_bim_model_modify::render::structure::overlay(inference, |id| inference.element_solids.get(id).is_some_and(|solid| visible(snapshot, id, solid, config, &shown)));
        overlays.meshes.extend(meshes);
        overlays.instances.extend(instances);
    }
    if let Some(envelope) = envelope::overlay(snapshot, inference, config) {
        overlays.meshes.extend(envelope.meshes);
        overlays.instances.extend(envelope.instances);
        overlays.annotations = envelope.annotations;
        overlays.scalar_field = envelope.scalar_field;
    }
    overlays
}

/// 🎞️ Everything of the scene except the mesh lane, which is cheap to build for every request, with the solids that lane is made of.
#[allow(clippy::too_many_arguments)]
fn framed_scene<'a>(snapshot: &ModelSnapshot, inference: &'a ModelInference, config: &config::BimWorldWindowConfig, selection: &[String], hover: &[String], revision: u32, preview: &Preview, overlays: &envelope::Overlay) -> (semio_plugin::World3dScene, Vec<(&'a String, &'a ElementSolid)>) {
    let solids = visible_solids(snapshot, inference, config);
    let mut instances: Vec<DslValue> = solids.iter().map(|(id, solid)| instance_entry(id, snapshot, solid)).collect();
    instances.extend(overlays.instances.iter().cloned());
    let camera = if config.framed { config.camera } else { framing_camera(&solids) };
    let camera_json = semio_plugin::world3d_camera_projection_json(camera.position, camera.target, camera.up, camera.zoom, &config.projection);
    let mut scene = semio_plugin::world3d_scene(
        camera_json,
        String::new(),
        semio_framework_pack_json::to_json_string(&instances),
        semio_plugin::world3d_selection_json_with_hovered_ids("rectangle", selection, hover.first().map(String::as_str), hover),
        &semio_plugin::WorldSunConfig::default(),
    );
    scene.domain_id = Some(BIM_ELEMENT_DOMAIN.into());
    scene.domain_granularity_id = solids.first().and_then(|(id, _)| kind_holding(snapshot, id)).map(|row| row.kind.to_string());
    let bounds = (!config.framed).then(|| world_bounds(solids.iter().map(|(_, solid)| *solid))).flatten();
    let fit = [("enabled".to_string(), DslValue::Bool(!config.framed)), ("revision".to_string(), DslValue::float(f64::from(revision))), ("padding".to_string(), DslValue::float(1.25))];
    let extent = bounds.into_iter().flat_map(|(minimum, maximum)| [("boundsMin".to_string(), array(&minimum)), ("boundsMax".to_string(), array(&maximum))]);
    scene.fit_json = Some(semio_framework_pack_json::to_json_string(&DslValue::object(fit.into_iter().chain(extent))));
    scene.modelling_options = section_options(config);
    scene.annotations = overlays.annotations.clone();
    scene.scalar_field = overlays.scalar_field.clone();
    let marks = preview_items(snapshot, inference, config, preview);
    scene.engagement_preview_json = (!marks.is_empty()).then(|| semio_framework_pack_json::to_json_string(&marks));
    (scene, solids)
}

/// 🧊️ Renders the world window.
pub fn render(snapshot: &ModelSnapshot, inference: &ModelInference, config: &config::BimWorldWindowConfig, selection: &[String], hover: &[String], revision: u32, locale: semio_plugin::Locale) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    render_over(snapshot, inference, config, selection, hover, revision, locale, &Preview::default(), false, false, None)
}

/// 🧊️ [`render`] with the marks of the gesture in progress painted over the model and, while `armed`, the 3D pointer work of a drawing utility. Without window resources every mesh travels inline.
pub fn render_over(snapshot: &ModelSnapshot, inference: &ModelInference, config: &config::BimWorldWindowConfig, selection: &[String], hover: &[String], revision: u32, locale: semio_plugin::Locale, preview: &Preview, armed: bool, cycles: bool, empty: Option<&DslValue>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let mut scene = scene_over(snapshot, inference, config, selection, hover, revision, preview);
    engage(&mut scene, snapshot, inference, config, armed, preview.running, cycles, preview.surface, empty);
    semio_plugin::scene_surface(SURFACE_ID, semio_ui_contract::SurfaceKind::World3d, &scene, semio_plugin::surface_name(locale, "Model view", "Modellansicht"), None)
}
/// 🚚️ Renders the addressed world through bounded window resource pages.
pub fn render_over_with_resources(snapshot: &ModelSnapshot, inference: &ModelInference, config: &config::BimWorldWindowConfig, selection: &[String], hover: &[String], revision: u32, locale: semio_plugin::Locale, preview: &Preview, armed: bool, cycles: bool, empty: Option<&DslValue>, requests: &semio_plugin::WindowResourceRequests<'_>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    render_pages(&pages_over(snapshot, inference, config, selection, hover, revision, preview, armed, cycles, empty, None, &mut MeshCache::default(), requests.window_id)?, locale, requests)
}
//#endregion 🔖️Scene

//#region 🔖️Meshes
/// 🧮️ How many solid meshes the windows of one app instance serialised and how many they took from the cache.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MeshCensus {
    pub built: u64,
    pub reused: u64,
    pub overlays: u64,
}

struct CachedPart {
    id: String,
    key: String,
    text: std::sync::Arc<str>,
}

struct CachedOverlays {
    revision: Option<[u8; 32]>,
    settings: config::BimWorldWindowConfig,
    scene: envelope::Overlay,
    meshes: Vec<CachedPart>,
}

/// 🎚️ What of a window's configuration its overlays depend on: everything but the camera, the projection and the section plane.
fn overlay_settings(config: &config::BimWorldWindowConfig) -> config::BimWorldWindowConfig {
    config::BimWorldWindowConfig { camera: INITIAL_CAMERA, projection: Default::default(), framed: false, section_enabled: false, section_axis: String::new(), section_offset: 0.0, ..config.clone() }
}

/// 🧱️ How many overlay sets of one revision the cache keeps, one per distinct overlay settings of the open windows.
const OVERLAY_SETS: usize = 4;

/// 🗃️ The mesh text of every solid the world windows of one app instance drew, held once and shared with the prepared scenes that name it. Within one committed revision a solid is not even compared; after an edit only a solid whose [`mesh_fingerprint`] changed is serialised again.
#[derive(Default)]
pub struct MeshCache {
    solids: SolidCache,
    overlays: Vec<std::sync::Arc<CachedOverlays>>,
    overlay_sets_built: u64,
}

impl MeshCache {
    pub fn census(&self) -> MeshCensus {
        let solids = self.solids.census();
        MeshCensus { built: solids.built, reused: solids.reused, overlays: self.overlay_sets_built }
    }

    /// 📖️ The mesh text a lane entry names.
    pub fn text(&self, key: &str) -> Option<&str> {
        let overlays = || self.overlays.iter().flat_map(|set| set.meshes.iter()).find(|mesh| mesh.key == key).map(|mesh| &*mesh.text);
        self.solids.text(key).or_else(overlays)
    }

    pub fn clear(&mut self) {
        self.solids.clear();
        self.overlays.clear();
    }

    pub fn is_empty(&self) -> bool {
        self.solids.is_empty() && self.overlays.is_empty()
    }

    fn overlays(&mut self, snapshot: &ModelSnapshot, inference: &ModelInference, config: &config::BimWorldWindowConfig, committed: Option<[u8; 32]>) -> semio_plugin::UiAssemblyResult<std::sync::Arc<CachedOverlays>> {
        let settings = overlay_settings(config);
        if let Some(cached) = self.overlays.iter().find(|cached| committed.is_some() && cached.revision == committed && cached.settings == settings) {
            return Ok(cached.clone());
        }
        let mut scene = overlays_of(snapshot, inference, config);
        let mut keys = SceneContent::default();
        let mut meshes = Vec::new();
        for mesh in std::mem::take(&mut scene.meshes) {
            let (Some(DslValue::String(id)), Some(data)) = (mesh.get("id"), mesh.get("data")) else { continue };
            let text: std::sync::Arc<str> = semio_framework_pack_json::to_json_string(data).into();
            meshes.push(CachedPart { id: id.clone(), key: keys.insert(text.clone())?, text });
        }
        if !meshes.is_empty() {
            self.overlay_sets_built += 1;
        }
        let built = std::sync::Arc::new(CachedOverlays { revision: committed, settings, scene, meshes });
        self.overlays.retain(|cached| cached.revision == committed);
        if committed.is_some() {
            if self.overlays.len() == OVERLAY_SETS {
                self.overlays.remove(0);
            }
            self.overlays.push(built.clone());
        }
        Ok(built)
    }
}
//#endregion 🔖️Meshes

//#region 🔖️Pages
/// 🔑️ Everything the scene of a world window depends on: the committed revision of the model (and with it the inference), the whole window configuration (camera, projection, section, visibility, overlays), the selection, the hover, the gesture preview, the framing revision whether a drawing utility is armed and whether Tab has a target. A change rebuilds only the cheap lanes; the meshes come from the [`MeshCache`]. The window itself keys the slot that holds it, and the locale only names the surface when a page is published.
#[derive(Clone, Debug, PartialEq)]
pub struct SceneKey {
    revision: [u8; 32],
    config: config::BimWorldWindowConfig,
    selection: Vec<String>,
    hover: Vec<String>,
    preview: Preview,
    framing: u32,
    armed: bool,
    cycles: bool,
    empty: Option<DslValue>,
}

impl SceneKey {
    pub fn of(revision: [u8; 32], config: &config::BimWorldWindowConfig, selection: &[String], hover: &[String], framing: u32, preview: &Preview, armed: bool, cycles: bool, empty: Option<&DslValue>) -> Self {
        Self { revision, config: config.clone(), selection: selection.to_vec(), hover: hover.to_vec(), preview: preview.clone(), framing, armed, cycles, empty: empty.cloned() }
    }
}

/// 🗃️ The prepared scene of each world window of one app instance.
pub type SceneSlots = semio_plugin::ScenePageSlots<SceneKey, semio_plugin::World3dScene>;

/// 🧊️ Builds the scene of the window [`scene_cached`] describes and splits it, with the mesh content it names, into resource pages once.
#[allow(clippy::too_many_arguments)]
pub fn pages_over(snapshot: &ModelSnapshot, inference: &ModelInference, config: &config::BimWorldWindowConfig, selection: &[String], hover: &[String], revision: u32, preview: &Preview, armed: bool, cycles: bool, empty: Option<&DslValue>, committed: Option<[u8; 32]>, cache: &mut MeshCache, window_id: &str) -> semio_plugin::UiAssemblyResult<semio_plugin::PreparedScenePages<semio_plugin::World3dScene>> {
    let (mut scene, content) = scene_cached(snapshot, inference, config, selection, hover, revision, preview, committed, cache)?;
    engage(&mut scene, snapshot, inference, config, armed, preview.running, cycles, preview.surface, empty);
    semio_plugin::prepare_scene_pages_with_content(SURFACE_ID, scene, content, window_id)
}

/// 🚚️ Publishes the page `requests` ask for from the prepared scene of the window.
pub fn render_pages(pages: &semio_plugin::PreparedScenePages<semio_plugin::World3dScene>, locale: semio_plugin::Locale, requests: &semio_plugin::WindowResourceRequests<'_>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    semio_plugin::scene_surface_from_pages(SURFACE_ID, semio_ui_contract::SurfaceKind::World3d, pages, semio_plugin::surface_name(locale, "Model view", "Modellansicht"), None, requests)
}
//#endregion 🔖️Pages



fn lowest_storey(snapshot: &ModelSnapshot) -> Option<String> {
    snapshot.buildings.keys().find_map(|building| semio_s_artifact_bim_model_authored::editor::bim::entities::field_codecs::ordered_storeys(snapshot, building).into_iter().next())
}

/// 🧊️ The storey the world window draws and picks on: the isolated one when it exists, else the lowest.
pub fn world_storey(snapshot: &ModelSnapshot, isolated: &str) -> String {
    Some(isolated.to_string()).filter(|storey| snapshot.storeys.contains_key(storey)).or_else(|| lowest_storey(snapshot)).unwrap_or_default()
}
