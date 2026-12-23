//! 🔷️ Shape operators: primitives of the kernel and composed outlines.

use super::direct::direct_operator;
use super::geometry::{self, add, distance, polar, sub, times};
use super::values::*;
use flow_extension_sdk::authoring::{read_integer, read_number, read_text};
use flow_extension_sdk::{Affine2D, DrawingFontFamily, DrawingHandle, DrawingKernel, FillStyle, LineCap, LineJoin, StrokeStyle};
use neural_engine::EvalError;
use semio_framework_2d::{PathSegment, Vec2};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

fn primitive(build: impl FnOnce(&mut flow_extension_sdk::DrawingStore) -> Result<DrawingHandle, semio_framework_2d::DrawingError>) -> Result<neural_engine::Dictionary, EvalError> {
    with_kernel(|store| {
        let handle = build(store).map_err(kernel)?;
        emit(store, &handle, None)
    })
}

direct_operator!(
    /// ▭️ Axis-aligned rectangle.
    ShapeRect, |input| {
        let [x, y] = numbers(input, ["x", "y"])?;
        let (width, height) = (size(input, "width")?, size(input, "height")?);
        primitive(|store| store.rect(x, y, width, height))
    }
);

direct_operator!(
    /// ⬭️ Ellipse around a center.
    ShapeEllipse, |input| {
        let [cx, cy] = numbers(input, ["cx", "cy"])?;
        let (rx, ry) = (size(input, "rx")?, size(input, "ry")?);
        primitive(|store| store.ellipse(cx, cy, rx, ry))
    }
);

direct_operator!(
    /// ⚪️ Circle around a center.
    ShapeCircle, |input| {
        let [cx, cy] = numbers(input, ["cx", "cy"])?;
        let r = size(input, "r")?;
        primitive(|store| store.circle(cx, cy, r))
    }
);

direct_operator!(
    /// ╱️ Line between two points.
    ShapeLine, |input| {
        let [x1, y1, x2, y2] = numbers(input, ["x1", "y1", "x2", "y2"])?;
        primitive(|store| store.line(x1, y1, x2, y2))
    }
);

direct_operator!(
    /// ⬡️ Closed polygon through points.
    ShapePolygon, |input| {
        let corners = corners_of(input, "points", 3, "polygon", "ein Vieleck")?;
        primitive(|store| store.polygon(&corners))
    }
);

direct_operator!(
    /// ⭐️ Star pointing upwards.
    ShapeStar, |input| {
        let center = numbers(input, ["cx", "cy"])?;
        let (outer, inner) = (size(input, "outer")?, size(input, "inner")?);
        let tips = count(input, "count", 2, 500)?;
        let corners: Vec<Vec2> = (0..tips * 2).map(|index| polar(center, if index % 2 == 0 { outer } else { inner }, PI * index as f64 / tips as f64 - FRAC_PI_2)).collect();
        emit_path(&geometry::polyline(&corners, true))
    }
);

direct_operator!(
    /// ▢️ Rectangle with rounded corners.
    ShapeRoundedRect, |input| {
        let [x, y] = numbers(input, ["x", "y"])?;
        let (width, height, radius) = (size(input, "width")?, size(input, "height")?, size(input, "radius")?);
        emit_path(&geometry::rounded_rect(x, y, width, height, radius))
    }
);

direct_operator!(
    /// 🍕️ Circular sector (pie slice).
    ShapeSector, |input| {
        let center = numbers(input, ["cx", "cy"])?;
        let r = size(input, "r")?;
        let (start, sweep) = (radians(input, "start")?, radians(input, "sweep")?);
        if r == 0.0 || sweep == 0.0 {
            return Err(refuse("a sector needs a radius and a sweep", "ein Kreissektor braucht einen Radius und einen Öffnungswinkel"));
        }
        if sweep.abs() >= TAU {
            return emit_path(&geometry::circle(center, r, sweep));
        }
        let mut segments = geometry::polyline(&[center, polar(center, r, start)], false);
        segments.extend(geometry::arc_cubics(center, r, start, sweep));
        segments.push(PathSegment::Close);
        emit_path(&segments)
    }
);

direct_operator!(
    /// ⭕️ Ring between two circles.
    ShapeRing, |input| {
        let center = numbers(input, ["cx", "cy"])?;
        let (outer, inner) = (size(input, "outer")?, size(input, "inner")?);
        if inner >= outer {
            return Err(refuse("inner must be smaller than outer", "inner muss kleiner als outer sein"));
        }
        let mut segments = geometry::circle(center, outer, 1.0);
        if inner > 0.0 {
            segments.extend(geometry::circle(center, inner, -1.0));
        }
        emit_path(&segments)
    }
);

direct_operator!(
    /// ⬢️ Regular polygon with its first corner upwards.
    ShapeRegularPolygon, |input| {
        let center = numbers(input, ["cx", "cy"])?;
        let r = size(input, "r")?;
        let sides = count(input, "sides", 3, 1000)?;
        let corners: Vec<Vec2> = (0..sides).map(|index| polar(center, r, TAU * index as f64 / sides as f64 - FRAC_PI_2)).collect();
        primitive(|store| store.polygon(&corners))
    }
);

direct_operator!(
    /// 🌐️ Grid lines that divide a box into columns and rows.
    ShapeGrid, |input| {
        let [x, y] = numbers(input, ["x", "y"])?;
        let (width, height) = (size(input, "width")?, size(input, "height")?);
        let (columns, rows) = (count(input, "columns", 1, 500)?, count(input, "rows", 1, 500)?);
        let mut segments = Vec::new();
        for column in 0..=columns {
            let at = x + width * column as f64 / columns as f64;
            segments.extend(geometry::polyline(&[[at, y], [at, y + height]], false));
        }
        for row in 0..=rows {
            let at = y + height * row as f64 / rows as f64;
            segments.extend(geometry::polyline(&[[x, at], [x + width, at]], false));
        }
        emit_path(&segments)
    }
);

fn head(tip: Vec2, direction: Vec2, length: f64) -> Vec<PathSegment> {
    let base = sub(tip, times(direction, length));
    let half = times([-direction[1], direction[0]], length * 0.35);
    geometry::polyline(&[tip, add(base, half), sub(base, half)], true)
}

direct_operator!(
    /// ➡️ Arrow from a start to a tip.
    ShapeArrow, |input| {
        let [x1, y1, x2, y2] = numbers(input, ["x1", "y1", "x2", "y2"])?;
        let length = distance([x1, y1], [x2, y2]);
        if length == 0.0 {
            return Err(refuse("an arrow needs two different points", "ein Pfeil braucht zwei verschiedene Punkte"));
        }
        let tip = size(input, "head")?.min(length);
        let direction = times(sub([x2, y2], [x1, y1]), 1.0 / length);
        let mut segments = geometry::polyline(&[[x1, y1], sub([x2, y2], times(direction, tip))], false);
        if tip > 0.0 {
            segments.extend(head([x2, y2], direction, tip));
        }
        emit_path(&segments)
    }
);

direct_operator!(
    /// 📏️ Dimension line with extension lines, arrow heads and the measured value.
    ShapeDimension, |input| {
        let [x1, y1, x2, y2] = numbers(input, ["x1", "y1", "x2", "y2"])?;
        let offset = read_number(input, "offset")?;
        let height = size(input, "size")?;
        let decimals = read_integer(input, "decimals")?;
        if !(0..=9).contains(&decimals) {
            return Err(refuse("decimals must be between 0 and 9", "decimals muss zwischen 0 und 9 liegen"));
        }
        let family = DrawingFontFamily::parse(read_text(input, "family")?).ok_or_else(|| refuse("unsupported font family", "nicht unterstützte Schriftfamilie"))?;
        let length = distance([x1, y1], [x2, y2]);
        if length == 0.0 || height == 0.0 {
            return Err(refuse("a dimension needs two different points and a size above zero", "eine Bemaßung braucht zwei verschiedene Punkte und eine Größe über null"));
        }
        let label = match read_text(input, "label")? {
            "" => format!("{length:.precision$}", precision = decimals as usize),
            label => label.to_string(),
        };
        let direction = times(sub([x2, y2], [x1, y1]), 1.0 / length);
        let normal = [direction[1], -direction[0]];
        let (from, to) = (add([x1, y1], times(normal, offset)), add([x2, y2], times(normal, offset)));
        let overshoot = times(normal, height * 0.25 * if offset < 0.0 { -1.0 } else { 1.0 });
        let mut lines = geometry::polyline(&[[x1, y1], add(from, overshoot)], false);
        lines.extend(geometry::polyline(&[[x2, y2], add(to, overshoot)], false));
        lines.extend(geometry::polyline(&[from, to], false));
        let tip = (height * 0.6).min(length / 2.0);
        let mut heads = head(from, times(direction, -1.0), tip);
        heads.extend(head(to, direction, tip));
        let mut angle = direction[1].atan2(direction[0]);
        if angle > FRAC_PI_2 || angle <= -FRAC_PI_2 {
            angle -= PI.copysign(angle);
        }
        let middle = times(add(from, to), 0.5);
        let width = geometry::text_box(0.0, 0.0, &label, height)[2];
        with_kernel(|store| {
            let ink = [0.0, 0.0, 0.0, 1.0];
            let lines = store.path(&lines).map_err(kernel)?;
            let lines = store.set_stroke(&lines, StrokeStyle { color: ink, width: height * 0.06, cap: LineCap::Butt, join: LineJoin::Miter, dash: Vec::new() }).map_err(kernel)?;
            let heads = store.path(&heads).map_err(kernel)?;
            let heads = store.set_fill(&heads, FillStyle::Solid { color: ink }).map_err(kernel)?;
            let text = store.text(-width / 2.0, -height * 0.3, &label, height, family).map_err(kernel)?;
            let text = store.transform(&text, Affine2D::translate(middle[0], middle[1]).multiply(Affine2D::rotate(angle))).map_err(kernel)?;
            let group = store.group(&[lines, heads, text]).map_err(kernel)?;
            emit(store, &group, None)
        })
    }
);
