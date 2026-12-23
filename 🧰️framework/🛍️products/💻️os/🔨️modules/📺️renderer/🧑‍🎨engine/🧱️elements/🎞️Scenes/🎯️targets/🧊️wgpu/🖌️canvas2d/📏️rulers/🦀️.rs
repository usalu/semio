//! 📏️ The top and left rulers of a canvas2d surface: the wgpu twin of `drawCanvasRulersV1` (`📐️Canvas2dHost/📏️guides`). See [`super`].

use super::*;
use semio_renderer_wgpu_scene_state::CANVAS_RULER_THICKNESS_PX;

/// 📐️ The smallest `{1,2,5} × 10^k` document units at least 64 pixels wide on screen; twin of `canvasRulerStepV1`.
pub(super) fn canvas_ruler_step(zoom: f64) -> Option<f64> {
    if !(zoom > 0.0 && zoom.is_finite()) {
        return None;
    }
    let least = 64.0 / zoom;
    let decade = 10f64.powf(least.log10().floor());
    [1.0, 2.0, 5.0, 10.0].into_iter().find(|step| step * decade >= least * (1.0 - 1e-12)).map(|step| step * decade)
}

/// 🏷️ A tick value with just the decimals its step needs; twin of `canvasRulerLabelV1`.
pub(super) fn canvas_ruler_label(value: f64, step: f64) -> String {
    let decimals = (-(step.log10() + 1e-9).floor()).clamp(0.0, 8.0) as usize;
    format!("{value:.decimals$}")
}

/// 🖌️ Paints both strips, their ticks and labels and the pointer marker over the canvas at `inner`.
pub(super) fn paint_canvas_rulers(viewport: &Viewport, inner: Rect, order: &mut CanvasPaintOrder, ctx: &mut FrameworkWidgetContext<'_>) {
    let zoom = f64::from(viewport.zoom);
    let size = CANVAS_RULER_THICKNESS_PX as f32;
    let Some(step) = canvas_ruler_step(zoom).filter(|_| inner.w > size && inner.h > size) else { return };
    let (fill, ink) = (ctx.theme.canvas_clear, ctx.theme.text_muted);
    order.quad(ctx.draw);
    ctx.draw.push_solid([inner.x, inner.y, inner.w, size], fill);
    ctx.draw.push_solid([inner.x, inner.y, size, inner.h], fill);
    let minor = step / 5.0;
    let mut labels = Vec::new();
    for horizontal in [true, false] {
        let (origin, extent) = if horizontal { (f64::from(viewport.x), f64::from(inner.w)) } else { (f64::from(viewport.y), f64::from(inner.h)) };
        let centre = extent / 2.0;
        let world = |screen: f64| (origin + (screen - centre) / zoom) / minor;
        for index in (world(CANVAS_RULER_THICKNESS_PX) - 1e-9).ceil() as i64..=(world(extent) + 1e-9).floor() as i64 {
            let major = index % 5 == 0;
            let at = ((index as f64 * minor - origin) * zoom + centre).round() as f32 + 0.5;
            let length = if major { size } else { size / 4.0 };
            if horizontal {
                ctx.draw.push_line(inner.x + at, inner.y + size - length, inner.x + at, inner.y + size, ink, 1.0);
            } else {
                ctx.draw.push_line(inner.x + size - length, inner.y + at, inner.x + size, inner.y + at, ink, 1.0);
            }
            if major {
                labels.push((horizontal, at, canvas_ruler_label(index as f64 * minor, step)));
            }
        }
    }
    let (x, y) = (ctx.input.pointer_x, ctx.input.pointer_y);
    if inner.contains(x, y) {
        ctx.draw.push_line(x, inner.y, x, inner.y + size, ink, 2.0);
        ctx.draw.push_line(inner.x, y, inner.x + size, y, ink, 2.0);
    }
    order.vector();
    order.quad(ctx.draw);
    for (horizontal, at, label) in labels {
        if horizontal {
            draw_text(ctx, &label, inner.x + at + 2.0, inner.y + 10.0, 10.0, ink);
        } else {
            semio_ui_wgpu_widget_kit::draw_text_face_affine_on(ctx.draw, ctx.atlas, Default::default(), &label, (0.0, 8.0), 10.0, ink, [0.0, -1.0, 1.0, 0.0, inner.x + 2.0, inner.y + at - 2.0]);
        }
    }
    ctx.draw.push_solid([inner.x, inner.y, size, size], fill);
}
