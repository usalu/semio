//! 🖼️ Scene nodes and image upload: the paint order, the scene node render and path fills, the canvas constants, the raster ledger reservation, the image upload and the admission refusal. See [`super`].

use super::*;
use std::borrow::Cow;

//#region Canvas2d
/// 🧅️ Keeps the Canvas2d paint in record order across the draw list's buckets: one draw layer paints its quads (solid
/// fills, glyphs) before its vector triangles, so a quad that follows vector paint opens a fresh draw layer. Every layer
/// sits under the canvas scissor, which clips the records to the canvas like React's `<canvas>` element.
pub(super) struct CanvasPaintOrder {
    pub(crate) inner: Rect,
    vectors: bool,
}

impl CanvasPaintOrder {
    pub(super) fn open(draw: &mut semio_ui_draw_contract::DrawList, inner: Rect) -> Self {
        draw.push_scissor(inner);
        Self { inner, vectors: false }
    }

    /// 🔺️ Records that vector triangles were pushed into the current draw layer.
    pub(super) fn vector(&mut self) {
        self.vectors = true;
    }

    /// 🟦️ Readies the draw list for a quad: a fresh draw layer when the current one already holds vector paint.
    pub(super) fn quad(&mut self, draw: &mut semio_ui_draw_contract::DrawList) {
        if self.vectors {
            draw.pop_scissor();
            draw.push_scissor(self.inner);
            self.vectors = false;
        }
    }

    /// ♻️ Records that a scope closed, so the draw list is on a fresh draw layer again.
    pub(super) fn reopened(&mut self) {
        self.vectors = false;
    }

    pub(super) fn close(self, draw: &mut semio_ui_draw_contract::DrawList) {
        draw.pop_scissor();
    }
}

/// 🧩️ Whether React paints `layer` through `drawSceneNode`: it carries `segments`, a `text` or an `image.src`.
pub(super) fn canvas_layer_is_scene_node(layer: &CanvasLayer) -> bool {
    layer.segments.as_ref().is_some_and(|segments| !segments.is_empty()) || layer.text.is_some() || layer.image.as_ref().is_some_and(|image| image.asset_id.as_deref().is_some_and(|id| !id.is_empty()) || image.src.as_deref().is_some_and(|src| !src.is_empty()))
}

/// 🎨️ `rgbaToCss`: an `[r, g, b, a?]` channel list with its alpha times `opacity`; the slate fallback below three channels.
fn scene_rgba(color: Option<&[f64]>, opacity: f32) -> Rgba {
    canvas_color_channels(color.filter(|channels| channels.len() >= 3).unwrap_or(&[]), opacity)
}

/// 🖋️ `canvasInkCss`: the theme paint an ink role names, kept legible on the canvas surface, with the ink's alpha times `opacity`; the slate fallback for an unknown role.
fn scene_ink(theme: &Theme, ink: &CanvasInkJson, opacity: f32) -> Rgba {
    let surface = theme.canvas_clear;
    let paint = match ink.role.as_str() {
        "surface" => Some(surface),
        "foreground" => Some(theme.text),
        "muted" => Some(theme.text_muted),
        "accent" => Some(theme.accent),
        "info" => Some(theme.info_ink),
        "success" => Some(theme.success_ink),
        "warning" => Some(theme.warning_ink),
        "danger" => Some(theme.error_ink),
        _ => None,
    };
    let Some(paint) = paint else { return scene_rgba(None, opacity) };
    let paint = if ink.role == "surface" {
        surface
    } else {
        let [r, g, b] = crate::canvas2d_paint::ink::legible_ink(paint.to_srgb8(), surface.to_srgb8());
        Rgba::from_srgb8(r, g, b, 255)
    };
    paint.with_alpha((ink.alpha.unwrap_or(1.0) as f32 * opacity).clamp(0.0, 1.0))
}

/// 🪣️ The colour of one solid paint: its ink when it names one, else its literal channels.
fn scene_paint(theme: &Theme, color: Option<&[f64]>, ink: Option<&CanvasInkJson>, opacity: f32) -> Rgba {
    ink.map_or_else(|| scene_rgba(color, opacity), |ink| scene_ink(theme, ink, opacity))
}

pub(super) fn constant_scene_gradient(fill: &CanvasFillJson, opacity: f32) -> Option<Rgba> {
    let degenerate = match fill.kind.as_deref() {
        Some("linearGradient") => fill.x1 == fill.x2 && fill.y1 == fill.y2,
        Some("radialGradient") => fill.r <= 0.0,
        _ => return None,
    };
    match fill.stops.as_slice() {
        [] => Some(scene_rgba(Some(&[0.0; 4]), opacity)),
        [stop] => stop.color.as_deref().map(|channels| scene_rgba(Some(channels), opacity)),
        stops if degenerate => stops.iter()
            .reduce(|last, stop| if stop.offset >= last.offset { stop } else { last })
            .and_then(|stop| stop.color.as_deref())
            .map(|channels| scene_rgba(Some(channels), opacity)),
        _ => None,
    }
}

pub fn screen_points(points: &[[f64; 2]]) -> Vec<[f32; 2]> {
    points.iter().map(|point| [point[0] as f32, point[1] as f32]).collect()
}

/// 🎭️ The screen coverage of every mask among the layers, keyed by the masked group: the union of its matte shapes.
pub(super) type CanvasMaskCoverage = std::collections::BTreeMap<String, Vec<crate::canvas2d_paint::Trapezoid>>;

/// 🎭️ Collects the outline coverage of every matte layer; the caller keeps the hard masks and paints every other mask through a compositing scope.
pub(super) fn canvas_mask_coverage(layers: &[CanvasLayer], camera: &crate::canvas2d_paint::Affine, rows: (f64, f64)) -> CanvasMaskCoverage {
    use crate::canvas2d_paint::{affine_stroke_polygons, fill_trapezoids, flatten, Affine, Contour, FillRule, LineCap, LineJoin, StrokeGeometry};
    let mut coverage = CanvasMaskCoverage::new();
    for layer in layers.iter().filter(|layer| layer.matte == Some(true) && layer.visible != Some(false)) {
        let scope = layer.groups.iter().flatten().rev().find(|group| group.blend_mode.starts_with("mask"));
        let Some(masked) = scope.and_then(|group| group.id.strip_suffix("#mask")) else { continue };
        let covered = coverage.entry(masked.to_owned()).or_default();
        let map = Affine::node(layer.transform.as_deref()).then(*camera);
        let contours = flatten(layer.segments.as_deref().unwrap_or_default(), &map);
        let stroke = layer.stroke.as_ref().filter(|stroke| stroke.width.unwrap_or(1.0).is_finite() && stroke.width.unwrap_or(1.0) > 0.0);
        if layer.fill.is_some() || stroke.is_none() {
            covered.extend(fill_trapezoids(&contours, FillRule::of(layer.fill_rule.as_deref()), rows));
        }
        if let Some(stroke) = stroke {
            let geometry = StrokeGeometry {
                width: stroke.width.unwrap_or(1.0),
                cap: LineCap::of(stroke.cap.as_deref()),
                join: LineJoin::of(stroke.join.as_deref()),
                dash: stroke.dash.clone().unwrap_or_default(),
                dash_offset: stroke.dash_offset.unwrap_or(0.0),
                miter_limit: stroke.miter_limit.unwrap_or(crate::canvas2d_paint::MITER_LIMIT),
            };
            let geometry = if stroke.screen_space { geometry.screen_space(&map) } else { geometry };
            for points in affine_stroke_polygons(&contours, &geometry, &map) {
                covered.extend(fill_trapezoids(&[Contour { points, closed: true }], FillRule::NonZero, rows));
            }
        }
        if let Some(image) = layer.image.as_ref() {
            let width = image.width.unwrap_or(CANVAS_SCENE_IMAGE_EXTENT);
            let height = image.height.unwrap_or(CANVAS_SCENE_IMAGE_EXTENT);
            let points = [[0.0, 0.0], [width, 0.0], [width, height], [0.0, height]].map(|point| map.apply(point)).to_vec();
            covered.extend(fill_trapezoids(&[Contour { points, closed: true }], FillRule::NonZero, rows));
        }
    }
    coverage
}

/// 🖌️ The wgpu twin of `drawSceneNode` (`📐️Canvas2dHost/🎨️paint`): under the node `transform` and the camera, the path's
/// fill (`evenodd` unless `nonzero`) and stroke (width, caps, joins, dash in layer units) from `canvas2d_paint`, then the
/// text lines (`◻️2d` line law, sized with the map) and the `image.src` raster at the node origin. `opacity` is the record's
/// after the scope plan, its blend the scope's; paint stays inside `window`. A stroke is at least one pixel wide.
pub(super) fn render_canvas_scene_node<'image>(layer: &CanvasLayer, masks: &CanvasMaskCoverage, image_key: impl FnOnce() -> Option<Cow<'image, str>>, tiles: [Option<String>; 2], opacity: f32, viewport: &Viewport, inner: Rect, window: Rect, order: &mut CanvasPaintOrder, ctx: &mut FrameworkWidgetContext<'_>) {
    use crate::canvas2d_paint::{affine_stroke_polygons, flatten, Affine, FillRule, LineCap, LineJoin, StrokeGeometry};
    let backdrop = ctx.theme.canvas_clear;
    let blend: Option<&str> = None;
    let camera = crate::canvas2d_paint::layer_camera(layer.viewport_anchored, Affine::camera(f64::from(viewport.x), f64::from(viewport.y), f64::from(viewport.zoom), f64::from(inner.x), f64::from(inner.y), f64::from(inner.w), f64::from(inner.h)), f64::from(inner.x), f64::from(inner.y));
    let clip_rect = if let Some([x, y, width, height]) = layer.clip_rect {
        if ![x, y, width, height].into_iter().all(f64::is_finite) || width <= 0.0 || height <= 0.0 {
            return;
        }
        let [left, top] = camera.apply([x, y]);
        let [right, bottom] = camera.apply([x + width, y + height]);
        Some(Rect { x: left as f32, y: top as f32, w: (right - left) as f32, h: (bottom - top) as f32 })
    } else {
        None
    };
    let polygons = layer.clip_polygons.as_deref().unwrap_or_default();
    let paths = layer.clip_paths.as_deref().unwrap_or_default();
    let masked: Vec<_> = layer.groups.iter().flatten().filter_map(|group| masks.get(&group.id)).collect();
    let clip_bands = (!polygons.is_empty() || !paths.is_empty() || !masked.is_empty()).then(|| {
        let screen = polygons.iter().map(|polygon| polygon.map(|point| camera.apply(point))).collect::<Vec<_>>();
        let rect = clip_rect.unwrap_or(window);
        let bounds = [
            f64::from(rect.x.max(window.x)),
            f64::from(rect.y.max(window.y)),
            f64::from((rect.x + rect.w).min(window.x + window.w)),
            f64::from((rect.y + rect.h).min(window.y + window.h)),
        ];
        if paths.is_empty() && masked.is_empty() {
            super::polygon_clipping::polygon_clip_bands(&screen, bounds)
        } else {
            let fills: Vec<_> = paths.iter().map(|path| {
                let contours = flatten(&path.segments, &camera);
                let rule = if path.fill_rule.as_deref() == Some("evenodd") { FillRule::EvenOdd } else { FillRule::NonZero };
                std::borrow::Cow::Owned(crate::canvas2d_paint::fill_trapezoids(&contours, rule, (bounds[1], bounds[3])))
            }).chain(masked.iter().map(|covered| Cow::Borrowed(covered.as_slice()))).collect();
            super::polygon_clipping::path_clip_bands(&screen, &fills, bounds)
        }
    });
    if clip_bands.as_ref().is_some_and(Vec::is_empty) {
        return;
    }
    let mut clipped = clip_rect.or_else(|| clip_bands.as_ref().map(|_| window)).map(|rect| CanvasPaintOrder::open(ctx.draw, rect));
    if let Some(bands) = clip_bands.as_deref() {
        if !ctx.draw.begin_scanline_clip(bands) {
            if let Some(clipped) = clipped {
                clipped.close(ctx.draw);
                order.vectors = false;
            }
            return;
        }
    }
    let layer_order = clipped.as_mut().unwrap_or(&mut *order);
    let map = Affine::node(layer.transform.as_deref()).then(camera);
    let contours = flatten(layer.segments.as_deref().unwrap_or_default(), &map);
    let stroke = layer.stroke.as_ref().filter(|stroke| stroke.width.unwrap_or(1.0).is_finite() && stroke.width.unwrap_or(1.0) > 0.0);
    let rows = (f64::from(window.y), f64::from(window.y + window.h));
    let [fill_tile, stroke_tile] = tiles;
    if let Some(fill) = &layer.fill {
        if fill.ink.is_none() && fill.kind.as_deref() == Some("pattern") {
            if let Some(key) = fill_tile {
                let covered = crate::canvas2d_paint::fill_trapezoids(&contours, FillRule::of(layer.fill_rule.as_deref()), rows);
                layer_order.quad(ctx.draw);
                super::pattern_paint::push_canvas_pattern(ctx.draw, &key, &covered, window, fill, &map, opacity);
            }
        } else {
            push_scene_path_fill(ctx.draw, ctx.theme, &contours, FillRule::of(layer.fill_rule.as_deref()), rows, fill, &map, opacity, blend, backdrop);
            layer_order.vector();
        }
    }
    if let Some(stroke) = stroke {
        let geometry = StrokeGeometry {
            width: stroke.width.unwrap_or(1.0),
            cap: LineCap::of(stroke.cap.as_deref()),
            join: LineJoin::of(stroke.join.as_deref()),
            dash: stroke.dash.clone().unwrap_or_default(),
            dash_offset: stroke.dash_offset.unwrap_or(0.0),
            miter_limit: stroke.miter_limit.unwrap_or(crate::canvas2d_paint::MITER_LIMIT),
        };
        let geometry = if stroke.screen_space { geometry.screen_space(&map) } else { geometry };
        let paint = stroke.paint.as_ref().filter(|_| stroke.ink.is_none());
        let color = canvas_apply_blend_mode(blend, backdrop, scene_paint(
            ctx.theme,
            paint.and_then(|paint| paint.color.as_deref()).or(stroke.color.as_deref()),
            stroke.ink.as_ref().or_else(|| paint.and_then(|paint| paint.ink.as_ref())),
            opacity,
        ));
        match paint.filter(|paint| paint.ink.is_none() && matches!(paint.kind.as_deref(), Some("pattern" | "linearGradient" | "radialGradient" | "conicGradient"))) {
            Some(paint) => {
                let covered: Vec<_> = affine_stroke_polygons(&contours, &geometry, &map)
                    .into_iter()
                    .flat_map(|polygon| crate::canvas2d_paint::fill_trapezoids(&[crate::canvas2d_paint::Contour { points: polygon.to_vec(), closed: true }], FillRule::NonZero, rows))
                    .collect();
                if paint.kind.as_deref() == Some("pattern") {
                    if let Some(key) = stroke_tile {
                        layer_order.quad(ctx.draw);
                        super::pattern_paint::push_canvas_pattern(ctx.draw, &key, &covered, window, paint, &map, opacity);
                    }
                } else {
                    push_scene_paint(ctx.draw, ctx.theme, &covered, paint, &map, opacity, blend, backdrop);
                    layer_order.vector();
                }
            }
            None => {
                for polygon in affine_stroke_polygons(&contours, &geometry, &map) {
                    ctx.draw.push_triangle_fan(&screen_points(&polygon), color);
                }
                layer_order.vector();
            }
        }
    }
    if let Some(content) = layer.text.as_ref().and_then(|text| text.content.as_deref()).filter(|content| !content.is_empty()) {
        let face=layer.text.as_ref().expect("text content retains its explicit font face").font_family;
        let size = layer.text.as_ref().and_then(|text| text.size).unwrap_or(14.0);
        let text_scale=map.line_scale();
        let pixels = (size * text_scale) as f32;
        let paint = layer.fill.as_ref().and_then(|fill| {
            if let Some(ink) = &fill.ink {
                return Some(scene_ink(ctx.theme, ink, opacity));
            }
            if let Some(color) = constant_scene_gradient(fill, opacity) {
                return Some(color);
            }
            if matches!(fill.kind.as_deref(), Some("linearGradient" | "radialGradient" | "conicGradient")) && !fill.stops.is_empty() {
                return Some(canvas_gradient_color_at(&fill.stops, 0.5, opacity));
            }
            fill.color.as_deref().map(|color| scene_rgba(Some(color), opacity))
        }).or_else(|| stroke.map(|stroke| scene_paint(ctx.theme, stroke.color.as_deref(), stroke.ink.as_ref(), opacity)));
        if let Some(color) = paint.filter(|_| pixels.is_finite() && pixels >= CANVAS_TEXT_MIN_PIXELS && text_scale.is_finite() && text_scale > 0.0) {
            layer_order.quad(ctx.draw);
            let color = canvas_apply_blend_mode(blend, backdrop, color);
            let [a,b,c,d,e,f]=map.0;
            let matrix=[(a/text_scale) as f32,(b/text_scale) as f32,(c/text_scale) as f32,(d/text_scale) as f32,e as f32,f as f32];
            for (index, line) in semio_framework_2d::text::drawing_text_lines(content).enumerate() {
                if line.is_empty() {
                    continue;
                }
                let origin=((layer.x*text_scale) as f32,((layer.y+size+index as f64*size*semio_framework_2d::text::DRAWING_TEXT_LINE_HEIGHT)*text_scale) as f32);
                semio_ui_wgpu_widget_kit::draw_text_face_affine_on(ctx.draw,ctx.atlas,face,line,origin,pixels,color,matrix);
            }
        }
    }
    if let Some(key) = image_key() {
        let image = layer.image.as_ref();
        let width = image.and_then(|image| image.width).or((layer.width != 0.0).then_some(layer.width)).unwrap_or(CANVAS_SCENE_IMAGE_EXTENT);
        let height = image.and_then(|image| image.height).or((layer.height != 0.0).then_some(layer.height)).unwrap_or(CANVAS_SCENE_IMAGE_EXTENT);
        layer_order.quad(ctx.draw);
        ctx.draw.push_raster_quad_affine(key.as_ref(),[0.0,0.0,width as f32,height as f32],image.and_then(|image| image.crop).map_or([0.0,0.0,1.0,1.0],|[x,y,across,down]| [x as f32,y as f32,(x+across) as f32,(y+down) as f32]),opacity,map.0.map(|value|value as f32));
    }
    if clip_bands.is_some() {
        ctx.draw.end_clip();
    }
    if let Some(clipped) = clipped {
        clipped.close(ctx.draw);
        order.vectors = false;
    }
}

/// 🪣️ Pushes a scene node's path fill (`fillStyleToPaint`) over the trapezoids of its outline.
#[allow(clippy::too_many_arguments, reason = "one argument per resolved paint/geometry input of the scene node")]
fn push_scene_path_fill(draw: &mut semio_ui_draw_contract::DrawList, theme: &Theme, contours: &[crate::canvas2d_paint::Contour], rule: crate::canvas2d_paint::FillRule, clip: (f64, f64), fill: &CanvasFillJson, map: &crate::canvas2d_paint::Affine, opacity: f32, blend: Option<&str>, backdrop: Rgba) {
    push_scene_paint(draw, theme, &crate::canvas2d_paint::fill_trapezoids(contours, rule, clip), fill, map, opacity, blend, backdrop);
}

/// 🌈️ Paints screen trapezoids with a fill or stroke paint: a solid colour as one fan per trapezoid; a linear, radial or
/// conic gradient (layer units) as small pieces, each coloured at its centre. Degenerate gradients use the shared solid colour rule.
#[allow(clippy::too_many_arguments, reason = "one argument per resolved paint/geometry input of the scene node")]
pub(super) fn push_scene_paint(draw: &mut semio_ui_draw_contract::DrawList, theme: &Theme, trapezoids: &[crate::canvas2d_paint::Trapezoid], fill: &CanvasFillJson, map: &crate::canvas2d_paint::Affine, opacity: f32, blend: Option<&str>, backdrop: Rgba) {
    let constant = match fill.ink.as_ref() {
        Some(ink) => Some(scene_ink(theme, ink, opacity)),
        None => constant_scene_gradient(fill, opacity),
    };
    let kind = fill.kind.as_deref().filter(|kind| matches!(*kind, "linearGradient" | "radialGradient" | "conicGradient") && !fill.stops.is_empty());
    if constant.is_some() || kind.is_none() {
        if let Some(color) = constant.or_else(|| fill.color.as_deref().map(|color| scene_rgba(Some(color), opacity))) {
            let color = canvas_apply_blend_mode(blend, backdrop, color);
            for trapezoid in trapezoids {
                draw.push_triangle_fan(&screen_points(&trapezoid.corners()), color);
            }
        }
        return;
    }
    let kind = kind.expect("varying scene paint has a gradient kind");
    let Some(inverse) = map.inverse() else { return };
    let (start, end, center) = ([fill.x1, fill.y1], [fill.x2, fill.y2], [fill.cx, fill.cy]);
    let span = [end[0] - start[0], end[1] - start[1]];
    let span_squared = span[0] * span[0] + span[1] * span[1];
    if (kind == "linearGradient" && span_squared == 0.0) || (kind == "radialGradient" && fill.r <= 0.0) {
        return;
    }
    let extent = match kind {
        "linearGradient" => (map.apply(end)[0] - map.apply(start)[0]).hypot(map.apply(end)[1] - map.apply(start)[1]),
        "radialGradient" => fill.r * map.line_scale(),
        _ => 0.0,
    };
    let area: f64 = trapezoids.iter().map(|t| ((t.top_right - t.top_left) + (t.bottom_right - t.bottom_left)).abs() * 0.5 * (t.bottom - t.top)).sum();
    let step = (extent / CANVAS_GRADIENT_BANDS as f64).max(CANVAS_GRADIENT_MIN_PIECE).max((area / CANVAS_GRADIENT_PIECE_LIMIT as f64).sqrt());
    for piece in trapezoids.iter().flat_map(|trapezoid| trapezoid.pieces(step)) {
        let local = inverse.apply(piece.center());
        let t = match kind {
            "linearGradient" => ((local[0] - start[0]) * span[0] + (local[1] - start[1]) * span[1]) / span_squared,
            "radialGradient" => (local[0] - center[0]).hypot(local[1] - center[1]) / fill.r,
            _ => canvas_conic_turn(local, center, fill.angle),
        };
        let color = canvas_apply_blend_mode(blend, backdrop, canvas_gradient_color_at(&fill.stops, t as f32, opacity));
        draw.push_triangle_fan(&screen_points(&piece.corners()), color);
    }
}

/// 🥧️ The stop offset of `point` under a conic gradient: the turn from `angle` around `center`, in `0..1`, clockwise on
/// screen as `createConicGradient` counts it.
pub(super) fn canvas_conic_turn(point: [f64; 2], center: [f64; 2], angle: f64) -> f64 {
    let (x, y) = (point[0] - center[0], point[1] - center[1]);
    if x == 0.0 && y == 0.0 {
        return 0.0;
    }
    ((y.atan2(x) - angle) / std::f64::consts::TAU).rem_euclid(1.0)
}

/// 🔡️ Scene-node text smaller than this many pixels is not painted (illegible, and it would churn the glyph atlas).
const CANVAS_TEXT_MIN_PIXELS: f32 = 2.0;

/// 🖼️ `drawSceneNode`'s image extent when neither the image nor the node names one.
const CANVAS_SCENE_IMAGE_EXTENT: f64 = 64.0;

/// 🌈️ The smallest gradient piece in pixels and the most pieces one gradient fill may push.
const CANVAS_GRADIENT_MIN_PIECE: f64 = 2.0;

const CANVAS_GRADIENT_PIECE_LIMIT: usize = 4096;

/// 🫙️ The literal `📐️Canvas2dHost` paints in an empty canvas (`🟦️.tsx:634`).
pub const CANVAS_2D_EMPTY_LABEL: &str = "Empty canvas";

/** 🧾️ Reserves the fixed raster ledger before source preparation or the one-backing decoder. */
/// 🖼️📥️ Queues ONE already-decoded RGBA8 bitmap under its own verbatim `key` — everything
/// [`queue_canvas_image_upload_with`] does for an encoded Canvas layer minus the decode and minus the
/// `canvas-image:<surface>:<layer>` key convention. Its caller is the renderer frame's drain of
/// `ui_wgpu::wgpu::take_ui_image_upload`: `admit_ui_image` already decoded that `data:` PNG in
/// first-party code (`semio-framework-pixels`) and the retained paint keys its `KIND_RASTER` quad by
/// the image `src` itself, so the key must survive unchanged or the quad finds no texture.
pub fn queue_decoded_raster_upload(surface_id: &str, key: String, width: u32, height: u32, mut pixels: Vec<u8>) -> Option<String> {
    queue_decoded_raster_upload_retaining_source(surface_id, key, width, height, &mut pixels).ok()
}

/// 🧾️ Leaves decoded pixels with the caller while fixed upload credits are unavailable.
pub fn queue_decoded_raster_upload_retaining_source(surface_id: &str, key: String, width: u32, height: u32, pixels: &mut Vec<u8>) -> Result<String, RasterUploadRefusal> {
    if scene_host_retiring(surface_id) {
        return Err(RasterUploadRefusal::Busy);
    }
    let expected = usize::try_from(width).ok()
        .and_then(|width| width.checked_mul(usize::try_from(height).ok()?))
        .and_then(|pixels| pixels.checked_mul(4))
        .ok_or(RasterUploadRefusal::Invalid("decoded raster dimensions overflowed"))?;
    if expected == 0 || expected > RASTER_UPLOAD_BYTE_CAPACITY || pixels.len() != expected || key.len() > RASTER_UPLOAD_KEY_BYTE_CAPACITY {
        return Err(RasterUploadRefusal::Invalid("decoded raster exceeded its upload credits"));
    }
    pixels.shrink_to_fit();
    let ready = PENDING_RASTER_STATE.with(|cell| {
        let surfaces = cell.borrow();
        surfaces.as_ref().and_then(|surfaces| surfaces.get(surface_id)).is_some_and(|surface| surface.admits_upload())
    });
    if !ready {
        return Err(RasterUploadRefusal::Busy);
    }
    let reserved = PENDING_RASTER_STATE.with(|cell| {
        let mut surfaces = cell.borrow_mut();
        let surface = surfaces.as_mut().and_then(|surfaces| surfaces.get_mut(surface_id)).ok_or(RasterUploadRefusal::Busy)?;
        match PreparedRasterReservation::try_reserve(key) {
            Ok(reservation) => {
                surface.admission = Some(reservation);
                Ok(())
            }
            Err(rejected) => {
                Err(surface.park_refusal(rejected))
            }
        }
    });
    reserved?;
    let claimed = PENDING_RASTER_STATE.with(|cell| {
        let mut surfaces = cell.borrow_mut();
        let surface = surfaces.as_mut().and_then(|surfaces| surfaces.get_mut(surface_id)).ok_or(RasterUploadRefusal::Busy)?;
        let reservation = surface.admission.take().ok_or(RasterUploadRefusal::Busy)?;
        match reservation.claim(width, height) {
            Ok(reservation) => {
                surface.admission = Some(reservation);
                Ok(())
            }
            Err(rejected) => {
                Err(surface.park_refusal(rejected))
            }
        }
    });
    claimed?;
    let admitted = PENDING_RASTER_STATE.with(|cell| cell.borrow_mut().as_mut().and_then(|surfaces| surfaces.get_mut(surface_id)).and_then(|surface| surface.admission.take()).map(|reservation| reservation.finalize(std::mem::take(pixels), Vec::new(), width, height)));
    let (producer, published_key) = match admitted {
        Some(Ok(admitted)) => admitted,
        Some(Err(rejected)) => {
            PENDING_RASTER_STATE.with(|cell| {
                if let Some(surface) = cell.borrow_mut().as_mut().and_then(|surfaces| surfaces.get_mut(surface_id)) {
                    surface.park_refusal(rejected);
                }
            });
            return Err(RasterUploadRefusal::Invalid("decoded raster failed its reserved publication"));
        }
        None => return Err(RasterUploadRefusal::Busy),
    };
    let accepted = PENDING_RASTER_STATE.with(|cell| {
        let mut surfaces = cell.borrow_mut();
        let Some(surface) = surfaces.as_mut().and_then(|surfaces| surfaces.get_mut(surface_id)) else { return false };
        match surface.queue.push_back(producer) {
            Ok(()) => true,
            Err(mut producer) => {
                producer.begin_close();
                surface.closing = Some(producer);
                false
            }
        }
    });
    accepted.then_some(published_key).ok_or(RasterUploadRefusal::Busy)
}

/// 🖼️ Reserves first, then measures, decodes and queues ONE encoded image backing under `canvas-image:<surface>:<layer>`. The
/// answer is typed ([`RasterUploadRefusal`]): `Busy` is back-pressure (no free slot, the process ledger at capacity, an owner still
/// retiring) and the caller offers the source again later; `Invalid` is the SOURCE's own refusal (undecodable, oversized) — a
/// per-image outcome the caller keeps instead of re-offering. Every refused owner is parked in the surface's refusal ring and retired
/// by the upload cursor without faulting the frame, so one bad image never blocks the next image on the same surface.
pub fn queue_canvas_image_upload_with(
    surface_id: &str,
    layer_id: &str,
    source_identity: &[u8],
    dimensions: impl FnOnce() -> Result<(u32, u32, Vec<u8>), Vec<u8>>,
    decode: impl FnOnce(&[u8]) -> Option<Vec<u8>>,
) -> Result<String, RasterUploadRefusal> {
    if scene_host_retiring(surface_id) {
        return Err(RasterUploadRefusal::Busy);
    }
    if surface_id.len().saturating_add(layer_id.len()).saturating_add(32) > RASTER_UPLOAD_KEY_BYTE_CAPACITY {
        return Err(RasterUploadRefusal::Invalid("raster key exceeded its fixed credits"));
    }
    if source_identity.len() > RASTER_UPLOAD_BYTE_CAPACITY.saturating_mul(2) {
        return Err(RasterUploadRefusal::Invalid("raster source exceeded Canvas upload credits"));
    }
    let key = format!("canvas-image:{surface_id}:{layer_id}");
    let ready = PENDING_RASTER_STATE.with(|cell| cell.borrow().as_ref().and_then(|surfaces| surfaces.get(surface_id)).is_some_and(|surface| surface.admits_upload()));
    if !ready {
        return Err(RasterUploadRefusal::Busy);
    }
    PENDING_RASTER_STATE.with(|cell| {
        let mut surfaces = cell.borrow_mut();
        let surface = surfaces.as_mut().and_then(|surfaces| surfaces.get_mut(surface_id)).ok_or(RasterUploadRefusal::Busy)?;
        match PreparedRasterReservation::try_reserve_source(key, source_identity.len()) {
            Ok(reservation) => {
                surface.admission = Some(reservation);
                Ok(())
            }
            Err(rejected) => Err(surface.park_refusal(rejected)),
        }
    })?;
    let (width, height, retained_source) = match dimensions() {
        Ok(dimensions) => dimensions,
        Err(retained_source) => return Err(refuse_raster_admission(surface_id, |reservation| reservation.reject_with_retained("raster source dimensions failed", Vec::new(), retained_source).into_content_refusal())),
    };
    let retained_source = PENDING_RASTER_STATE.with(|cell| {
        let mut surfaces = cell.borrow_mut();
        let surface = surfaces.as_mut().and_then(|surfaces| surfaces.get_mut(surface_id)).ok_or(RasterUploadRefusal::Busy)?;
        let reservation = surface.admission.take().ok_or(RasterUploadRefusal::Busy)?;
        match reservation.claim_with_retained(width, height, retained_source) {
            Ok((reservation, retained_source)) => {
                surface.admission = Some(reservation);
                Ok(retained_source)
            }
            Err(rejected) => Err(surface.park_refusal(rejected.into_content_refusal())),
        }
    })?;
    let Some(pixels) = decode(&retained_source) else {
        return Err(refuse_raster_admission(surface_id, |reservation| reservation.reject_with_retained("raster source decode failed", Vec::new(), retained_source).into_content_refusal()));
    };
    let expected = (width as usize).saturating_mul(height as usize).saturating_mul(4);
    if expected > RASTER_UPLOAD_BYTE_CAPACITY || pixels.len() != expected {
        return Err(refuse_raster_admission(surface_id, |reservation| reservation.reject_with_retained("decoded raster exceeded Canvas upload credits", pixels, retained_source).into_content_refusal()));
    }
    let admitted = PENDING_RASTER_STATE.with(|cell| cell.borrow_mut().as_mut().and_then(|surfaces| surfaces.get_mut(surface_id)).and_then(|surface| surface.admission.take()).map(|reservation| reservation.finalize(pixels, retained_source, width, height)));
    let (producer, published_key) = match admitted {
        Some(Ok(admitted)) => admitted,
        Some(Err(rejected)) => {
            PENDING_RASTER_STATE.with(|cell| {
                if let Some(surface) = cell.borrow_mut().as_mut().and_then(|surfaces| surfaces.get_mut(surface_id)) {
                    surface.rejected = Some(rejected);
                }
            });
            return Err(RasterUploadRefusal::Busy);
        }
        None => return Err(RasterUploadRefusal::Busy),
    };
    let accepted = PENDING_RASTER_STATE.with(|cell| {
        let mut surfaces = cell.borrow_mut();
        let Some(surface) = surfaces.as_mut().and_then(|surfaces| surfaces.get_mut(surface_id)) else { return false };
        match surface.queue.push_back(producer) {
            Ok(()) => true,
            Err(mut producer) => {
                producer.begin_close();
                surface.closing = Some(producer);
                false
            }
        }
    });
    if !accepted {
        return Err(RasterUploadRefusal::Busy);
    }
    Ok(published_key)
}

/// 🖼️ Parks `surface_id`'s in-flight admission as the refusal `reject` turns it into, answering the typed outcome.
fn refuse_raster_admission(surface_id: &str, reject: impl FnOnce(PreparedRasterReservation) -> PreparedRasterRejected) -> RasterUploadRefusal {
    PENDING_RASTER_STATE.with(|cell| {
        let mut surfaces = cell.borrow_mut();
        let Some(surface) = surfaces.as_mut().and_then(|surfaces| surfaces.get_mut(surface_id)) else { return RasterUploadRefusal::Busy };
        let Some(reservation) = surface.admission.take() else { return RasterUploadRefusal::Busy };
        surface.park_refusal(reject(reservation))
    })
}
//#endregion Canvas2d

#[cfg(test)]
mod image_reference_tests {
    use super::*;

    #[test]
    fn canvas_linear_and_radial_gradients_share_constant_paint_rules() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("../../../../../📐️Canvas2dHost/🧪️tests/🧫️fixtures/🎨️paint/gradient-constant.json")).unwrap();
        for row in cases.as_array().unwrap() {
            let layer: CanvasLayer = serde_json::from_value(serde_json::json!({"fill": row["fill"]})).unwrap();
            let expected: Option<Vec<f64>> = serde_json::from_value(row["expected"].clone()).unwrap();
            let actual = constant_scene_gradient(layer.fill.as_ref().unwrap(), 1.0);
            assert_eq!(actual, expected.as_deref().map(|rgba| scene_rgba(Some(rgba), 1.0)), "{}", row["id"]);
        }
    }

    #[test]
    fn canvas_image_reference_is_a_scene_node() {
        let layer: CanvasLayer = serde_json::from_str(r#"{"id":"image","kind":"image","image":{"assetId":"asset","width":8,"height":4}}"#).unwrap();
        assert_eq!(layer.image.as_ref().and_then(|image| image.asset_id.as_deref()), Some("asset"));
        assert!(canvas_layer_is_scene_node(&layer));
        let direct: CanvasLayer = serde_json::from_str(r#"{"image":{"src":"data:image/png;base64,AA=="}}"#).unwrap();
        assert!(canvas_layer_is_scene_node(&direct));
        let empty: CanvasLayer = serde_json::from_str(r#"{"image":{"assetId":"","src":""}}"#).unwrap();
        assert!(!canvas_layer_is_scene_node(&empty));
    }
}
