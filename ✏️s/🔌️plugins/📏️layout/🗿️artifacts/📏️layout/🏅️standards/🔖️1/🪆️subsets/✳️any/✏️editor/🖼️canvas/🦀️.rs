//! 🖼️ Layout play app — shared canvas-scene chrome. Config-typed helpers with more than one taxonomy
//! consumer (both windows' `render()` call `canvas_layers`; `active_page` is also reached by the pointer
//! commands' hit-testing) live here rather than in the artifact engine, per the rule: a helper that takes
//! an exact window-state type (`LayoutWindowConfig`) as a parameter stays at this shared renderer no matter how many
//! consumers it has, because artifacts must never depend on apps.

use crate::modes::edit::windows::blueprint::config::LayoutWindowConfig;
use crate::modes::edit::windows::blueprint::{select, transform};
use crate::modes::edit::windows::blueprint::transient::LayoutWindowTransient;
use crate::LayoutInteractionSnapshot;
use semio_s_artifact_layout_layout_engine::scene::layout_engine_and_views::build_interactive_display_list;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::Page;
use serde_json::{json, Value};
use semio_s_artifact_layout_layout_engine::scene::canvas_layers::{rect_segments, host_layer, drop_preview_fill, display_list_to_host_layers, LAYOUT_DROP_PREVIEW_WIDTH, LAYOUT_DROP_PREVIEW_HEIGHT};

//#region 🔖️ActivePage
/// 👁️ The page shown/edited on the Blueprint surface — the config's `active_page_id`, falling back to
/// the document's first page when that id no longer resolves.
pub fn active_page<'a>(doc: &'a LayoutSnapshot, config: &LayoutWindowConfig) -> Option<&'a Page> {
    doc.pages.iter().find(|page| page.id == config.active_page_id).or_else(|| doc.pages.first())
}
//#endregion 🔖️ActivePage

//#region 🔖️CanvasScene
/// 🧭️ The `meta:gumball` layer of the Transform utility: pivot = the centroid of the selected frame centres on the
/// active page — the very pivot the transform tool records for a turn or scaling, so the overlay's screen math and the
/// leaf agree. The page IS the layer space (no `modelToLayer`), and `liveDispatch` asks both hosts to stream the gesture
/// (`phase` stream/commit/abort): the Blueprint window previews the open transaction from its transient
/// (`📐️Canvas2dHost/🧬️schema/🔣️gumball-meta`).
fn gumball_layers(doc: &LayoutSnapshot, config: &LayoutWindowConfig, interaction: &LayoutInteractionSnapshot, blueprint: bool, preview:Option<&semio_s_artifact_layout_layout_model::FrameBoundsPreview>) -> Vec<Value> {
    if !blueprint {
        return Vec::new();
    }
    let utility = if config.active_utility.is_empty() { select::UTILITY_ID } else { config.active_utility.as_str() };
    let mut layers = vec![json!({ "id": "meta:utility", "role": "meta", "utility": utility })];
    if utility != transform::UTILITY_ID {
        return layers;
    }
    let options = transform::options();
    let Some(page) = active_page(doc, config) else { return layers };
    let selected:std::collections::HashSet<_>=interaction.ids.iter().map(String::as_str).collect();
    let page_index=preview.and_then(|_|doc.pages.iter().position(|candidate|std::ptr::eq(candidate,page)));
    let (x,y,count)=page.frames.iter().enumerate().filter(|(_,frame)|selected.contains(frame.id())).fold(
        (0.0,0.0,0usize),|(x,y,count),(index,frame)|{
            let bounds=preview.zip(page_index).and_then(|(preview,page)|preview.bounds(doc,page,index)).unwrap_or_else(||frame.bounds());
            let (cx,cy)=semio_s_artifact_layout_layout_diff::layout_frame_centre(bounds);
            (x+cx,y+cy,count+1)
        }
    );
    if count==0 { return layers; }
    let pivot=[x/count as f64,y/count as f64];
    layers.push(json!({
        "id": "meta:gumball",
        "role": "meta",
        "gumball": {
            "active": true,
            "liveDispatch": true,
            "gestureActions": { "translate": "streamTranslateSelection", "rotate": "streamRotateSelection", "scale": "streamScaleSelection", "abort": "abortTransform" },
            "pivotLayer": pivot,
            "selectionIds": interaction.ids,
            "config": { "moveAxes": options.move_axes, "rotate": options.rotate, "scaleAxes": options.scale_axes, "scaleUniform": options.scale_uniform }
        }
    }));
    layers
}

/// 🖼️ Builds the host canvas-2d layer JSON for the given surface (`blueprint` or `preview`) — the
/// single shared render path both `🎭️modes/✏️edit/🪟️windows/📐️blueprint` and `…/👁️preview` call.
pub fn canvas_layers(doc: &LayoutSnapshot, config: &LayoutWindowConfig, transient: &LayoutWindowTransient, interaction: &LayoutInteractionSnapshot, blueprint: bool) -> String {
    let page = match active_page(doc, config) {
        Some(page) => page,
        None => return "[]".into(),
    };
    let camera = &config.camera;
    let preview=if blueprint {
        transient.transform_tool.as_deref().and_then(|tool|transform::layout_transform_tool_preview(doc,tool))
    } else { None };
    let list = build_interactive_display_list(doc, page, &page.id, &interaction.ids, interaction.hovered_id(), blueprint, camera.x, camera.y, camera.zoom,preview.as_ref());
    let mut layers = display_list_to_host_layers(&list, blueprint, &transient.drop_preview);
    layers.extend(gumball_layers(doc, config, interaction, blueprint,preview.as_ref()));
    serde_json::to_string(&layers).unwrap_or_else(|_| "[]".into())
}
//#endregion 🔖️CanvasScene


/// 🧵️ Supplies the addressed Editor canvas state and its authoring overlays.
pub fn prepare_render_work(
    work: &mut semio_s_artifact_layout_layout_engine::render_work::LayoutRenderWork,
    doc: &LayoutSnapshot,
    config: &LayoutWindowConfig,
    transient: &LayoutWindowTransient,
    interaction: &LayoutInteractionSnapshot,
    blueprint: bool,
) -> Result<(), String> {
    use semio_s_artifact_layout_layout_engine::render_work::CanvasRenderInput;
    let camera = [config.camera.x, config.camera.y, config.camera.zoom];
    if !blueprint {
        return work.prepare(doc, CanvasRenderInput::preview(&config.active_page_id, camera));
    }
    let preview = transient.transform_tool.as_deref().and_then(|tool| transform::layout_transform_tool_preview(doc, tool));
    let mut overlay = Vec::new();
    let drop = &transient.drop_preview;
    if !drop.kind.is_empty() && drop.kind != "page" {
        overlay.push(host_layer("layout.drop-preview", &rect_segments(drop.x, drop.y, LAYOUT_DROP_PREVIEW_WIDTH, LAYOUT_DROP_PREVIEW_HEIGHT), Some(drop_preview_fill(&drop.kind)), Some(([0.1, 0.45, 0.95, 0.85], 2.0, None))));
    }
    overlay.extend(gumball_layers(doc, config, interaction, true, preview.as_ref()));
    let overlay = serde_json::to_string(&overlay).map_err(|error| error.to_string())?;
    work.prepare(doc, CanvasRenderInput {
        page_id: &config.active_page_id, camera, selected_ids: &interaction.ids,
        hovered_id: interaction.hovered_id(), blueprint, preview, overlay,
    })
}
