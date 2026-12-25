//! 🖋️ Creation of entities on the current layer with the current colour, linetype and lineweight.

use super::geometry::{angle, circle_through, distance, dot, left, sub, sweep, turn, unit, Point, EPSILON};
use super::*;
use semio_s_artifact_stdio_dwg_snapshot_objects_entities::*;
use std::f64::consts::{PI, TAU};

pub(crate) fn z_axis() -> Vec<f64> {
    vec![0.0, 0.0, 1.0]
}

pub(crate) fn xyz(point: Point) -> Vec<f64> {
    vec![point[0], point[1], 0.0]
}

fn single(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, space: DwgEditSpace, build: impl FnOnce(&Draft, DwgEntityCommon) -> Result<(u16, &'static str, DwgEntityBody), DwgEditFault>) -> DwgEditResult {
    let mut draft = Draft::new(drawing, header);
    let record = draft.space_record(space)?;
    let common = draft.current_common()?;
    let (type_code, class_name, body) = build(&draft, common)?;
    let handle = draft.adopt(record, entity_object(type_code, class_name, body));
    draft.selection = vec![handle];
    draft.finish()
}

pub fn create_line(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, space: DwgEditSpace, start: Point, end: Point) -> DwgEditResult {
    finite_points(&[start, end])?;
    positive(distance(start, end))?;
    single(drawing, header, space, |_, common| Ok((19, "LINE", DwgEntityBody::Line(DwgLineEntity { common, start: xyz(start), end: xyz(end), extrusion: z_axis(), ..Default::default() }))))
}

pub(crate) fn polyline_body(common: DwgEntityCommon, vertices: &[DwgEditVertex], closed: bool) -> DwgEntityBody {
    DwgEntityBody::LwPolyline(DwgLwPolylineEntity { common, closed, extrusion: z_axis(), vertices: vertices.iter().map(|vertex| DwgLwPolylineVertex { point: vertex.point.to_vec(), bulge: vertex.bulge, ..Default::default() }).collect(), ..Default::default() })
}

pub fn create_polyline(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, space: DwgEditSpace, vertices: &[DwgEditVertex], closed: bool) -> DwgEditResult {
    for vertex in vertices {
        finite(&[vertex.point[0], vertex.point[1], vertex.bulge])?;
    }
    if vertices.len() < 2 || vertices.iter().all(|vertex| distance(vertex.point, vertices[0].point) <= EPSILON) {
        return Err(DwgEditFault::Degenerate);
    }
    single(drawing, header, space, |_, common| Ok((77, "LWPOLYLINE", polyline_body(common, vertices, closed))))
}

pub fn create_rectangle(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, space: DwgEditSpace, corner: Point, opposite: Point) -> DwgEditResult {
    finite_points(&[corner, opposite])?;
    positive((opposite[0] - corner[0]).abs())?;
    positive((opposite[1] - corner[1]).abs())?;
    let vertices = [corner, [opposite[0], corner[1]], opposite, [corner[0], opposite[1]]].map(|point| DwgEditVertex { point, bulge: 0.0 });
    create_polyline(drawing, header, space, &vertices, true)
}

/// ⬡️ A regular polygon whose first vertex (inscribed) or first edge midpoint (circumscribed) lies at `rotation`.
pub fn create_polygon(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, space: DwgEditSpace, center: Point, radius: f64, sides: u32, inscribed: bool, rotation: f64) -> DwgEditResult {
    finite(&[center[0], center[1], rotation])?;
    let radius = positive(radius)?;
    if !(3..=1024).contains(&sides) {
        return Err(DwgEditFault::OutOfRange);
    }
    let half = PI / f64::from(sides);
    let (reach, first) = if inscribed { (radius, rotation) } else { (radius / half.cos(), rotation + half) };
    let vertices: Vec<DwgEditVertex> = (0..sides).map(|corner| DwgEditVertex { point: geometry::polar(center, reach, first + TAU * f64::from(corner) / f64::from(sides)), bulge: 0.0 }).collect();
    create_polyline(drawing, header, space, &vertices, true)
}

pub fn create_circle(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, space: DwgEditSpace, center: Point, radius: f64) -> DwgEditResult {
    finite(&center)?;
    let radius = positive(radius)?;
    single(drawing, header, space, |_, common| Ok((18, "CIRCLE", DwgEntityBody::Circle(DwgCircleEntity { common, center: xyz(center), radius, extrusion: z_axis(), ..Default::default() }))))
}

/// 🌙️ The arc running counter-clockwise from `start_angle` to `end_angle`.
pub fn create_arc(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, space: DwgEditSpace, center: Point, radius: f64, start_angle: f64, end_angle: f64) -> DwgEditResult {
    finite(&[center[0], center[1], start_angle, end_angle])?;
    let radius = positive(radius)?;
    if sweep(start_angle, end_angle) >= TAU {
        return Err(DwgEditFault::Degenerate);
    }
    single(drawing, header, space, |_, common| Ok((17, "ARC", DwgEntityBody::Arc(DwgArcEntity { common, center: xyz(center), radius, extrusion: z_axis(), start_angle: turn(start_angle), end_angle: turn(end_angle), ..Default::default() }))))
}

pub fn create_arc_three_points(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, space: DwgEditSpace, start: Point, through: Point, end: Point) -> DwgEditResult {
    finite_points(&[start, through, end])?;
    let (center, radius) = circle_through(start, through, end).ok_or(DwgEditFault::Degenerate)?;
    let (mut from, mut to) = (angle(sub(start, center)), angle(sub(end, center)));
    if geometry::cross(sub(through, start), sub(end, start)) < 0.0 {
        std::mem::swap(&mut from, &mut to);
    }
    create_arc(drawing, header, space, center, radius, from, to)
}

pub fn create_ellipse(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, space: DwgEditSpace, center: Point, major_axis: Point, ratio: f64, start_parameter: f64, end_parameter: f64) -> DwgEditResult {
    finite(&[center[0], center[1], major_axis[0], major_axis[1], start_parameter, end_parameter])?;
    positive(geometry::length(major_axis))?;
    let ratio = positive(ratio)?;
    if ratio > 1.0 {
        return Err(DwgEditFault::OutOfRange);
    }
    let full = (end_parameter - start_parameter).abs() >= TAU - 1e-9;
    let (start_parameter, end_parameter) = if full { (0.0, TAU) } else { (turn(start_parameter), turn(start_parameter) + sweep(start_parameter, end_parameter)) };
    single(drawing, header, space, |_, common| Ok((35, "ELLIPSE", DwgEntityBody::Ellipse(DwgEllipseEntity { common, center: xyz(center), major_axis: xyz(major_axis), extrusion: z_axis(), axis_ratio: ratio, start_parameter, end_parameter }))))
}

/// 〰️ A clamped uniform B-spline over the control points, periodic-free; `closed` repeats the first point.
pub fn create_spline(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, space: DwgEditSpace, control_points: &[Point], degree: u32, closed: bool) -> DwgEditResult {
    finite_points(control_points)?;
    if !(1..=11).contains(&degree) {
        return Err(DwgEditFault::OutOfRange);
    }
    let mut points = control_points.to_vec();
    if closed {
        points.extend(control_points.first().copied());
    }
    let degree_count = degree as usize;
    if points.len() <= degree_count || points.iter().all(|point| distance(*point, points[0]) <= EPSILON) {
        return Err(DwgEditFault::Degenerate);
    }
    let spans = points.len() - degree_count;
    let knots: Vec<f64> = (0..points.len() + degree_count + 1).map(|knot| knot.saturating_sub(degree_count).min(spans) as f64).collect();
    let flat: Vec<f64> = points.iter().flat_map(|point| [point[0], point[1], 0.0]).collect();
    single(drawing, header, space, |_, common| Ok((36, "SPLINE", DwgEntityBody::Spline(DwgSplineEntity { common, degree, rational: false, closed, periodic: false, knot_tolerance: 1e-10, control_tolerance: 1e-10, knots, control_points: flat, weights: Vec::new() }))))
}

pub fn create_point(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, space: DwgEditSpace, at: Point) -> DwgEditResult {
    finite(&at)?;
    single(drawing, header, space, |_, common| Ok((27, "POINT", DwgEntityBody::Point(DwgPointEntity { common, point: xyz(at), extrusion: z_axis(), ..Default::default() }))))
}

fn current_text_style(draft: &Draft) -> u64 {
    let style = draft.header.relations.text_style;
    if draft.get(style).is_some() { style } else { new_document_handles::STANDARD_TEXT_STYLE }
}

fn current_dimension_style(draft: &Draft) -> u64 {
    let style = draft.header.relations.dimension_style;
    if draft.get(style).is_some() { style } else { new_document_handles::STANDARD_DIMSTYLE }
}

pub fn create_text(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, space: DwgEditSpace, at: Point, height: f64, rotation: f64, value: &str) -> DwgEditResult {
    finite(&[at[0], at[1], rotation])?;
    let height = positive(height)?;
    if value.is_empty() {
        return Err(DwgEditFault::Degenerate);
    }
    single(drawing, header, space, |draft, common| Ok((1, "TEXT", DwgEntityBody::Text(DwgTextEntity { common, insertion: at.to_vec(), extrusion: z_axis(), rotation: turn(rotation), height, width_factor: 1.0, value: value.into(), style_handle: current_text_style(draft), ..Default::default() }))))
}

/// 📜️ Multi-line text wrapped at `width` (`0` = no wrapping), anchored at the top left.
pub fn create_mtext(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, space: DwgEditSpace, at: Point, width: f64, height: f64, rotation: f64, value: &str) -> DwgEditResult {
    finite(&[at[0], at[1], width, rotation])?;
    let height = positive(height)?;
    if value.is_empty() || width < 0.0 {
        return Err(DwgEditFault::Degenerate);
    }
    single(drawing, header, space, |draft, common| Ok((44, "MTEXT", DwgEntityBody::MText(DwgMTextEntity { common, insertion: xyz(at), extrusion: z_axis(), x_axis_direction: vec![rotation.cos(), rotation.sin(), 0.0], rectangle_width: width, height, attachment: 1, drawing_direction: 1, value: value.replace('\n', "\\P"), style_handle: current_text_style(draft), line_spacing_style: 1, line_spacing_factor: 1.0, ..Default::default() }))))
}

/// ▨️ A solid or `ANSI31`-style lined hatch bounded by closed polyline loops.
pub fn create_hatch(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, space: DwgEditSpace, loops: &[Vec<DwgEditVertex>], pattern: Option<(f64, f64)>) -> DwgEditResult {
    for vertex in loops.iter().flatten() {
        finite(&[vertex.point[0], vertex.point[1], vertex.bulge])?;
    }
    if loops.is_empty() || loops.iter().any(|boundary| boundary.len() < 2) {
        return Err(DwgEditFault::Degenerate);
    }
    let lines = match pattern {
        None => Vec::new(),
        Some((angle, spacing)) => {
            finite(&[angle])?;
            let spacing = positive(spacing)?;
            let direction = angle + PI / 4.0;
            vec![DwgHatchPatternLine { angle: direction, base: vec![0.0, 0.0], offset: vec![-direction.sin() * spacing, direction.cos() * spacing], dashes: Vec::new() }]
        }
    };
    let paths = loops.iter().enumerate().map(|(index, boundary)| DwgHatchPath { flags: if index == 0 { 3 } else { 2 }, closed: true, has_bulges: boundary.iter().any(|vertex| vertex.bulge != 0.0), vertices: boundary.iter().map(|vertex| DwgHatchVertex { point: vertex.point.to_vec(), bulge: vertex.bulge }).collect(), ..Default::default() }).collect();
    single(drawing, header, space, |_, common| {
        Ok((78, "HATCH", DwgEntityBody::Hatch(DwgHatchEntity { common, extrusion: z_axis(), pattern_name: if pattern.is_some() { "ANSI31" } else { "SOLID" }.into(), solid: pattern.is_none(), paths, pattern_type: 1, pattern_angle: pattern.map_or(0.0, |(angle, _)| angle), pattern_scale: pattern.map_or(1.0, |(_, spacing)| spacing / 0.125), pattern_lines: lines, ..Default::default() })))
    })
}

/// ↗️ A leader through `points` whose first point carries the arrowhead.
pub fn create_leader(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, space: DwgEditSpace, points: &[Point]) -> DwgEditResult {
    finite_points(points)?;
    if points.len() < 2 || points.windows(2).any(|pair| distance(pair[0], pair[1]) <= EPSILON) {
        return Err(DwgEditFault::Degenerate);
    }
    let flat: Vec<f64> = points.iter().flat_map(|point| [point[0], point[1], 0.0]).collect();
    single(drawing, header, space, |draft, common| Ok((45, "LEADER", DwgEntityBody::Leader(DwgLeaderEntity { common, annotation_type: 3, points: flat, origin: vec![0.0; 3], extrusion: z_axis(), x_direction: vec![1.0, 0.0, 0.0], block_offset: vec![0.0; 3], annotation_offset: vec![0.0; 3], arrowhead: true, dimension_style_handle: current_dimension_style(draft), ..Default::default() }))))
}

/// 📦️ A reference to the block record `block`, with one attribute per variable attribute definition of the block.
pub fn create_insert(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, space: DwgEditSpace, block: u64, at: Point, scale: Point, rotation: f64) -> DwgEditResult {
    finite(&[at[0], at[1], scale[0], scale[1], rotation])?;
    positive(scale[0].abs())?;
    positive(scale[1].abs())?;
    let mut draft = Draft::new(drawing, header);
    let record = draft.space_record(space)?;
    let common = draft.current_common()?;
    let handle = insert_reference(&mut draft, record, common, block, at, scale, rotation)?;
    draft.selection = vec![handle];
    draft.finish()
}

pub(crate) fn insert_reference(draft: &mut Draft, record: u64, common: DwgEntityCommon, block: u64, at: Point, scale: Point, rotation: f64) -> Result<u64, DwgEditFault> {
    let definition = block_record(draft.require(block)?).ok_or(DwgEditFault::MissingObject)?;
    if draft.model_record() == Ok(block) || draft.paper_record() == Ok(block) || super::blocks::references(draft, block, record) {
        return Err(DwgEditFault::InUse);
    }
    let base = definition.base_point;
    let backreferenced = !definition.insert_backreference_handles.is_empty();
    let members = draft.members(block)?;
    let handle = draft.allocate();
    let map = geometry::Affine::translation(at);
    let (sin, cos) = rotation.sin_cos();
    let place = |point: &[f64]| {
        let local = [(point.first().copied().unwrap_or_default() - base[0]) * scale[0], (point.get(1).copied().unwrap_or_default() - base[1]) * scale[1]];
        map.point([local[0] * cos - local[1] * sin, local[0] * sin + local[1] * cos])
    };
    let definitions: Vec<DwgAttributeEntity> = members.iter().filter_map(|member| draft.get(*member).and_then(entity_body)).filter_map(|body| match body {
        DwgEntityBody::AttributeDefinition(value) if value.flags & 2 == 0 => Some(value.clone()),
        _ => None,
    }).collect();
    let mut attributes = Vec::new();
    for definition in definitions {
        let mut attribute = definition;
        attribute.common = DwgEntityCommon { layer_handle: common.layer_handle, ..attribute.common.clone() };
        attribute.insertion = place(&attribute.insertion).to_vec();
        attribute.alignment = attribute.alignment.as_deref().map(|point| place(point).to_vec());
        attribute.height *= scale[1].abs();
        attribute.rotation = turn(attribute.rotation + rotation);
        attributes.push(draft.attach(handle, entity_object(2, "ATTRIB", DwgEntityBody::Attribute(attribute))));
    }
    let sequence_end = (!attributes.is_empty()).then(|| draft.attach(handle, entity_object(6, "SEQEND", DwgEntityBody::SequenceEnd(DwgSequenceEndEntity { common: common.clone() }))));
    let mut object = entity_object(7, "INSERT", DwgEntityBody::Insert(DwgInsertEntity { common, insertion: xyz(at), scale: vec![scale[0], scale[1], scale[0].abs()], rotation: turn(rotation), extrusion: z_axis(), block_header_handle: block, attribute_handles: attributes, sequence_end_handle: sequence_end }));
    object.handle = handle;
    draft.adopt(record, object);
    if backreferenced {
        draft.change(block, |object| {
            if let Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::BlockHeader(value))) = object.body.as_mut() {
                value.insert_backreference_handles.push(handle);
            }
            Ok(())
        })?;
    }
    Ok(handle)
}

fn dimension_common(draft: &Draft, common: DwgEntityCommon, text_midpoint: Point, measurement: f64) -> DwgDimensionEntityCommon {
    DwgDimensionEntityCommon { common, extrusion: z_axis(), text_midpoint: text_midpoint.to_vec(), insertion_scale: vec![1.0; 3], line_spacing_factor: 1.0, actual_measurement: measurement, clone_insertion_point: vec![0.0, 0.0], dimension_style_handle: current_dimension_style(draft), ..Default::default() }
}

/// 📏️ The distance between `first` and `second` measured along `rotation`, its line passing through `line_point`.
pub fn create_linear_dimension(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, space: DwgEditSpace, first: Point, second: Point, line_point: Point, rotation: f64) -> DwgEditResult {
    finite(&[first[0], first[1], second[0], second[1], line_point[0], line_point[1], rotation])?;
    let along = [rotation.cos(), rotation.sin()];
    let measurement = positive(dot(sub(second, first), along).abs())?;
    let normal = left(along);
    let height = dot(sub(line_point, second), normal);
    let definition = geometry::add(second, geometry::scale(normal, height));
    let middle = geometry::sub(definition, geometry::scale(along, dot(sub(second, first), along) / 2.0));
    single(drawing, header, space, |draft, common| Ok((21, "DIMENSION", DwgEntityBody::DimensionLinear(DwgLinearDimensionEntity { dimension: dimension_common(draft, common, middle, measurement), extension_line_1: xyz(first), extension_line_2: xyz(second), definition_point: xyz(definition), oblique_angle: 0.0, dimension_rotation: turn(rotation) }))))
}

/// 📐️ The true distance between `first` and `second`, offset to pass through `line_point`.
pub fn create_aligned_dimension(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, space: DwgEditSpace, first: Point, second: Point, line_point: Point) -> DwgEditResult {
    finite_points(&[first, second, line_point])?;
    let along = unit(sub(second, first)).ok_or(DwgEditFault::Degenerate)?;
    let measurement = distance(first, second);
    let normal = left(along);
    let definition = geometry::add(second, geometry::scale(normal, dot(sub(line_point, second), normal)));
    let middle = geometry::sub(definition, geometry::scale(along, measurement / 2.0));
    single(drawing, header, space, |draft, common| Ok((22, "DIMENSION", DwgEntityBody::DimensionAligned(DwgAlignedDimensionEntity { dimension: dimension_common(draft, common, middle, measurement), extension_line_1: xyz(first), extension_line_2: xyz(second), definition_point: xyz(definition), oblique_angle: 0.0 }))))
}

/// ◔️ The radius of the circle or arc `target`, labelled at `text_point`.
pub fn create_radius_dimension(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, space: DwgEditSpace, target: u64, text_point: Point) -> DwgEditResult {
    radial_dimension(drawing, header, space, target, text_point, false)
}

/// ⌀️ The diameter of the circle or arc `target`, labelled at `text_point`.
pub fn create_diameter_dimension(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, space: DwgEditSpace, target: u64, text_point: Point) -> DwgEditResult {
    radial_dimension(drawing, header, space, target, text_point, true)
}

fn radial_dimension(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, space: DwgEditSpace, target: u64, text_point: Point, diameter: bool) -> DwgEditResult {
    finite(&text_point)?;
    let draft = Draft::new(drawing, header);
    let (center, radius) = match draft.entity(target)? {
        DwgEntityBody::Circle(circle) => (super::modify::world(&circle.extrusion, &circle.center)?, circle.radius),
        DwgEntityBody::Arc(arc) => (super::modify::world(&arc.extrusion, &arc.center)?, arc.radius),
        _ => return Err(DwgEditFault::Unsupported),
    };
    let toward = unit(sub(text_point, center)).ok_or(DwgEditFault::Degenerate)?;
    let chord = geometry::add(center, geometry::scale(toward, radius));
    let opposite = geometry::sub(center, geometry::scale(toward, radius));
    let leader = (distance(text_point, center) - radius).max(0.0);
    single(drawing, header, space, |draft, common| {
        let value = DwgRadialDimensionEntity { dimension: dimension_common(draft, common, text_point, if diameter { radius * 2.0 } else { radius }), definition_point: xyz(if diameter { opposite } else { center }), chord_point: xyz(chord), leader_length: leader };
        Ok(if diameter { (26, "DIMENSION", DwgEntityBody::DimensionDiameter(value)) } else { (25, "DIMENSION", DwgEntityBody::DimensionRadius(value)) })
    })
}

/// ∠️ The angle at `vertex` between `first` and `second`, its arc passing through `arc_point`.
pub fn create_angular_dimension(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, space: DwgEditSpace, vertex: Point, first: Point, second: Point, arc_point: Point) -> DwgEditResult {
    finite_points(&[vertex, first, second, arc_point])?;
    let (a, b, at) = (unit(sub(first, vertex)).ok_or(DwgEditFault::Degenerate)?, unit(sub(second, vertex)).ok_or(DwgEditFault::Degenerate)?, unit(sub(arc_point, vertex)).ok_or(DwgEditFault::Degenerate)?);
    let inner = sweep(angle(a), angle(b));
    let measurement = if turn(angle(at) - angle(a)) <= inner { inner } else { TAU - inner };
    single(drawing, header, space, |draft, common| Ok((23, "DIMENSION", DwgEntityBody::DimensionAngular3Point(DwgAngular3PointDimensionEntity { dimension: dimension_common(draft, common, arc_point, measurement), definition_point: xyz(arc_point), extension_line_1: xyz(first), extension_line_2: xyz(second), vertex: xyz(vertex) }))))
}
