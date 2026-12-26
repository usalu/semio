//! 🔧️ Transforms, copies, arrays, erase, explode, grips, draw order and property matching.

use super::geometry::{angle, circle_through, distance, turn, Affine, Point, HALF_TURN};
use super::create::{xyz, z_axis};
use super::*;
use semio_s_artifact_stdio_dwg_snapshot_objects_entities::*;
use std::f64::consts::TAU;

//#region 🔖️Coordinates
/// 🪟️ `+1` or `−1` for an extrusion along ±Z; other object coordinate systems are not edited.
pub(crate) fn facing(extrusion: &[f64]) -> Result<f64, DwgEditFault> {
    match extrusion {
        [] => Ok(1.0),
        [x, y, z] if x.abs() < 1e-9 && y.abs() < 1e-9 && z.abs() > 0.0 => Ok(z.signum()),
        _ => Err(DwgEditFault::Unsupported),
    }
}

pub(crate) fn plane(values: &[f64]) -> Point {
    [values.first().copied().unwrap_or_default(), values.get(1).copied().unwrap_or_default()]
}

/// 🌍️ The world position of an object-coordinate point.
pub(crate) fn world(extrusion: &[f64], values: &[f64]) -> Result<Point, DwgEditFault> {
    let [x, y] = plane(values);
    Ok([x * facing(extrusion)?, y])
}

fn map_in_place(values: &mut [f64], map: &Affine) {
    if values.len() >= 2 {
        let point = map.point([values[0], values[1]]);
        values[..2].copy_from_slice(&point);
    }
}

fn map_triples(values: &mut [f64], map: &Affine, height: f64) {
    for triple in values.chunks_mut(3) {
        map_in_place(triple, map);
        if let Some(z) = triple.get_mut(2) {
            *z *= height;
        }
    }
}

fn map_direction(values: &mut [f64], map: &Affine) {
    if values.len() >= 2 {
        let vector = map.vector([values[0], values[1]]);
        values[..2].copy_from_slice(&vector);
    }
}
//#endregion 🔖️Coordinates

//#region 🔖️Transform
/// ⬭️ The ellipse `center + u cos t + v sin t` over `[start, end]` with principal axes and a +Z normal.
fn principal(common: DwgEntityCommon, center: Point, z: f64, u: Point, v: Point, start: f64, end: f64) -> Result<DwgEllipseEntity, DwgEditFault> {
    let shift = 0.5 * (2.0 * geometry::dot(u, v)).atan2(geometry::dot(u, u) - geometry::dot(v, v));
    let major = geometry::add(geometry::scale(u, shift.cos()), geometry::scale(v, shift.sin()));
    let minor = geometry::add(geometry::scale(u, -shift.sin()), geometry::scale(v, shift.cos()));
    let size = positive(geometry::length(major))?;
    let ratio = positive(geometry::length(minor))? / size;
    let full = end - start >= TAU - 1e-9;
    let (mut from, mut to) = (start - shift, end - shift);
    if geometry::cross(major, minor) < 0.0 {
        (from, to) = (-to, -from);
    }
    let (from, to) = if full { (0.0, TAU) } else { (turn(from), turn(from) + (to - from)) };
    Ok(DwgEllipseEntity { common, center: vec![center[0], center[1], z], major_axis: xyz(major), extrusion: z_axis(), axis_ratio: ratio.min(1.0), start_parameter: from, end_parameter: to })
}

fn mirrored_alignment(horizontal: u16) -> u16 {
    match horizontal {
        0 => 2,
        2 => 0,
        other => other,
    }
}

struct TextFields<'a> {
    insertion: &'a mut Vec<f64>,
    alignment: &'a mut Option<Vec<f64>>,
    rotation: &'a mut f64,
    height: &'a mut f64,
    oblique: &'a mut f64,
    generation: &'a mut u16,
    horizontal: &'a mut u16,
}

fn transform_text(text: TextFields<'_>, map: &Affine, mirror_text: bool) -> Result<(), DwgEditFault> {
    let factor = map.similarity().ok_or(DwgEditFault::Unsupported)?;
    map_in_place(text.insertion, map);
    if let Some(alignment) = text.alignment.as_mut() {
        map_in_place(alignment, map);
    }
    *text.height *= factor;
    *text.rotation = turn(map.direction(*text.rotation));
    if map.determinant() < 0.0 {
        if mirror_text {
            *text.rotation = turn(*text.rotation + HALF_TURN);
            *text.generation ^= 2;
        } else {
            *text.oblique = -*text.oblique;
            if *text.horizontal <= 2 {
                if text.alignment.is_none() {
                    *text.alignment = Some(text.insertion.clone());
                }
                *text.horizontal = mirrored_alignment(*text.horizontal);
            }
        }
    }
    Ok(())
}

fn transform_dimension_common(dimension: &mut DwgDimensionEntityCommon, map: &Affine, factor: f64, measures_length: bool) {
    map_in_place(&mut dimension.text_midpoint, map);
    map_in_place(&mut dimension.clone_insertion_point, map);
    if dimension.text_rotation != 0.0 {
        dimension.text_rotation = turn(map.direction(dimension.text_rotation));
    }
    if measures_length {
        dimension.actual_measurement *= factor;
    }
}

fn transform_hatch(hatch: &mut DwgHatchEntity, map: &Affine) -> Result<(), DwgEditFault> {
    let similarity = map.similarity();
    let mirrored = map.determinant() < 0.0;
    for path in &mut hatch.paths {
        if similarity.is_none() && (path.vertices.iter().any(|vertex| vertex.bulge != 0.0) || path.edges.iter().any(|edge| edge.kind == DwgHatchEdgeKind::CircularArc)) {
            return Err(DwgEditFault::Unsupported);
        }
        for vertex in &mut path.vertices {
            map_in_place(&mut vertex.point, map);
            if mirrored {
                vertex.bulge = -vertex.bulge;
            }
        }
        for edge in &mut path.edges {
            match edge.kind {
                DwgHatchEdgeKind::Line => edge.points.chunks_mut(2).for_each(|point| map_in_place(point, map)),
                DwgHatchEdgeKind::CircularArc => {
                    map_in_place(&mut edge.points, map);
                    edge.radius *= similarity.unwrap_or(1.0);
                    let counter_clockwise = edge.counter_clockwise != mirrored;
                    let direction = map.direction(if edge.counter_clockwise { edge.start_angle } else { -edge.start_angle });
                    let span = edge.end_angle - edge.start_angle;
                    edge.start_angle = turn(if counter_clockwise { direction } else { -direction });
                    edge.end_angle = edge.start_angle + span;
                    edge.counter_clockwise = counter_clockwise;
                }
                DwgHatchEdgeKind::EllipticalArc => {
                    if similarity.is_none() {
                        return Err(DwgEditFault::Unsupported);
                    }
                    if edge.points.len() >= 4 {
                        map_in_place(&mut edge.points[..2], map);
                        map_direction(&mut edge.points[2..4], map);
                    }
                    edge.counter_clockwise = edge.counter_clockwise != mirrored;
                }
                DwgHatchEdgeKind::Spline => {
                    edge.control_points.chunks_mut(2).for_each(|point| map_in_place(point, map));
                    edge.fit_points.chunks_mut(2).for_each(|point| map_in_place(point, map));
                    edge.tangents.chunks_mut(2).for_each(|vector| map_direction(vector, map));
                }
            }
        }
    }
    hatch.seeds.chunks_mut(2).for_each(|point| map_in_place(point, map));
    if let Some(factor) = similarity {
        let turned = map.direction(0.0);
        let sense = if mirrored { -1.0 } else { 1.0 };
        hatch.pattern_angle = turn(sense * hatch.pattern_angle + turned);
        hatch.pattern_scale *= factor;
        for line in &mut hatch.pattern_lines {
            line.angle = turn(sense * line.angle + turned);
            map_direction(&mut line.base, map);
            map_direction(&mut line.offset, map);
            line.dashes.iter_mut().for_each(|dash| *dash *= factor);
        }
    }
    Ok(())
}

/// 🔀️ Applies a plane map to one entity body; a circle or arc under unequal scales becomes an ellipse, named in the result.
pub(crate) fn transform(body: &mut DwgEntityBody, world_map: &Affine, mirror_text: bool) -> Result<Option<(u16, &'static str)>, DwgEditFault> {
    let object_map = |extrusion: &[f64]| facing(extrusion).map(|sign| if sign < 0.0 { world_map.flipped() } else { *world_map });
    let similarity = world_map.similarity();
    let height = similarity.unwrap_or(1.0);
    let mirrored = world_map.determinant() < 0.0;
    let bulges = |mirrored: bool, bulge: f64| if mirrored { -bulge } else { bulge };
    match body {
        DwgEntityBody::Line(value) => {
            map_triples(&mut value.start, world_map, height);
            map_triples(&mut value.end, world_map, height);
        }
        DwgEntityBody::Point(value) => map_triples(&mut value.point, world_map, height),
        DwgEntityBody::Circle(value) => {
            let map = object_map(&value.extrusion)?;
            match similarity {
                Some(factor) => {
                    map_in_place(&mut value.center, &map);
                    value.radius *= factor;
                }
                None => {
                    let sign = facing(&value.extrusion)?;
                    let center = world(&value.extrusion, &value.center)?;
                    let ellipse = principal(value.common.clone(), world_map.point(center), value.center.get(2).copied().unwrap_or_default() * sign, world_map.vector([value.radius, 0.0]), world_map.vector([0.0, value.radius]), 0.0, TAU)?;
                    *body = DwgEntityBody::Ellipse(ellipse);
                    return Ok(Some((35, "ELLIPSE")));
                }
            }
        }
        DwgEntityBody::Arc(value) => {
            let map = object_map(&value.extrusion)?;
            match similarity {
                Some(factor) => {
                    map_in_place(&mut value.center, &map);
                    value.radius *= factor;
                    let (start, end) = (turn(map.direction(value.start_angle)), turn(map.direction(value.end_angle)));
                    (value.start_angle, value.end_angle) = if map.determinant() < 0.0 { (end, start) } else { (start, end) };
                }
                None => {
                    let sign = facing(&value.extrusion)?;
                    let center = world(&value.extrusion, &value.center)?;
                    let span = geometry::sweep(value.start_angle, value.end_angle);
                    let (u, v) = (world_map.vector([sign * value.radius, 0.0]), world_map.vector([0.0, value.radius]));
                    let ellipse = principal(value.common.clone(), world_map.point(center), value.center.get(2).copied().unwrap_or_default() * sign, u, v, value.start_angle, value.start_angle + span)?;
                    *body = DwgEntityBody::Ellipse(ellipse);
                    return Ok(Some((35, "ELLIPSE")));
                }
            }
        }
        DwgEntityBody::Ellipse(value) => {
            let sign = facing(&value.extrusion)?;
            let u = plane(&value.major_axis);
            let v = geometry::scale(geometry::left(u), value.axis_ratio * sign);
            let end = if value.end_parameter <= value.start_parameter { value.end_parameter + TAU } else { value.end_parameter };
            *value = principal(value.common.clone(), world_map.point(plane(&value.center)), value.center.get(2).copied().unwrap_or_default() * height, world_map.vector(u), world_map.vector(v), value.start_parameter, end)?;
        }
        DwgEntityBody::LwPolyline(value) => {
            if similarity.is_none() && value.vertices.iter().any(|vertex| vertex.bulge != 0.0) {
                return Err(DwgEditFault::Unsupported);
            }
            let map = object_map(&value.extrusion)?;
            let flipped = map.determinant() < 0.0;
            for vertex in &mut value.vertices {
                map_in_place(&mut vertex.point, &map);
                vertex.bulge = bulges(flipped, vertex.bulge);
                vertex.start_width = vertex.start_width.map(|width| width * height);
                vertex.end_width = vertex.end_width.map(|width| width * height);
            }
            value.constant_width = value.constant_width.map(|width| width * height);
        }
        DwgEntityBody::Polyline2d(value) => {
            facing(&value.extrusion)?;
            value.start_width *= height;
            value.end_width *= height;
        }
        DwgEntityBody::Vertex2d(value) => {
            map_in_place(&mut value.point, world_map);
            value.bulge = bulges(mirrored, value.bulge);
            value.start_width *= height;
            value.end_width *= height;
            if value.tangent != 0.0 {
                value.tangent = turn(world_map.direction(value.tangent));
            }
        }
        DwgEntityBody::Vertex(value) => map_triples(&mut value.point, world_map, height),
        DwgEntityBody::Polyline3d(_) | DwgEntityBody::PolyfaceMesh(_) | DwgEntityBody::PolyfaceFace(_) | DwgEntityBody::SequenceEnd(_) | DwgEntityBody::BlockBegin(_) | DwgEntityBody::BlockEnd(_) => {}
        DwgEntityBody::Spline(value) => map_triples(&mut value.control_points, world_map, height),
        DwgEntityBody::Face3d(value) => map_triples(&mut value.corners, world_map, height),
        DwgEntityBody::Solid(value) | DwgEntityBody::Trace(value) => {
            let map = object_map(&value.extrusion)?;
            value.corners.chunks_mut(2).for_each(|point| map_in_place(point, &map));
        }
        DwgEntityBody::Text(value) => {
            let map = object_map(&value.extrusion)?;
            transform_text(TextFields { insertion: &mut value.insertion, alignment: &mut value.alignment, rotation: &mut value.rotation, height: &mut value.height, oblique: &mut value.oblique_angle, generation: &mut value.generation, horizontal: &mut value.horizontal_alignment }, &map, mirror_text)?;
        }
        DwgEntityBody::Attribute(value) | DwgEntityBody::AttributeDefinition(value) => {
            let map = object_map(&value.extrusion)?;
            transform_text(TextFields { insertion: &mut value.insertion, alignment: &mut value.alignment, rotation: &mut value.rotation, height: &mut value.height, oblique: &mut value.oblique_angle, generation: &mut value.generation, horizontal: &mut value.horizontal_alignment }, &map, mirror_text)?;
        }
        DwgEntityBody::MText(value) => {
            let factor = similarity.ok_or(DwgEditFault::Unsupported)?;
            map_triples(&mut value.insertion, world_map, height);
            if value.x_axis_direction.len() < 2 {
                value.x_axis_direction = vec![1.0, 0.0, 0.0];
            }
            map_direction(&mut value.x_axis_direction, world_map);
            let size = positive(geometry::length(plane(&value.x_axis_direction)))?;
            let reverse = if mirrored && !mirror_text { -1.0 } else { 1.0 };
            value.x_axis_direction[..2].iter_mut().for_each(|component| *component *= reverse / size);
            if reverse < 0.0 {
                value.attachment = match value.attachment % 3 {
                    1 => value.attachment + 2,
                    0 if value.attachment > 0 => value.attachment - 2,
                    _ => value.attachment,
                };
            }
            value.height *= factor;
            value.rectangle_width *= factor;
            value.rectangle_height *= factor;
            value.extents_width *= factor;
            value.extents_height *= factor;
        }
        DwgEntityBody::Insert(value) => transform_insert(value, &object_map(&value.extrusion)?)?,
        DwgEntityBody::MInsert(value) => {
            let map = object_map(&value.insert.extrusion)?;
            let factor = map.similarity().ok_or(DwgEditFault::Unsupported)?;
            transform_insert(&mut value.insert, &map)?;
            value.column_spacing *= factor;
            value.row_spacing *= factor;
        }
        DwgEntityBody::DimensionLinear(value) => {
            let factor = similarity.ok_or(DwgEditFault::Unsupported)?;
            facing(&value.dimension.extrusion)?;
            transform_dimension_common(&mut value.dimension, world_map, factor, true);
            map_in_place(&mut value.extension_line_1, world_map);
            map_in_place(&mut value.extension_line_2, world_map);
            map_in_place(&mut value.definition_point, world_map);
            value.dimension_rotation = turn(world_map.direction(value.dimension_rotation));
        }
        DwgEntityBody::DimensionAligned(value) => {
            let factor = similarity.ok_or(DwgEditFault::Unsupported)?;
            facing(&value.dimension.extrusion)?;
            transform_dimension_common(&mut value.dimension, world_map, factor, true);
            map_in_place(&mut value.extension_line_1, world_map);
            map_in_place(&mut value.extension_line_2, world_map);
            map_in_place(&mut value.definition_point, world_map);
        }
        DwgEntityBody::DimensionRadius(value) | DwgEntityBody::DimensionDiameter(value) => {
            let factor = similarity.ok_or(DwgEditFault::Unsupported)?;
            transform_dimension_common(&mut value.dimension, world_map, factor, true);
            map_in_place(&mut value.definition_point, world_map);
            map_in_place(&mut value.chord_point, world_map);
            value.leader_length *= factor;
        }
        DwgEntityBody::DimensionAngular3Point(value) => {
            let factor = similarity.ok_or(DwgEditFault::Unsupported)?;
            transform_dimension_common(&mut value.dimension, world_map, factor, false);
            for point in [&mut value.definition_point, &mut value.extension_line_1, &mut value.extension_line_2, &mut value.vertex] {
                map_in_place(point, world_map);
            }
        }
        DwgEntityBody::DimensionAngular2Line(value) => {
            let factor = similarity.ok_or(DwgEditFault::Unsupported)?;
            transform_dimension_common(&mut value.dimension, world_map, factor, false);
            for point in [&mut value.arc_point, &mut value.line_1_start, &mut value.line_1_end, &mut value.line_2_start, &mut value.definition_point] {
                map_in_place(point, world_map);
            }
        }
        DwgEntityBody::DimensionOrdinate(value) => {
            let factor = similarity.ok_or(DwgEditFault::Unsupported)?;
            transform_dimension_common(&mut value.dimension, world_map, factor, true);
            for point in [&mut value.definition_point, &mut value.feature_location, &mut value.leader_endpoint] {
                map_in_place(point, world_map);
            }
        }
        DwgEntityBody::Leader(value) => {
            map_triples(&mut value.points, world_map, height);
            map_direction(&mut value.x_direction, world_map);
        }
        DwgEntityBody::Hatch(value) => {
            let map = object_map(&value.extrusion)?;
            transform_hatch(value, &map)?;
        }
        DwgEntityBody::Ray(value) | DwgEntityBody::XLine(value) => {
            map_triples(&mut value.point, world_map, height);
            map_direction(&mut value.direction, world_map);
            let size = positive(geometry::length(plane(&value.direction)))?;
            value.direction.iter_mut().for_each(|component| *component /= size);
        }
        _ => return Err(DwgEditFault::Unsupported),
    }
    Ok(None)
}

fn transform_insert(value: &mut DwgInsertEntity, map: &Affine) -> Result<(), DwgEditFault> {
    let [sx, sy] = [value.scale.first().copied().unwrap_or(1.0), value.scale.get(1).copied().unwrap_or(1.0)];
    let (sin, cos) = value.rotation.sin_cos();
    let first = map.vector([cos * sx, sin * sx]);
    let second = map.vector([-sin * sy, cos * sy]);
    let (width, depth) = (positive(geometry::length(first))?, positive(geometry::length(second))?);
    if geometry::dot(first, second).abs() > 1e-9 * width * depth {
        return Err(DwgEditFault::Unsupported);
    }
    let sense = if geometry::cross(first, second) < 0.0 { -1.0 } else { 1.0 };
    let along = if sense < 0.0 { geometry::scale(first, -1.0) } else { first };
    value.rotation = turn(angle(along));
    let height = map.similarity().unwrap_or(1.0);
    value.scale = vec![sense * width, depth, value.scale.get(2).copied().unwrap_or(1.0) * height];
    map_in_place(&mut value.insertion, map);
    Ok(())
}

/// 🔀️ Maps a top-level entity with its sub-entities and its anonymous dimension picture.
pub(crate) fn transform_entity(draft: &mut Draft, handle: u64, map: &Affine) -> Result<(), DwgEditFault> {
    let mirror_text = draft.header.modes.mirror_text;
    let body = draft.entity(handle)?;
    let children = sub_entities(body);
    let picture = dimension_picture(body);
    draft.change(handle, |object| {
        let renamed = transform(entity_body_mut(object).ok_or(DwgEditFault::NotAnEntity)?, map, mirror_text)?;
        if let Some((type_code, class_name)) = renamed {
            object.type_code = type_code;
            object.class_name = class_name.into();
        }
        Ok(())
    })?;
    for child in children {
        if draft.get(child).is_some() {
            draft.change_entity(child, |body| transform(body, map, mirror_text).map(|_| ()))?;
        }
    }
    if let Some(block) = picture {
        let anonymous = draft.get(block).and_then(block_record).is_some_and(|record| record.common.name.starts_with("*D"));
        let members = if anonymous { draft.members(block)? } else { Vec::new() };
        let mapped = anonymous && members.iter().all(|member| draft.get(*member).and_then(entity_body).is_some_and(|body| transform(&mut body.clone(), map, mirror_text) == Ok(None)));
        if mapped {
            for member in members {
                draft.change_entity(member, |body| transform(body, map, mirror_text).map(|_| ()))?;
            }
        } else {
            forget_picture(draft, handle)?;
        }
    }
    Ok(())
}

pub(crate) fn dimension_common_of(body: &DwgEntityBody) -> Option<&DwgDimensionEntityCommon> {
    Some(match body {
        DwgEntityBody::DimensionLinear(value) => &value.dimension,
        DwgEntityBody::DimensionAligned(value) => &value.dimension,
        DwgEntityBody::DimensionRadius(value) | DwgEntityBody::DimensionDiameter(value) => &value.dimension,
        DwgEntityBody::DimensionAngular3Point(value) => &value.dimension,
        DwgEntityBody::DimensionAngular2Line(value) => &value.dimension,
        DwgEntityBody::DimensionOrdinate(value) => &value.dimension,
        _ => return None,
    })
}

pub(crate) fn dimension_common_mut(body: &mut DwgEntityBody) -> Option<&mut DwgDimensionEntityCommon> {
    Some(match body {
        DwgEntityBody::DimensionLinear(value) => &mut value.dimension,
        DwgEntityBody::DimensionAligned(value) => &mut value.dimension,
        DwgEntityBody::DimensionRadius(value) | DwgEntityBody::DimensionDiameter(value) => &mut value.dimension,
        DwgEntityBody::DimensionAngular3Point(value) => &mut value.dimension,
        DwgEntityBody::DimensionAngular2Line(value) => &mut value.dimension,
        DwgEntityBody::DimensionOrdinate(value) => &mut value.dimension,
        _ => return None,
    })
}

fn dimension_picture(body: &DwgEntityBody) -> Option<u64> {
    dimension_common_of(body)?.dimension_block_handle
}

/// 🖼️ Drops the stale picture block of a changed dimension, so it is drawn from its definition points.
pub(crate) fn forget_picture(draft: &mut Draft, handle: u64) -> Result<(), DwgEditFault> {
    draft.change_entity(handle, |body| {
        if let Some(dimension) = dimension_common_mut(body) {
            dimension.dimension_block_handle = None;
        }
        Ok(())
    })
}

fn transform_all(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, handles: &[u64], map: Affine) -> DwgEditResult {
    let mut draft = Draft::new(drawing, header);
    let selected = draft.selected(handles)?;
    for handle in &selected {
        transform_entity(&mut draft, *handle, &map)?;
    }
    draft.selection = selected;
    draft.finish()
}

pub fn move_entities(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, handles: &[u64], delta: Point) -> DwgEditResult {
    finite(&delta)?;
    transform_all(drawing, header, handles, Affine::translation(delta))
}

pub fn rotate_entities(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, handles: &[u64], center: Point, by: f64) -> DwgEditResult {
    finite(&[center[0], center[1], by])?;
    transform_all(drawing, header, handles, Affine::rotation(center, by))
}

pub fn scale_entities(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, handles: &[u64], center: Point, factor: f64) -> DwgEditResult {
    finite(&center)?;
    let factor = positive(factor)?;
    transform_all(drawing, header, handles, Affine::scaling(center, factor, factor))
}
//#endregion 🔖️Transform

//#region 🔖️Copies
/// 🔗️ Rewrites the sub-entity handles of a body.
pub(crate) fn relink(body: &mut DwgEntityBody, map: &HashMap<u64, u64>) {
    let apply = |handle: &mut u64| *handle = map.get(handle).copied().unwrap_or(*handle);
    let insert = |value: &mut DwgInsertEntity| {
        value.attribute_handles.iter_mut().for_each(apply);
        value.sequence_end_handle.iter_mut().for_each(apply);
    };
    match body {
        DwgEntityBody::Insert(value) => insert(value),
        DwgEntityBody::MInsert(value) => insert(&mut value.insert),
        DwgEntityBody::Polyline2d(value) => {
            value.vertex_handles.iter_mut().for_each(apply);
            apply(&mut value.sequence_end_handle);
        }
        DwgEntityBody::Polyline3d(value) => {
            value.vertex_handles.iter_mut().for_each(apply);
            apply(&mut value.sequence_end_handle);
        }
        DwgEntityBody::PolyfaceMesh(value) => {
            value.vertex_handles.iter_mut().for_each(apply);
            apply(&mut value.sequence_end_handle);
        }
        _ => {}
    }
}

/// 📑️ Copies an entity and its sub-entities into the block record `record` under fresh handles.
pub(crate) fn duplicate(draft: &mut Draft, handle: u64, record: u64) -> Result<u64, DwgEditFault> {
    let mut object = draft.require(handle)?.clone();
    let body = entity_body(&object).ok_or(DwgEditFault::NotAnEntity)?;
    let children: Vec<DwgLogicalObject> = sub_entities(body).into_iter().filter_map(|child| draft.get(child).cloned()).collect();
    let inserted = match body {
        DwgEntityBody::Insert(value) => Some(value.block_header_handle),
        DwgEntityBody::MInsert(value) => Some(value.insert.block_header_handle),
        _ => None,
    };
    object.handle = draft.allocate();
    object.reactor_handles.clear();
    object.extension_dictionary_handle = None;
    let mut map = HashMap::new();
    let children: Vec<DwgLogicalObject> = children
        .into_iter()
        .map(|mut child| {
            let fresh = draft.allocate();
            map.insert(child.handle, fresh);
            child.handle = fresh;
            child.reactor_handles.clear();
            child.extension_dictionary_handle = None;
            child
        })
        .collect();
    if let Some(body) = entity_body_mut(&mut object) {
        relink(body, &map);
        if let Some(dimension) = dimension_common_mut(body) {
            dimension.dimension_block_handle = None;
        }
    }
    let fresh = object.handle;
    for child in children {
        draft.attach(fresh, child);
    }
    draft.adopt(record, object);
    if let Some(block) = inserted {
        if draft.get(block).and_then(block_record).is_some_and(|value| !value.insert_backreference_handles.is_empty()) {
            draft.change(block, |object| {
                if let Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::BlockHeader(value))) = object.body.as_mut() {
                    value.insert_backreference_handles.push(fresh);
                }
                Ok(())
            })?;
        }
    }
    Ok(fresh)
}

fn copies(draft: &mut Draft, selected: &[u64], maps: impl IntoIterator<Item = Affine>) -> Result<(), DwgEditFault> {
    for map in maps {
        for handle in selected {
            let owner = draft.owner_of(*handle)?;
            let fresh = duplicate(draft, *handle, owner)?;
            transform_entity(draft, fresh, &map)?;
            draft.selection.push(fresh);
        }
    }
    Ok(())
}

pub fn copy_entities(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, handles: &[u64], delta: Point) -> DwgEditResult {
    finite(&delta)?;
    let mut draft = Draft::new(drawing, header);
    let selected = draft.selected(handles)?;
    copies(&mut draft, &selected, [Affine::translation(delta)])?;
    draft.finish()
}

pub fn mirror_entities(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, handles: &[u64], axis_start: Point, axis_end: Point, keep_source: bool) -> DwgEditResult {
    finite_points(&[axis_start, axis_end])?;
    let map = Affine::mirror(axis_start, axis_end).ok_or(DwgEditFault::Degenerate)?;
    if !keep_source {
        return transform_all(drawing, header, handles, map);
    }
    let mut draft = Draft::new(drawing, header);
    let selected = draft.selected(handles)?;
    copies(&mut draft, &selected, [map])?;
    draft.finish()
}

/// 🧲️ Moves (and optionally scales) the selection so that two source points land on two target points.
pub fn align_entities(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, handles: &[u64], source: [Point; 2], target: [Point; 2], rescale: bool) -> DwgEditResult {
    finite_points(&source)?;
    finite_points(&target)?;
    let (from, to) = (geometry::sub(source[1], source[0]), geometry::sub(target[1], target[0]));
    let factor = positive(geometry::length(to))? / positive(geometry::length(from))?;
    let factor = if rescale { factor } else { 1.0 };
    let turned = Affine::rotation([0.0, 0.0], angle(to) - angle(from));
    let linear = Affine { a: turned.a * factor, b: turned.b * factor, c: turned.c * factor, d: turned.d * factor, ..Affine::IDENTITY };
    let moved = linear.point(source[0]);
    transform_all(drawing, header, handles, Affine { tx: target[0][0] - moved[0], ty: target[0][1] - moved[1], ..linear })
}

pub fn array_rectangular(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, handles: &[u64], rows: u32, columns: u32, row_spacing: f64, column_spacing: f64) -> DwgEditResult {
    finite(&[row_spacing, column_spacing])?;
    let mut draft = Draft::new(drawing, header);
    let selected = draft.selected(handles)?;
    let cells = u64::from(rows) * u64::from(columns);
    if rows == 0 || columns == 0 || cells < 2 || cells.saturating_mul(selected.len() as u64) > 100_000 {
        return Err(DwgEditFault::OutOfRange);
    }
    if (rows > 1 && row_spacing == 0.0) || (columns > 1 && column_spacing == 0.0) {
        return Err(DwgEditFault::Degenerate);
    }
    let maps = (0..rows).flat_map(|row| (0..columns).map(move |column| (row, column))).skip(1).map(|(row, column)| Affine::translation([f64::from(column) * column_spacing, f64::from(row) * row_spacing]));
    copies(&mut draft, &selected, maps)?;
    draft.finish()
}

/// 🎡️ `count` items (the originals included) spread over `total` radians around `center`.
pub fn array_polar(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, handles: &[u64], center: Point, count: u32, total: f64, rotate_items: bool) -> DwgEditResult {
    finite(&[center[0], center[1], total])?;
    let mut draft = Draft::new(drawing, header);
    let selected = draft.selected(handles)?;
    if count < 2 || u64::from(count).saturating_mul(selected.len() as u64) > 100_000 || total == 0.0 || total.abs() > TAU + 1e-9 {
        return Err(DwgEditFault::OutOfRange);
    }
    let step = if total.abs() >= TAU - 1e-9 { total / f64::from(count) } else { total / f64::from(count - 1) };
    let anchor = if rotate_items { center } else { anchor_of(&draft, &selected)? };
    let maps = (1..count).map(|item| {
        let turned = Affine::rotation(center, step * f64::from(item));
        if rotate_items {
            turned
        } else {
            Affine::translation(geometry::sub(turned.point(anchor), anchor))
        }
    });
    copies(&mut draft, &selected, maps)?;
    draft.finish()
}

/// 🎯️ The center of the box around the defining points of the entities.
fn anchor_of(draft: &Draft, handles: &[u64]) -> Result<Point, DwgEditFault> {
    let mut low = [f64::INFINITY; 2];
    let mut high = [f64::NEG_INFINITY; 2];
    for handle in handles {
        let points = match draft.entity(*handle)? {
            DwgEntityBody::Line(value) => vec![plane(&value.start), plane(&value.end)],
            DwgEntityBody::Point(value) => vec![plane(&value.point)],
            DwgEntityBody::Circle(value) => vec![world(&value.extrusion, &value.center)?],
            DwgEntityBody::Arc(value) => vec![world(&value.extrusion, &value.center)?],
            DwgEntityBody::Ellipse(value) => vec![plane(&value.center)],
            DwgEntityBody::Text(value) => vec![world(&value.extrusion, &value.insertion)?],
            DwgEntityBody::MText(value) => vec![plane(&value.insertion)],
            DwgEntityBody::Insert(value) => vec![world(&value.extrusion, &value.insertion)?],
            DwgEntityBody::LwPolyline(value) => value.vertices.iter().map(|vertex| world(&value.extrusion, &vertex.point)).collect::<Result<_, _>>()?,
            DwgEntityBody::Spline(value) => value.control_points.chunks(3).map(plane).collect(),
            _ => return Err(DwgEditFault::Unsupported),
        };
        for point in points {
            for axis in 0..2 {
                low[axis] = low[axis].min(point[axis]);
                high[axis] = high[axis].max(point[axis]);
            }
        }
    }
    Ok([(low[0] + high[0]) / 2.0, (low[1] + high[1]) / 2.0])
}

pub fn erase_entities(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, handles: &[u64]) -> DwgEditResult {
    let mut draft = Draft::new(drawing, header);
    for handle in draft.selected(handles)? {
        draft.erase(handle)?;
    }
    draft.finish()
}
//#endregion 🔖️Copies

//#region 🔖️Grips
/// ✊️ The grip of an entity being dragged; the kinds are those the scene reports.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DwgEditGrip {
    Vertex(usize),
    Midpoint(usize),
    Center,
    Quadrant(usize),
    Insertion,
    Control(usize),
    Node,
}

fn set_plane(values: &mut Vec<f64>, point: Point) {
    if values.len() < 2 {
        values.resize(3, 0.0);
    }
    values[..2].copy_from_slice(&point);
}

fn local(extrusion: &[f64], point: Point) -> Result<Point, DwgEditFault> {
    Ok([point[0] * facing(extrusion)?, point[1]])
}

/// 🌙️ The bulge of the arc from `a` through `through` to `b`.
fn bulge_through(a: Point, through: Point, b: Point) -> f64 {
    let (u, v) = (geometry::sub(through, a), geometry::sub(b, through));
    let inscribed = geometry::cross(u, v).atan2(geometry::dot(u, v));
    (inscribed / 2.0).tan()
}

fn reshape_arc(arc: &mut DwgArcEntity, start: Point, through: Point, end: Point) -> Result<(), DwgEditFault> {
    let (center, radius) = circle_through(start, through, end).ok_or(DwgEditFault::Degenerate)?;
    let (mut from, mut to) = (angle(geometry::sub(start, center)), angle(geometry::sub(end, center)));
    if geometry::cross(geometry::sub(through, start), geometry::sub(end, start)) < 0.0 {
        std::mem::swap(&mut from, &mut to);
    }
    set_plane(&mut arc.center, center);
    arc.radius = radius;
    arc.start_angle = turn(from);
    arc.end_angle = turn(to);
    Ok(())
}

fn grip_index<T>(values: &mut [T], index: usize) -> Result<&mut T, DwgEditFault> {
    values.get_mut(index).ok_or(DwgEditFault::OutOfRange)
}

fn drag(body: &mut DwgEntityBody, grip: DwgEditGrip, to: Point) -> Result<(), DwgEditFault> {
    use DwgEditGrip::{Center, Control, Insertion, Midpoint, Node, Quadrant, Vertex};
    let shift = |values: &mut Vec<f64>, delta: Point| {
        let moved = geometry::add(plane(values), delta);
        set_plane(values, moved);
    };
    match body {
        DwgEntityBody::Line(line) => match grip {
            Vertex(0) => set_plane(&mut line.start, to),
            Vertex(1) => set_plane(&mut line.end, to),
            Midpoint(_) | Center => {
                let delta = geometry::sub(to, geometry::scale(geometry::add(plane(&line.start), plane(&line.end)), 0.5));
                shift(&mut line.start, delta);
                shift(&mut line.end, delta);
            }
            _ => return Err(DwgEditFault::OutOfRange),
        },
        DwgEntityBody::Circle(circle) => match grip {
            Center => set_plane(&mut circle.center, local(&circle.extrusion, to)?),
            Quadrant(_) => circle.radius = positive(distance(plane(&circle.center), local(&circle.extrusion, to)?))?,
            _ => return Err(DwgEditFault::OutOfRange),
        },
        DwgEntityBody::Arc(arc) => {
            let to = local(&arc.extrusion, to)?;
            let center = plane(&arc.center);
            let at = |value: f64| geometry::polar(center, arc.radius, value);
            let (start, end, middle) = (at(arc.start_angle), at(arc.end_angle), at(arc.start_angle + geometry::sweep(arc.start_angle, arc.end_angle) / 2.0));
            match grip {
                Center => set_plane(&mut arc.center, to),
                Quadrant(_) => arc.radius = positive(distance(center, to))?,
                Vertex(0) => reshape_arc(arc, to, middle, end)?,
                Vertex(1) => reshape_arc(arc, start, middle, to)?,
                Midpoint(_) => reshape_arc(arc, start, to, end)?,
                _ => return Err(DwgEditFault::OutOfRange),
            }
        }
        DwgEntityBody::Ellipse(ellipse) => match grip {
            Center => set_plane(&mut ellipse.center, to),
            Quadrant(index) => {
                let arm = geometry::sub(to, plane(&ellipse.center));
                let size = positive(geometry::length(arm))?;
                let major = geometry::length(plane(&ellipse.major_axis));
                if index % 2 == 0 {
                    let minor = ellipse.axis_ratio * major;
                    let sense = if index % 4 == 0 { 1.0 } else { -1.0 };
                    let size = size.max(minor);
                    set_plane(&mut ellipse.major_axis, geometry::scale(arm, sense * size / geometry::length(arm)));
                    ellipse.axis_ratio = minor / size;
                } else {
                    ellipse.axis_ratio = (size / major).min(1.0);
                }
            }
            _ => return Err(DwgEditFault::OutOfRange),
        },
        DwgEntityBody::LwPolyline(polyline) => {
            let to = local(&polyline.extrusion, to)?;
            let count = polyline.vertices.len();
            match grip {
                Vertex(index) => grip_index(&mut polyline.vertices, index)?.point = to.to_vec(),
                Midpoint(index) => {
                    if index >= count || (index + 1 == count && !polyline.closed) {
                        return Err(DwgEditFault::OutOfRange);
                    }
                    let next = (index + 1) % count;
                    let (a, b, bulge) = (plane(&polyline.vertices[index].point), plane(&polyline.vertices[next].point), polyline.vertices[index].bulge);
                    if bulge != 0.0 {
                        polyline.vertices[index].bulge = bulge_through(a, to, b);
                    } else {
                        let delta = geometry::sub(to, geometry::scale(geometry::add(a, b), 0.5));
                        shift(&mut polyline.vertices[index].point, delta);
                        shift(&mut polyline.vertices[next].point, delta);
                    }
                }
                _ => return Err(DwgEditFault::OutOfRange),
            }
        }
        DwgEntityBody::Spline(spline) => match grip {
            Control(index) | Vertex(index) => {
                let point = spline.control_points.chunks_mut(3).nth(index).ok_or(DwgEditFault::OutOfRange)?;
                point[..2].copy_from_slice(&to);
            }
            _ => return Err(DwgEditFault::OutOfRange),
        },
        DwgEntityBody::Point(point) => set_plane(&mut point.point, to),
        DwgEntityBody::Text(text) => {
            let to = local(&text.extrusion, to)?;
            let delta = geometry::sub(to, plane(&text.insertion));
            shift(&mut text.insertion, delta);
            if let Some(alignment) = text.alignment.as_mut() {
                shift(alignment, delta);
            }
        }
        DwgEntityBody::Attribute(text) | DwgEntityBody::AttributeDefinition(text) => {
            let to = local(&text.extrusion, to)?;
            let delta = geometry::sub(to, plane(&text.insertion));
            shift(&mut text.insertion, delta);
            if let Some(alignment) = text.alignment.as_mut() {
                shift(alignment, delta);
            }
        }
        DwgEntityBody::MText(text) => set_plane(&mut text.insertion, to),
        DwgEntityBody::Insert(insert) => set_plane(&mut insert.insertion, local(&insert.extrusion, to)?),
        DwgEntityBody::MInsert(value) => set_plane(&mut value.insert.insertion, local(&value.insert.extrusion, to)?),
        DwgEntityBody::Leader(leader) => match grip {
            Vertex(index) => leader.points.chunks_mut(3).nth(index).ok_or(DwgEditFault::OutOfRange)?[..2].copy_from_slice(&to),
            _ => return Err(DwgEditFault::OutOfRange),
        },
        DwgEntityBody::Solid(solid) | DwgEntityBody::Trace(solid) => match grip {
            Vertex(index) => {
                let to = local(&solid.extrusion, to)?;
                solid.corners.chunks_mut(2).nth(index).ok_or(DwgEditFault::OutOfRange)?.copy_from_slice(&to);
            }
            _ => return Err(DwgEditFault::OutOfRange),
        },
        DwgEntityBody::Face3d(face) => match grip {
            Vertex(index) => face.corners.chunks_mut(3).nth(index).ok_or(DwgEditFault::OutOfRange)?[..2].copy_from_slice(&to),
            _ => return Err(DwgEditFault::OutOfRange),
        },
        DwgEntityBody::Ray(ray) | DwgEntityBody::XLine(ray) => match grip {
            Vertex(0) | Center | Insertion | Node => set_plane(&mut ray.point, to),
            Vertex(1) => {
                let direction = geometry::unit(geometry::sub(to, plane(&ray.point))).ok_or(DwgEditFault::Degenerate)?;
                set_plane(&mut ray.direction, direction);
            }
            _ => return Err(DwgEditFault::OutOfRange),
        },
        DwgEntityBody::DimensionLinear(value) => {
            let along = [value.dimension_rotation.cos(), value.dimension_rotation.sin()];
            match grip {
                Vertex(0) => set_plane(&mut value.extension_line_1, to),
                Vertex(1) => set_plane(&mut value.extension_line_2, to),
                Vertex(2) => set_plane(&mut value.definition_point, to),
                Insertion => {
                    set_plane(&mut value.dimension.text_midpoint, to);
                    value.dimension.status.user_positioned_text = true;
                }
                _ => return Err(DwgEditFault::OutOfRange),
            }
            let normal = geometry::left(along);
            let height = geometry::dot(geometry::sub(plane(&value.definition_point), plane(&value.extension_line_2)), normal);
            let definition = geometry::add(plane(&value.extension_line_2), geometry::scale(normal, height));
            set_plane(&mut value.definition_point, definition);
            value.dimension.actual_measurement = geometry::dot(geometry::sub(plane(&value.extension_line_2), plane(&value.extension_line_1)), along).abs();
            value.dimension.dimension_block_handle = None;
        }
        DwgEntityBody::DimensionAligned(value) => {
            match grip {
                Vertex(0) => set_plane(&mut value.extension_line_1, to),
                Vertex(1) => set_plane(&mut value.extension_line_2, to),
                Vertex(2) => set_plane(&mut value.definition_point, to),
                Insertion => {
                    set_plane(&mut value.dimension.text_midpoint, to);
                    value.dimension.status.user_positioned_text = true;
                }
                _ => return Err(DwgEditFault::OutOfRange),
            }
            let span = geometry::sub(plane(&value.extension_line_2), plane(&value.extension_line_1));
            let normal = geometry::left(geometry::unit(span).ok_or(DwgEditFault::Degenerate)?);
            let height = geometry::dot(geometry::sub(plane(&value.definition_point), plane(&value.extension_line_2)), normal);
            let definition = geometry::add(plane(&value.extension_line_2), geometry::scale(normal, height));
            set_plane(&mut value.definition_point, definition);
            value.dimension.actual_measurement = geometry::length(span);
            value.dimension.dimension_block_handle = None;
        }
        other => match (dimension_common_mut(other), grip) {
            (Some(dimension), Insertion) => {
                set_plane(&mut dimension.text_midpoint, to);
                dimension.status.user_positioned_text = true;
                dimension.dimension_block_handle = None;
            }
            _ => return Err(DwgEditFault::Unsupported),
        },
    }
    Ok(())
}

/// ✊️ Stretches an entity by dragging one of its grips to `to`.
pub fn move_grip(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, handle: u64, grip: DwgEditGrip, to: Point) -> DwgEditResult {
    finite(&to)?;
    let mut draft = Draft::new(drawing, header);
    let body = draft.editable(handle)?;
    let children = sub_entities(body);
    let vertexed = matches!(body, DwgEntityBody::Polyline2d(_) | DwgEntityBody::Polyline3d(_));
    match grip {
        DwgEditGrip::Vertex(index) if vertexed => {
            let child = *children.get(index).filter(|_| index + 1 < children.len()).ok_or(DwgEditFault::OutOfRange)?;
            draft.change_entity(child, |body| {
                match body {
                    DwgEntityBody::Vertex2d(vertex) => set_plane(&mut vertex.point, to),
                    DwgEntityBody::Vertex(vertex) => set_plane(&mut vertex.point, to),
                    _ => return Err(DwgEditFault::Unsupported),
                }
                Ok(())
            })?;
        }
        _ => draft.change_entity(handle, |body| drag(body, grip, to))?,
    }
    draft.selection = vec![handle];
    draft.finish()
}
//#endregion 🔖️Grips

//#region 🔖️Explode
fn explode_insert(draft: &mut Draft, handle: u64, value: &DwgInsertEntity, columns: u16, rows: u16, spacing: Point, owner: u64) -> Result<(), DwgEditFault> {
    let record = block_record(draft.require(value.block_header_handle)?).ok_or(DwgEditFault::MissingObject)?;
    let base = [record.base_point[0], record.base_point[1]];
    let members = draft.members(value.block_header_handle)?;
    let sign = facing(&value.extrusion)?;
    let scale = [value.scale.first().copied().unwrap_or(1.0), value.scale.get(1).copied().unwrap_or(1.0)];
    let insertion = plane(&value.insertion);
    let (sin, cos) = value.rotation.sin_cos();
    let cells = u64::from(columns.max(1)) * u64::from(rows.max(1));
    if cells.saturating_mul(members.len() as u64) > 100_000 {
        return Err(DwgEditFault::OutOfRange);
    }
    let outer = value.common.clone();
    let zero = draft.layer_zero()?;
    for row in 0..rows.max(1) {
        for column in 0..columns.max(1) {
            let offset = [f64::from(column) * spacing[0], f64::from(row) * spacing[1]];
            let (a, b, c, d) = (cos * scale[0], -sin * scale[1], sin * scale[0], cos * scale[1]);
            let origin = [insertion[0] + cos * offset[0] - sin * offset[1], insertion[1] + sin * offset[0] + cos * offset[1]];
            let block_map = Affine { a, b, c, d, tx: origin[0] - a * base[0] - b * base[1], ty: origin[1] - c * base[0] - d * base[1] };
            let map = if sign < 0.0 { Affine { a: -block_map.a, b: -block_map.b, tx: -block_map.tx, ..block_map } } else { block_map };
            for member in &members {
                let body = draft.entity(*member)?;
                if matches!(body, DwgEntityBody::AttributeDefinition(definition) if definition.flags & 2 == 0) {
                    continue;
                }
                let fresh = duplicate(draft, *member, owner)?;
                transform_entity(draft, fresh, &map)?;
                inherit(draft, fresh, &outer, zero)?;
                draft.selection.push(fresh);
            }
        }
    }
    for attribute in &value.attribute_handles {
        let Some(DwgEntityBody::Attribute(attribute)) = draft.get(*attribute).and_then(entity_body).cloned() else { continue };
        if attribute.flags & 1 != 0 {
            continue;
        }
        let text = DwgTextEntity { common: attribute.common, elevation: attribute.elevation, insertion: attribute.insertion, alignment: attribute.alignment, extrusion: attribute.extrusion, thickness: attribute.thickness, oblique_angle: attribute.oblique_angle, rotation: attribute.rotation, height: attribute.height, width_factor: attribute.width_factor, value: attribute.value, generation: attribute.generation, horizontal_alignment: attribute.horizontal_alignment, vertical_alignment: attribute.vertical_alignment, style_handle: attribute.style_handle };
        let fresh = draft.adopt(owner, entity_object(1, "TEXT", DwgEntityBody::Text(text)));
        draft.selection.push(fresh);
    }
    draft.erase(handle)
}

/// 🧬️ Block content on layer `0` takes the insert's layer, ByBlock properties its colour, linetype and lineweight.
fn inherit(draft: &mut Draft, handle: u64, outer: &DwgEntityCommon, zero: u64) -> Result<(), DwgEditFault> {
    let apply = |body: &mut DwgEntityBody| {
        let common = body.common_mut();
        if common.layer_handle == zero {
            common.layer_handle = outer.layer_handle;
        }
        if common.color.kind == DwgEntityColorKind::ByBlock {
            common.color = outer.color.clone();
        }
        if common.linetype == DwgEntityReferenceMode::ByBlock {
            common.linetype = outer.linetype;
            common.linetype_handle = outer.linetype_handle;
        }
        if common.lineweight == 30 {
            common.lineweight = outer.lineweight;
        }
        Ok(())
    };
    let children = sub_entities(draft.entity(handle)?);
    for target in children.into_iter().chain([handle]) {
        draft.change_entity(target, apply)?;
    }
    Ok(())
}

/// 🧨️ One line or arc per segment; neither has a width, so a wide polyline explodes into its centreline as in AutoCAD.
fn explode_path(draft: &mut Draft, owner: u64, common: &DwgEntityCommon, vertices: &[(Point, f64)], closed: bool) {
    let count = vertices.len();
    let segments = if closed { count } else { count.saturating_sub(1) };
    for index in 0..segments {
        let (a, bulge) = vertices[index];
        let b = vertices[(index + 1) % count].0;
        if distance(a, b) <= geometry::EPSILON {
            continue;
        }
        let piece = geometry::Piece { bulge, ..geometry::Piece::line(a, b) };
        let object = match piece.circle() {
            Some((center, radius, start, sweep)) => {
                let (from, to) = if sweep > 0.0 { (start, start + sweep) } else { (start + sweep, start) };
                entity_object(17, "ARC", DwgEntityBody::Arc(DwgArcEntity { common: common.clone(), center: xyz(center), radius, extrusion: z_axis(), start_angle: turn(from), end_angle: turn(to), ..Default::default() }))
            }
            None => entity_object(19, "LINE", DwgEntityBody::Line(DwgLineEntity { common: common.clone(), start: xyz(a), end: xyz(b), extrusion: z_axis(), ..Default::default() })),
        };
        let handle = draft.adopt(owner, object);
        draft.selection.push(handle);
    }
}

/// 💥️ The lines and text a dimension without a picture block stands for.
fn explode_dimension(draft: &mut Draft, handle: u64, body: &DwgEntityBody, owner: u64) -> Result<(), DwgEditFault> {
    let dimension = dimension_common_of(body).ok_or(DwgEditFault::Unsupported)?;
    let common = dimension.common.clone();
    if let Some(block) = dimension.dimension_block_handle.filter(|block| draft.get(*block).and_then(block_record).is_some()) {
        for member in draft.members(block)? {
            let fresh = duplicate(draft, member, owner)?;
            draft.selection.push(fresh);
        }
        return draft.erase(handle);
    }
    let (first, second, definition) = match body {
        DwgEntityBody::DimensionLinear(value) => {
            let along = [value.dimension_rotation.cos(), value.dimension_rotation.sin()];
            let definition = plane(&value.definition_point);
            let first = plane(&value.extension_line_1);
            let foot = geometry::add(definition, geometry::scale(along, geometry::dot(geometry::sub(first, definition), along)));
            (first, plane(&value.extension_line_2), [foot, definition])
        }
        DwgEntityBody::DimensionAligned(value) => {
            let (first, second, definition) = (plane(&value.extension_line_1), plane(&value.extension_line_2), plane(&value.definition_point));
            (first, second, [geometry::add(first, geometry::sub(definition, second)), definition])
        }
        _ => return Err(DwgEditFault::Unsupported),
    };
    for (a, b) in [(first, definition[0]), (second, definition[1]), (definition[0], definition[1])] {
        explode_path(draft, owner, &common, &[(a, 0.0), (b, 0.0)], false);
    }
    let height = if draft.header.dimensions.text_height > 0.0 { draft.header.dimensions.text_height } else { 2.5 };
    let value = if dimension.user_text.is_empty() { format!("{:.4}", dimension.actual_measurement).trim_end_matches('0').trim_end_matches('.').to_string() } else { dimension.user_text.clone() };
    let style = draft.header.relations.text_style;
    let style_handle = if draft.get(style).is_some() { style } else { new_document_handles::STANDARD_TEXT_STYLE };
    let middle = dimension.text_midpoint.clone();
    let text = DwgTextEntity { common, insertion: middle.clone(), alignment: Some(middle), extrusion: z_axis(), height, width_factor: 1.0, value, horizontal_alignment: 1, vertical_alignment: 2, style_handle, ..Default::default() };
    let fresh = draft.adopt(owner, entity_object(1, "TEXT", DwgEntityBody::Text(text)));
    draft.selection.push(fresh);
    draft.erase(handle)
}

/// 💥️ Breaks polylines into lines and arcs, block references into their content and dimensions into lines and text.
pub fn explode_entities(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, handles: &[u64]) -> DwgEditResult {
    let mut draft = Draft::new(drawing, header);
    for handle in draft.selected(handles)? {
        let owner = draft.owner_of(handle)?;
        match draft.entity(handle)?.clone() {
            DwgEntityBody::LwPolyline(value) => {
                let sign = facing(&value.extrusion)?;
                let vertices: Vec<(Point, f64)> = value.vertices.iter().map(|vertex| ([vertex.point.first().copied().unwrap_or_default() * sign, vertex.point.get(1).copied().unwrap_or_default()], vertex.bulge * sign)).collect();
                explode_path(&mut draft, owner, &value.common, &vertices, value.closed);
                draft.erase(handle)?;
            }
            DwgEntityBody::Polyline2d(value) => {
                let sign = facing(&value.extrusion)?;
                let vertices: Vec<(Point, f64)> = value.vertex_handles.iter().filter_map(|vertex| match draft.get(*vertex).and_then(entity_body) {
                    Some(DwgEntityBody::Vertex2d(vertex)) => Some(([vertex.point.first().copied().unwrap_or_default() * sign, vertex.point.get(1).copied().unwrap_or_default()], vertex.bulge * sign)),
                    _ => None,
                }).collect();
                explode_path(&mut draft, owner, &value.common, &vertices, value.flags & 1 != 0);
                draft.erase(handle)?;
            }
            DwgEntityBody::Polyline3d(value) => {
                let vertices: Vec<(Point, f64)> = value.vertex_handles.iter().filter_map(|vertex| match draft.get(*vertex).and_then(entity_body) {
                    Some(DwgEntityBody::Vertex(vertex)) => Some((plane(&vertex.point), 0.0)),
                    _ => None,
                }).collect();
                explode_path(&mut draft, owner, &value.common, &vertices, value.flags & 1 != 0);
                draft.erase(handle)?;
            }
            DwgEntityBody::Insert(value) => explode_insert(&mut draft, handle, &value, 1, 1, [0.0, 0.0], owner)?,
            DwgEntityBody::MInsert(value) => explode_insert(&mut draft, handle, &value.insert, value.columns, value.rows, [value.column_spacing, value.row_spacing], owner)?,
            body => explode_dimension(&mut draft, handle, &body, owner)?,
        }
    }
    draft.finish()
}
//#endregion 🔖️Explode

//#region 🔖️Order
/// 🥞️ Where reordered entities go in the draw order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DwgEditOrder {
    Front,
    Back,
    Above(u64),
    Below(u64),
}

pub fn reorder_entities(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, handles: &[u64], order: DwgEditOrder) -> DwgEditResult {
    let mut draft = Draft::new(drawing, header);
    let selected = draft.selected(handles)?;
    let owner = draft.owner_of(selected[0])?;
    for handle in &selected {
        if draft.owner_of(*handle)? != owner {
            return Err(DwgEditFault::Unsupported);
        }
    }
    let mut members = draft.members(owner)?;
    let table = draft.sort_table(owner);
    if let Some(DwgLogicalObjectBody::SortEntitiesTable(value)) = table.and_then(|table| draft.get(table)).and_then(|object| object.body.as_ref()) {
        let keys: HashMap<u64, u64> = value.entries.iter().map(|entry| (entry.entity_handle, entry.sort_handle)).collect();
        members.sort_by_key(|handle| keys.get(handle).copied().unwrap_or(*handle));
    }
    let moved: HashSet<u64> = selected.iter().copied().collect();
    let block: Vec<u64> = members.iter().copied().filter(|handle| moved.contains(handle)).collect();
    members.retain(|handle| !moved.contains(handle));
    let at = match order {
        DwgEditOrder::Front => members.len(),
        DwgEditOrder::Back => 0,
        DwgEditOrder::Above(anchor) => members.iter().position(|handle| *handle == anchor).ok_or(DwgEditFault::MissingObject)? + 1,
        DwgEditOrder::Below(anchor) => members.iter().position(|handle| *handle == anchor).ok_or(DwgEditFault::MissingObject)?,
    };
    members.splice(at..at, block);
    draft.reorder(owner, members);
    if let Some(table) = table {
        draft.change(table, |object| {
            if let Some(DwgLogicalObjectBody::SortEntitiesTable(value)) = object.body.as_mut() {
                value.entries.clear();
            }
            Ok(())
        })?;
    }
    draft.selection = selected;
    draft.finish()
}

/// 🖌️ Gives the targets the layer, colour, linetype, linetype scale and lineweight of `source`, and text its height and style.
pub fn match_properties(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, source: u64, targets: &[u64]) -> DwgEditResult {
    let mut draft = Draft::new(drawing, header);
    let from = draft.entity(source)?.clone();
    let common = from.common().clone();
    draft.unlocked(common.layer_handle)?;
    let targets = draft.selected(targets)?;
    for target in &targets {
        let children = sub_entities(draft.entity(*target)?);
        for handle in children.into_iter().chain([*target]) {
            draft.change_entity(handle, |body| {
                let own = body.common_mut();
                own.layer_handle = common.layer_handle;
                own.color = common.color.clone();
                own.linetype = common.linetype;
                own.linetype_handle = common.linetype_handle;
                own.linetype_scale = common.linetype_scale;
                own.lineweight = common.lineweight;
                if let (DwgEntityBody::Text(text), DwgEntityBody::Text(model)) = (body, &from) {
                    text.height = model.height;
                    text.style_handle = model.style_handle;
                }
                Ok(())
            })?;
        }
    }
    draft.selection = targets;
    draft.finish()
}
//#endregion 🔖️Order
