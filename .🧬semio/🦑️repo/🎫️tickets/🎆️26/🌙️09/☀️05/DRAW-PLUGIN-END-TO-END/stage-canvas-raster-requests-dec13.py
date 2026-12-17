from pathlib import Path
import difflib

root = Path(__file__).resolve().parents[7]
ticket = Path(__file__).parent
canvas = next(root.glob("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖌️canvas2d"))
changes = {}
def replace(path, before, after):
    text = changes.get(path, path.read_text())
    assert text.count(before) == 1, (path, before, text.count(before))
    changes[path] = text.replace(before, after, 1)

packet = canvas / "🪣️packet-image-and-blend/🦀️.rs"
node = canvas / "🖼️scene-nodes-and-image-upload/🦀️.rs"
module = canvas / "🦀️.rs"
replace(packet, "pub fn draw_checkerboard(", (ticket / "canvas-raster-requests-dec13.rs").read_text() + "\npub fn draw_checkerboard(")
replace(module, "    CANVAS2D_SELECTION_GLOW, CANVAS2D_SELECTION_RING,", "    CanvasRasterRequests, CanvasRasterRequestError, CANVAS2D_SELECTION_GLOW, CANVAS2D_SELECTION_RING,")
signature = "pub(super) fn render_canvas_scene_node(scene: &UiComponentSceneNode, layer: &CanvasLayer, image_source: Option<&str>, viewport: &Viewport, inner: Rect, order: &mut CanvasPaintOrder, ctx: &mut FrameworkWidgetContext<'_>) {"
wrappers = """pub(super) fn render_canvas_scene_node(scene: &UiComponentSceneNode, layer: &CanvasLayer, image_source: Option<&str>, viewport: &Viewport, inner: Rect, order: &mut CanvasPaintOrder, ctx: &mut FrameworkWidgetContext<'_>) {
    let _ = render_canvas_scene_node_impl(scene, layer, image_source, viewport, inner, order, ctx, None, false);
}

pub(super) fn render_canvas_scene_node_staged(scene: &UiComponentSceneNode, layer: &CanvasLayer, image_source: Option<&str>, viewport: &Viewport, inner: Rect, order: &mut CanvasPaintOrder, ctx: &mut FrameworkWidgetContext<'_>, requests: &mut CanvasRasterRequests, isolated_node: bool) -> Result<(), CanvasRasterRequestError> {
    render_canvas_scene_node_impl(scene, layer, image_source, viewport, inner, order, ctx, Some(requests), isolated_node)
}

fn render_canvas_scene_node_impl(scene: &UiComponentSceneNode, layer: &CanvasLayer, image_source: Option<&str>, viewport: &Viewport, inner: Rect, order: &mut CanvasPaintOrder, ctx: &mut FrameworkWidgetContext<'_>, mut requests: Option<&mut CanvasRasterRequests>, isolated_node: bool) -> Result<(), CanvasRasterRequestError> {"""
replace(node, signature, wrappers)
replace(node, "let opacity = layer.opacity.unwrap_or(1.0).clamp(0.0, 1.0);\n    let blend = layer.blend_mode.as_deref();", "let opacity = if isolated_node { 1.0 } else { layer.opacity.unwrap_or(1.0).clamp(0.0, 1.0) };\n    let blend = if isolated_node { None } else { layer.blend_mode.as_deref() };")
start = changes[node].index("fn render_canvas_scene_node_impl(")
end = changes[node].index("/// 🪣️ Pushes a scene node", start)
part = changes[node][start:end]
assert part.count("return;") == 3
part = part.replace("return;", "return Ok(());")
part = part.replace("""            return Ok(());
        }
    }
    let layer_order""", """            return if requests.is_some() { Err(CanvasRasterRequestError::Capacity) } else { Ok(()) };
        }
    }
    let layer_order""", 1)
assert part.count("if let Some(key) = queue_canvas_image_upload(&scene.host_id, &layer.id, src) {") == 1
part = part.replace("if let Some(key) = queue_canvas_image_upload(&scene.host_id, &layer.id, src) {", "if let Some(key) = match requests.as_deref_mut() { Some(requests) => Some(requests.collect(&scene.host_id, &layer.id, src)?), None => queue_canvas_image_upload(&scene.host_id, &layer.id, src) } {")
assert part.endswith("}\n\n")
part = part[:-3] + "    Ok(())\n}\n\n"
changes[node] = changes[node][:start] + part + changes[node][end:]
patch = []
for path, candidate in changes.items():
    name = str(path.relative_to(root))
    patch.extend(difflib.unified_diff(path.read_text().splitlines(True), candidate.splitlines(True), fromfile="a/"+name, tofile="b/"+name))
(ticket / "canvas-raster-requests-dec13.guarded.patch").write_text("".join(patch))
print("guarded", len(changes), "paths")
