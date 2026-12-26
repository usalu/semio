//! 🔷️ Shape fills and render: the shape fill and outline pushes, the gradient fills, the packet item render, the framing and `render_canvas_2d`. See [`super`].

use super::*;
use semio_framework_value::SharedUtf8;
use serde::de::{Error as _, SeqAccess, Visitor};
use std::{borrow::Cow, collections::BTreeMap, ops::Range};

/// 🔑️ Lends the exact texture key for an asset in a prepared Canvas2d raster roster.
pub type CanvasRasterKeys<'a> = dyn Fn(&str) -> Option<&'a str> + 'a;

#[derive(serde::Deserialize)]
struct RasterSource<'a>(#[serde(borrow)] Cow<'a, str>, #[serde(borrow)] Cow<'a, str>);

struct CanvasRasterAsset<'a> {
    uri: Cow<'a, str>,
    texture: Option<Option<String>>,
}

impl CanvasRasterAsset<'_> {
    fn texture_key(&mut self, owner: &SharedUtf8, offer: impl FnOnce(&str) -> Option<String>) -> Option<&str> {
        let uri = &self.uri;
        self.texture.get_or_insert_with(|| {
            CanvasRasterSource::from_lane(owner, uri).uri().filter(|uri| uri.starts_with("data:")).and_then(offer)
        }).as_deref()
    }
}

pub(super) enum CanvasRasterSource<'a> {
    Shared { owner: &'a SharedUtf8, range: Range<usize> },
    Inline(&'a str),
}

impl<'a> CanvasRasterSource<'a> {
    fn from_lane(owner: &'a SharedUtf8, uri: &'a Cow<'_, str>) -> Self {
        let Cow::Borrowed(value) = uri else { return Self::Inline(uri.as_ref()) };
        let base = owner.as_ptr() as usize;
        if let Some(range) = (value.as_ptr() as usize).checked_sub(base).and_then(|start| {
            let end = start.checked_add(value.len())?;
            owner.as_str().get(start..end)?;
            Some(start..end)
        }) {
            return Self::Shared { owner, range };
        }
        Self::Inline(uri.as_ref())
    }

    pub(super) fn uri(&self) -> Option<&'a str> {
        match self {
            Self::Shared { owner, range } => (*owner).as_str().get(range.clone()),
            Self::Inline(uri) => Some(*uri),
        }
    }
}

struct RasterSourcesVisitor;

impl<'de> Visitor<'de> for RasterSourcesVisitor {
    type Value = BTreeMap<Cow<'de, str>, CanvasRasterAsset<'de>>;

    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("a list of unique Canvas2d raster asset and source pairs")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut rows: A) -> Result<Self::Value, A::Error> {
        let mut sources = BTreeMap::new();
        while let Some(RasterSource(asset, source)) = rows.next_element()? {
            if sources.insert(asset, CanvasRasterAsset { uri: source, texture: None }).is_some() {
                return Err(A::Error::custom("duplicate Canvas2d raster asset"));
            }
        }
        Ok(sources)
    }
}

fn canvas_raster_sources(lane: &str) -> Option<BTreeMap<Cow<'_, str>, CanvasRasterAsset<'_>>> {
    let mut decoder = serde_json::Deserializer::from_str(lane);
    let sources = serde::Deserializer::deserialize_seq(&mut decoder, RasterSourcesVisitor).ok()?;
    decoder.end().ok()?;
    Some(sources)
}

//#region Canvas2d
fn push_shape_fill(draw: &mut semio_ui_draw_contract::DrawList, rect: Rect, color: Rgba, is_circle: bool) {
    if is_circle {
        let cx = rect.x + rect.w * 0.5;
        let cy = rect.y + rect.h * 0.5;
        let radius = rect.w.min(rect.h) * 0.5;
        draw.push_triangle_fan(&canvas_circle_points(cx, cy, radius.max(0.5), CANVAS_CIRCLE_SEGMENTS), color);
    } else {
        draw.push_rounded([rect.x, rect.y, rect.w, rect.h], color, 4.0);
    }
}

fn push_circle_outline(draw: &mut semio_ui_draw_contract::DrawList, cx: f32, cy: f32, radius: f32, color: Rgba, width: f32) {
    let points = canvas_circle_points(cx, cy, radius.max(0.5), CANVAS_CIRCLE_SEGMENTS);
    for i in 0..points.len() {
        let a = points[i];
        let b = points[(i + 1) % points.len()];
        draw.push_line(a[0], a[1], b[0], b[1], color, width);
    }
}

fn push_shape_outline(draw: &mut semio_ui_draw_contract::DrawList, rect: Rect, color: Rgba, width: f32, is_circle: bool, dash: Option<&[f64]>) {
    if is_circle {
        let cx = rect.x + rect.w * 0.5;
        let cy = rect.y + rect.h * 0.5;
        let radius = rect.w.min(rect.h) * 0.5;
        push_circle_outline(draw, cx, cy, radius, color, width);
        return;
    }
    if dash.is_some_and(|d| !d.is_empty()) {
        draw_dashed_line(draw, rect.x, rect.y, rect.x + rect.w, rect.y, color, width);
        draw_dashed_line(draw, rect.x + rect.w, rect.y, rect.x + rect.w, rect.y + rect.h, color, width);
        draw_dashed_line(draw, rect.x + rect.w, rect.y + rect.h, rect.x, rect.y + rect.h, color, width);
        draw_dashed_line(draw, rect.x, rect.y + rect.h, rect.x, rect.y, color, width);
    } else {
        draw_ink_rect_outline(draw, rect.x, rect.y, rect.w, rect.h, color, width);
    }
}

pub fn push_linear_gradient_fill(draw: &mut semio_ui_draw_contract::DrawList, viewport: &Viewport, inner: Rect, clip: Rect, origin_x: f64, origin_y: f64, fill: &CanvasFillJson, opacity: f32, blend: Option<&str>, backdrop: Rgba) {
    let (sx1, sy1) = viewport.world_to_screen((origin_x + fill.x1) as f32, (origin_y + fill.y1) as f32, inner);
    let (sx2, sy2) = viewport.world_to_screen((origin_x + fill.x2) as f32, (origin_y + fill.y2) as f32, inner);
    let dx = sx2 - sx1;
    let dy = sy2 - sy1;
    let len = (dx * dx + dy * dy).sqrt();
    draw.push_scissor(clip);
    if len < 0.5 {
        let color = canvas_apply_blend_mode(blend, backdrop, canvas_gradient_color_at(&fill.stops, 1.0, opacity));
        draw.push_rounded([clip.x, clip.y, clip.w, clip.h], color, 0.0);
        draw.pop_scissor();
        return;
    }
    let ux = dx / len;
    let uy = dy / len;
    let px = -uy;
    let py = ux;
    let overhang = (clip.w + clip.h).max(32.0);
    for i in 0..CANVAS_GRADIENT_BANDS {
        let t0 = i as f32 / CANVAS_GRADIENT_BANDS as f32;
        let t1 = (i + 1) as f32 / CANVAS_GRADIENT_BANDS as f32;
        let color = canvas_apply_blend_mode(blend, backdrop, canvas_gradient_color_at(&fill.stops, (t0 + t1) * 0.5, opacity));
        let a0 = if i == 0 { -overhang } else { t0 * len };
        let a1 = if i == CANVAS_GRADIENT_BANDS - 1 { len + overhang } else { t1 * len };
        let bx = sx1 + ux * a0;
        let by = sy1 + uy * a0;
        let ex = sx1 + ux * a1;
        let ey = sy1 + uy * a1;
        let points = [[bx + px * overhang, by + py * overhang], [ex + px * overhang, ey + py * overhang], [ex - px * overhang, ey - py * overhang], [bx - px * overhang, by - py * overhang]];
        draw.push_triangle_fan(&points, color);
    }
    draw.pop_scissor();
}

pub fn push_radial_gradient_fill(draw: &mut semio_ui_draw_contract::DrawList, viewport: &Viewport, inner: Rect, clip: Rect, origin_x: f64, origin_y: f64, fill: &CanvasFillJson, opacity: f32, blend: Option<&str>, backdrop: Rgba) {
    let (scx, scy) = viewport.world_to_screen((origin_x + fill.cx) as f32, (origin_y + fill.cy) as f32, inner);
    let sr = (fill.r as f32 * viewport.zoom).max(0.5);
    draw.push_scissor(clip);
    let outer_radius = sr.max(clip.w.max(clip.h));
    for i in (0..CANVAS_GRADIENT_BANDS).rev() {
        let t = (i + 1) as f32 / CANVAS_GRADIENT_BANDS as f32;
        let radius = if i == CANVAS_GRADIENT_BANDS - 1 { outer_radius } else { sr * t };
        let color = canvas_apply_blend_mode(blend, backdrop, canvas_gradient_color_at(&fill.stops, t, opacity));
        draw.push_triangle_fan(&canvas_circle_points(scx, scy, radius.max(0.5), CANVAS_CIRCLE_SEGMENTS), color);
    }
    draw.pop_scissor();
}

#[allow(clippy::too_many_arguments, reason = "one arg per resolved paint/geometry input; grouping into a struct is a T2 restructure, out of scope")]
pub fn render_canvas_shape_fill(draw: &mut semio_ui_draw_contract::DrawList, viewport: &Viewport, inner: Rect, shape_rect: Rect, layer: &CanvasLayer, opacity: f32, fallback_fill: Rgba, fallback_stroke: Rgba, backdrop: Rgba, is_circle: bool) {
    let blend: Option<&str> = None;
    match &layer.fill {
        Some(fill) if fill.kind.as_deref() == Some("linearGradient") && !fill.stops.is_empty() => {
            push_linear_gradient_fill(draw, viewport, inner, shape_rect, layer.x, layer.y, fill, opacity, blend, backdrop);
        }
        Some(fill) if fill.kind.as_deref() == Some("radialGradient") && !fill.stops.is_empty() => {
            push_radial_gradient_fill(draw, viewport, inner, shape_rect, layer.x, layer.y, fill, opacity, blend, backdrop);
        }
        Some(fill) if fill.color.is_some() => {
            let solid = canvas_apply_blend_mode(blend, backdrop, canvas_color_channels(fill.color.as_deref().unwrap_or(&[]), opacity));
            push_shape_fill(draw, shape_rect, solid, is_circle);
        }
        _ => {
            let solid = canvas_apply_blend_mode(blend, backdrop, fallback_fill);
            push_shape_fill(draw, shape_rect, solid, is_circle);
        }
    }
    if let Some(stroke) = &layer.stroke {
        let color = stroke.color.as_deref().map(|c| canvas_apply_blend_mode(blend, backdrop, canvas_color_channels(c, opacity))).unwrap_or_else(|| fallback_stroke.with_alpha(fallback_stroke.a * opacity));
        let width = (stroke.width.unwrap_or(1.0) as f32).max(1.0);
        push_shape_outline(draw, shape_rect, color, width, is_circle, stroke.dash.as_deref());
    }
}

fn render_canvas2d_packet_item(item: &Canvas2dPacketItem<'_>, viewport: &Viewport, inner: Rect, ctx: &mut FrameworkWidgetContext<'_>) {
    let theme = ctx.theme;
    let color = if item.id.starts_with("residual-field-") {
        theme.diagram_field_residual
    } else if item.id.starts_with("reaction-field-") || item.id.starts_with("load-") {
        theme.diagram_field_reaction
    } else if item.id.starts_with("displacement-field-") || item.id.starts_with("mode-field-") {
        theme.diagram_field_displacement
    } else {
        theme.diagram_accent
    };
    if item.kind == "line" {
        let (x0, y0) = viewport.world_to_screen(item.x0 as f32, item.y0 as f32, inner);
        let (x1, y1) = viewport.world_to_screen(item.x1 as f32, item.y1 as f32, inner);
        ctx.draw.push_line(x0, y0, x1, y1, color, (2.0 * viewport.zoom).max(1.0));
    } else if item.kind == "circle" {
        let (x, y) = viewport.world_to_screen(item.x as f32, item.y as f32, inner);
        let width = (item.width as f32 * viewport.zoom).max(4.0);
        let height = (item.height as f32 * viewport.zoom).max(4.0);
        ctx.draw.push_solid([x, y, width, height], color);
    } else if item.kind == "text" {
        let Some(text) = item.text.as_ref() else { return };
        let (x, y) = viewport.world_to_screen(item.x as f32, item.y as f32, inner);
        draw_text(ctx, text.content, x, y + text.size as f32, (text.size as f32).max(8.0), theme.text);
    }
}

/// 📷️ Resolves one framing revision after layout and publishes its resulting local camera.
pub fn apply_canvas_framing(scene: &UiComponentSceneNode, bounds: Rect) -> bool {
    let Some(request) = scene.canvas_2d.as_ref().and_then(|canvas| canvas.framing.as_ref()) else { return false };
    if scene_state(&scene.host_id).canvas_framing_revision == Some(request.revision) {
        return false;
    }
    let Some(camera) = request.fit(bounds.w as f64, bounds.h as f64) else { return false };
    publish_canvas_framing(scene, request.revision, camera)
}

fn publish_canvas_framing(scene: &UiComponentSceneNode, revision: u32, camera: ui_scene::Canvas2dFrameCamera) -> bool {
    let viewport = Viewport { x: camera.x as f32, y: camera.y as f32, zoom: camera.zoom as f32 };
    if ![viewport.x, viewport.y, viewport.zoom].iter().all(|value| value.is_finite()) {
        return false;
    }
    mutate_scene_state(&scene.host_id, |state| {
        state.viewport = viewport;
        state.canvas_framing_revision = Some(revision);
        state.camera_dispatch_controller_id = Some(scene.controller_id.clone());
    });
    schedule_scene_camera_dispatch(&scene.host_id, &scene.surface_id);
    true
}


/// 🖼️ Measures opt-in text once for a new frame, using the same atlas and zoom-dependent glyph quads as painting.
fn apply_canvas_framing_with_text(scene: &UiComponentSceneNode, bounds: Rect, ctx: &mut FrameworkWidgetContext<'_>) -> bool {
    let Some(canvas) = scene.canvas_2d.as_ref() else { return false };
    let Some(request) = canvas.framing.as_ref() else { return false };
    if scene_state(&scene.host_id).canvas_framing_revision == Some(request.revision) { return false; }
    if canvas.snapshot.is_some() { return apply_canvas_framing(scene,bounds); }
    let layers = semio_renderer_wgpu_scene_state::canvas_layers::<CanvasLayer>(canvas);
    if !layers.iter().any(|layer| layer.role.as_deref() == Some("meta") && layer.text_framing) { return apply_canvas_framing(scene,bounds); }
    let camera = super::text_fit::fit_measured_text(request, bounds.w as f64, bounds.h as f64, |zoom| {
        super::text_fit::measured_text_bounds(&layers, zoom, |layer,line,origin,size,matrix| {
            semio_ui_wgpu_widget_kit::text_face_affine_bounds_on(ctx.atlas,layer.text.as_ref()?.font_family,line,origin,size,matrix)
        })
    });
    camera.is_some_and(|camera| publish_canvas_framing(scene,request.revision,camera))
}

/// 🔤️ Hands the published edit to the canvas text field, which owns keyboard and pointer while it is open.
fn sync_text_overlay(controller_id: &str, surface_id: &str, layers: &[CanvasLayer], viewport: &Viewport, inner: Rect, ctx: &mut FrameworkWidgetContext<'_>) {
    let published = layers.iter().filter(|layer| layer.role.as_deref() == Some("meta")).find_map(|layer| layer.text_edit.as_ref());
    let camera = [f64::from(viewport.x), f64::from(viewport.y), f64::from(viewport.zoom)];
    semio_renderer_wgpu_scene_state::canvas_text_sync(controller_id, surface_id, published, camera, [inner.x, inner.y, inner.w, inner.h].map(f64::from), ctx.input);
}

/// 🗒️ `role === "meta"` (activeUtility bookkeeping) and `visible === false` records are
/// non-visual — skip rendering entirely, matches `layers.filter(role !== "meta")` in
/// `canvas-2d-host.tsx`'s `JsonLayersCanvasSession.renderFrame`.
/// 🖼️ Generic bounds-rect (or `kind === "circle"`) draw record — resolves solid/gradient
/// fill, blend-mode approximation, and stroke, matching `drawSceneNode`'s bounds-layer path.
/// 🖊️ Overlay annotation: a two-pass selection highlight (soft outer glow + crisp amber ring)
/// drawn on top of the shape, matches `drawBoundsLayer`'s `isSelected` glow+ring pair in
/// `canvas-2d-host.tsx` (glow at +4px/width 5, ring at +0px/width 2.5, both amber).
/// 🫙️ `layers.length === 0 → ctx.fillText("Empty canvas", -36, 0)` in
/// `🧱️elements/📐️Canvas2dHost/🟦️.tsx`'s `renderFrame` — React counts the same `role !== "meta"`
/// records this loop iterates, so the emptiness verdict matches without a second parse.
pub fn render_canvas_2d(scene: &UiComponentSceneNode, bounds: Rect, ctx: &mut FrameworkWidgetContext<'_>, prepared_rasters: Option<&CanvasRasterKeys<'_>>) {
    let theme = ctx.theme;
    let Some(canvas) = &scene.canvas_2d else {
        return render_placeholder(bounds, ctx);
    };
    let inner = bounds;
    ctx.draw.begin_srgb_paint();
    let mut order = CanvasPaintOrder::open(ctx.draw, inner);
    ctx.draw.push_solid([inner.x, inner.y, inner.w, inner.h], theme.canvas_clear);
    let mut viewport = Viewport { x: canvas.camera_x as f32, y: canvas.camera_y as f32, zoom: canvas.zoom as f32 };
    apply_canvas_framing_with_text(scene, inner, ctx);
    let local = scene_state(&scene.host_id);
    if local.viewport.zoom > 0.0 && scene.component_kind == SurfaceKind::Canvas2d {
        viewport = local.viewport;
    }
    if let Some(snapshot) = canvas.snapshot {
        draw_canvas_infinite_grid(ctx.draw, &viewport, inner, theme);
        order.vector();
        for page_index in 0..snapshot.page_count {
            let _ = semio_ui_declaration::ui::canvas2d_snapshot_with_page(snapshot, page_index, |page| {
                for item in serde_json::Deserializer::from_slice(page.bytes()).into_iter::<Canvas2dPacketItem<'_>>().flatten() {
                    if item.kind == "line" {
                        render_canvas2d_packet_item(&item, &viewport, inner, ctx);
                        order.vector();
                    } else {
                        order.quad(ctx.draw);
                        render_canvas2d_packet_item(&item, &viewport, inner, ctx);
                    }
                }
            });
        }
        semio_renderer_wgpu_canvas2d_host::paint(scene, inner, (f64::from(viewport.x), f64::from(viewport.y), f64::from(viewport.zoom)), ctx.theme, ctx.draw);
        order.close(ctx.draw);
        ctx.draw.end_srgb_paint();
        ctx.input.register_hit(HitTarget { rect: inner, event: None, control_id: Some(scene.host_id.clone()), kind: HitKind::Generic, drag_axis: Some(DragAxis::Both), drag_data: None });
        return;
    }
    let mut layers = semio_renderer_wgpu_scene_state::canvas_layers::<CanvasLayer>(canvas);
    if CANVAS_SYSTEM_COLORS.with(std::cell::Cell::get) {
        paint_chrome_in_system_colors(std::rc::Rc::make_mut(&mut layers).as_mut_slice(), theme);
    }
    sync_text_overlay(&scene.controller_id, &scene.surface_id, &layers, &viewport, inner, ctx);
    let raster_lane = canvas.raster_sources_json.as_ref();
    let has_raster_assets = layers.iter().any(|layer| {
        canvas_layer_should_render(layer) && (layer.image.as_ref().and_then(|image| image.asset_id.as_ref()).is_some() || [layer.fill.as_ref(), layer.stroke.as_ref().and_then(|stroke| stroke.paint.as_ref())].into_iter().flatten().any(|paint| paint.asset.is_some()))
    });
    let mut sources = raster_lane.filter(|_| prepared_rasters.is_none() && has_raster_assets).and_then(|lane| canvas_raster_sources(lane.as_str()));
    if layers.iter().any(|layer| layer.kind == "polyline") {
        draw_checkerboard(ctx.draw, &viewport, inner, ctx.theme, 1024.0);
    }
    draw_canvas_infinite_grid(ctx.draw, &viewport, inner, theme);
    order.vector();
    let camera = crate::canvas2d_paint::Affine::camera(f64::from(viewport.x), f64::from(viewport.y), f64::from(viewport.zoom), f64::from(inner.x), f64::from(inner.y), f64::from(inner.w), f64::from(inner.h));
    let plan = super::scopes::plan_canvas_scopes(&layers, &camera, f64::from(viewport.zoom), inner, super::scopes::canvas_paint_seed(theme));
    let mut masks = canvas_mask_coverage(&layers, &camera, (0.0, f64::from(ctx.draw.screen_height().max(inner.y + inner.h) * 2.0)));
    masks.retain(|id, _| plan.hard_masks.contains(id));
    let settling = super::scopes::canvas_zoom_settling(&scene.host_id, viewport.zoom, ctx.draw.clock_seconds());
    let mut scopes: Vec<(semio_ui_draw_contract::ScopeMark, CanvasPaintOrder)> = Vec::new();
    let mut refused = 0_usize;
    for step in &plan.steps {
        let (index, opacity) = match *step {
            super::scopes::CanvasScopeStep::Begin { .. } if refused > 0 => {
                refused += 1;
                continue;
            }
            super::scopes::CanvasScopeStep::End if refused > 0 => {
                refused -= 1;
                continue;
            }
            super::scopes::CanvasScopeStep::Begin { opacity, blend, effect, bounds, region, revision } => {
                if effect.is_some() && settling {
                    ctx.draw.note_motion_pending();
                }
                let mark = ctx.draw.begin_scope(bounds, opacity, semio_ui_draw_contract::CompositeScope { region: [region.x, region.y, region.w, region.h], blend, effect, revision, settling });
                if !mark.opened() && blend.masks() {
                    refused = 1;
                    continue;
                }
                let window = CanvasPaintOrder::open(ctx.draw, region);
                scopes.push((mark, window));
                continue;
            }
            super::scopes::CanvasScopeStep::End => {
                if let Some((mark, window)) = scopes.pop() {
                    window.close(ctx.draw);
                    ctx.draw.end_scope(mark);
                    scopes.last_mut().map_or(&mut order, |scope| &mut scope.1).reopened();
                }
                continue;
            }
            super::scopes::CanvasScopeStep::Layer { .. } if refused > 0 => continue,
            super::scopes::CanvasScopeStep::Layer { index, opacity } => (index, opacity),
        };
        let layer = &layers[index];
        let order = scopes.last_mut().map_or(&mut order, |scope| &mut scope.1);
        let window = order.inner;
        if canvas_layer_is_scene_node(layer) {
            let sources = &mut sources;
            let mut tile = |paint: Option<&CanvasFillJson>, slot: &str| -> Option<String> {
                let asset = paint.filter(|paint| paint.kind.as_deref() == Some("pattern"))?.asset.as_deref()?;
                let offer = |uri: &str| queue_canvas_image_upload(&scene.host_id, &format!("{}#{slot}", layer.id), uri);
                match prepared_rasters {
                    Some(keys) => keys(asset).map(str::to_owned),
                    None => sources.as_mut()?.get_mut(asset)?.texture_key(raster_lane?, offer).map(str::to_owned),
                }
            };
            let tiles = [tile(layer.fill.as_ref(), "fill"), tile(layer.stroke.as_ref().and_then(|stroke| stroke.paint.as_ref()), "stroke")];
            render_canvas_scene_node(layer, &masks, move || {
                let image = layer.image.as_ref()?;
                let offer = |uri: &str| queue_canvas_image_upload(&scene.host_id, &layer.id, uri);
                if let Some(asset) = image.asset_id.as_deref() {
                    return match prepared_rasters {
                        Some(keys) => keys(asset).map(Cow::Borrowed),
                        None => sources.as_mut()?.get_mut(asset)?.texture_key(raster_lane?, offer).map(Cow::Borrowed),
                    };
                }
                if prepared_rasters.is_some() { return None; }
                image.src.as_deref().filter(|uri| uri.starts_with("data:")).and_then(offer).map(Cow::Owned)
            }, tiles, opacity, &viewport, inner, window, order, ctx);
            continue;
        }
        if layer.kind == "image" && layer.data_url.is_some() {
            if prepared_rasters.is_some() { continue; }
            if let Some(data_url) = layer.data_url.as_deref().filter(|src| src.starts_with("data:")) {
                if let Some(key) = queue_canvas_image_upload(&scene.host_id, &layer.id, data_url) {
                    let (sx, sy) = viewport.world_to_screen(layer.x as f32, layer.y as f32, inner);
                    let w = layer.width as f32 * viewport.zoom;
                    let h = layer.height as f32 * viewport.zoom;
                    ctx.draw.push_raster_quad(&key, [sx, sy, w.max(1.0), h.max(1.0)], [0.0, 0.0, 1.0, 1.0], opacity);
                }
            }
            continue;
        }
        if let Some(points) = layer.points.as_ref().filter(|points| layer.kind == "polyline" && !points.is_empty()) {
            let stroke = theme.diagram_stroke.with_alpha(theme.diagram_stroke.a * opacity);
            let seam_stroke = theme.diagram_seam.with_alpha(theme.diagram_seam.a * opacity);
            let width = (1.5 * viewport.zoom).max(1.0);
            for (edge_index, chunk) in points.chunks(2).enumerate() {
                if chunk.len() < 2 {
                    continue;
                }
                let (x0, y0) = viewport.world_to_screen(chunk[0][0] as f32, chunk[0][1] as f32, inner);
                let (x1, y1) = viewport.world_to_screen(chunk[1][0] as f32, chunk[1][1] as f32, inner);
                let is_seam = layer.seams.as_ref().and_then(|seams| seams.get(edge_index)).copied().unwrap_or(0) != 0;
                if is_seam {
                    draw_dashed_line(ctx.draw, x0, y0, x1, y1, seam_stroke, width);
                } else {
                    ctx.draw.push_line(x0, y0, x1, y1, stroke, width);
                }
            }
            order.vector();
            continue;
        }
        let hue = (index * 47 % 360) as f32;
        if layer.kind == "line" || layer.x0.is_some() {
            let x0 = layer.x0.unwrap_or(layer.x) as f32;
            let y0 = layer.y0.unwrap_or(layer.y) as f32;
            let x1 = layer.x1.unwrap_or(layer.x + layer.width) as f32;
            let y1 = layer.y1.unwrap_or(layer.y + layer.height) as f32;
            let (sx0, sy0) = viewport.world_to_screen(x0, y0, inner);
            let (sx1, sy1) = viewport.world_to_screen(x1, y1, inner);
            let base_stroke = layer
                .stroke
                .as_ref()
                .and_then(|stroke| stroke.color.as_deref())
                .map(|c| canvas_color_channels(c, opacity))
                .unwrap_or_else(|| Rgba::new(theme.diagram_accent.r + hue / 720.0, theme.diagram_accent.g, theme.diagram_accent.b, theme.diagram_accent.a * opacity));
            ctx.draw.push_line(sx0, sy0, sx1, sy1, base_stroke, (2.0 * viewport.zoom).max(1.0));
            order.vector();
            continue;
        }
        let (sx, sy) = viewport.world_to_screen(layer.x as f32, layer.y as f32, inner);
        let w = (layer.width as f32 * viewport.zoom).max(8.0);
        let h = (layer.height as f32 * viewport.zoom).max(8.0);
        let shape_rect = Rect::new(sx, sy, w, h);
        let is_circle = layer.kind == "circle";
        let fallback_fill = Rgba::new(theme.diagram_accent_fill.r + hue / 720.0, theme.diagram_accent_fill.g, theme.diagram_accent_fill.b, theme.diagram_accent_fill.a * opacity);
        order.quad(ctx.draw);
        render_canvas_shape_fill(ctx.draw, &viewport, inner, shape_rect, layer, opacity, fallback_fill, theme.diagram_shape_outline, theme.canvas_clear, is_circle);
        if layer.selected.unwrap_or(false) {
            if is_circle {
                let cx = sx + w * 0.5;
                let cy = sy + h * 0.5;
                let r = w.min(h) * 0.5;
                push_circle_outline(ctx.draw, cx, cy, r + 4.0, CANVAS2D_SELECTION_GLOW, 5.0);
                push_circle_outline(ctx.draw, cx, cy, r, CANVAS2D_SELECTION_RING, 2.5);
            } else {
                draw_ink_rect_outline(ctx.draw, sx - 4.0, sy - 4.0, w + 8.0, h + 8.0, CANVAS2D_SELECTION_GLOW, 5.0);
                draw_ink_rect_outline(ctx.draw, sx, sy, w, h, CANVAS2D_SELECTION_RING, 2.5);
            }
        }
        order.vector();
        let label = if layer.name.is_empty() { layer.id.as_str() } else { layer.name.as_str() };
        if !label.is_empty() {
            order.quad(ctx.draw);
            draw_text(ctx, label, sx + 4.0, sy + 14.0, theme.font_size_small, theme.text);
        }
    }
    if !layers.iter().any(|layer| layer.role.as_deref() != Some("meta")) {
        order.quad(ctx.draw);
        draw_text(ctx, CANVAS_2D_EMPTY_LABEL, inner.x + inner.w * 0.5 - 36.0, inner.y + inner.h * 0.5, theme.font_size_small, theme.text_muted);
    }
    let typing = semio_renderer_wgpu_scene_state::canvas_text_over(&scene.surface_id);
    if !typing {
        semio_renderer_wgpu_canvas2d_host::paint(scene, inner, (f64::from(viewport.x), f64::from(viewport.y), f64::from(viewport.zoom)), ctx.theme, ctx.draw);
    }
    for (corners, [r, g, b, a], caret) in semio_renderer_wgpu_scene_state::canvas_text_quads(&scene.surface_id, semio_renderer_wgpu_scene_state::canvas_text_clock_ms(), ctx.draw.reduced_motion()) {
        let color = if caret { canvas_color_channels(&[r, g, b, a], 1.0) } else { Rgba::new(theme.diagram_accent.r, theme.diagram_accent.g, theme.diagram_accent.b, theme.diagram_accent.a * 0.35) };
        ctx.draw.push_triangle_fan(&corners, color);
        order.vector();
    }
    if semio_renderer_wgpu_scene_state::canvas_shows_rulers(scene) {
        super::rulers::paint_canvas_rulers(&viewport, inner, &mut order, ctx);
    }
    order.close(ctx.draw);
    ctx.draw.end_srgb_paint();
    ctx.input.register_hit(HitTarget { rect: inner, event: None, control_id: Some(scene.host_id.clone()), kind: HitKind::Generic, drag_axis: Some(DragAxis::Both), drag_data: None });
}
//#endregion Canvas2d

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layers_sharing_a_raster_asset_share_one_texture_offer_per_paint() {
        let owner = SharedUtf8::from(r#"[["shared","data:image/png;base64,AA=="],["refused","data:image/png;base64,AQ=="],["separate","data:image/png;base64,Ag=="]]"#);
        let mut sources = canvas_raster_sources(owner.as_str()).unwrap();
        for line in include_str!("🔣️raster-texture-reuse.tsv").lines() {
            let mut fields = line.split('\t');
            let asset = fields.next().unwrap();
            let layer = fields.next().unwrap();
            let admitted = fields.next().unwrap();
            let key = fields.next().unwrap();
            let offers: usize = fields.next().unwrap().parse().unwrap();
            let mut actual_offers = 0;
            let resolved = sources.get_mut(asset).unwrap().texture_key(&owner, |uri| {
                assert!(uri.starts_with("data:image/png;"));
                actual_offers += 1;
                (admitted != "-").then(|| admitted.to_owned())
            });
            assert_eq!(resolved, (key != "-").then_some(key), "{layer}");
            assert_eq!(actual_offers, offers, "{layer}");
        }
    }

    #[test]
    fn canvas_raster_sources_keep_only_exact_borrowed_spans() {
        for line in include_str!("🔣️raster-source-range.tsv").lines() {
            let mut fields = line.split('\t');
            let case = fields.next().unwrap();
            let owner = SharedUtf8::from(fields.next().unwrap());
            let asset = fields.next().unwrap();
            let expected_uri = fields.next().unwrap();
            let expected_kind = fields.next().unwrap();
            assert!(fields.next().is_none());
            let sources = canvas_raster_sources(owner.as_str());
            let resolved = sources.as_ref().and_then(|sources| sources.get(asset))
                .map(|source| CanvasRasterSource::from_lane(&owner, &source.uri));
            let (kind, uri) = match &resolved {
                Some(CanvasRasterSource::Shared { owner, range }) => {
                    let original = owner.as_str().get(range.clone()).unwrap();
                    assert_eq!(original.as_ptr(), resolved.as_ref().unwrap().uri().unwrap().as_ptr());
                    ("shared", original)
                }
                Some(CanvasRasterSource::Inline(uri)) => ("inline", *uri),
                None => ("missing", "-"),
            };
            assert_eq!((kind, uri), (expected_kind, expected_uri), "{case}");
        }
    }
}

thread_local! {
    static CANVAS_SYSTEM_COLORS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// 🌓️ Whether the platform asks for forced colours or more contrast; the next canvas paint then draws its chrome in theme colours.
pub fn set_canvas_system_colors(wanted: bool) {
    CANVAS_SYSTEM_COLORS.with(|cell| cell.set(wanted));
}

/// 🎨️ The wgpu twin of React's `canvasForcedRecordV1`: a `chrome` record strokes in the focus ring colour, a light handle fill takes
/// the canvas colour, a solid fill the focus ring colour and a translucent wash is not painted.
pub fn paint_chrome_in_system_colors(layers: &mut [CanvasLayer], theme: &Theme) {
    let channels = |color: semio_ui_theme::Rgba| {
        let [r, g, b] = color.to_srgb8().map(|channel| f64::from(channel) / 255.0);
        vec![r, g, b, f64::from(color.a)]
    };
    for layer in layers.iter_mut().filter(|layer| layer.chrome == Some(true)) {
        if let Some(stroke) = layer.stroke.as_mut() {
            stroke.color = Some(channels(theme.focus_ring));
        }
        if let Some(color) = layer.fill.as_ref().and_then(|fill| fill.color.clone()) {
            let channel = |at: usize| color.get(at).copied().unwrap_or(if at == 3 { 1.0 } else { 0.0 });
            if channel(3) < 0.5 {
                layer.fill = None;
            } else if let Some(fill) = layer.fill.as_mut() {
                let light = 0.2126 * channel(0) + 0.7152 * channel(1) + 0.0722 * channel(2) > 0.9;
                fill.color = Some(channels(if light { theme.canvas_clear } else { theme.focus_ring }));
            }
        }
    }
}
