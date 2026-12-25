//! 🧭️ The map's always visible chrome: tile attribution, loading and failure notice with retry, scale bar, coordinate readout, measure line, focused handle name and legend.
//!
//! See `🧱️elements/🧭️TiledMapHost/🟦️.tsx`.

use super::*;
use semio_renderer_wgpu_engine_board::tiled_map::{map_chrome, stage_map_chrome_nodes, MapChromeNode, MapChromeRole};
use semio_ui_wgpu_widget_kit::draw_text;

const MAP_CHROME_RESERVE_ITEMS: usize = 1024;

/// 🏷️ One text chip whose top left corner `place` derives from its size; answers the chip rect.
fn chip(ctx: &mut FrameworkWidgetContext<'_>, text: &str, color: Rgba, place: impl FnOnce(f32, f32) -> (f32, f32)) -> Rect {
    let size = ctx.theme.font_size_small;
    let (width, height) = ctx.atlas.measure_text(text, size);
    let pad = ctx.theme.padding_standard * 0.5;
    let (x, y) = place(width + pad * 2.0, height + pad * 2.0);
    ctx.draw.push_rounded([x, y, width + pad * 2.0, height + pad * 2.0], ctx.theme.background, ctx.theme.border_radius);
    draw_text(ctx, text, x + pad, y + pad + height, size, color);
    Rect::new(x, y, width + pad * 2.0, height + pad * 2.0)
}

/// 🖌️ Paints the chrome of one drawing map surface over `bounds` and stages its texts, tile Retry button and credit links.
pub fn render_map_chrome(scene: &UiComponentSceneNode, bounds: Rect, ctx: &mut FrameworkWidgetContext<'_>, labels: SceneChromeLabels) {
    let Some(map) = scene.tiled_map.as_ref() else { return };
    let Some(chrome) = map_chrome(&scene.host_id, &map.render_mode, labels.german) else {
        stage_map_chrome_nodes(&scene.host_id, Vec::new());
        return;
    };
    if ctx.draw.try_reserve_retained_items(MAP_CHROME_RESERVE_ITEMS).is_err() {
        return;
    }
    let text = ctx.theme.text;
    let muted = ctx.theme.text_muted;
    let gap = ctx.theme.gap_standard * 0.5;
    let (left, right, top, bottom) = (bounds.x + gap, bounds.x + bounds.w - gap, bounds.y + gap, bounds.y + bounds.h - gap);
    ctx.draw.push_scissor(bounds);

    let mut credit_bottom = bottom;
    let mut nodes = Vec::new();
    for (index, (credit, url)) in chrome.credits.iter().enumerate().rev() {
        let rect = chip(ctx, credit, muted, |width, height| (right - width, credit_bottom - height));
        credit_bottom = rect.y;
        nodes.push(MapChromeNode { part: format!("credit.{index}"), role: MapChromeRole::Link, label: (*credit).to_string(), url: Some(*url), rect });
    }
    nodes.reverse();

    let mut left_bottom = bottom;
    if let Some((label, pixels)) = &chrome.scale {
        ctx.draw.push_rounded([left, left_bottom - 3.0, *pixels, 3.0], text, 0.0);
        left_bottom = chip(ctx, label, text, |_, height| (left, left_bottom - 3.0 - gap - height)).y - gap;
    }
    if let Some(readout) = &chrome.readout {
        let rect = chip(ctx, readout, text, |_, height| (left, left_bottom - height));
        let name = if labels.german { "Koordinaten" } else { "Coordinates" };
        nodes.push(MapChromeNode { part: "readout".into(), role: MapChromeRole::Text, label: format!("{name}: {readout}"), url: None, rect });
    }

    let mut left_top = top;
    for (part, role, line) in [("measure", MapChromeRole::Text, &chrome.measure), ("handle", MapChromeRole::Status, &chrome.handle)] {
        let Some(line) = line else { continue };
        let rect = chip(ctx, line, text, |_, _| (left, left_top));
        left_top = rect.y + rect.h + gap;
        nodes.push(MapChromeNode { part: part.into(), role, label: line.clone(), url: None, rect });
    }

    let mut notice_top = top;
    let mut status: Option<(String, Rect)> = None;
    for line in [chrome.tiles.loading_text(labels.german), chrome.tiles.failed_text(labels.german)].into_iter().flatten() {
        let rect = chip(ctx, &line, text, |width, _| (bounds.x + (bounds.w - width) * 0.5, notice_top));
        notice_top = rect.y + rect.h + gap;
        status = Some(match status {
            Some((said, area)) => {
                let x = area.x.min(rect.x);
                (format!("{said}. {line}"), Rect::new(x, area.y, (area.x + area.w).max(rect.x + rect.w) - x, rect.y + rect.h - area.y))
            }
            None => (line, rect),
        });
    }
    if let Some((label, rect)) = status {
        nodes.push(MapChromeNode { part: "status".into(), role: MapChromeRole::Status, label, url: None, rect });
    }
    if chrome.tiles.failed > 0 {
        let rect = chip(ctx, labels.map.retry, text, |width, _| (bounds.x + (bounds.w - width) * 0.5, notice_top));
        nodes.push(MapChromeNode { part: "tiles.retry".into(), role: MapChromeRole::Button, label: labels.map.retry.to_string(), url: None, rect });
    }
    stage_map_chrome_nodes(&scene.host_id, nodes);

    let mut legend_top = top;
    let swatch = ctx.theme.font_size_small;
    for (name, [r, g, b, a]) in &chrome.legend {
        let rect = chip(ctx, name, text, |width, _| (right - width, legend_top));
        ctx.draw.push_rounded([rect.x - gap - swatch, rect.y + (rect.h - swatch) * 0.5, swatch, swatch], Rgba { r: *r, g: *g, b: *b, a: *a }, ctx.theme.border_radius);
        legend_top = rect.y + rect.h + gap;
    }
    ctx.draw.pop_scissor();
}
