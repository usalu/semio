//! 🖼️ Drawing viewer — the Canvas window: a read-only render of the 2D drawing document, built from the
//! same artifact-level pure snapshot→scene helpers the editor's own Canvas window
//! (the sibling editor module's `🎭️modes/✏️edit/🪟️windows/🖼️canvas`) uses — this file itself imports
//! nothing from that sibling surface (`policyViewerPurityBreaches` forbids it outright). No
//! selection, no gesture overlay, no engagement: a viewer has no utilities that edit and emits no
//! mutations by construction (`ViewEmit`).

use semio_s_artifact_draw_drawing_scene::preparation::DocumentScenePlan;
use semio_s_artifact_draw_drawing_geometry::resolve_drawing_artboard;
use semio_s_artifact_draw_drawing_model::{DrawingArtboard, PathSegment};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_framework_value::DslValue;
use semio_plugin::scene_surface;
use semio_plugin::BuiltNode;
use semio_plugin::Canvas2dScene;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::SurfaceKind;
use semio_plugin::UiAssemblyResult;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;

#[path = "🎚️config/🦀️.rs"]
pub mod config;
#[path = "📤️json/🦀️.rs"]
pub mod image_json;
pub const SET_CAMERA_ACTION_ID: &str = "setCamera";
pub const HOST_INPUT_ACTION_IDS: [&str; 7] = ["canvasPointerDown", "canvasPointerMove", "canvasPointerUp", "canvasDoubleClick", "canvasDragOver", "canvasDragLeave", "canvasDrop"];
pub const HOST_ACTION_IDS: [&str; 8] = [SET_CAMERA_ACTION_ID, "canvasPointerDown", "canvasPointerMove", "canvasPointerUp", "canvasDoubleClick", "canvasDragOver", "canvasDragLeave", "canvasDrop"];

/// 📷️ Local camera navigation is available in a read-only canvas.
fn set_camera_action() -> semio_plugin::ActionDefinition {
    let mut action = semio_plugin::ActionDefinition::bounded_catalog(SET_CAMERA_ACTION_ID,LocalizedLabel::native("Set Camera","Kamera festlegen"),semio_plugin::ActionKind::View)
        .with_args(vec![semio_plugin::ActionArgDef::text("camera",LocalizedLabel::native("Camera","Kamera")).required()]);
    action.semantics.execution.interactive_job = semio_plugin::InteractiveJobClassification::Migrated;
    action.in_palette = false;
    action
}

/// 🖱️ The pointer and catalogue-drag vocabulary the shared canvas surface dispatches at every `Canvas2d` window, read-only or not; declared inert so a hover over the viewer is never dropped as undeclared.
fn host_input_actions() -> Vec<semio_plugin::ActionDefinition> {
    let labels = [
        LocalizedLabel::native("Canvas Pointer Down","Leinwand-Zeiger gedrückt"),
        LocalizedLabel::native("Canvas Pointer Move","Leinwand-Zeiger bewegt"),
        LocalizedLabel::native("Canvas Pointer Up","Leinwand-Zeiger gelöst"),
        LocalizedLabel::native("Canvas Double Click","Leinwand-Doppelklick"),
        LocalizedLabel::native("Canvas Drag Over","Leinwand-Ziehen darüber"),
        LocalizedLabel::native("Canvas Drag Leave","Leinwand-Ziehen verlassen"),
        LocalizedLabel::native("Canvas Drop","Leinwand-Ablage"),
    ];
    HOST_INPUT_ACTION_IDS.into_iter().zip(labels).map(|(id,label)| {
        let mut action = semio_plugin::ActionDefinition::bounded_catalog(id,label,semio_plugin::ActionKind::View);
        action.semantics.execution.interactive_job = semio_plugin::InteractiveJobClassification::Migrated;
        action.in_palette = false;
        action
    }).collect()
}

//#region 🔖️Constants
pub const WINDOW_KIND_ID: &str = "drawing-view-canvas";
pub const BODY_KEY: &str = "drawing.view.canvas";
pub const SURFACE_ID: &str = "drawing.view.composite";
const DRAWING_ARTBOARD_FILL: [f64; 4] = [0.969, 0.953, 0.890, 1.0];
const DRAWING_ARTBOARD_STROKE: [f64; 4] = [0.198, 0.223, 0.205, 0.55];
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the viewer manifest by `crate::viewer::drawing::create_drawing_viewer`.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: WINDOW_KIND_ID.into(),
        label: LocalizedLabel::native("Canvas", "Leinwand"),
        body_key: BODY_KEY.into(),
        surface_kind: SurfaceKind::Canvas2d,
        icon_id: "pen-tool".into(),
        options: WindowOptions::default(),
        actions: std::iter::once(set_camera_action()).chain(host_input_actions()).collect(),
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
/// 🗃️ One prepared picture's record list as the scene surface carries it: identity of the plan build and artboard it was projected from, the serialized records and the world bounds framing reads.
#[derive(PartialEq, Eq, Clone, Copy)]
struct LayersKey {
    revision: u32,
    plan: usize,
    artboard: [u64; 2],
}

struct Layers {
    json: String,
    bounds: [f64; 4],
}

const LAYERS_CACHE_CAPACITY: usize = 8;

thread_local! {
    static LAYERS: std::cell::RefCell<Vec<(LayersKey, std::rc::Rc<Layers>)>> = const { std::cell::RefCell::new(Vec::new()) };
    static LAYER_BUILDS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// 🔢️ How many times the record list was projected from a plan on this thread, the observable of the cache.
#[cfg(test)]
fn layer_builds() -> u32 {
    LAYER_BUILDS.with(std::cell::Cell::get)
}

/// 🧱️ Projects the artboard frame and every completed node into the serialized record list; independent of the camera, which only the surface fields carry.
fn build_layers(plan: Option<&DocumentScenePlan>, document: &DrawingSnapshot) -> UiAssemblyResult<Layers> {
    LAYER_BUILDS.with(|builds| builds.set(builds.get().wrapping_add(1)));
    let artboard_records = artboard_scene_records(document);
    let scene_nodes = match plan { Some(plan) => semio_s_artifact_draw_drawing_scene::view::nodes(plan, None).map_err(|error| semio_plugin::PluginAssemblyError::new("drawing.viewer.canvas", error.to_string()))?, None => Vec::new() };
    let mut records: Vec<DslValue> = Vec::with_capacity(scene_nodes.len() + artboard_records.len());
    records.extend(artboard_records);
    for node in &scene_nodes {
        records.push(semio_framework_value::ToValue::to_value(node));
    }
    Ok(Layers { json: semio_framework_pack_json::to_json_string(&records), bounds: semio_s_artifact_draw_drawing_scene::view::bounds(document.artboard.as_ref(), &scene_nodes) })
}

/// 🗃️ The record list of the plan built at `revision`, projected once per (build, plan, artboard) and shared by every render that only moves the camera; a render without a build identity projects fresh.
fn layers(plan: Option<&DocumentScenePlan>, revision: Option<u32>, document: &DrawingSnapshot) -> UiAssemblyResult<std::rc::Rc<Layers>> {
    let (Some(plan_ref), Some(revision)) = (plan, revision) else { return build_layers(plan, document).map(std::rc::Rc::new) };
    let artboard = resolve_drawing_artboard(document).unwrap_or(DrawingArtboard { width: 1024.0, height: 1024.0 });
    let key = LayersKey { revision, plan: std::ptr::from_ref(plan_ref) as usize, artboard: [artboard.width.to_bits(), artboard.height.to_bits()] };
    if let Some(hit) = LAYERS.with(|cache| cache.borrow().iter().find(|(held, _)| *held == key).map(|(_, layers)| layers.clone())) {
        return Ok(hit);
    }
    let built = std::rc::Rc::new(build_layers(plan, document)?);
    LAYERS.with(|cache| {
        let mut cache = cache.borrow_mut();
        if cache.len() >= LAYERS_CACHE_CAPACITY {
            cache.remove(0);
        }
        cache.push((key, built.clone()));
    });
    Ok(built)
}

/// 🚚 Projects the exact mounted lane through the window's bounded page receiver.
pub fn render_mounted_pages<S: semio_plugin::ScenePageSegment, P: semio_plugin::ScenePageSource + ?Sized>(payload:&P,digest:u64,segments:&[S],bounds:[f64;4],config:&config::DrawingViewerCanvasWindowConfig,view:&semio_plugin::ViewModel) -> UiAssemblyResult<BuiltNode> {
    let requests=semio_plugin::WindowResourceRequests::scene(view,BODY_KEY).ok_or_else(||semio_plugin::PluginAssemblyError::new("drawing.viewer.page-receiver","the window has not advertised a scene page receiver"))?;
    let camera=config.viewport;
    let spine=Canvas2dScene { framing:(!config.framed).then(||semio_plugin::Canvas2dFraming{revision:0,bounds,padding:48.0}),camera_x:camera.x,camera_y:camera.y,zoom:camera.zoom,layers_json:"[]".into(),snapshot:None,tool_run_trace:None, raster_sources_json: None,overlay_layers_json: None, lanes:Vec::new() };
    semio_plugin::canvas2d_surface_from_borrowed_pages(SURFACE_ID,spine,semio_plugin::Canvas2dSceneLane::Layers,payload,digest,segments,semio_plugin::surface_name(view.locale,"Drawing canvas","Zeichenfläche"),None,&requests)
}
/// 👁️ Read-only scene with measured initial fitting to the artifact world bounds.
pub fn render(plan: Option<&DocumentScenePlan>, document: &DrawingSnapshot, locale: semio_plugin::Locale) -> UiAssemblyResult<BuiltNode> {
    render_with_camera(plan,None,document,&config::DrawingViewerCanvasWindowConfig::default(),locale)
}

/// 🧭️ Restored local navigation suppresses the initial artwork fit; `revision` is the build identity of `plan` that keys the record cache.
pub fn render_with_camera(plan: Option<&DocumentScenePlan>, revision: Option<u32>, document: &DrawingSnapshot,config: &config::DrawingViewerCanvasWindowConfig, locale: semio_plugin::Locale) -> UiAssemblyResult<BuiltNode> {
    let camera = config.viewport;
    let layers = layers(plan, revision, document)?;
    scene_surface(SURFACE_ID, semio_ui_contract::SurfaceKind::Canvas2d, &Canvas2dScene { framing: (!config.framed).then(|| semio_plugin::Canvas2dFraming { revision: 0,bounds: layers.bounds,padding: 48.0 }), camera_x: camera.x, camera_y: camera.y, zoom: camera.zoom, layers_json: layers.json.clone(), snapshot: None, tool_run_trace: None, raster_sources_json: None, overlay_layers_json: None, lanes: Vec::new() }, semio_plugin::surface_name(locale, "Drawing canvas", "Zeichenfläche"), None)
}

/// 👁️ Read-only twin of the editor's `edit::artboard_scene_records` frame-only half (no dimension
/// label — cosmetic, dropped for the viewer's minimal first pass) — duplicated on purpose rather than
/// imported through the sibling editor module, which `policyViewerPurityBreaches` forbids outright.
fn artboard_scene_records(document: &DrawingSnapshot) -> Vec<DslValue> {
    let artboard = resolve_drawing_artboard(document).unwrap_or(DrawingArtboard { width: 1024.0, height: 1024.0 });
    let width = artboard.width.max(1.0);
    let height = artboard.height.max(1.0);
    let segments = vec![PathSegment::Move { to: [0.0, 0.0] }, PathSegment::Line { to: [width, 0.0] }, PathSegment::Line { to: [width, height] }, PathSegment::Line { to: [0.0, height] }, PathSegment::Close];
    vec![DslValue::object([
        ("id".to_string(), DslValue::String("artboard:frame".to_string())),
        ("role".to_string(), DslValue::String("overlay".to_string())),
        ("transform".to_string(), semio_framework_value::ToValue::to_value(&vec![1.0_f64, 0.0, 0.0, 1.0, 0.0, 0.0])),
        ("segments".to_string(), semio_framework_value::ToValue::to_value(&segments)),
        ("fill".to_string(), DslValue::object([("kind".to_string(), DslValue::String("solid".to_string())), ("color".to_string(), semio_framework_value::ToValue::to_value(&DRAWING_ARTBOARD_FILL.to_vec()))])),
        (
            "stroke".to_string(),
            DslValue::object([
                ("color".to_string(), semio_framework_value::ToValue::to_value(&DRAWING_ARTBOARD_STROKE.to_vec())),
                ("width".to_string(), DslValue::float(1.0)),
                ("cap".to_string(), DslValue::String("round".to_string())),
                ("join".to_string(), DslValue::String("round".to_string())),
            ]),
        ),
        ("opacity".to_string(), DslValue::float(1.0)),
        ("blendMode".to_string(), DslValue::String("normal".to_string())),
        ("visible".to_string(), DslValue::Bool(true)),
        ("fillRule".to_string(), DslValue::String("evenodd".to_string())),
    ])]
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
