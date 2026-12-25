//! 🎯️ The hover readout of a chart: every drawn point, already worded, travels beside the layers in meta
//! records, so the host finds the nearest one and speaks it without asking the app.

use super::{chart_envelope, chart_layers_json, chart_step, ChartKind, ChartView, CHART_SERIES_COLORS, LEGEND_ROW, MARGIN_BOTTOM, MARGIN_LEFT, MARGIN_RIGHT, MARGIN_TOP};
use semio_plugin_interaction::{ui_assembly_error, UiAssemblyResult};
use semio_plugin_window_transient::scene_surface;
use semio_ui_contract::{BuiltNode, SurfaceKind};
use semio_ui_locale::Locale;
use semio_ui_scene::{Canvas2dFraming, Canvas2dScene};
use serde_json::{json, Value};

/// 🧮️ Samples per half of a series up to which every sample is read out; longer series keep their extremes.
const READOUT_BUCKETS: usize = 512;

/// 🗣️ What a caller says about a chart beyond its picture: the unit of the values and the time or x label of a sample.
pub struct ChartReadout<'a> {
    pub unit: &'a str,
    pub at: &'a dyn Fn(usize) -> String,
    pub locale: Locale,
}

/// 📐️ Where the samples of a chart land, in chart pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChartPlot {
    pub left: f64,
    pub right: f64,
    pub top: f64,
    pub bottom: f64,
    pub low: f64,
    pub high: f64,
    pub samples: usize,
    pub kind: ChartKind,
}

impl ChartPlot {
    /// ↔️ The horizontal pixel of a sample position: spread edge to edge on lines, centred in its band on columns.
    pub fn x_of(&self, position: f64) -> f64 {
        match self.kind {
            ChartKind::Lines => self.left + position / (self.samples.saturating_sub(1)).max(1) as f64 * (self.right - self.left),
            ChartKind::StackedColumns => self.left + (position + 0.5) * self.band(),
        }
    }

    /// ↕️ The vertical pixel of a value.
    pub fn y_of(&self, value: f64) -> f64 {
        self.bottom - (value - self.low) / (self.high - self.low) * (self.bottom - self.top)
    }

    /// 🧱️ The width one column sample owns.
    pub fn band(&self) -> f64 {
        (self.right - self.left) / self.samples.max(1) as f64
    }

    /// 📏️ The axis step between grid lines.
    pub fn step(&self) -> f64 {
        chart_step(self.high - self.low)
    }
}

/// 📐️ The plot area and value range of `view`.
pub fn chart_plot(view: &ChartView) -> ChartPlot {
    let series = view.series.len().min(CHART_SERIES_COLORS.len());
    let legend = if series > 1 { LEGEND_ROW * series.div_ceil(3) as f64 } else { 0.0 };
    let (low, high) = view.value_range();
    ChartPlot { left: MARGIN_LEFT, right: view.width - MARGIN_RIGHT, top: MARGIN_TOP + legend, bottom: view.height - MARGIN_BOTTOM, low, high, samples: view.samples(), kind: view.kind }
}

/// 🏷️ The unit a title such as `Energy [kWh]` ends with, empty when it names none.
pub fn chart_unit(title: &str) -> &str {
    title.trim_end().strip_suffix(']').and_then(|head| head.rsplit_once('[')).map_or("", |(_, unit)| unit)
}

/// 🔢️ A read-out value with four significant digits, never rounding away whole units.
pub fn chart_value(value: f64, unit: &str, decimal_comma: bool) -> String {
    let decimals = if value == 0.0 { 0 } else { (3.0 - value.abs().log10().floor()).clamp(0.0, 6.0) as usize };
    let mut text = format!("{value:.decimals$}");
    if text.contains('.') {
        text = text.trim_end_matches('0').trim_end_matches('.').to_string();
    }
    if decimal_comma {
        text = text.replace('.', ",");
    }
    if unit.is_empty() {
        text
    } else {
        format!("{text} {unit}")
    }
}

fn pixel(value: f64) -> f64 {
    (value * 10.0).round() / 10.0
}

/// 🧾️ The meta records of a chart: one header with the plot and the words, then one record per series that has a point.
pub fn chart_readout_records(view: &ChartView, name: &str, readout: &ChartReadout<'_>) -> Vec<Value> {
    let plot = chart_plot(view);
    let series = &view.series[..view.series.len().min(CHART_SERIES_COLORS.len())];
    let mut floors = vec![0.0_f64; plot.samples];
    let mut records = Vec::new();
    for (index, row) in series.iter().enumerate() {
        let drawn: Vec<(usize, f64, f64, f64)> = match view.kind {
            ChartKind::Lines => chart_envelope(&row.values, READOUT_BUCKETS).into_iter().filter(|(_, value)| value.is_finite()).map(|(position, value)| (position as usize, plot.y_of(value), plot.y_of(value), value)).collect(),
            ChartKind::StackedColumns => row
                .values
                .iter()
                .enumerate()
                .filter(|(_, value)| value.is_finite())
                .map(|(position, value)| {
                    let floor = floors[position];
                    floors[position] += value.max(0.0);
                    (position, plot.y_of(floors[position]), plot.y_of(floor), *value)
                })
                .collect(),
        };
        let mut held: Vec<(usize, usize, f64, f64, String, String)> = Vec::new();
        for (position, top, bottom, value) in drawn {
            let (at, value) = ((readout.at)(position), chart_value(value, readout.unit, view.decimal_comma));
            match held.last_mut() {
                Some(last) if last.4 == at && last.5 == value => last.1 = position,
                _ => held.push((position, position, top, bottom, at, value)),
            }
        }
        let points: Vec<Value> = held.into_iter().map(|(first, last, top, bottom, at, value)| json!([pixel(plot.x_of((first + last) as f64 / 2.0)), pixel(top), pixel(bottom), at, value])).collect();
        if !points.is_empty() {
            records.push(json!({ "id": format!("readout-{index}"), "role": "meta", "chartSeries": { "name": row.label, "points": points } }));
        }
    }
    if records.is_empty() {
        return records;
    }
    let (label, hint) = match (readout.locale, records.len() > 1) {
        (Locale::En, false) => (format!("Values of chart “{name}”"), "Left and right arrows move between values, Escape closes."),
        (Locale::En, true) => (format!("Values of chart “{name}”"), "Left and right arrows move between values, up and down arrows between data series, Escape closes."),
        (Locale::De, false) => (format!("Werte des Diagramms „{name}“"), "Pfeiltasten links und rechts wechseln die Werte, Escape schließt."),
        (Locale::De, true) => (format!("Werte des Diagramms „{name}“"), "Pfeiltasten links und rechts wechseln die Werte, oben und unten die Datenreihen, Escape schließt."),
    };
    records.insert(0, json!({ "id": "readout", "role": "meta", "hover": false, "chartReadout": { "plot": [pixel(plot.left), pixel(plot.top), pixel(plot.right), pixel(plot.bottom)], "label": label, "hint": hint } }));
    records
}

/// 🤫️ The record that keeps idle pointer moves over a chart in the host.
pub fn chart_quiet_record() -> Value {
    json!({ "id": "chart", "role": "meta", "hover": false })
}

fn with_records(mut layers: String, records: Vec<Value>) -> String {
    layers.pop();
    for record in records {
        layers.push(',');
        layers.push_str(&record.to_string());
    }
    layers.push(']');
    layers
}

/// 🖼️ [`chart_layers_json`] of a chart without readout: the app hears no idle pointer moves over it.
pub fn chart_quiet_layers_json(view: &ChartView) -> String {
    with_records(chart_layers_json(view), vec![chart_quiet_record()])
}

/// 🖼️ [`chart_layers_json`] followed by the meta records of the readout.
pub fn chart_readout_layers_json(view: &ChartView, name: &str, readout: &ChartReadout<'_>) -> String {
    let records = chart_readout_records(view, name, readout);
    if records.is_empty() {
        chart_quiet_layers_json(view)
    } else {
        with_records(chart_layers_json(view), records)
    }
}

/// 🖼️ The fitted canvas-2d surface of a chart's layers.
pub(super) fn framed_chart(id: &str, view: &ChartView, layers: String, name: &str, description: &str, revision: u32) -> UiAssemblyResult<BuiltNode> {
    if !(view.width > 0.0 && view.height > 0.0) {
        return Err(ui_assembly_error("chart-window.extent"));
    }
    let mut scene = Canvas2dScene::base(view.width / 2.0, view.height / 2.0, 1.0, layers);
    scene.framing = Some(Canvas2dFraming { revision, bounds: [0.0, 0.0, view.width, view.height], padding: 4.0 });
    scene_surface(id, SurfaceKind::Canvas2d, &scene, name, Some(description))
}

/// 🎯️ [`super::chart_surface`] with a hover and keyboard readout of its values.
pub fn chart_readout_surface(id: &str, view: &ChartView, name: &str, description: &str, revision: u32, readout: &ChartReadout<'_>) -> UiAssemblyResult<BuiltNode> {
    framed_chart(id, view, chart_readout_layers_json(view, name, readout), name, description, revision)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
