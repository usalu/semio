//! 🛤️ Path operators: curve construction and editing of outlines.

use super::geometry::{self, Contour, Flat};
use super::values::*;
use flow_extension_sdk::authoring::{number, outputs, read_boolean, read_number, read_text};
use flow_extension_sdk::{immediate_operator, DrawingKernel, DrawingStore};
use neural_engine::{Dictionary, EvalError};
use semio_framework_2d::PathSegment;

immediate_operator!(
    /// 〰️ Open polyline through points.
    PathPolyline, |input| {
        let through = points(input, "points")?;
        with_kernel(|store| {
            let handle = store.polyline_path(&through).map_err(kernel)?;
            emit(store, &handle, None)
        })
    }
);

immediate_operator!(
    /// ▭️ Rectangle as a path.
    PathRect, |input| {
        let [x, y] = numbers(input, ["x", "y"])?;
        let (width, height) = (size(input, "width")?, size(input, "height")?);
        with_kernel(|store| {
            let handle = store.rect_path(x, y, width, height).map_err(kernel)?;
            emit(store, &handle, None)
        })
    }
);

immediate_operator!(
    /// 🌙️ Circular arc.
    PathArc, |input| {
        let center = numbers(input, ["cx", "cy"])?;
        let r = size(input, "r")?;
        let [start, sweep] = numbers(input, ["start", "sweep"])?;
        if r == 0.0 || sweep == 0.0 {
            return Err(refuse("an arc needs a radius and a sweep"));
        }
        let mut segments = vec![PathSegment::Move { to: geometry::polar(center, r, start) }];
        segments.extend(geometry::arc_cubics(center, r, start, sweep.clamp(-std::f64::consts::TAU, std::f64::consts::TAU)));
        emit_path(&segments)
    }
);

immediate_operator!(
    /// ⤴️ Quadratic Bézier curve.
    PathQuadratic, |input| {
        let [x1, y1, cx, cy, x2, y2] = numbers(input, ["x1", "y1", "cx", "cy", "x2", "y2"])?;
        emit_path(&[PathSegment::Move { to: [x1, y1] }, PathSegment::Quad { ctrl: [cx, cy], to: [x2, y2] }])
    }
);

immediate_operator!(
    /// 🪢️ Cubic Bézier curve.
    PathCubic, |input| {
        let [x1, y1, c1x, c1y, c2x, c2y, x2, y2] = numbers(input, ["x1", "y1", "c1x", "c1y", "c2x", "c2y", "x2", "y2"])?;
        emit_path(&[PathSegment::Move { to: [x1, y1] }, PathSegment::Cubic { ctrl1: [c1x, c1y], ctrl2: [c2x, c2y], to: [x2, y2] }])
    }
);

immediate_operator!(
    /// 🌈️ Smooth curve through points.
    PathSpline, |input| {
        let through = points(input, "points")?;
        let closed = read_boolean(input, "closed")?;
        if through.len() < 2 {
            return Err(refuse("a spline needs at least 2 points"));
        }
        emit_path(&geometry::spline(&through, closed))
    }
);

immediate_operator!(
    /// 📜️ Path from SVG path data.
    PathSvg, |input| {
        emit_path(&geometry::parse_svg_path(read_text(input, "data")?).map_err(refuse)?)
    }
);

fn edit(input: &Dictionary, change: impl FnOnce(&[PathSegment]) -> Result<Vec<PathSegment>, EvalError>) -> Result<Dictionary, EvalError> {
    let source = drawing(input, "drawing")?;
    with_kernel(|store| {
        let scene = store.flatten_scene(&source.handle).map_err(kernel)?;
        let outline: Vec<PathSegment> = geometry::leaves(&scene).into_iter().filter(|leaf| !leaf.text).flat_map(|leaf| leaf.segments).collect();
        let edited = change(&outline)?;
        if edited.len() < 2 {
            return Err(refuse("the drawing has no outline to edit"));
        }
        let mut handle = store.path(&edited).map_err(kernel)?;
        if let [only] = scene.nodes.as_slice() {
            handle = restyle(store, handle, only)?;
        }
        emit(store, &handle, source.name.as_deref())
    })
}

fn restyle(store: &mut DrawingStore, mut handle: flow_extension_sdk::DrawingHandle, style: &flow_extension_sdk::SceneNode) -> Result<flow_extension_sdk::DrawingHandle, EvalError> {
    if let Some(fill) = style.fill.clone() {
        handle = store.set_fill(&handle, fill).map_err(kernel)?;
    }
    if let Some(stroke) = style.stroke.clone() {
        handle = store.set_stroke(&handle, stroke).map_err(kernel)?;
    }
    if style.opacity != 1.0 {
        handle = store.set_opacity(&handle, style.opacity).map_err(kernel)?;
    }
    Ok(handle)
}

immediate_operator!(
    /// 🔒️ Closes every open contour.
    PathClose, |input| {
        edit(input, |outline| Ok(geometry::segments_of(&geometry::contours(outline).into_iter().map(|contour| Contour { closed: true, ..contour }).collect::<Vec<_>>())))
    }
);

immediate_operator!(
    /// ↩️ Reverses the direction of every contour.
    PathReverse, |input| {
        edit(input, |outline| Ok(geometry::segments_of(&geometry::contours(outline).iter().rev().map(geometry::reversed).collect::<Vec<_>>())))
    }
);

fn polylines(flats: &[Flat]) -> Vec<PathSegment> {
    flats.iter().filter(|flat| flat.points.len() > 1).flat_map(|flat| geometry::polyline(&flat.points, flat.closed)).collect()
}

immediate_operator!(
    /// 🪄️ Parallel outline at a distance.
    PathOffset, |input| {
        let by = read_number(input, "distance")?;
        edit(input, |outline| {
            let flats = flat(outline)?;
            let moved = flats.iter().map(|source| geometry::offset(source, by).ok_or_else(|| refuse("the offset collapses the outline"))).collect::<Result<Vec<_>, _>>()?;
            Ok(polylines(&moved))
        })
    }
);

immediate_operator!(
    /// 🪶️ Removes points that barely change the outline.
    PathSimplify, |input| {
        let tolerance = size(input, "tolerance")?;
        edit(input, |outline| {
            let flats = flat(outline)?;
            if flats.iter().any(|flat| flat.points.len() > 5000) {
                return Err(refuse("a contour is too detailed to simplify (more than 5000 points)"));
            }
            Ok(polylines(&flats.iter().map(|source| geometry::simplify(source, tolerance)).collect::<Vec<_>>()))
        })
    }
);

fn outline_of(input: &Dictionary) -> Result<(Vec<Flat>, f64), EvalError> {
    let source = drawing(input, "drawing")?;
    let flats: Vec<Flat> = with_kernel(|store| Ok(flat_leaves(store, &source.handle)?.into_iter().filter(|(_, text)| !text).flat_map(|(flats, _)| flats).collect()))?;
    let total = geometry::length(&flats);
    if total > 0.0 && total.is_finite() { Ok((flats, total)) } else { Err(refuse("the drawing has no length")) }
}

immediate_operator!(
    /// 📍️ Point, tangent and length at a fraction of the outline.
    PathAt, |input| {
        let t = read_number(input, "t")?;
        if !(0.0..=1.0).contains(&t) {
            return Err(refuse("t must be between 0 and 1"));
        }
        let (flats, total) = outline_of(input)?;
        let (at, tangent) = geometry::sample(&flats, total * t).ok_or_else(|| refuse("the drawing has no length"))?;
        let angle = tangent[1].atan2(tangent[0]);
        finite(&[at[0], at[1], tangent[0], tangent[1], angle, total * t])?;
        Ok(outputs([("point", coordinates("point", at)), ("tangent", coordinates("vector", tangent)), ("direction", number(angle)?), ("length", number(total * t)?)]))
    }
);

immediate_operator!(
    /// ➗️ Points that divide the outline into equal parts.
    PathDivide, |input| {
        let parts = count(input, "count", 1, 10_000)?;
        let (flats, total) = outline_of(input)?;
        let closed = matches!(flats.as_slice(), [only] if only.closed);
        let samples: Vec<_> = (0..if closed { parts } else { parts + 1 }).filter_map(|index| geometry::sample(&flats, total * index as f64 / parts as f64)).collect();
        finite(&[total / parts as f64])?;
        let at = coordinate_list("point", &samples.iter().map(|sample| sample.0).collect::<Vec<_>>())?;
        let tangents = coordinate_list("vector", &samples.iter().map(|sample| sample.1).collect::<Vec<_>>())?;
        Ok(outputs([("points", at), ("tangents", tangents), ("spacing", number(total / parts as f64)?)]))
    }
);
