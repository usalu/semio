//! 🏔️ The terrain overlays of a World3d viewport: load status with retry and cancel, the legend and the measure readout.

use super::*;
use semio_os_infinite_world_scene::{surface_load_status, surface_measure, TerrainOverlayAction};
use semio_ui_wgpu_widget_kit::draw_text_overlay;

const MARGIN: f32 = 8.0;
const PADDING: f32 = 6.0;
const SWATCH: f32 = 10.0;
const PROFILE_WIDTH: f32 = 256.0;
const PROFILE_HEIGHT: f32 = 72.0;
const MEASURE_TOP: f32 = 64.0;
const MEASURE_COLOUR: [f32; 4] = [1.0, 0.25, 0.0, 1.0];

type Context<'a, 'b> = &'a mut semio_ui_wgpu_widget_kit::WidgetContext<'b, ActionDescriptor>;

#[derive(Default)]
struct TerrainPanel {
    lines: Vec<(String, Option<[u8; 3]>, bool)>,
    profile: Vec<[f32; 4]>,
    button: Vec<(String, TerrainOverlayAction)>,
}

impl TerrainPanel {
    fn text(&mut self, text: String) {
        if !text.is_empty() {
            self.lines.push((text, None, false));
        }
    }

    fn size(&self, ctx: Context<'_, '_>) -> (f32, f32) {
        let size = ctx.theme.font_size_small;
        let row = size + PADDING;
        let lines = self.lines.iter().map(|(text, swatch, _)| ctx.atlas.measure_text(text, size).0 + swatch.map_or(0.0, |_| SWATCH + PADDING)).fold(0.0_f32, f32::max);
        let buttons = self.button.iter().map(|(text, _)| ctx.atlas.measure_text(text, size).0 + 2.0 * PADDING).fold(0.0_f32, f32::max);
        let profile = if self.profile.is_empty() { (0.0, 0.0) } else { (PROFILE_WIDTH, PROFILE_HEIGHT + PADDING) };
        (lines.max(buttons).max(profile.0) + 2.0 * PADDING, (self.lines.len() + self.button.len()) as f32 * row + profile.1 + 2.0 * PADDING)
    }

    fn paint(self, ctx: Context<'_, '_>, x: f32, y: f32, buttons: &mut Vec<(Rect, TerrainOverlayAction)>) -> Rect {
        let (width, height) = self.size(ctx);
        let theme = ctx.theme;
        let size = theme.font_size_small;
        let row = size + PADDING;
        ctx.draw.push_rounded_overlay([x, y, width, height], Rgba::new(theme.panel.r, theme.panel.g, theme.panel.b, 0.9), theme.border_radius.min(4.0));
        let (left, mut top) = (x + PADDING, y + PADDING);
        for (text, swatch, alert) in &self.lines {
            let mut at = left;
            if let Some([r, g, b]) = *swatch {
                ctx.draw.push_solid_overlay([at - 1.0, top + 1.0, SWATCH + 2.0, SWATCH + 2.0], theme.text);
                ctx.draw.push_solid_overlay([at, top + 2.0, SWATCH, SWATCH], Rgba::from_srgb8(r, g, b, 255));
                at += SWATCH + PADDING;
            }
            draw_text_overlay(ctx, text, at, top + size, size, if *alert { theme.error } else { theme.text });
            top += row;
        }
        if !self.profile.is_empty() {
            ctx.draw.push_line_overlay(left, top, left, top + PROFILE_HEIGHT, theme.text_muted, 1.0);
            ctx.draw.push_line_overlay(left, top + PROFILE_HEIGHT, left + PROFILE_WIDTH, top + PROFILE_HEIGHT, theme.text_muted, 1.0);
            for [x0, y0, x1, y1] in &self.profile {
                ctx.draw.push_line_overlay(left + x0, top + y0, left + x1, top + y1, theme.text, 2.0);
            }
            top += PROFILE_HEIGHT + PADDING;
        }
        for (text, action) in self.button {
            let rect = Rect::new(left, top, ctx.atlas.measure_text(&text, size).0 + 2.0 * PADDING, row - 2.0);
            ctx.draw.push_rounded_overlay([rect.x, rect.y, rect.w, rect.h], Rgba::new(theme.background.r, theme.background.g, theme.background.b, 1.0), theme.border_radius.min(4.0));
            draw_text_overlay(ctx, &text, rect.x + PADDING, rect.y + size, size, theme.text);
            buttons.push((rect, action));
            top += row;
        }
        Rect::new(x, y, width, height)
    }
}

fn load_panel(state: &mut World3dState, locale: &str) -> Option<TerrainPanel> {
    let mut status = state.terrain.terrain_load_status()?;
    if let surface_load_status::TerrainLoadStatus::Tiles(counts) = &mut status {
        counts.stroke_limited = state.authority.interaction_authority.as_ref().is_some_and(|authority| authority.terrain_stroke_limited);
    }
    let notice = surface_load_status::terrain_load_notice(status, locale);
    let mut panel = TerrainPanel::default();
    panel.text(notice.progress);
    if !notice.alert.is_empty() {
        panel.lines.push((notice.alert, None, true));
    }
    if panel.lines.is_empty() {
        return None;
    }
    state.overlay.terrain_accessibility.push(("terrain-load", "status", panel.lines.iter().map(|line| line.0.as_str()).collect::<Vec<_>>().join(" "), true));
    if notice.retry {
        panel.button.push((surface_load_status::terrain_load_action_label(true, locale), TerrainOverlayAction::Retry));
    }
    if notice.cancel && state.terrain.terrain_measure_grid().is_none() {
        panel.button.push((surface_load_status::terrain_load_action_label(false, locale), TerrainOverlayAction::Cancel));
    }
    Some(panel)
}

fn legend_panel(state: &mut World3dState, locale: &str) -> Option<TerrainPanel> {
    let legend = state.terrain.terrain_legend(locale)?;
    let mut panel = TerrainPanel::default();
    panel.text(legend.title);
    panel.lines.extend(legend.entries.into_iter().rev().map(|entry| (entry.text, Some(entry.colour), false)));
    panel.text(legend.note.unwrap_or_default());
    state.overlay.terrain_accessibility.push(("terrain-legend", "group", panel.lines.iter().map(|line| line.0.as_str()).collect::<Vec<_>>().join("; "), false));
    Some(panel)
}

fn measure_panel(state: &mut World3dState, locale: &str) -> Option<TerrainPanel> {
    use surface_measure::TerrainMeasureWord as Word;
    if !state.terrain.terrain_measure_active() {
        if let Some(authority) = state.authority.interaction_authority.as_mut() {
            authority.terrain_measure.clear();
        }
        return None;
    }
    let measure = state.authority.interaction_authority.as_ref()?.terrain_measure;
    let word = |word| surface_measure::terrain_measure_word(word, locale);
    let mut panel = TerrainPanel::default();
    panel.text(word(Word::Panel));
    let Some(grid) = state.terrain.terrain_measure_grid() else {
        panel.text(word(Word::Streamed));
        state.overlay.terrain_accessibility.push(("terrain-measure", "status", word(Word::Streamed), true));
        return Some(panel);
    };
    let point = |name: &str, at| surface_measure::terrain_measure_point(name, at, surface_measure::terrain_elevation_at(grid, at), locale);
    let mut spoken = vec![word(match (measure.from, measure.to) {
        (_, Some(_)) => Word::Third,
        (Some(_), None) => Word::Second,
        (None, None) => Word::First,
    })];
    let pointer = measure.pointer.map(|at| point(&word(Word::Pointer), at));
    spoken.extend(measure.from.map(|at| point("A", at)));
    spoken.extend(measure.to.map(|at| point("B", at)));
    let result = measure.from.zip(measure.to).and_then(|(from, to)| surface_measure::terrain_measurement(grid, from, to));
    let mut visible = spoken.clone();
    if let Some(pointer) = &pointer {
        visible.insert(1, pointer.clone());
    }
    for line in visible {
        panel.text(line);
    }
    if let Some(result) = &result {
        for (label, value) in surface_measure::terrain_measure_rows(result, locale) {
            spoken.push(format!("{label}: {value}"));
            panel.text(format!("{label}: {value}"));
        }
        if let (Some(low), Some(high)) = (result.minimum, result.maximum) {
            spoken.push(surface_measure::terrain_measure_summary(result, locale));
            panel.text(format!("{}: {} – {}", word(Word::Profile), surface_measure::terrain_measure_metres(Some(low), locale), surface_measure::terrain_measure_metres(Some(high), locale)));
            let span = (high - low).max(1.0);
            let x = |distance: f64| if result.distance > 0.0 { (distance / result.distance) as f32 * PROFILE_WIDTH } else { 0.0 };
            let y = |elevation: f64| PROFILE_HEIGHT - 4.0 - ((elevation - low) / span) as f32 * (PROFILE_HEIGHT - 8.0);
            panel.profile = result.profile.iter().map(|&[a, from, b, to]| [x(a), y(from), x(b), y(to)]).collect();
        }
    }
    if measure.from.is_some() {
        panel.button.push((word(Word::Clear), TerrainOverlayAction::ClearMeasure));
    }
    state.overlay.terrain_accessibility.push(("terrain-measure", "status", spoken.join(" "), true));
    if let Some(pointer) = pointer {
        state.overlay.terrain_accessibility.push(("terrain-measure::pointer", "paragraph", pointer, false));
    }
    Some(panel)
}

/// 📐️ Draws the measured line along the surface and a post on each picked point into the scene pass.
pub(super) fn append_terrain_measure_lines(state: &World3dState, lines: &mut Vec<LineVertex3d>) {
    let Some(measure) = state.authority.interaction_authority.as_ref().map(|authority| authority.terrain_measure) else { return };
    let (Some(from), Some(grid)) = (measure.from, state.terrain.terrain_measure_grid()) else { return };
    let distance = measure.to.map_or(0.0, |to| surface_measure::terrain_distance_metres(from, to));
    let bias = (distance * 0.002).max(0.5) as f32;
    let vertex = |at: [f64; 2], elevation: f64, lift: f32| state.terrain.terrain_world_position(at, elevation).map(|[x, y, z]| LineVertex3d { position: [x, y, z + lift], color: MEASURE_COLOUR });
    let post = (distance * 0.03).max(20.0) as f32;
    for at in [Some(from), measure.to].into_iter().flatten() {
        let Some(elevation) = surface_measure::terrain_elevation_at(grid, at) else { continue };
        if let Some((foot, head)) = vertex(at, elevation, bias).zip(vertex(at, elevation, post)) {
            lines.extend([foot, head]);
        }
    }
    let Some(to) = measure.to else { return };
    let Some(result) = surface_measure::terrain_measurement(grid, from, to).filter(|result| result.distance > 0.0) else { return };
    for [a, low, b, high] in result.profile {
        let at = |along: f64| {
            let fraction = along / result.distance;
            [from[0] + (to[0] - from[0]) * fraction, from[1] + (to[1] - from[1]) * fraction]
        };
        if let Some((start, end)) = vertex(at(a), low, bias).zip(vertex(at(b), high, bias)) {
            lines.extend([start, end]);
        }
    }
}

/// 👁️ Draws the heights of the open stroke over the unchanged surface, so lowered ground stays visible.
pub(super) fn paint_world3d_terrain_stroke_preview(ctx: Context<'_, '_>, state: &World3dState, view_proj: &[f32; 16], inner: Rect) {
    let Some(samples) = state.authority.interaction_authority.as_ref().and_then(|authority| authority.terrain_press_samples()) else { return };
    let screen = |[x, y, z]: [f32; 3]| {
        let [clip_x, clip_y, _, clip_w]: [f32; 4] = std::array::from_fn(|row| view_proj[row] * x + view_proj[row + 4] * y + view_proj[row + 8] * z + view_proj[row + 12]);
        (clip_w > 0.0).then(|| [inner.x + (clip_x / clip_w + 1.0) * 0.5 * inner.w, inner.y + (1.0 - clip_y / clip_w) * 0.5 * inner.h])
    };
    ctx.draw.push_scissor(inner);
    for [from, to] in state.terrain.terrain_stroke_preview_segments(samples) {
        if let Some(([x0, y0], [x1, y1])) = screen(from).zip(screen(to)) {
            ctx.draw.push_line_overlay(x0, y0, x1, y1, ctx.theme.text, 1.0);
        }
    }
    ctx.draw.pop_scissor();
}

/// 🚦️ Applies the retry or cancel press of the previous frames.
pub(super) fn apply_terrain_load_request(state: &mut World3dState) {
    match state.authority.interaction_authority.as_mut().and_then(|authority| authority.terrain_load_request.take()) {
        Some(TerrainOverlayAction::Retry) => state.terrain.retry_terrain_load(),
        Some(TerrainOverlayAction::Cancel) => state.terrain.cancel_terrain_load(),
        Some(TerrainOverlayAction::ClearMeasure) | None => {}
    }
}

/// 🎨️ Paints the status at the top, the legend at the lower right and the measure readout at the upper left, and records their pointer targets and accessible text.
pub(super) fn paint_world3d_terrain_overlay(ctx: Context<'_, '_>, state: &mut World3dState, inner: Rect) {
    let locale = state.session.modelling_locale;
    state.overlay.terrain_accessibility.clear();
    let mut buttons = Vec::new();
    state.terrain.terrain_measure_panel = None;
    ctx.draw.push_scissor(inner);
    if let Some(panel) = load_panel(state, locale) {
        let (width, _) = panel.size(ctx);
        panel.paint(ctx, inner.x + ((inner.w - width) * 0.5).max(MARGIN), inner.y + MARGIN, &mut buttons);
    }
    if let Some(panel) = legend_panel(state, locale) {
        let (width, height) = panel.size(ctx);
        panel.paint(ctx, inner.x + inner.w - width - MARGIN, inner.y + inner.h - height - MARGIN, &mut buttons);
    }
    if let Some(panel) = measure_panel(state, locale) {
        state.terrain.terrain_measure_panel = Some(panel.paint(ctx, inner.x + MARGIN, inner.y + MEASURE_TOP, &mut buttons));
    }
    ctx.draw.pop_scissor();
    state.terrain.terrain_overlay_buttons = buttons;
}
