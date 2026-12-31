//! 📈️ The chart window kit: lines and stacked columns lowered to canvas-2d layers, one axis per chart,
//! with a legend for two or more series. A chart is a picture only, so the window that shows it also
//! publishes the same figures as a table.
//!
//! 🎨️ Series take the fixed categorical order of a colour-vision-checked palette and a chart paints its
//! own light card, so it reads the same under every theme.

use semio_plugin_interaction::{ui_assembly_error, UiAssemblyResult};
use semio_plugin_window_transient::scene_surface;
use semio_ui_contract::{BuiltNode, SurfaceKind};
use semio_ui_scene::{Canvas2dFraming, Canvas2dScene};
use std::fmt::Write;

/// 🎨️ Categorical series colours, assigned in order and never cycled.
pub const CHART_SERIES_COLORS: [[u8; 3]; 8] = [[0x25, 0x7d, 0xe0], [0xf4, 0x72, 0x30], [0x00, 0xb8, 0x94], [0xf2, 0xa6, 0x00], [0xee, 0x7f, 0xac], [0x00, 0x8a, 0x17], [0x6a, 0x4c, 0xe2], [0xec, 0x46, 0x47]];
const INK: [u8; 3] = [0x19, 0x19, 0x19];
const MUTED: [u8; 3] = [0x66, 0x66, 0x66];
const GRID: [u8; 3] = [0xe4, 0xe4, 0xe4];
const CARD: [u8; 3] = [0xff, 0xff, 0xff];
const FONT: f64 = 12.0;
const GLYPH_ADVANCE_EM: f64 = 0.54;
const MARGIN_LEFT: f64 = 64.0;
const MARGIN_RIGHT: f64 = 16.0;
const MARGIN_TOP: f64 = 34.0;
const MARGIN_BOTTOM: f64 = 44.0;
const LEGEND_ROW: f64 = 18.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChartKind {
    Lines,
    StackedColumns,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChartSeries {
    pub label: String,
    pub values: Vec<f64>,
}

/// 📈️ One chart. Every series is sampled at the same positions; `x_ticks` names some of them. Past the
/// eighth series nothing is drawn, so a caller folds the rest into one series.
#[derive(Clone, Debug, PartialEq)]
pub struct ChartView {
    pub kind: ChartKind,
    pub x_title: String,
    pub y_title: String,
    pub x_ticks: Vec<(usize, String)>,
    pub series: Vec<ChartSeries>,
    pub width: f64,
    pub height: f64,
    pub decimal_comma: bool,
}

impl ChartView {
    fn samples(&self) -> usize {
        self.series.iter().map(|series| series.values.len()).max().unwrap_or(0)
    }

    /// 📏️ The value range the axis spans: nice bounds around the data, always including zero for columns.
    pub fn value_range(&self) -> (f64, f64) {
        let mut low = f64::INFINITY;
        let mut high = f64::NEG_INFINITY;
        if self.kind == ChartKind::StackedColumns {
            low = 0.0;
            high = (0..self.samples()).map(|index| self.series.iter().filter_map(|series| series.values.get(index)).map(|value| value.max(0.0)).sum::<f64>()).fold(0.0, f64::max);
        } else {
            for value in self.series.iter().flat_map(|series| series.values.iter().copied()).filter(|value| value.is_finite()) {
                low = low.min(value);
                high = high.max(value);
            }
        }
        if !low.is_finite() || !high.is_finite() {
            return (0.0, 1.0);
        }
        if high - low < 1e-9 {
            (low, high) = (low.min(0.0), low.max(0.0) + 1.0);
        }
        let step = chart_step(high - low);
        ((low / step).floor() * step, (high / step).ceil() * step)
    }
}

/// 📏️ The 1-2-5 step that divides `span` into about five intervals.
pub fn chart_step(span: f64) -> f64 {
    let raw = span.abs().max(1e-12) / 5.0;
    let magnitude = 10f64.powf(raw.log10().floor());
    [1.0, 2.0, 5.0, 10.0].into_iter().map(|factor| factor * magnitude).find(|step| *step >= raw * 0.999).unwrap_or(10.0 * magnitude)
}

/// 📉️ Reduces a line to at most `buckets` minimum and maximum pairs, keeping every extreme, as `(position, value)`.
pub fn chart_envelope(values: &[f64], buckets: usize) -> Vec<(f64, f64)> {
    if values.len() <= buckets.max(1) * 2 {
        return values.iter().enumerate().map(|(index, value)| (index as f64, *value)).collect();
    }
    let mut points = Vec::with_capacity(buckets * 2);
    for bucket in 0..buckets {
        let (start, end) = (bucket * values.len() / buckets, (bucket + 1) * values.len() / buckets);
        let Some(slice) = values.get(start..end).filter(|slice| !slice.is_empty()) else { continue };
        let (mut low, mut high) = (0, 0);
        for (index, value) in slice.iter().enumerate() {
            if *value < slice[low] {
                low = index;
            }
            if *value > slice[high] {
                high = index;
            }
        }
        for index in [low.min(high), low.max(high)] {
            points.push(((start + index) as f64, slice[index]));
        }
    }
    points
}

fn number(value: f64, decimal_comma: bool) -> String {
    let magnitude = value.abs();
    let decimals = if magnitude >= 100.0 || magnitude == 0.0 { 0 } else if magnitude >= 1.0 { 1 } else { 2 };
    let mut text = format!("{value:.decimals$}");
    if text.contains('.') {
        text = text.trim_end_matches('0').trim_end_matches('.').to_string();
    }
    if decimal_comma {
        text = text.replace('.', ",");
    }
    text
}

struct Layers(String);

impl Layers {
    fn open(&mut self) {
        self.0.push(if self.0.is_empty() { '[' } else { ',' });
    }

    fn color(rgb: [u8; 3]) -> String {
        let [red, green, blue] = rgb.map(|channel| f64::from(channel) / 255.0);
        format!("[{red:.4},{green:.4},{blue:.4},1]")
    }

    fn path(&mut self, id: &str, points: &[(f64, f64)], closed: bool, fill: Option<[u8; 3]>, stroke: Option<([u8; 3], f64)>) {
        if points.is_empty() {
            return;
        }
        self.open();
        let _ = write!(self.0, "{{\"id\":\"{id}\",\"kind\":\"path\",\"segments\":[");
        for (index, (x, y)) in points.iter().enumerate() {
            let kind = if index == 0 { "move" } else { "line" };
            let _ = write!(self.0, "{}{{\"kind\":\"{kind}\",\"to\":[{x:.1},{y:.1}]}}", if index == 0 { "" } else { "," });
        }
        if closed {
            self.0.push_str(",{\"kind\":\"close\"}");
        }
        self.0.push(']');
        if let Some(color) = fill {
            let _ = write!(self.0, ",\"fill\":{{\"kind\":\"solid\",\"color\":{}}}", Self::color(color));
        }
        if let Some((color, width)) = stroke {
            let _ = write!(self.0, ",\"stroke\":{{\"color\":{},\"width\":{width},\"cap\":\"round\",\"join\":\"round\",\"dash\":[]}}", Self::color(color));
        }
        self.0.push('}');
    }

    fn rect(&mut self, id: &str, x0: f64, y0: f64, x1: f64, y1: f64, fill: [u8; 3]) {
        self.path(id, &[(x0, y0), (x1, y0), (x1, y1), (x0, y1)], true, Some(fill), None);
    }

    /// 🔤️ Text whose `anchor` (0 start, 0.5 middle, 1 end) sits at `x` and whose cap height is centred on `y`.
    fn text(&mut self, id: &str, x: f64, y: f64, anchor: f64, content: &str, color: [u8; 3]) {
        self.open();
        let x = x - content.chars().count() as f64 * FONT * GLYPH_ADVANCE_EM * anchor;
        let y = y - FONT + FONT * 0.35;
        let _ = write!(self.0, "{{\"id\":\"{id}\",\"kind\":\"text\",\"x\":{x:.1},\"y\":{y:.1},\"text\":{{\"content\":\"");
        for character in content.chars() {
            match character {
                '"' => self.0.push_str("\\\""),
                '\\' => self.0.push_str("\\\\"),
                control if u32::from(control) < 0x20 => self.0.push(' '),
                other => self.0.push(other),
            }
        }
        let _ = write!(self.0, "\",\"size\":{FONT},\"fontFamily\":\"Share Tech Mono\"}},\"fill\":{{\"kind\":\"solid\",\"color\":{}}}}}", Self::color(color));
    }
}

/// 🖼️ The canvas-2d layer array of a chart, in chart pixels from `(0, 0)` to `(width, height)`.
pub fn chart_layers_json(view: &ChartView) -> String {
    let mut layers = Layers(String::new());
    let series = &view.series[..view.series.len().min(CHART_SERIES_COLORS.len())];
    let legend = if series.len() > 1 { LEGEND_ROW * series.len().div_ceil(3) as f64 } else { 0.0 };
    let (left, right, top, bottom) = (MARGIN_LEFT, view.width - MARGIN_RIGHT, MARGIN_TOP + legend, view.height - MARGIN_BOTTOM);
    let (low, high) = view.value_range();
    let y_of = |value: f64| bottom - (value - low) / (high - low) * (bottom - top);
    let samples = view.samples();
    let band = (right - left) / samples.max(1) as f64;
    let x_of = |position: f64| match view.kind {
        ChartKind::Lines => left + position / (samples.saturating_sub(1)).max(1) as f64 * (right - left),
        ChartKind::StackedColumns => left + (position + 0.5) * band,
    };
    layers.rect("card", 0.0, 0.0, view.width, view.height, CARD);
    layers.text("y-title", 8.0, 16.0, 0.0, &view.y_title, MUTED);
    layers.text("x-title", (left + right) / 2.0, view.height - 12.0, 0.5, &view.x_title, MUTED);
    let step = chart_step(high - low);
    for tick in 0..=((high - low) / step).round().max(1.0) as usize {
        let value = low + tick as f64 * step;
        let y = y_of(value);
        layers.path(&format!("grid-{tick}"), &[(left, y), (right, y)], false, None, Some((GRID, 1.0)));
        layers.text(&format!("y-{tick}"), left - 6.0, y, 1.0, &number(value, view.decimal_comma), MUTED);
    }
    for (index, (position, label)) in view.x_ticks.iter().enumerate() {
        layers.text(&format!("x-{index}"), x_of(*position as f64), bottom + 12.0, 0.5, label, MUTED);
    }
    match view.kind {
        ChartKind::Lines => {
            for (index, row) in series.iter().enumerate() {
                let mut start = 0;
                let mut run = 0;
                while start < row.values.len() {
                    if !row.values[start].is_finite() {
                        start += 1;
                        continue;
                    }
                    let end = start + row.values[start..].iter().position(|value| !value.is_finite()).unwrap_or(row.values.len() - start);
                    let id = if run == 0 { format!("series-{index}") } else { format!("series-{index}-{run}") };
                    if end - start == 1 {
                        let (x, y) = (x_of(start as f64), y_of(row.values[start]));
                        layers.rect(&id, x - 1.0, y - 1.0, x + 1.0, y + 1.0, CHART_SERIES_COLORS[index]);
                    } else {
                        let buckets = (end - start).saturating_mul(((right - left) as usize / 2).max(1)).div_ceil(row.values.len()).max(1);
                        let mut envelope = chart_envelope(&row.values[start..end], buckets);
                        if envelope.first().map(|point| point.0) == envelope.last().map(|point| point.0) {
                            *envelope.last_mut().unwrap() = ((end - start - 1) as f64, row.values[end - 1]);
                        }
                        let points: Vec<(f64, f64)> = envelope.into_iter().map(|(position, value)| (x_of(start as f64 + position), y_of(value))).collect();
                        layers.path(&id, &points, false, None, Some((CHART_SERIES_COLORS[index], 2.0)));
                    }
                    start = end;
                    run += 1;
                }
            }
        }
        ChartKind::StackedColumns => {
            let width = (band * 0.7).min(32.0);
            for sample in 0..samples {
                let mut floor = 0.0;
                for (index, row) in series.iter().enumerate() {
                    let value = row.values.get(sample).copied().unwrap_or(0.0).max(0.0);
                    let (from, to) = (y_of(floor), y_of(floor + value));
                    floor += value;
                    if from - to > 0.5 {
                        let x = x_of(sample as f64);
                        layers.rect(&format!("column-{sample}-{index}"), x - width / 2.0, to, x + width / 2.0, (from - 2.0).max(to + 0.5), CHART_SERIES_COLORS[index]);
                    }
                }
            }
        }
    }
    if series.len() > 1 {
        let slot = (view.width - MARGIN_LEFT) / 3.0;
        for (index, row) in series.iter().enumerate() {
            let (x, y) = (MARGIN_LEFT + (index % 3) as f64 * slot, MARGIN_TOP + (index / 3) as f64 * LEGEND_ROW - 4.0);
            layers.rect(&format!("key-{index}"), x, y - 5.0, x + 10.0, y + 5.0, CHART_SERIES_COLORS[index]);
            layers.text(&format!("legend-{index}"), x + 16.0, y, 0.0, &row.label, INK);
        }
    }
    layers.0.push(']');
    layers.0
}

/// 🖼️ The chart surface of one window body, fitted into the space the window gives it. `name` and
/// `description` are what assistive technology reads; `revision` changes when the chart should be refitted.
pub fn chart_surface(id: &str, view: &ChartView, name: &str, description: &str, revision: u32) -> UiAssemblyResult<BuiltNode> {
    if !(view.width > 0.0 && view.height > 0.0) {
        return Err(ui_assembly_error("chart-window.extent"));
    }
    let mut scene = Canvas2dScene::base(view.width / 2.0, view.height / 2.0, 1.0, chart_layers_json(view));
    scene.framing = Some(Canvas2dFraming { revision, bounds: [0.0, 0.0, view.width, view.height], padding: 4.0 });
    scene_surface(id, SurfaceKind::Canvas2d, &scene, name, Some(description))
}

/// 🎯️ The hover readout of a chart.
#[path = "🎯️readout/🦀️.rs"]
pub mod readout;

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
