//! 📍️ The wgpu reading and painting of the `semio.ui.point-plot@1` extension: its authored props and the grid, curve and
//! point handles in an external slot's rect. Mounted as `semio_ui_wgpu_controls::point_plot`; the law is
//! `semio_ui_point_plot`, the twin of React's `🧱️elements/📍️PointPlot/🟦️.tsx`.

use semio_ui_draw_contract::DrawList;
use semio_ui_point_plot::{point_label, sample, Interpolation, PlotRect, PlotSpec, Point, HIT_RADIUS};
use semio_ui_theme::geometry::Rect;
use semio_ui_theme::{Rgba, Theme};

/// 🧮️ The most draw items one plot pushes: ten grid lines, the curve and three discs per point.
pub const PAINT_ITEMS: usize = 10 + CURVE_STEPS + 2 + 3 * 64;
const CURVE_STEPS: usize = 64;
const HANDLE_RADIUS: f32 = 6.0;

/// 🧾️ The props of one plot node.
#[derive(Clone, Debug, PartialEq)]
pub struct PlotProps {
    pub spec: PlotSpec,
    pub points: Vec<Point>,
    pub disabled: bool,
    pub plot_label: String,
    pub point_template: String,
    pub instructions: String,
}

impl PlotProps {
    /// 🏷️ The name of the point `index` of `points`.
    pub fn name(&self, points: &[Point], index: usize) -> String {
        point_label(&self.point_template, points, index)
    }
}

fn pair(value: &serde_json::Value) -> Option<Point> {
    let [x, y] = value.as_array()?.as_slice() else { return None };
    Some([x.as_f64()?, y.as_f64()?])
}

/// 📖️ The props a plot node states, `None` for any other shape.
pub fn plot_props(params_json: &str) -> Option<PlotProps> {
    let value: serde_json::Value = serde_json::from_str(params_json).ok()?;
    let labels = value.get("labels")?;
    let text = |name: &str| labels.get(name).and_then(serde_json::Value::as_str).map(str::to_string);
    let count = |name: &str| value.get(name).and_then(serde_json::Value::as_f64).map(|count| count as usize);
    let interpolation = match value.get("interpolation")?.as_str()? {
        "linear" => Interpolation::Linear,
        "monotone" => Interpolation::Monotone,
        _ => return None,
    };
    let points = value.get("points")?.as_array()?.iter().map(pair).collect::<Option<Vec<_>>>()?;
    let (x, y) = (pair(value.get("domain")?.get("x")?)?, pair(value.get("domain")?.get("y")?)?);
    let step = value.get("step")?.as_f64()?;
    if points.is_empty() || points.len() > 64 || step <= 0.0 || x[1] <= x[0] || y[1] <= y[0] || points.windows(2).any(|pair| pair[1][0] <= pair[0][0]) {
        return None;
    }
    Some(PlotProps {
        spec: PlotSpec { x, y, step, interpolation, minimum_points: count("minimumPoints")?, maximum_points: count("maximumPoints")?.min(64) },
        points,
        disabled: value.get("disabled")?.as_bool()?,
        plot_label: text("plot")?,
        point_template: text("point")?,
        instructions: text("instructions")?,
    })
}

/// 📦️ The part of `bounds` the domain maps onto: inset by the hit radius so the outer points stay whole.
pub fn plot_rect(bounds: Rect) -> PlotRect {
    let inset = HIT_RADIUS;
    PlotRect { x: f64::from(bounds.x) + inset, y: f64::from(bounds.y) + inset, width: (f64::from(bounds.w) - 2.0 * inset).max(0.0), height: (f64::from(bounds.h) - 2.0 * inset).max(0.0) }
}

fn disc(draw: &mut DrawList, center: [f32; 2], radius: f32, color: Rgba) {
    draw.push_rounded([center[0] - radius, center[1] - radius, radius * 2.0, radius * 2.0], color, radius);
}

/// 🎨️ Paints the plot with `points`; the selected handle is filled and ringed while the plot holds visible focus.
pub fn paint_point_plot(draw: &mut DrawList, theme: &Theme, bounds: Rect, props: &PlotProps, points: &[Point], selected: usize, focus_visible: bool) {
    let rect = plot_rect(bounds);
    let spec = props.spec;
    let place = |point: Point| {
        let [x, y] = spec.project(rect, point);
        [x as f32, y as f32]
    };
    for share in [0.0, 0.25, 0.5, 0.75, 1.0] {
        let x = spec.x[0] + share * (spec.x[1] - spec.x[0]);
        let y = spec.y[0] + share * (spec.y[1] - spec.y[0]);
        for [from, to] in [[[x, spec.y[0]], [x, spec.y[1]]], [[spec.x[0], y], [spec.x[1], y]]] {
            let ([x0, y0], [x1, y1]) = (place(from), place(to));
            draw.push_line(x0, y0, x1, y1, theme.separator, 1.0);
        }
    }
    let at = |step: usize| {
        let x = spec.x[0] + (spec.x[1] - spec.x[0]) * step as f64 / CURVE_STEPS as f64;
        place([x, sample(points, spec.interpolation, x).max(spec.y[0]).min(spec.y[1])])
    };
    let ink = if props.disabled { theme.text_muted } else { theme.text };
    for step in 0..CURVE_STEPS {
        let ([x0, y0], [x1, y1]) = (at(step), at(step + 1));
        draw.push_line(x0, y0, x1, y1, ink, 1.5);
    }
    for (index, point) in points.iter().enumerate() {
        let center = place(*point);
        if focus_visible && index == selected {
            disc(draw, center, HANDLE_RADIUS + 3.0, theme.focus_ring);
        }
        disc(draw, center, HANDLE_RADIUS, ink);
        disc(draw, center, HANDLE_RADIUS - 1.5, if index == selected { theme.accent } else { theme.background });
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
