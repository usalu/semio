//! 🧩️ Bitmap viewer — `output` window: the PROBLEM's output surface, read-only. A viewer runs no
//! collapse: the solved bitmap is an inference an editor instance drives and caches, and rendering
//! one here would mean either running a full solve per frame or showing another surface's cache.
//! What this pane states instead is real and cheap — the declared output extent and every pinned
//! cell in its own palette colour, which is exactly the part of the answer the document itself
//! authors.

use crate::BitmapSnapshot;
use semio_plugin::scene_surface;
use semio_plugin::BuiltNode;
use semio_plugin::Canvas2dScene;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::SurfaceKind;
use semio_plugin::UiAssemblyResult;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;
use semio_ui_contract::SurfaceKind as ContractSurfaceKind;

//#region 🔖️Constants
pub const WFC_BITMAP_VIEW_WINDOW_OUTPUT: &str = "wfc-bitmap-output";
pub const BODY_KEY: &str = "wfc.bitmap.output";
const SURFACE_ID: &str = "wfc.bitmap.view.output";
const VIEW_ZOOM: f64 = 8.0;
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the viewer manifest by `crate::viewer::bitmap::create_bitmap_viewer`.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: WFC_BITMAP_VIEW_WINDOW_OUTPUT.into(),
        label: LocalizedLabel::native("Output", "Ausgabe"),
        body_key: BODY_KEY.into(),
        surface_kind: SurfaceKind::Canvas2d,
        icon_id: "grid-3x3".into(),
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
/// 👁️ Builds the read-only output surface and propagates assembly failures.
pub fn render(document: &BitmapSnapshot, locale: semio_ui_locale::Locale) -> UiAssemblyResult<BuiltNode> {
    let layers = crate::bitmap_layers_json("out", document.output.width, document.output.height, &document.input.palette, &[], &document.pinned);
    scene_surface(SURFACE_ID, ContractSurfaceKind::Canvas2d, &Canvas2dScene::base(0.0, 0.0, VIEW_ZOOM, layers), semio_plugin::surface_name(locale, "Output", "Ausgabe"), None)
}

struct PagedViewerOutput {
    document: BitmapSnapshot,
    pages: std::rc::Rc<semio_plugin::PreparedScenePages<Canvas2dScene>>,
}

thread_local! {
    static PAGED_VIEWER_OUTPUT: std::cell::RefCell<Option<PagedViewerOutput>> = const { std::cell::RefCell::new(None) };
}

/// 🚚️ Publishes the complete authored pin scene through the addressed resource lane.
pub fn render_with_resources(document: &BitmapSnapshot, locale: semio_ui_locale::Locale, requests: &semio_plugin::WindowResourceRequests<'_>) -> UiAssemblyResult<BuiltNode> {
    let cached = PAGED_VIEWER_OUTPUT.with(|slot| slot.borrow().as_ref().filter(|memo| memo.pages.window_id() == requests.window_id && memo.document == *document).map(|memo| memo.pages.clone()));
    let pages = match cached {
        Some(pages) => pages,
        None => {
            let layers = crate::bitmap_layers_json("out", document.output.width, document.output.height, &document.input.palette, &[], &document.pinned);
            let scene = Canvas2dScene::base(0.0, 0.0, VIEW_ZOOM, layers);
            let pages = std::rc::Rc::new(semio_plugin::prepare_scene_pages(SURFACE_ID, &scene, requests.window_id)?);
            let memo = (pages.payload_bytes() >= 512 * 1024).then(|| PagedViewerOutput { document: document.clone(), pages: pages.clone() });
            PAGED_VIEWER_OUTPUT.with(|slot| *slot.borrow_mut() = memo);
            pages
        }
    };
    semio_plugin::scene_surface_from_pages(SURFACE_ID, ContractSurfaceKind::Canvas2d, &pages, semio_plugin::surface_name(locale, "Output", "Ausgabe"), None, requests)
}

//#endregion 🔖️Render

//#region 🧪️Tests

//#endregion 🧪️Tests
