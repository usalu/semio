//! 🔍️ Inspecting and exporting operators.

use super::direct::direct_operator;
use super::geometry::{self, Flat};
use super::staged::{staged_operator, Tick, Work};
use super::values::*;
use flow_extension_sdk::authoring::{boolean, number, outputs, text};
use flow_extension_sdk::{export_pdf_json, DrawingKernel, FillRule};
use neural_engine::{Dictionary, EvalError};

type Shapes = Vec<(Vec<Flat>, bool)>;

fn shapes(input: &Dictionary) -> Result<Shapes, EvalError> {
    let source = drawing(input, "drawing")?;
    with_kernel(|store| flat_leaves(store, &source.handle))
}

fn outlines(shapes: Shapes) -> Vec<Vec<Flat>> {
    shapes.into_iter().filter(|(_, text)| !text).map(|(flats, _)| flats).collect()
}

/// 🫧️ The outlines of each shape with its fill rule.
fn filled(input: &Dictionary) -> Result<Vec<(Vec<Flat>, FillRule)>, EvalError> {
    let source = drawing(input, "drawing")?;
    with_kernel(|store| leaves(store, &source.handle)?.into_iter().filter(|leaf| !leaf.text).map(|leaf| Ok((flat(&leaf.segments)?, leaf.rule))).collect())
}

/// ✳️ Whether the painted area of a shape differs from the sum of its contour areas: even-odd, crossing or overlapping same-wound contours.
fn tangled(flats: &[Flat], rule: FillRule) -> bool {
    let closed: Vec<&Flat> = flats.iter().filter(|flat| flat.closed && flat.points.len() > 2).collect();
    if rule == FillRule::Evenodd {
        return true;
    }
    let outlines: Vec<([f64; 4], f64)> = closed.iter().filter_map(|flat| Some((geometry::bounds(std::slice::from_ref(*flat))?, geometry::signed_area(&flat.points)))).collect();
    let overlap = |a: &[f64; 4], b: &[f64; 4]| a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3];
    closed.iter().any(|flat| geometry::crosses_itself(flat)) || outlines.iter().enumerate().any(|(index, one)| outlines[index + 1..].iter().any(|other| one.1.signum() == other.1.signum() && overlap(&one.0, &other.0)))
}

/// ⬛️ Painted area of one shape; a tangled one is first rewound into simple nonzero outlines.
fn painted_area(flats: &[Flat], rule: FillRule) -> Result<f64, EvalError> {
    if !tangled(flats, rule) {
        return Ok(geometry::area(flats));
    }
    let segments: Vec<_> = flats.iter().filter(|flat| flat.closed && flat.points.len() > 2).flat_map(|flat| geometry::polyline(&flat.points, true)).collect();
    if segments.is_empty() {
        return Ok(0.0);
    }
    let rewound = with_kernel(|store| store.nonzero_outlines(&segments, rule).map_err(kernel))?;
    Ok(geometry::area(&flat(&rewound)?))
}

fn enclosed(input: &Dictionary, tick: Tick) -> Result<Work, EvalError> {
    let shapes = filled(input)?;
    Ok(Box::pin(async move {
        tick.plan(shapes.len());
        let mut area = 0.0;
        for (flats, rule) in shapes {
            area += painted_area(&flats, rule)?;
            tick.turn().await;
        }
        Ok(outputs([("area", number(area)?)]))
    }))
}

direct_operator!(
    /// 📦️ Bounding box of a drawing.
    InspectBounds, |input| {
        let flats: Vec<Flat> = shapes(input)?.into_iter().flat_map(|(flats, _)| flats).collect();
        let [x, y, width, height] = geometry::bounds(&flats).ok_or_else(|| refuse("the drawing is empty", "die Zeichnung ist leer"))?;
        finite(&[x, y, width, height, x + width / 2.0, y + height / 2.0])?;
        Ok(outputs([("x", number(x)?), ("y", number(y)?), ("width", number(width)?), ("height", number(height)?), ("center", coordinates("point", [x + width / 2.0, y + height / 2.0]))]))
    }
);

staged_operator!(
    /// ⬛️ Enclosed area, summed over the shapes of a drawing.
    InspectArea, enclosed
);

direct_operator!(
    /// ⭕️ Length of all outlines.
    InspectPerimeter, |input| {
        let length: f64 = outlines(shapes(input)?).iter().map(|flats| geometry::length(flats)).sum();
        Ok(outputs([("perimeter", number(length)?)]))
    }
);

direct_operator!(
    /// 🎯️ Whether a point lies in a drawing.
    InspectContains, |input| {
        let at = point_of(optional(input, "point").ok_or_else(|| EvalError::MissingInput("point".into()))?, "point")?;
        Ok(outputs([("inside", boolean(filled(input)?.iter().any(|(flats, rule)| geometry::contains(flats, at, *rule))))]))
    }
);

direct_operator!(
    /// ⚬️ Corner and end points of the outlines.
    InspectPoints, |input| {
        let source = drawing(input, "drawing")?;
        let anchors = with_kernel(|store| {
            let mut anchors = Vec::new();
            for leaf in leaves(store, &source.handle)?.into_iter().filter(|leaf| !leaf.text) {
                for contour in geometry::contours(&leaf.segments) {
                    let first = anchors.len();
                    anchors.push(contour.start);
                    anchors.extend(contour.body.iter().filter_map(|segment| match *segment {
                        semio_framework_2d::PathSegment::Line { to } | semio_framework_2d::PathSegment::Quad { to, .. } | semio_framework_2d::PathSegment::Cubic { to, .. } => Some(to),
                        _ => None,
                    }));
                    if contour.closed && anchors.len() > first + 1 && geometry::distance(anchors[first], anchors[anchors.len() - 1]) < 1e-9 {
                        anchors.pop();
                    }
                }
                if anchors.len() > geometry::MAX_POINTS {
                    return Err(refuse("the drawing has too many points", "die Zeichnung hat zu viele Punkte"));
                }
            }
            Ok(anchors)
        })?;
        let total = anchors.len();
        Ok(outputs([("points", coordinate_list("point", &anchors)?), ("count", tally(total)?)]))
    }
);

direct_operator!(
    /// 🔢️ Number of shapes and contours.
    InspectCount, |input| {
        let shapes = shapes(input)?;
        let contours = shapes.iter().filter(|(_, text)| !text).map(|(flats, _)| flats.len()).sum();
        Ok(outputs([("shapes", tally(shapes.len())?), ("contours", tally(contours)?)]))
    }
);

direct_operator!(
    /// 🏷️ Name of a named group.
    InspectName, |input| {
        Ok(outputs([("name", text(drawing(input, "drawing")?.name.unwrap_or_default()))]))
    }
);

/// 🏷️ The SVG document with the group name as its title.
fn titled(mut svg: String, name: Option<&str>) -> String {
    if let (Some(name), Some(open)) = (name.filter(|name| !name.is_empty()), svg.find('>')) {
        let escaped = name.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
        svg.insert_str(open + 1, &format!("<title>{escaped}</title>"));
    }
    svg
}

direct_operator!(
    /// 📄️ Drawing as SVG text.
    ExportSvg, |input| {
        let source = drawing(input, "drawing")?;
        let svg = with_kernel(|store| store.export_svg(&source.handle).map_err(kernel))?;
        Ok(outputs([("svg", text(titled(svg, source.name.as_deref())))]))
    }
);

direct_operator!(
    /// 📑️ Drawing as a PDF file in base64.
    ExportPdf, |input| {
        let source = drawing(input, "drawing")?;
        let reply = semio_framework_pack_json::parse(&export_pdf_json(source.handle.as_str()), semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|_| refuse("the PDF export failed", "der PDF-Export ist fehlgeschlagen"))?;
        match reply.get("pdf").and_then(semio_framework_pack_json::Value::as_str) {
            Some(pdf) => Ok(outputs([("pdf", text(pdf))])),
            None => Err(reply.get("error").and_then(semio_framework_pack_json::Value::as_str).map_or_else(|| refuse("the PDF export failed", "der PDF-Export ist fehlgeschlagen"), |error| EvalError::InvalidInput(error.into()))),
        }
    }
);
