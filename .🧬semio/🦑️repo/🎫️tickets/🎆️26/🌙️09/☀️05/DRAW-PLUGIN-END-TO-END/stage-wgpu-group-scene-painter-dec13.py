"""🧩 Stage the real Canvas layer loop as a private group-aware painter patch."""
from pathlib import Path
from difflib import unified_diff
import subprocess

ticket = Path(__file__).resolve().parent
source = Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖌️canvas2d/🔷️shape-fills-and-render/🦀️.rs')
base = source.read_text()
start = '    for (index, layer) in layers.iter().enumerate() {\n'
end = '    if !layers.iter().any(|layer| layer.role.as_deref() != Some("meta")) {\n'
assert base.count(start) == base.count(end) == 1
body = base.split(start, 1)[1].split(end, 1)[0]
assert body.endswith('    }\n')
body = body[:-6]
old = '            render_canvas_scene_node(scene, layer, image_source, &viewport, inner, &mut order, ctx);'
new = '            super::scene_nodes_and_image_upload::render_canvas_scene_node_staged(scene, layer, image_source, viewport, inner, &mut order, ctx, requests, isolated_node).map_err(CanvasCandidatePaintError::Raster)?;'
assert body.count(old) == 1
body = body.replace(old, new).replace('&viewport', 'viewport')
body = body.replace('sources.get(asset).map(std::borrow::Cow::as_ref)', 'sources.get(asset).map(String::as_str)')
body = body.replace('        let opacity = layer.opacity.unwrap_or(1.0).clamp(0.0, 1.0);\n        let blend = layer.blend_mode.as_deref();', '        let opacity = if isolated_node { 1.0 } else { layer.opacity.unwrap_or(1.0).clamp(0.0, 1.0) };\n        let blend = if isolated_node { None } else { layer.blend_mode.as_deref() };')
body = body.replace('render_canvas_shape_fill(ctx.draw, viewport, inner, shape_rect, layer, opacity, fallback_fill, theme.diagram_shape_outline, theme.canvas_clear, is_circle);', 'render_canvas_shape_fill_with_blend(ctx.draw, viewport, inner, shape_rect, layer, opacity, fallback_fill, theme.diagram_shape_outline, theme.canvas_clear, is_circle, blend);')
old = '                if let Some(key) = queue_canvas_image_upload(&scene.host_id, &layer.id, data_url) {'
new = '                { let key = requests.collect(&scene.host_id, &layer.id, data_url).map_err(CanvasCandidatePaintError::Raster)?;'
assert body.count(old) == 1
body = body.replace(old, new)
prefix = '''
/// ❌ A private Canvas candidate could not be completed.
pub enum CanvasCandidatePaintError {
    InvalidPlan,
    Allocation,
    Group(semio_ui_draw_contract::GroupError),
    Output(semio_ui_draw_contract::RetainedOutputError),
    Raster(CanvasRasterRequestError),
}

fn canvas_group_blend(mode: &str) -> Option<semio_ui_draw_contract::GroupBlendMode> {
    use semio_ui_draw_contract::GroupBlendMode as B;
    Some(match mode {
        "normal" => B::Normal, "multiply" => B::Multiply, "screen" => B::Screen,
        "overlay" => B::Overlay, "darken" => B::Darken, "lighten" => B::Lighten,
        "color-dodge" => B::ColorDodge, "color-burn" => B::ColorBurn,
        "hard-light" => B::HardLight, "soft-light" => B::SoftLight,
        "difference" => B::Difference, "exclusion" => B::Exclusion,
        "hue" => B::Hue, "saturation" => B::Saturation, "color" => B::Color,
        "luminosity" => B::Luminosity, _ => return None,
    })
}

/// 🎨 Paints into an already admitted private candidate; the caller owns every side effect.
pub fn paint_canvas_group_candidate(
    scene: &UiComponentSceneNode, inner: Rect, viewport: &Viewport,
    layers: &[CanvasLayer], sources: &std::collections::BTreeMap<String, String>,
    ops: &[semio_renderer_wgpu_scene_state::CanvasScopeOp], requests: &mut CanvasRasterRequests,
    item_limit: usize, byte_limit: usize,
    ctx: &mut FrameworkWidgetContext<'_>,
) -> Result<(), CanvasCandidatePaintError> {
    use semio_renderer_wgpu_scene_state::{CanvasScopeIdentity, CanvasScopeOp};
    let theme = ctx.theme;
    ctx.draw.begin_retained_layered_output(item_limit, byte_limit).map_err(CanvasCandidatePaintError::Output)?;
    let mut stack: Vec<(&CanvasScopeIdentity, semio_ui_draw_contract::GroupMark)> = Vec::new();
    stack.try_reserve_exact(semio_ui_draw_contract::GROUP_ALPHA_DEPTH).map_err(|_| CanvasCandidatePaintError::Allocation)?;
    let mut serial = 0u64;
    let mut order = CanvasPaintOrder::open(ctx.draw, inner);
    ctx.draw.push_solid([inner.x, inner.y, inner.w, inner.h], theme.canvas_clear);
    if layers.iter().any(|layer| layer.kind == "polyline") {
        draw_checkerboard(ctx.draw, viewport, inner, theme, 1024.0);
    }
    draw_canvas_infinite_grid(ctx.draw, viewport, inner, theme);
    order.vector();
    for op in ops {
        let (index, isolated_node) = match op {
            CanvasScopeOp::Begin(scope) => {
                if stack.len() == semio_ui_draw_contract::GROUP_ALPHA_DEPTH { return Err(CanvasCandidatePaintError::InvalidPlan); }
                serial = serial.checked_add(1).ok_or(CanvasCandidatePaintError::InvalidPlan)?;
                let blend = canvas_group_blend(&scope.blend_mode).ok_or(CanvasCandidatePaintError::InvalidPlan)?;
                let mark = ctx.draw.begin_group(inner, scope.opacity, blend, true, serial).map_err(CanvasCandidatePaintError::Group)?;
                stack.push((&scope.identity, mark));
                continue;
            }
            CanvasScopeOp::End(identity) => {
                if stack.last().is_none_or(|(open, _)| *open != identity) { return Err(CanvasCandidatePaintError::InvalidPlan); }
                let (_, mark) = stack.pop().ok_or(CanvasCandidatePaintError::InvalidPlan)?;
                ctx.draw.end_group(mark).map_err(CanvasCandidatePaintError::Group)?;
                continue;
            }
            CanvasScopeOp::Paint(index) => (*index, matches!(stack.last(), Some((CanvasScopeIdentity::Layer(open), _)) if open == index)),
        };
        let layer = layers.get(index).ok_or(CanvasCandidatePaintError::InvalidPlan)?;
'''
suffix = '''    }
    if !stack.is_empty() { return Err(CanvasCandidatePaintError::InvalidPlan); }
    if !layers.iter().any(|layer| layer.role.as_deref() != Some("meta")) {
        order.quad(ctx.draw);
        draw_text(ctx, CANVAS_2D_EMPTY_LABEL, inner.x + inner.w * 0.5 - 36.0, inner.y + inner.h * 0.5, theme.font_size_small, theme.text_muted);
    }
    semio_renderer_wgpu_canvas2d_host::paint(scene, inner, (f64::from(viewport.x), f64::from(viewport.y), f64::from(viewport.zoom)), ctx.theme, ctx.draw);
    order.close(ctx.draw);
    ctx.draw.finish_retained_output().map_err(CanvasCandidatePaintError::Output)?;
    Ok(())
}
'''
shape = '    let blend = layer.blend_mode.as_deref();\n    match &layer.fill {'
assert base.count(shape) == 1
candidate = base.replace(shape, '''    render_canvas_shape_fill_with_blend(draw, viewport, inner, shape_rect, layer, opacity, fallback_fill, fallback_stroke, backdrop, is_circle, layer.blend_mode.as_deref());
}

fn render_canvas_shape_fill_with_blend(draw: &mut semio_ui_draw_contract::DrawList, viewport: &Viewport, inner: Rect, shape_rect: Rect, layer: &CanvasLayer, opacity: f32, fallback_fill: Rgba, fallback_stroke: Rgba, backdrop: Rgba, is_circle: bool, blend: Option<&str>) {
    match &layer.fill {''') + prefix + body + suffix
patch = ''.join(unified_diff(base.splitlines(keepends=True), candidate.splitlines(keepends=True), fromfile=str(source), tofile=str(source)))
state = Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🗃️scene-state/🦀️.rs')
state_base = state.read_text()
needle = '    CanvasGradientStopJson, CanvasImageFieldJson, CanvasLayer, CanvasStrokeJson, CanvasTextFieldJson,\n'
assert state_base.count(needle) == 1
state_candidate = state_base.replace(needle, needle + '    CanvasGroup, CanvasScope, CanvasScopeError, CanvasScopeIdentity, CanvasScopeOp, canvas_scope_plan,\n')
patch += ''.join(unified_diff(state_base.splitlines(keepends=True), state_candidate.splitlines(keepends=True), fromfile=str(state), tofile=str(state)))
module = Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖌️canvas2d/🦀️.rs')
module_base = module.read_text()
needle = '    render_canvas_shape_fill,\n'
assert module_base.count(needle) == 1
module_candidate = module_base.replace(needle, '    render_canvas_shape_fill, paint_canvas_group_candidate, CanvasCandidatePaintError,\n')
patch += ''.join(unified_diff(module_base.splitlines(keepends=True), module_candidate.splitlines(keepends=True), fromfile=str(module), tofile=str(module)))
(ticket / 'wgpu-group-scene-painter-dec13.patch').write_text(patch)
output = ticket / '🗑️generated' / 'wgpu-group-scene-painter-check.rs'
output.write_text(candidate)
try:
    subprocess.run(['repo', 'tools', 'exec', '--light', 'rustc', '--', '--edition=2024', '-Zunpretty=ast-tree', str(output)], check=True, stdout=subprocess.DEVNULL)
finally:
    output.unlink(missing_ok=True)
print('Canvas candidate patch: exact source loop and Rust syntax verified')
