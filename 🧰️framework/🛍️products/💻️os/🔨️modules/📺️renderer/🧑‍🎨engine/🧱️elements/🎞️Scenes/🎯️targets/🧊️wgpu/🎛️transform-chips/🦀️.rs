//! 🎛️ Paints the free transform and crop controls of a paint-2d surface and records their rects for the pointer.

use super::*;
use semio_renderer_wgpu_engine_board::paint2d::chips::{paint2d_transform_chip_focus, paint2d_transform_chips, stage_paint2d_transform_chips, transform_chip_layout};
use semio_ui_wgpu_widget_kit::draw_text;

/// 🖌️ Draws the row over the surface, the keyboard's control ringed; `false` when the frame has no room for it.
pub fn paint_paint2d_transform_chips(scene: &UiComponentSceneNode, bounds: Rect, ctx: &mut FrameworkWidgetContext<'_>, german: bool) -> bool {
    let chips = paint2d_transform_chips(scene);
    if chips.is_empty() {
        stage_paint2d_transform_chips(&scene.host_id, german, Vec::new());
        return true;
    }
    if ctx.draw.try_reserve_retained_items(128).is_err() {
        return false;
    }
    let theme = *ctx.theme;
    let sizes: Vec<(f32, f32)> = chips.iter().map(|chip| ctx.atlas.measure_text(chip.label(german), theme.font_size_small)).collect();
    let widths: Vec<f32> = sizes.iter().map(|size| size.0 + 2.0 * theme.padding_standard).collect();
    let rects = transform_chip_layout(&widths, bounds, theme.control_height, theme.gap_standard);
    let focus = paint2d_transform_chip_focus(&scene.host_id);
    for ((chip, rect), size) in chips.iter().zip(&rects).zip(&sizes) {
        ctx.draw.push_rounded([rect.x, rect.y, rect.w, rect.h], theme.button, theme.border_radius);
        if focus == Some(*chip) {
            let (left, top, right, bottom) = (rect.x, rect.y, rect.x + rect.w, rect.y + rect.h);
            for [x0, y0, x1, y1] in [[left, top, right, top], [left, bottom, right, bottom], [left, top, left, bottom], [right, top, right, bottom]] {
                ctx.draw.push_line(x0, y0, x1, y1, theme.accent, 2.0);
            }
        }
        draw_text(ctx, chip.label(german), rect.x + theme.padding_standard, rect.y + (rect.h + size.1) * 0.5, theme.font_size_small, theme.text);
    }
    stage_paint2d_transform_chips(&scene.host_id, german, chips.into_iter().zip(rects).collect());
    true
}
