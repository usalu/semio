//! 🥧 Bounded numeric geometry for a cached pie-chart preview.

use std::fmt::Write;

const COLORS: [&str; 16] = ["#1769aa", "#e26b0a", "#76933c", "#8064a2", "#4bacc6", "#c0504d", "#9bbb59", "#f79646", "#4f81bd", "#a5a5a5", "#d8a21b", "#6699a1", "#8f5b5b", "#7b8d3c", "#6e75a8", "#b36b92"];

/// 🖼 Appends closed SVG wedges using only admitted numeric values and fixed colors.
pub fn render(result: &mut String, values: &[f64]) {
    let total: f64 = values.iter().sum();
    let count = values.iter().filter(|value| **value > 0.0).count();
    if count == 1 {
        let index = values.iter().position(|value| *value > 0.0).unwrap();
        write!(result, "<circle cx=\"160\" cy=\"80\" r=\"60\" fill=\"{}\"/>", COLORS[index]).expect("writing to a String succeeds");
        return;
    }
    let mut angle = -std::f64::consts::FRAC_PI_2;
    for (index, value) in values.iter().enumerate() {
        if *value == 0.0 { continue; }
        let sweep = std::f64::consts::TAU * *value / total;
        let end = angle + sweep;
        let point = |angle: f64| (160.0 + 60.0 * angle.cos(), 80.0 + 60.0 * angle.sin());
        let (x0, y0) = point(angle);
        let (x1, y1) = point(end);
        write!(result, "<path d=\"M160 80 L{x0:.3} {y0:.3} ").expect("writing to a String succeeds");
        if sweep > std::f64::consts::PI {
            let (xm, ym) = point(angle + sweep / 2.0);
            write!(result, "A60 60 0 0 1 {xm:.3} {ym:.3} ").expect("writing to a String succeeds");
        }
        write!(result, "A60 60 0 0 1 {x1:.3} {y1:.3} Z\" fill=\"{}\"/>", COLORS[index]).expect("writing to a String succeeds");
        angle = end;
    }
}

/// 🍩 Appends the same wedges and the admitted hole percentage.
pub fn render_doughnut(result: &mut String, values: &[f64], hole: u8) {
    render(result, values);
    let radius = 60.0 * f64::from(hole) / 100.0;
    write!(result, "<circle cx=\"160\" cy=\"80\" r=\"{radius:.3}\" fill=\"white\"/>").expect("writing to a String succeeds");
}

/// 📏 Admits an OOXML hole percentage, defaulting the missing value to ten percent.
pub fn hole_size(value: Option<&str>) -> Option<u8> {
    let Some(value) = value else { return Some(10) };
    let digits = value.strip_suffix('%').unwrap_or(value);
    if digits.is_empty() || digits.len() > 64 || !digits.bytes().all(|byte| byte.is_ascii_digit()) { return None; }
    let size = digits.parse::<u8>().ok()?;
    (1..=90).contains(&size).then_some(size)
}
