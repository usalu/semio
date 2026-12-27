//! 👁️ Edit-mode preview window: the drawings and shapes of the selected nodes, otherwise of every node with preview on, on a 2D canvas or in a 3D world as their kind asks.

use crate::editor::flow::editor_vocabulary::{flow_graph_node_target_id, FLOW_INTERACTION_GRAPH, FLOW_PLAY_WINDOW_PREVIEW};
use crate::editor::flow::modes::edit::windows::main::config::FlowMainWindowConfig;
use flow::FlowEvalSession;
use semio_os_flow_preview::{preview_drawing_payload, preview_geometry_payload, preview_shapes, preview_show_mode, preview_shown_widgets, PreviewDrawingPayload, PreviewGeometryPayload, PreviewMeshLookup, PreviewShape, PreviewSurface};
use semio_plugin::{built_text_node, scene_surface, world3d_scene, world3d_selection_json, BuiltNode, Canvas2dScene, SurfaceKind, UiAssemblyResult, WindowKindDefinition, WindowOptions, WorldSunConfig};
use semio_ui_contract::SurfaceKind as ContractSurfaceKind;
use semio_ui_locale::{Label, LocalizedLabel};

#[path = "🌳️outline/🦀️.rs"]
mod outline;

//#region 🔖️Constants
pub const FLOW_PLAY_BODY_PREVIEW: &str = "flow.play.preview";
const FLOW_PLAY_SURFACE_PREVIEW: &str = "flow.play.preview";
const FLOW_PREVIEW_NODE_GRANULARITY: &str = "node";
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the app manifest by `crate::editor::flow::create_flow_app`.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: FLOW_PLAY_WINDOW_PREVIEW.into(),
        label: LocalizedLabel::native("Preview", "Vorschau"),
        body_key: FLOW_PLAY_BODY_PREVIEW.into(),
        surface_kind: SurfaceKind::World3d,
        icon_id: "eye".into(),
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
/// 🔢️ Names what is shown, so a canvas or camera frames it again only when the shown nodes change.
fn framing_revision(shown: &[&str]) -> u32 {
    shown.iter().flat_map(|id| id.bytes().chain([0])).fold(0x811c_9dc5_u32, |hash, byte| (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193))
}

fn drawing_scene(revision: u32, payload: PreviewDrawingPayload, names: &[(String, String)], selection: &[String], paged: Option<(&str, u64)>, locale: semio_plugin::Locale) -> UiAssemblyResult<BuiltNode> {
    use semio_framework_pack_json::{Object, Value};
    let pick: Object = [("domainId".into(), FLOW_INTERACTION_GRAPH.into()), ("granularity".into(), FLOW_PREVIEW_NODE_GRANULARITY.into())].into_iter().collect();
    let meta: Object = [("role".into(), "meta".into()), ("pickSelect".into(), true.into()), ("pick".into(), Value::Object(pick)), ("leftDragPans".into(), true.into()), ("hover".into(), false.into()), ("textFraming".into(), true.into())].into_iter().collect();
    let selection_outline_json = outline::preview_outline(&payload.layers, names, selection, paged, locale).map(|outline| semio_framework_pack_json::to_string(&outline));
    let layers: Vec<_> = std::iter::once(Value::Object(meta)).chain(payload.layers).collect();
    let bounds = payload.bounds.unwrap_or([0.0, 0.0, 0.0, 0.0]);
    let scene = Canvas2dScene {
        framing: payload.bounds.map(|bounds| semio_plugin::Canvas2dFraming { revision, bounds, padding: 24.0 }),
        overlay_layers_json: (!payload.overlay.is_empty()).then(|| semio_framework_pack_json::to_string(&semio_framework_pack_json::Value::from(payload.overlay))),
        selection_outline_json,
        ..Canvas2dScene::base((bounds[0] + bounds[2]) * 0.5, (bounds[1] + bounds[3]) * 0.5, 1.0, semio_framework_pack_json::to_string(&semio_framework_pack_json::Value::from(layers)))
    };
    scene_surface(FLOW_PLAY_SURFACE_PREVIEW, ContractSurfaceKind::Canvas2d, &scene, semio_plugin::surface_name(locale, "Drawing preview", "Zeichnungsvorschau"), None)
}

fn geometry_scene(revision: u32, payload: PreviewGeometryPayload, names: &[(String, String)], selection: &[String], paged: Option<(&str, u64)>, locale: semio_plugin::Locale) -> UiAssemblyResult<BuiltNode> {
    let selection_outline_json = outline::preview_outline_targets(payload.interaction_targets.iter().map(String::as_str), names, selection, paged, locale).map(|value| semio_framework_pack_json::to_string(&value));
    let scene = semio_ui_declaration::ui::World3dScene {
        selection_outline_json,
        drawing_planes_json: payload.drawing_planes_json,
        fit_json: Some(semio_ui_declaration::ui::world3d_fit_json(revision, semio_os_flow_preview::PREVIEW_FIT_PADDING, payload.bounds)),
        domain_id: Some(FLOW_INTERACTION_GRAPH.into()),
        domain_granularity_id: Some(FLOW_PREVIEW_NODE_GRANULARITY.into()),
        ..world3d_scene(
            semio_ui_declaration::ui::world3d_camera_json([8.0, -10.0, 8.0], [0.0, 0.0, 0.0], 45.0),
            payload.meshes_json,
            payload.instances_json,
            world3d_selection_json("rectangle", &payload.selected, None),
            &WorldSunConfig::default(),
        )
    };
    scene_surface(FLOW_PLAY_SURFACE_PREVIEW, ContractSurfaceKind::World3d, &scene, semio_plugin::surface_name(locale, "Shape preview", "Formvorschau"), None)
}

/// 🏞️ Renders the shapes of the retained evaluation under the preview settings of the graph window; the picture of the previous evaluation stays until the new one is ready.
pub fn render_source(live: &dyn semio_framework_artifact_flow_flow::FlowSnapshotSource, config: &FlowMainWindowConfig, selection: &[String], paged: Option<(&str, u64)>, session: &FlowEvalSession, locale: semio_plugin::Locale) -> UiAssemblyResult<BuiltNode> {
    let widgets: Vec<&str> = live.widgets().iter().map(semio_framework_artifact_flow_flow::widget_id_for).collect();
    let shown = preview_shown_widgets(&widgets, &config.preview_off_node_ids, selection);
    let eval = semio_framework_pack_json::parse(session.painted_eval_json(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap_or(semio_framework_pack_json::Value::Null);
    let (surface, shapes): (PreviewSurface, Vec<PreviewShape<'_, '_>>) = preview_shapes(&eval, &shown);
    let revision = framing_revision(&shown);
    let names = widgets.iter().copied().zip(super::main::node_names(live, locale)).map(|(id, name)| (id.to_string(), name)).collect::<Vec<_>>();
    match surface {
        PreviewSurface::Drawing => {
            drawing_scene(revision, preview_drawing_payload(&eval, &shapes, "flow-preview", &flow_graph_node_target_id, selection), &names, selection, paged, locale)
        },
        PreviewSurface::Geometry => geometry_scene(revision, preview_geometry_payload(&eval, &shapes, &PreviewMeshLookup::new(session), &flow_graph_node_target_id, selection, preview_show_mode(&config.preview_display)), &names, selection, paged, locale),
        PreviewSurface::Empty => built_text_node(Label::data(semio_plugin::surface_name(
            locale,
            "Nothing to preview: add a node that makes a drawing or a shape, or turn its preview on.",
            "Nichts anzuzeigen: Füge einen Knoten hinzu, der eine Zeichnung oder Form erzeugt, oder schalte seine Vorschau ein.",
        )))
        .map_err(|_| semio_plugin::PluginAssemblyError::new("ui.preview.empty", "fixed UI empty-preview admission failed")),
    }
}
//#endregion 🔖️Render
