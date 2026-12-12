//! 👁️ Generation2d viewer — the Preview window: a read-only schematic render of every widget's
//! position, built from the same pure artifact-level `widget_id` helper the editor's own preview
//! window (`🎭️modes/✏️edit/🪟️windows/👁️preview`) uses for its "wire" overlay — this file itself
//! imports nothing from the sibling editor surface (`policyViewerPurityBreaches` forbids it outright).
//! No live flow-evaluation session, no camera persistence (a viewer has no config store — a fixed
//! default camera is used instead), no selection: a viewer emits no mutations by construction
//! (`ViewEmit`), so this render duplicates the small, pure structural layer instead of sharing it.

use semio_s_artifact_procedural_2d_model::widget_id;
use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;
use semio_plugin::BuiltNode;
use semio_plugin::Canvas2dScene;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::SurfaceKind;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;

//#region 🔖️Constants
pub const WINDOW_KIND_ID: &str = "generation2d-view-preview";
pub const BODY_KEY: &str = "generation2d.view.preview";
const SURFACE_ID: &str = "generation2d.view.preview";
/// 👁️ Read-only counterpart of the editor's `GENERATION2D_PLAY_APP_ID` controller id — kept distinct
/// so a viewer session's canvas controller can never be mistaken for an editor session's.
const GENERATION2D_VIEW_CONTROLLER_ID: &str = "generation2d-view";
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the viewer manifest by `crate::viewer::generation2d::create_generation2d_viewer`.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: WINDOW_KIND_ID.into(),
        label: LocalizedLabel::native("Preview", "Vorschau"),
        body_key: BODY_KEY.into(),
        surface_kind: SurfaceKind::Canvas2d,
        icon_id: "preview".into(),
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
//#endregion 🔖️Definition

//#region 🔖️Render
/// 👁️ Pure `Generation2dSnapshot -> BuiltNode` read: a fixed default camera (a viewer has no persisted
/// per-session camera — `Config = NoConfig`), one schematic box per widget at its stored layout
/// position — no evaluated drawing-handle overlay (that needs a live `semio_os_flow::FlowEvalSession`, an
/// editor-dispatch-time concept a stateless viewer render never has access to).
pub fn render(document: &Generation2dSnapshot, locale: semio_ui_locale::Locale) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let fixture = &document.host_snapshot;
    let layers: Vec<semio_framework_value::DslValue> = fixture
        .widgets
        .iter()
        .map(|widget| {
            let id = widget_id(widget).to_string();
            let (x, y) = fixture.layout.get(&id).map_or((48.0, 240.0), |layout| (layout.x, layout.y));
            semio_framework_value::DslValue::object([
                ("id".to_string(), semio_framework_value::DslValue::String(format!("widget-{id}"))),
                ("kind".to_string(), semio_framework_value::DslValue::String("node".to_string())),
                ("name".to_string(), semio_framework_value::DslValue::String(id)),
                ("x".to_string(), semio_framework_value::DslValue::float(x)),
                ("y".to_string(), semio_framework_value::DslValue::float(y)),
                ("width".to_string(), semio_framework_value::DslValue::float(96.0)),
                ("height".to_string(), semio_framework_value::DslValue::float(48.0)),
            ])
        })
        .collect();
    let _ = GENERATION2D_VIEW_CONTROLLER_ID;
    semio_s_procedural_core_semantic_ui::scene_surface(
        SURFACE_ID,
        semio_plugin::plugin_app_close_prelude::SurfaceKind::Canvas2d,
        &Canvas2dScene { framing: None, camera_x: 0.0, camera_y: 0.0, zoom: 1.0, layers_json: semio_framework_pack_json::to_json_string(&semio_framework_value::DslValue::Array(layers)), snapshot: None, tool_run_trace: None, overlay_layers_json: None, raster_sources_json: None, lanes: Vec::new() },
        semio_plugin::surface_name(locale, "Preview", "Vorschau"),
        None,
    )
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "./🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
