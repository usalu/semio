//! 🔍️ Inspecting and exporting operators.

use super::geometry::{self, Flat};
use super::values::*;
use flow_extension_sdk::authoring::{boolean, number, outputs, text};
use flow_extension_sdk::{export_pdf_json, immediate_operator, DrawingKernel};
use neural_engine::{Dictionary, EvalError};

type Shapes = Vec<(Vec<Flat>, bool)>;

fn shapes(input: &Dictionary) -> Result<Shapes, EvalError> {
    let source = drawing(input, "drawing")?;
    with_kernel(|store| flat_leaves(store, &source.handle))
}

fn outlines(shapes: Shapes) -> Vec<Vec<Flat>> {
    shapes.into_iter().filter(|(_, text)| !text).map(|(flats, _)| flats).collect()
}

immediate_operator!(
    /// 📦️ Bounding box of a drawing.
    InspectBounds, |input| {
        let flats: Vec<Flat> = shapes(input)?.into_iter().flat_map(|(flats, _)| flats).collect();
        let [x, y, width, height] = geometry::bounds(&flats).ok_or_else(|| refuse("the drawing is empty"))?;
        finite(&[x, y, width, height, x + width / 2.0, y + height / 2.0])?;
        Ok(outputs([("x", number(x)?), ("y", number(y)?), ("width", number(width)?), ("height", number(height)?), ("center", coordinates("point", [x + width / 2.0, y + height / 2.0]))]))
    }
);

immediate_operator!(
    /// ⬛️ Enclosed area, summed over the shapes of a drawing.
    InspectArea, |input| {
        let area: f64 = outlines(shapes(input)?).iter().map(|flats| geometry::area(flats)).sum();
        Ok(outputs([("area", number(area)?)]))
    }
);

immediate_operator!(
    /// ⭕️ Length of all outlines.
    InspectPerimeter, |input| {
        let length: f64 = outlines(shapes(input)?).iter().map(|flats| geometry::length(flats)).sum();
        Ok(outputs([("perimeter", number(length)?)]))
    }
);

immediate_operator!(
    /// 🎯️ Whether a point lies in a drawing.
    InspectContains, |input| {
        let at = point_of(optional(input, "point").ok_or_else(|| EvalError::MissingInput("point".into()))?, "point")?;
        Ok(outputs([("inside", boolean(outlines(shapes(input)?).iter().any(|flats| geometry::contains(flats, at))))]))
    }
);

immediate_operator!(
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
                    return Err(refuse("the drawing has too many points"));
                }
            }
            Ok(anchors)
        })?;
        let total = anchors.len();
        Ok(outputs([("points", coordinate_list("point", &anchors)?), ("count", tally(total)?)]))
    }
);

immediate_operator!(
    /// 🔢️ Number of shapes and contours.
    InspectCount, |input| {
        let shapes = shapes(input)?;
        let contours = shapes.iter().filter(|(_, text)| !text).map(|(flats, _)| flats.len()).sum();
        Ok(outputs([("shapes", tally(shapes.len())?), ("contours", tally(contours)?)]))
    }
);

immediate_operator!(
    /// 🏷️ Name of a named group.
    InspectName, |input| {
        Ok(outputs([("name", text(drawing(input, "drawing")?.name.unwrap_or_default()))]))
    }
);

immediate_operator!(
    /// 📄️ Drawing as SVG text.
    ExportSvg, |input| {
        let source = drawing(input, "drawing")?;
        let svg = with_kernel(|store| store.export_svg(&source.handle).map_err(kernel))?;
        Ok(outputs([("svg", text(svg))]))
    }
);

immediate_operator!(
    /// 📑️ Drawing as a PDF file in base64.
    ExportPdf, |input| {
        let source = drawing(input, "drawing")?;
        let reply = semio_framework_pack_json::parse(&export_pdf_json(source.handle.as_str()), semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|_| refuse("the PDF export failed"))?;
        match reply.get("pdf").and_then(semio_framework_pack_json::Value::as_str) {
            Some(pdf) => Ok(outputs([("pdf", text(pdf))])),
            None => Err(refuse(reply.get("error").and_then(semio_framework_pack_json::Value::as_str).unwrap_or("the PDF export failed"))),
        }
    }
);
