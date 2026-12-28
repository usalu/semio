//! 📐 Zero-inclusive bounded cartesian chart geometry.

use std::fmt::Write;

pub const SERIES_COLORS: [&str; 4] = ["#1769aa", "#b33a20", "#39783b", "#8248a5"];
pub const SERIES_DASHES: [&str; 4] = ["", "5 3", "2 2", "8 3 2 3"];

fn escaped_text(label: &str, limit: usize) -> String {
    let mut text = if label.chars().count() > limit { format!("{}…", label.chars().take(limit.saturating_sub(1)).collect::<String>()) } else { label.to_owned() };
    text = text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&apos;");
    text
}

/// 🗂️ Draws one clipped top-band key for each admitted series.
pub fn series_legend(result: &mut String, labels: &[String], lines: bool) { legend(result, labels, lines, false); }

/// 🔵 Draws circle keys for scatter markers and optional connecting lines.
pub fn scatter_legend(result: &mut String, labels: &[String], lines: bool, markers: bool) { legend(result, labels, lines, markers); }

fn legend(result: &mut String, labels: &[String], lines: bool, markers: bool) {
    if !(2..=4).contains(&labels.len()) { return; }
    let slot = 320.0 / labels.len() as f64;
    for (index, label) in labels.iter().enumerate() {
        let left = slot * index as f64 + 2.0;
        let width = slot - 4.0;
        let limit = ((width - 24.0) / 6.0).floor().max(1.0) as usize;
        let text = escaped_text(label, limit);
        let color = SERIES_COLORS[index];
        write!(result, "<svg x=\"{left:.3}\" y=\"0\" width=\"{width:.3}\" height=\"16\" overflow=\"hidden\">").expect("writing to a String succeeds");
        if lines {
            let dash = SERIES_DASHES[index];
            write!(result, "<path d=\"M2 8H17\" stroke=\"{color}\" stroke-width=\"2\"").expect("writing to a String succeeds");
            if !dash.is_empty() { write!(result, " stroke-dasharray=\"{dash}\"").expect("writing to a String succeeds"); }
            result.push_str("/>");
        }
        if markers {
            write!(result, "<circle cx=\"9.5\" cy=\"8\" r=\"3\" fill=\"{color}\"/>").expect("writing to a String succeeds");
        } else if !lines {
            write!(result, "<rect x=\"2\" y=\"4\" width=\"15\" height=\"8\" fill=\"{color}\"/>").expect("writing to a String succeeds");
        }
        write!(result, "<text x=\"22\" y=\"11\" font-family=\"sans-serif\" font-size=\"10\" fill=\"#333\">{text}</text></svg>").expect("writing to a String succeeds");
    }
}

/// 📏 Maps admitted finite cached values onto the preview's vertical plot extent.
#[derive(Clone, Copy)]
pub struct Scale { low: f64, range: f64 }

impl Scale {
    /// 🌱 Includes zero in the vertical extent so positive and negative values share a baseline.
    pub fn new(values: &[f64]) -> Self {
        let low = values.iter().copied().fold(0.0_f64, f64::min);
        let high = values.iter().copied().fold(0.0_f64, f64::max);
        Self { low, range: if high == low { 1.0 } else { high - low } }
    }

    /// 📐 Uses already validated finite explicit axis bounds.
    pub fn bounds(low: f64, high: f64) -> Self { Self { low, range: high - low } }

    /// ↔️ Projects a value into the horizontal bar plot extent.
    pub fn x(self, value: f64) -> f64 { 100.0 + (value - self.low) / self.range * 200.0 }

    /// 📍 Projects a value into SVG coordinates.
    pub fn y(self, value: f64) -> f64 { 140.0 - (value - self.low) / self.range * 120.0 }
}

/// ↔️ Maps a logical point ordinal onto the horizontal plot extent.
pub fn x(index: usize, count: usize) -> f64 {
    if count <= 1 { 160.0 } else { 20.0 + 280.0 * index as f64 / (count - 1) as f64 }
}

/// 🖼 Appends a filled, zero-anchored area using only admitted numeric coordinates.
pub fn area(result: &mut String, values: &[f64], scale: Scale) {
    let baseline = scale.y(0.0);
    write!(result, "<path d=\"M{:.3} {baseline:.3}", x(0, values.len())).expect("writing to a String succeeds");
    for (index, value) in values.iter().enumerate() {
        write!(result, " L{:.3} {:.3}", x(index, values.len()), scale.y(*value)).expect("writing to a String succeeds");
    }
    write!(result, " L{:.3} {baseline:.3} Z\" fill=\"#1769aa\" fill-opacity=\"0.45\" stroke=\"#1769aa\"/>", x(values.len() - 1, values.len())).expect("writing to a String succeeds");
}

#[derive(Clone, Copy)]
struct ObservedAxis { low: f64, high: f64 }

impl ObservedAxis {
    fn new(values: &[f64]) -> Self {
        let low = values.iter().copied().fold(f64::INFINITY, f64::min);
        let high = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        Self { low, high }
    }

    fn fraction(self, value: f64) -> f64 {
        if self.low == self.high { 0.5 } else { (value - self.low) / (self.high - self.low) }
    }

    fn zero(self) -> f64 {
        if self.low == self.high {
            if self.low > 0.0 { 0.0 } else if self.high < 0.0 { 1.0 } else { 0.5 }
        } else { self.fraction(0.0).clamp(0.0, 1.0) }
    }
}

/// 🔵 Draws paired series on shared numeric axes in authored order.
pub fn scatter(result: &mut String, series: &[(&[f64], &[f64])], lines: bool, markers: bool) {
    if (!lines && !markers) || series.is_empty() || series.len() > SERIES_COLORS.len() || series.iter().any(|(x, y)| x.is_empty() || x.len() != y.len() || x.iter().chain(*y).any(|value| !value.is_finite() || value.abs() > 1e100)) { return; }
    let xs = series.iter().flat_map(|(x, _)| x.iter().copied()).collect::<Vec<_>>();
    let ys = series.iter().flat_map(|(_, y)| y.iter().copied()).collect::<Vec<_>>();
    let x_axis = ObservedAxis::new(&xs);
    let y_axis = ObservedAxis::new(&ys);
    let x = |value| 20.0 + 280.0 * x_axis.fraction(value);
    let y = |value| 140.0 - 120.0 * y_axis.fraction(value);
    let x_zero = 20.0 + 280.0 * x_axis.zero();
    let y_zero = 140.0 - 120.0 * y_axis.zero();
    write!(result, "<path d=\"M{x_zero:.3} 20 V140 M20 {y_zero:.3} H300\" stroke=\"#333\"/>").expect("writing to a String succeeds");
    for (index, (x_values, y_values)) in series.iter().enumerate() {
        let color = SERIES_COLORS[index];
        if lines && x_values.len() >= 2 {
            result.push_str("<polyline points=\"");
            for (x_value, y_value) in x_values.iter().zip(*y_values) {
                write!(result, "{:.3},{:.3} ", x(*x_value), y(*y_value)).expect("writing to a String succeeds");
            }
            write!(result, "\" fill=\"none\" stroke=\"{color}\" stroke-width=\"2\"").expect("writing to a String succeeds");
            if !SERIES_DASHES[index].is_empty() { write!(result, " stroke-dasharray=\"{}\"", SERIES_DASHES[index]).expect("writing to a String succeeds"); }
            result.push_str("/>");
        }
        if markers {
            for (x_value, y_value) in x_values.iter().zip(*y_values) {
                write!(result, "<circle cx=\"{:.3}\" cy=\"{:.3}\" r=\"3\" fill=\"{color}\"/>", x(*x_value), y(*y_value)).expect("writing to a String succeeds");
            }
        }
    }
}

/// 🏷️ Places escaped category labels in disjoint clipped slots below the plot.
pub fn category_labels(result: &mut String, labels: &[String], columns: bool) {
    if labels.is_empty() || labels.len() > 16 { return; }
    let count = labels.len();
    let spacing = if columns { 280.0 / count as f64 } else if count > 1 { 280.0 / (count - 1) as f64 } else { 280.0 };
    for (index, label) in labels.iter().enumerate() {
        let center = if columns { 20.0 + spacing * (index as f64 + 0.5) } else { x(index, count) };
        let (left, right) = if columns { (20.0 + spacing * index as f64, 20.0 + spacing * (index + 1) as f64) }
            else { (if index == 0 { 0.0 } else { center - spacing / 2.0 }, if index + 1 == count { 320.0 } else { center + spacing / 2.0 }) };
        let left = left.max(center - 48.0) + 2.0;
        let right = right.min(center + 48.0) - 2.0;
        let width = right - left;
        let limit = ((center - left).min(right - center) * 2.0 / 6.0).floor().max(1.0) as usize;
        let text = escaped_text(label, limit);
        write!(result, "<svg x=\"{left:.3}\" y=\"143\" width=\"{width:.3}\" height=\"15\" overflow=\"hidden\"><text x=\"{:.3}\" y=\"11\" text-anchor=\"middle\" font-family=\"sans-serif\" font-size=\"10\" fill=\"#333\">{text}</text></svg>", center - left).expect("writing to a String succeeds");
    }
}

/// 🏷️ Places escaped category labels in clipped horizontal-bar row slots.
pub fn bar_category_labels(result: &mut String, labels: &[String]) {
    if labels.is_empty() || labels.len() > 12 { return; }
    let step = 120.0 / labels.len() as f64;
    let font = (step - 2.0).min(10.0);
    for (index, label) in labels.iter().enumerate() {
        let top = 140.0 - step * (index + 1) as f64;
        let text = escaped_text(label, 15);
        write!(result, "<svg x=\"0\" y=\"{top:.3}\" width=\"96\" height=\"{step:.3}\" overflow=\"hidden\"><text x=\"94\" y=\"{:.3}\" text-anchor=\"end\" font-family=\"sans-serif\" font-size=\"{font:.3}\" fill=\"#333\">{text}</text></svg>", (step + font) / 2.0 - 1.0).expect("writing to a String succeeds");
    }
}
