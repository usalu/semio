//! 🖼️ Icon render scene frame, layout and chrome.

use super::*;
use semio_renderer_wgpu_icon_export::request::*;

#[cfg(not(target_os = "wasi"))]
#[path = "🖼️svg-pane/🦀️.rs"]
pub mod svg_panes;

//#region IconRender
fn render_icon_render_empty(bounds: Rect, ctx: &mut FrameworkWidgetContext<'_>, message: &str) {
    let theme = ctx.theme;
    let size = theme.font_size_body;
    let width = ctx.atlas.measure_text(message, size).0;
    draw_text(ctx, message, bounds.x + (bounds.w - width) * 0.5, bounds.y + bounds.h * 0.5, size, theme.text_muted);
}

fn icon_render_footer_layout(bounds: Rect, footer: Option<&str>, atlas: &mut semio_ui_text::FontAtlas, size: f32) -> (f32, Vec<std::ops::Range<usize>>) {
    let Some(footer) = footer.filter(|footer| !footer.is_empty()) else { return (0.0, Vec::new()) };
    let lines = atlas.wrap_lines(footer, (bounds.w - 24.0).max(0.0), size);
    (lines.len() as f32 * semio_ui_text::line_height(size) + 8.0, lines)
}

fn icon_render_frame(bounds: Rect, width: f64, height: f64, footer_height: f32) -> Rect {
    let width = width.max(1.0) as f32;
    let height = height.max(1.0) as f32;
    let body_height = (bounds.h - footer_height).max(0.0);
    let scale = (bounds.w / width).min(body_height / height).max(0.0);
    Rect::new(bounds.x + (bounds.w - width * scale) * 0.5, bounds.y + (body_height - height * scale) * 0.5, width * scale, height * scale)
}

fn icon_render_content_frame(frame: Rect, border: f32) -> Rect {
    frame.inset(border)
}

/// 🏷️ The dimensions chip of React's `IconShotFrame`: its glass box, the inline-start rule of a rectangle, the box of its one label line and the label as cut to that box.
struct IconRenderBadge {
    bounds: Rect,
    rule: Option<Rect>,
    text: Rect,
    label: String,
}

fn icon_render_badge_label(width: f64, height: f64) -> String {
    format!("{}×{}", width.round() as i64, height.round() as i64)
}

/// ✂️ CSS `text-overflow: ellipsis` of one mono line.
fn icon_render_badge_truncate(label: &str, width: f32, size: f32, atlas: &mut semio_ui_text::FontAtlas) -> String {
    if atlas.measure_text_face(TextFace::Mono, label, size).0 <= width {
        return label.to_owned();
    }
    let mut kept = label.to_owned();
    while kept.pop().is_some() {
        let candidate = format!("{kept}…");
        if atlas.measure_text_face(TextFace::Mono, &candidate, size).0 <= width {
            return candidate;
        }
    }
    String::new()
}

/// 📐️ A rectangle puts the chip in the bottom inline-end corner of the content; an ellipse spans its bottom and centres a label at most 60 % wide.
fn icon_render_badge_layout(content: Rect, label: &str, shape: &str, inline: ui_contract::FlowInline, atlas: &mut semio_ui_text::FontAtlas, theme: &Theme) -> IconRenderBadge {
    let size = theme.font_size_tiny;
    let padding = theme.padding_standard;
    let hair = theme.stroke_hairline;
    let line = semio_ui_text::line_height(size);
    let natural = atlas.measure_text_face(TextFace::Mono, label, size).0;
    let ellipse = shape == "ellipse";
    let mirrored = inline.is_rtl();
    let (width, height, leading, label_width) = if ellipse {
        let inner = (content.w - 2.0 * padding).max(0.0);
        let label_width = natural.min(inner * 0.6);
        (content.w, hair + line + padding, padding + (inner - label_width) * 0.5, label_width)
    } else {
        let width = (hair + 2.0 * padding + natural).min(content.w);
        (width, hair + line, if mirrored { padding } else { hair + padding }, natural.min((width - hair - 2.0 * padding).max(0.0)))
    };
    let bounds = Rect::new(if mirrored { content.x } else { content.x + content.w - width }, content.y + content.h - height, width, height);
    let rule = (!ellipse).then(|| Rect::new(if mirrored { bounds.x + width - hair } else { bounds.x }, bounds.y + hair, hair, height - hair));
    IconRenderBadge { bounds, rule, text: Rect::new(bounds.x + leading, bounds.y + hair, label_width, line), label: icon_render_badge_truncate(label, label_width, size, atlas) }
}

/// 🥚️ Pixel rows of `area` inside the ellipse inscribed in `ellipse`; glass regions have no elliptical mask of their own.
fn icon_render_ellipse_bands(ellipse: Rect, area: Rect) -> Vec<[u32; 4]> {
    let (rx, ry) = (ellipse.w * 0.5, ellipse.h * 0.5);
    let (cx, cy) = (ellipse.x + rx, ellipse.y + ry);
    (area.y.max(0.0).floor() as u32..(area.y + area.h).max(0.0).ceil() as u32)
        .filter_map(|row| {
            let dy = (row as f32 + 0.5 - cy) / ry.max(f32::EPSILON);
            let half = rx * (1.0 - dy * dy).max(0.0).sqrt();
            let start = (cx - half).max(0.0).round() as u32;
            let end = (cx + half).max(0.0).round() as u32;
            (end > start).then(|| [start, row, end - start, 1])
        })
        .collect()
}

fn with_icon_render_mask(ctx: &mut FrameworkWidgetContext<'_>, frame: Rect, shape: &str, paint: impl FnOnce(&mut FrameworkWidgetContext<'_>)) {
    ctx.draw.push_scissor(frame);
    let first_layer = ctx.draw.layers.len().saturating_sub(1);
    let first_instance = ctx.draw.layers.last().map_or(0, |layer| layer.ui_instances.len());
    paint(ctx);
    if shape == "ellipse" {
        for (index, layer) in ctx.draw.layers.iter_mut().enumerate().skip(first_layer) {
            for instance in layer.ui_instances.iter_mut().skip(if index == first_layer { first_instance } else { 0 }) {
                instance.clip_ellipse = [frame.x, frame.y, frame.w, frame.h];
            }
        }
    }
    ctx.draw.pop_scissor();
}

/// 🪟️ Paints the export-derived SVG texture or the shaded GLB preview inside the shot frame.
pub fn render_icon_render(scene: &UiComponentSceneNode, bounds: Rect, ctx: &mut FrameworkWidgetContext<'_>, hosts: &mut SceneEngineHosts<'_>) {
    let Some(icon_render) = &scene.icon_render else {
        #[cfg(not(target_os = "wasi"))]
        svg_panes::cancel(&scene.host_id);
        return render_icon_render_empty(bounds, ctx, hosts.chrome_labels.icon_render.empty_scene);
    };
    #[cfg(not(target_os = "wasi"))]
    let cached = svg_panes::existing(&scene.host_id, &icon_render.request_json);
    #[cfg(target_os = "wasi")]
    let cached: Option<(std::sync::Arc<IconRenderRequestFields>, ())> = None;
    let request = if let Some((request, _)) = &cached {
        request.clone()
    } else {
        let Ok(request) = serde_json::from_str::<IconRenderRequestFields>(&icon_render.request_json) else {
            #[cfg(not(target_os = "wasi"))]
            svg_panes::cancel(&scene.host_id);
            return render_icon_render_empty(bounds, ctx, hosts.chrome_labels.icon_render.empty_scene);
        };
        std::sync::Arc::new(request)
    };

    let asset_url = match request.single_asset_url() {
        Ok(url) => url,
        Err(_) => return render_icon_render_empty(bounds, ctx, icon_render_status_message(IconRenderStatus::Failed, hosts.chrome_labels.icon_render).unwrap_or(hosts.chrome_labels.icon_render.empty_scene)),
    };

    let shape = request.shape.clone().unwrap_or_else(|| "rectangle".into());
    let (footer_height, _) = icon_render_footer_layout(bounds, icon_render.footer.as_deref(), ctx.atlas, ctx.theme.font_size_small);
    let frame = icon_render_frame(bounds, request.width, request.height, footer_height);
    let content_frame = icon_render_content_frame(frame, ctx.theme.stroke_hairline);

    #[cfg(not(target_os = "wasi"))]
    if matches!(request.format, IconRenderFormat::Svg) {
        use svg_panes::Paint;
        let fitted = icon_render_frame(content_frame, request.width, request.height, 0.0);
        let scale = ctx.atlas.raster_scale();
        let pixels = ((fitted.w * scale).round() as u32, (fitted.h * scale).round() as u32);
        let (drawing, percent, status) = match svg_panes::observe(&scene.host_id, &icon_render.request_json, pixels) {
            Paint::Ready(shown) => (Some(shown), None, None),
            Paint::Rendering(stale) => (stale, None, Some((IconRenderStatus::Rendering, ctx.theme.text_muted))),
            Paint::Drawing(percent, stale) => (stale, Some(percent), Some((IconRenderStatus::Rendering, ctx.theme.text_muted))),
            Paint::Failed => (None, None, Some((IconRenderStatus::Failed, ctx.theme.error))),
        };
        with_icon_render_mask(ctx, fitted, &shape, |ctx| {
            ctx.draw.push_solid([fitted.x, fitted.y, fitted.w, fitted.h], Rgba::new(1.0, 1.0, 1.0, 1.0));
        });
        if let Some(shown) = drawing {
            let preview = icon_render_frame(content_frame, f64::from(shown.width), f64::from(shown.height), 0.0);
            ctx.draw.begin_srgb_paint();
            ctx.draw.push_raster_quad(&shown.key, [preview.x, preview.y, preview.w, preview.h], [0.0, 0.0, 1.0, 1.0], 1.0);
            ctx.draw.end_srgb_paint();
        }
        if let Some((status, color)) = status {
            if let Some(message) = icon_render_status_message(status, hosts.chrome_labels.icon_render) {
                let progress = percent.map(|percent| format!("{message} {percent}%"));
                with_icon_render_mask(ctx, content_frame, &shape, |ctx| render_icon_render_status(ctx, content_frame, progress.as_deref().unwrap_or(message), color));
            }
        }
        paint_icon_render_chrome(ctx, bounds, frame, &request, &shape, hosts.chrome_labels.inline, icon_render.footer.as_deref());
        return;
    }
    #[cfg(not(target_os = "wasi"))]
    svg_panes::cancel(&scene.host_id);
    let asset_url = crate::mesh_assets::mesh_asset_transport_url(asset_url);
    let mesh_id = if asset_url.starts_with("data:") { "mesh:icon-render-subject".to_owned() } else { semio_plugin::world3d_mesh_id_from_url(&asset_url) };
    let surface_id = scene.surface_id.clone();
    let controller_id = scene.controller_id.clone();
    let Some(state) = hosts.world3d_states.get_or_insert_with(scene.host_id.clone(), || infinite_world::world::World3dState::new(surface_id, controller_id)) else {
        return render_icon_render_empty(bounds, ctx, hosts.chrome_labels.icon_render.empty_scene);
    };
    let subject_bounds = state.mesh_lease(&mesh_id).and_then(|mesh| mesh.aabb().ok());
    let synthetic_scene = icon_render_world_component_scene(
        &request,
        &asset_url,
        &mesh_id,
        subject_bounds,
        f64::from(content_frame.w) / request.width.max(1.0),
        scene.host_id.clone(),
        scene.surface_id.clone(),
        scene.controller_id.clone(),
    );

    infinite_world::world::render_world_3d(&synthetic_scene, content_frame, ctx, state, hosts.world_resources, icon_render_shadow_profile(&request));
    let source_handle = if asset_url.starts_with("data:") { format!("asset:inline:{mesh_id}") } else { asset_url.clone() };
    let status = icon_render_subject_status(state, &mesh_id, &source_handle);
    if let Some(message) = icon_render_status_message(status, hosts.chrome_labels.icon_render) {
        let color = if status == IconRenderStatus::Failed { ctx.theme.error } else { ctx.theme.text_muted };
        with_icon_render_mask(ctx, content_frame, &shape, |ctx| render_icon_render_status(ctx, content_frame, message, color));
    }
    paint_icon_render_chrome(ctx, bounds, frame, &request, &shape, hosts.chrome_labels.inline, icon_render.footer.as_deref());
}

/// 🖼️ The three states React's `IconRenderHost` shows, resolved from the ONE subject mesh's residency.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum IconRenderStatus {
    Ready,
    Rendering,
    Failed,
}

/// 🖼️ `Ready` once the subject's GLB lease is published (the frame now draws real geometry),
/// `Failed` when the state recorded a snapshot/capacity fault while it was still missing, else
/// `Rendering` — the asset lane is still fetching or decoding it. Takes the two predicates rather
/// than the state so the three-way mapping is testable without a live `World3dState`.
fn icon_render_status(mesh_resident: bool, faulted: bool) -> IconRenderStatus {
    if mesh_resident {
        IconRenderStatus::Ready
    } else if faulted {
        IconRenderStatus::Failed
    } else {
        IconRenderStatus::Rendering
    }
}

fn icon_render_subject_status(state: &infinite_world::world::World3dState, mesh_id: &str, url: &str) -> IconRenderStatus {
    icon_render_status(state.mesh_lease(mesh_id).is_some(), state.snapshot_fault().is_some() || infinite_world::world::world3d_asset_url_missed(&state.assets, url))
}

fn icon_render_status_message(status: IconRenderStatus, labels: IconRenderChromeLabels) -> Option<&'static str> {
    match status {
        IconRenderStatus::Ready => None,
        IconRenderStatus::Rendering => Some(labels.rendering),
        IconRenderStatus::Failed => Some(labels.failed),
    }
}

/// 🖼️ Centres one status line inside the shot frame, over the (empty) world draw — React puts the
/// same text inside `IconShotFrame`, not beside it.
fn render_icon_render_status(ctx: &mut FrameworkWidgetContext<'_>, frame: Rect, message: &str, color: Rgba) {
    let size = ctx.theme.font_size_body;
    let (width, height) = ctx.atlas.measure_text(message, size);
    draw_text(ctx, message, frame.x + (frame.w - width) * 0.5, frame.y + (frame.h + height) * 0.5, size, color);
}

/// 🖼️ React's `IconShotFrame`: a hairline emphasized frame, the dimensions chip in window chip glass and the optional footer caption.
fn paint_icon_render_chrome(ctx: &mut FrameworkWidgetContext<'_>, bounds: Rect, frame: Rect, request: &IconRenderRequestFields, shape: &str, inline: ui_contract::FlowInline, footer: Option<&str>) {
    let theme = ctx.theme;
    let hair = theme.stroke_hairline;
    if shape == "ellipse" {
        let centre = [frame.x + frame.w * 0.5, frame.y + frame.h * 0.5];
        let outer = [frame.w * 0.5, frame.h * 0.5];
        let inner = [(outer[0] - hair).max(0.0), (outer[1] - hair).max(0.0)];
        let point = |angle: f32, radius: [f32; 2]| [centre[0] + radius[0] * angle.cos(), centre[1] + radius[1] * angle.sin()];
        for segment in 0..128 {
            let start = std::f32::consts::TAU * segment as f32 / 128.0;
            let end = std::f32::consts::TAU * (segment + 1) as f32 / 128.0;
            ctx.draw.push_triangle_fan(&[point(start, outer), point(end, outer), point(end, inner), point(start, inner)], theme.border_emphasized);
        }
    } else {
        ctx.draw.push_solid([frame.x, frame.y, frame.w, hair], theme.border_emphasized);
        ctx.draw.push_solid([frame.x, frame.y + frame.h - hair, frame.w, hair], theme.border_emphasized);
        ctx.draw.push_solid([frame.x, frame.y, hair, frame.h], theme.border_emphasized);
        ctx.draw.push_solid([frame.x + frame.w - hair, frame.y, hair, frame.h], theme.border_emphasized);
    }

    let content = icon_render_content_frame(frame, hair);
    let badge = icon_render_badge_layout(content, &icon_render_badge_label(request.width, request.height), shape, inline, ctx.atlas, theme);
    let ellipse = shape == "ellipse";
    with_icon_render_mask(ctx, content, shape, |ctx| {
        let Rect { x, y, w, h } = badge.bounds;
        let banded = ellipse && ctx.draw.begin_scanline_clip(&icon_render_ellipse_bands(content, badge.bounds));
        let glass = ctx.draw.push_glass([x, y, w, h], 0.0, theme.chip_glass(Level::Window));
        if banded {
            ctx.draw.end_clip();
        }
        ctx.draw.begin_glass_content(glass);
        ctx.draw.push_solid([x, y, w, hair], theme.border_normal);
        if let Some(rule) = badge.rule {
            ctx.draw.push_solid([rule.x, rule.y, rule.w, rule.h], theme.border_normal);
        }
        let size = theme.font_size_tiny;
        draw_text_face(ctx, TextFace::Mono, &badge.label, badge.text.x, badge.text.y + (badge.text.h + size) * 0.5, size, theme.text);
        ctx.draw.end_glass_content();
    });

    if let Some(footer) = footer {
        let footer_size = theme.font_size_small;
        let (height, lines) = icon_render_footer_layout(bounds, Some(footer), ctx.atlas, footer_size);
        let line_height = semio_ui_text::line_height(footer_size);
        for (index, range) in lines.into_iter().enumerate() {
            let text = &footer[range];
            let width = ctx.atlas.measure_text(text, footer_size).0;
            let baseline = bounds.y + bounds.h - height + index as f32 * line_height + (line_height + footer_size) * 0.5;
            draw_text(ctx, text, bounds.x + (bounds.w - width) * 0.5, baseline, footer_size, theme.text.with_alpha(0.6));
        }
    }
}

//#endregion IconRender

//#region IconRenderTests
pub use semio_renderer_wgpu_icon_export as icon_export;

#[cfg(test)]
#[path = "../../../🧪️tests/🔬️wgpu-icon-render/🦀️.rs"]
mod icon_render_tests;
//#endregion IconRenderTests
