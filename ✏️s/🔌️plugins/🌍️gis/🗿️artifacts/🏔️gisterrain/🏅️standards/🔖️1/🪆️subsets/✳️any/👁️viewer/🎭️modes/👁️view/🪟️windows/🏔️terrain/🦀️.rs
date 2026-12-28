//! 🏔️ GIS terrain viewer — the Terrain window: a read-only World3d render of the DEM patch, built from the same
//! pure snapshot→scene helpers the editor's Terrain window uses; this file imports nothing from the editor surface
//! (`policyViewerPurityBreaches`). Everything it can change is how ONE window looks: camera, display mode, colour ramp and sun.

use crate::standards::v1::subsets::any::io::text::snapshot::{
    build_terrain_scene_json, fixture_descriptor, restored_terrain_camera_json,
};
use crate::GisTerrainSnapshot;
use semio_plugin::plugin_app_close_prelude::SurfaceKind as ContractSurfaceKind;
use semio_plugin::scene_surface;
use semio_plugin::world3d_selection_json;
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::SurfaceKind;
use semio_plugin::UiAssemblyResult;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;
use semio_plugin::World3dScene;
use semio_framework_surface::terrain::display::{catalog, TerrainDisplayLabel};
use semio_plugin::{ActionArgDef, ActionArgOption, ArgSchema, ActionDefinition, ActionKind, InteractiveJobClassification};

#[path = "🎚️config/🦀️.rs"]
pub mod config;

//#region 🔖️Constants
pub const WINDOW_KIND_ID: &str = "gis3d-view-terrain";
pub const BODY_KEY: &str = "gis3d.view.terrain";
const SURFACE_ID: &str = "gis3d.view.composite";
pub const SET_CAMERA_ACTION_ID: &str = "setCamera";
pub const CONFIGURE_DISPLAY_ACTION_ID: &str = "configureTerrainDisplay";
pub const FIT_VIEW_ACTION_ID: &str = "fitTerrainView";
//#endregion 🔖️Constants

//#region 🔖️Definition
fn view_action(id: &str, icon: &str, label: LocalizedLabel, description: LocalizedLabel, args: Vec<ActionArgDef>) -> ActionDefinition {
    let mut action = ActionDefinition::new(id, label, ActionKind::View, icon).describe(description).with_args(args);
    action.semantics.execution.interactive_job = InteractiveJobClassification::Migrated;
    action
}

fn option(id: &str, label: &TerrainDisplayLabel) -> ActionArgOption {
    ActionArgOption::new(id, LocalizedLabel::native(&label.en, &label.de))
}

/// 🧱️ The read-only window's verbs; each writes only this window's own config.
pub fn actions() -> Vec<ActionDefinition> {
    vec![
        view_action(
            SET_CAMERA_ACTION_ID,
            "camera",
            LocalizedLabel::native("Set Camera", "Kamera festlegen"),
            LocalizedLabel::native("Sets the terrain window camera.", "Legt die Kamera des Geländefensters fest."),
            vec![ActionArgDef::text("camera", LocalizedLabel::native("Camera", "Kamera")).required()],
        ),
        view_action(
            CONFIGURE_DISPLAY_ACTION_ID,
            "palette",
            LocalizedLabel::native("Terrain Display", "Geländedarstellung"),
            LocalizedLabel::native("Chooses elevation, slope, aspect or hillshade colouring, the colour ramp and the hillshade sun for this terrain window.", "Wählt für dieses Geländefenster die Färbung nach Höhe, Hangneigung, Exposition oder Schummerung, den Farbverlauf und den Sonnenstand der Schummerung."),
            vec![
                ActionArgDef::select("mode", LocalizedLabel::native("Display", "Darstellung"), catalog().modes.iter().map(|mode| option(&mode.id, &mode.label)).collect()),
                ActionArgDef::select("ramp", LocalizedLabel::native("Colour Ramp", "Farbverlauf"), catalog().ramps.iter().map(|ramp| option(&ramp.id, &ramp.label)).collect()),
                ActionArgDef::with_schema("sunAzimuthDegrees", LocalizedLabel::native("Sun Azimuth (°)", "Sonnenazimut (°)"), ArgSchema::number(Some(0.0), Some(360.0), Some(1.0), true)),
                ActionArgDef::with_schema("sunAltitudeDegrees", LocalizedLabel::native("Sun Altitude (°)", "Sonnenhöhe (°)"), ArgSchema::number(Some(0.0), Some(90.0), Some(1.0), true)),
            ],
        ),
        view_action(
            FIT_VIEW_ACTION_ID,
            "focus",
            LocalizedLabel::native("Fit Terrain View", "Gelände einpassen"),
            LocalizedLabel::native("Resets this window's camera to frame the whole terrain.", "Setzt die Kamera dieses Fensters zurück, sodass das gesamte Gelände sichtbar ist."),
            Vec::new(),
        ),
    ]
}

/// 🧱️ Stitched into the viewer manifest by `crate::viewer::gisterrain::create_gisterrain_viewer`.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: WINDOW_KIND_ID.into(),
        label: LocalizedLabel::native("Terrain", "Gelände"),
        body_key: BODY_KEY.into(),
        surface_kind: SurfaceKind::World3d,
        icon_id: "terrain-3d".into(),
        options: WindowOptions::default(),
        actions: actions(),
        utilities: Vec::new(),
        interactions: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 👁️ Renders the same terrain and GIS overlays as the editor from this window's own camera and display, with the `selected` features marked.
pub fn render(document: &GisTerrainSnapshot, window: config::GisTerrainViewerWindowConfig, selected: &[String], view: &semio_plugin::ViewModel) -> UiAssemblyResult<BuiltNode> {
    let descriptor = fixture_descriptor(document);
    let Some(terrain_json) = build_terrain_scene_json(document, &descriptor, &window.display) else {
        return crate::schema::terrain_descriptor::scene::terrain_source_required(view);
    };
    let mut scene = World3dScene::base(
        restored_terrain_camera_json(&window.camera_json, document, &descriptor),
        "[]".into(),
        "[]".into(),
        world3d_selection_json("rectangle", selected, None),
    );
    scene.domain_id = Some("features".into());
    scene.domain_granularity_id = Some("pin".into());
    scene.terrain_json = Some(terrain_json);
    scene_surface(SURFACE_ID, ContractSurfaceKind::World3d, &scene, semio_plugin::surface_name(view.locale, "Terrain view", "Geländeansicht"), None)
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
