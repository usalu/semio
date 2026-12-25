//! ➕️ Text, dimension, fill and construction entity decoders (ODA §20.4), each reading its main,
//! string and handle streams to the end.

use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::io::binary::snapshot::DwgBitReader;
use semio_s_artifact_stdio_dwg_snapshot_objects_entities::{DwgAlignedDimensionEntity, DwgAngular2LineDimensionEntity, DwgAngular3PointDimensionEntity, DwgAttributeEntity, DwgDimensionEntityCommon, DwgDimensionStatus, DwgEntityBody, DwgEntityCommon, DwgHatchColor, DwgHatchEdge, DwgHatchEdgeKind, DwgHatchEntity, DwgHatchGradient, DwgHatchGradientColor, DwgHatchPath, DwgHatchPatternLine, DwgHatchVertex, DwgInsertEntity, DwgLeaderEntity, DwgLinearDimensionEntity, DwgMInsertEntity, DwgMTextBackground, DwgMTextEntity, DwgOrdinateDimensionEntity, DwgPolyline2dEntity, DwgRadialDimensionEntity, DwgRayEntity, DwgSolidEntity, DwgVertex2dEntity};

use super::{decode_r2010_entity_common_handles, dimension_attachment_logical, dimension_spacing_logical, DwgDecodedEntityCommon, DwgObjectLayout, DwgObjectRecordFrame};
use crate::standards::v_ac1024::subsets::any::io::import::records::fields::{read_object_handle, DwgObjectRelations};

/// 🚧️ The most elements one entity list may declare before the record counts as damaged.
const LIMIT: usize = 1 << 20;

/// 🏷️ The DXF name of the entity types this module decodes.
pub fn extended_entity_name(type_code: u16) -> Option<&'static str> {
    Some(match type_code {
        2 => "ATTRIB",
        3 => "ATTDEF",
        8 => "MINSERT",
        10 => "VERTEX_2D",
        15 => "POLYLINE_2D",
        20 => "DIMENSION_ORDINATE",
        21 => "DIMENSION_LINEAR",
        22 => "DIMENSION_ALIGNED",
        23 => "DIMENSION_ANG3PT",
        24 => "DIMENSION_ANG2LN",
        25 => "DIMENSION_RADIUS",
        26 => "DIMENSION_DIAMETER",
        31 => "SOLID",
        32 => "TRACE",
        40 => "RAY",
        41 => "XLINE",
        44 => "MTEXT",
        45 => "LEADER",
        78 => "HATCH",
        _ => return None,
    })
}

fn count(data: &mut DwgBitReader<'_>, value: usize, what: &str) -> Result<usize, String> {
    if value > LIMIT || value > data.bytes.len().saturating_mul(8) {
        return Err(format!("{what} count {value} exceeds the codec limit"));
    }
    Ok(value)
}

fn long_count(data: &mut DwgBitReader<'_>, what: &str) -> Result<usize, String> {
    let value = data.read_bl()? as usize;
    count(data, value, what)
}

fn point2(data: &mut DwgBitReader<'_>) -> Result<Vec<f64>, String> {
    Ok(data.read_2rd()?.to_vec())
}

fn point3(data: &mut DwgBitReader<'_>) -> Result<Vec<f64>, String> {
    Ok(data.read_3bd()?.to_vec())
}

fn reference(frame: &mut DwgObjectRecordFrame<'_>, what: &str) -> Result<u64, String> {
    read_object_handle(&mut frame.handles, frame.handle)?.ok_or_else(|| format!("{what} handle is null"))
}

fn owned(frame: &mut DwgObjectRecordFrame<'_>, total: usize) -> Result<Vec<u64>, String> {
    let mut handles = Vec::with_capacity(total.min(4096));
    for _ in 0..total {
        handles.push(reference(frame, "owned entity")?);
    }
    Ok(handles)
}

/// ⏭️ AC1015 names only the first and last owned record; the reader links all of them by owner.
fn skip_ends(frame: &mut DwgObjectRecordFrame<'_>) -> Result<(), String> {
    for _ in 0..2 {
        read_object_handle(&mut frame.handles, frame.handle)?;
    }
    Ok(())
}

/// 🎨️ A CMC colour: index, raw colour long and the optional book names of the string stream.
fn color(frame: &mut DwgObjectRecordFrame<'_>) -> Result<DwgHatchColor, String> {
    let index = frame.data.read_bs()?;
    if frame.layout == DwgObjectLayout::R2000 {
        return Ok(DwgHatchColor { index, rgb: 0, name: None, book_name: None });
    }
    let rgb = frame.data.read_bl()?;
    let flags = frame.data.read_rc()?;
    let name = if flags & 1 != 0 { Some(frame.text()?) } else { None };
    let book_name = if flags & 2 != 0 { Some(frame.text()?) } else { None };
    Ok(DwgHatchColor { index, rgb, name, book_name })
}

fn text_fields(frame: &mut DwgObjectRecordFrame<'_>) -> Result<DwgAttributeEntity, String> {
    let data = &mut frame.data;
    let flags = data.read_rc()?;
    let elevation = if flags & 0x01 == 0 { data.read_rd()? } else { 0.0 };
    let insertion = data.read_2rd()?;
    let alignment = if flags & 0x02 == 0 { Some(vec![data.read_dd(insertion[0])?, data.read_dd(insertion[1])?]) } else { None };
    let extrusion = data.read_be()?.to_vec();
    let thickness = data.read_bt()?;
    let oblique_angle = if flags & 0x04 == 0 { data.read_rd()? } else { 0.0 };
    let rotation = if flags & 0x08 == 0 { data.read_rd()? } else { 0.0 };
    let height = data.read_rd()?;
    let width_factor = if flags & 0x10 == 0 { data.read_rd()? } else { 1.0 };
    let value = frame.text()?;
    let data = &mut frame.data;
    let generation = if flags & 0x20 == 0 { data.read_bs()? } else { 0 };
    let horizontal_alignment = if flags & 0x40 == 0 { data.read_bs()? } else { 0 };
    let vertical_alignment = if flags & 0x80 == 0 { data.read_bs()? } else { 0 };
    Ok(DwgAttributeEntity { elevation, insertion: insertion.to_vec(), alignment, extrusion, thickness, oblique_angle, rotation, height, width_factor, value, generation, horizontal_alignment, vertical_alignment, ..Default::default() })
}

fn attribute(frame: &mut DwgObjectRecordFrame<'_>, definition: bool) -> Result<DwgAttributeEntity, String> {
    let mut attribute = text_fields(frame)?;
    if frame.layout >= DwgObjectLayout::R2010 {
        frame.data.read_rc()?;
    }
    attribute.tag = frame.text()?;
    attribute.field_length = frame.data.read_bs()?;
    attribute.flags = frame.data.read_rc()?;
    attribute.lock_position = frame.layout >= DwgObjectLayout::R2007 && frame.data.read_b()?;
    if definition {
        if frame.layout >= DwgObjectLayout::R2010 {
            frame.data.read_rc()?;
        }
        attribute.prompt = frame.text()?;
    }
    Ok(attribute)
}

fn mtext(frame: &mut DwgObjectRecordFrame<'_>) -> Result<DwgMTextEntity, String> {
    let layout = frame.layout;
    let data = &mut frame.data;
    let insertion = point3(data)?;
    let extrusion = point3(data)?;
    let x_axis_direction = point3(data)?;
    let rectangle_width = data.read_bd()?;
    let rectangle_height = if layout >= DwgObjectLayout::R2007 { data.read_bd()? } else { 0.0 };
    let height = data.read_bd()?;
    let attachment = data.read_bs()?;
    let drawing_direction = data.read_bs()?;
    let extents_height = data.read_bd()?;
    let extents_width = data.read_bd()?;
    let value = frame.text()?;
    let data = &mut frame.data;
    let line_spacing_style = data.read_bs()?;
    let line_spacing_factor = data.read_bd()?;
    let reserved_flag = data.read_b()?;
    let background_flags = if layout >= DwgObjectLayout::R2004 { data.read_bl()? } else { 0 };
    let background = if background_flags & 1 != 0 {
        let scale = frame.data.read_bd()?;
        let color = color(frame)?;
        Some(DwgMTextBackground { scale, color, transparency: frame.data.read_bl()? })
    } else {
        None
    };
    Ok(DwgMTextEntity { common: DwgEntityCommon::default(), insertion, extrusion, x_axis_direction, rectangle_width, rectangle_height, height, attachment, drawing_direction, extents_height, extents_width, value, style_handle: 0, line_spacing_style, line_spacing_factor, reserved_flag, background_flags, background })
}

fn dimension_common(frame: &mut DwgObjectRecordFrame<'_>) -> Result<DwgDimensionEntityCommon, String> {
    if frame.layout >= DwgObjectLayout::R2010 {
        frame.data.read_rc()?;
    }
    let data = &mut frame.data;
    let extrusion = point3(data)?;
    let text_midpoint = point2(data)?;
    let elevation = data.read_bd()?;
    let flags = data.read_rc()?;
    let user_text = frame.text()?;
    let flips = frame.layout >= DwgObjectLayout::R2007;
    let data = &mut frame.data;
    Ok(DwgDimensionEntityCommon {
        extrusion,
        text_midpoint,
        elevation,
        status: DwgDimensionStatus { block_reference_is_exclusive: flags & 0x20 != 0, user_positioned_text: flags & 0x80 != 0 },
        user_text,
        text_rotation: data.read_bd()?,
        horizontal_direction: data.read_bd()?,
        insertion_scale: point3(data)?,
        insertion_rotation: data.read_bd()?,
        attachment: dimension_attachment_logical(data.read_bs()?)?,
        line_spacing_style: dimension_spacing_logical(data.read_bs()?)?,
        line_spacing_factor: data.read_bd()?,
        actual_measurement: data.read_bd()?,
        flip_arrow_1: flips && {
            data.read_b()?;
            data.read_b()?
        },
        flip_arrow_2: flips && data.read_b()?,
        clone_insertion_point: point2(data)?,
        ..Default::default()
    })
}

fn dimension(frame: &mut DwgObjectRecordFrame<'_>) -> Result<DwgEntityBody, String> {
    let dimension = dimension_common(frame)?;
    let data = &mut frame.data;
    Ok(match frame.type_code {
        20 => DwgEntityBody::DimensionOrdinate(DwgOrdinateDimensionEntity { dimension, definition_point: point3(data)?, feature_location: point3(data)?, leader_endpoint: point3(data)?, flags: data.read_rc()? }),
        21 => DwgEntityBody::DimensionLinear(DwgLinearDimensionEntity { dimension, extension_line_1: point3(data)?, extension_line_2: point3(data)?, definition_point: point3(data)?, oblique_angle: data.read_bd()?, dimension_rotation: data.read_bd()? }),
        22 => DwgEntityBody::DimensionAligned(DwgAlignedDimensionEntity { dimension, extension_line_1: point3(data)?, extension_line_2: point3(data)?, definition_point: point3(data)?, oblique_angle: data.read_bd()? }),
        23 => DwgEntityBody::DimensionAngular3Point(DwgAngular3PointDimensionEntity { dimension, definition_point: point3(data)?, extension_line_1: point3(data)?, extension_line_2: point3(data)?, vertex: point3(data)? }),
        24 => DwgEntityBody::DimensionAngular2Line(DwgAngular2LineDimensionEntity { dimension, arc_point: point2(data)?, line_1_start: point3(data)?, line_1_end: point3(data)?, line_2_start: point3(data)?, definition_point: point3(data)? }),
        25 => DwgEntityBody::DimensionRadius(DwgRadialDimensionEntity { dimension, definition_point: point3(data)?, chord_point: point3(data)?, leader_length: data.read_bd()? }),
        _ => DwgEntityBody::DimensionDiameter(DwgRadialDimensionEntity { dimension, chord_point: point3(data)?, definition_point: point3(data)?, leader_length: data.read_bd()? }),
    })
}

fn hatch_edge(data: &mut DwgBitReader<'_>, layout: DwgObjectLayout) -> Result<DwgHatchEdge, String> {
    let mut edge = DwgHatchEdge::default();
    match data.read_rc()? {
        1 => {
            edge.points = point2(data)?;
            edge.points.extend(data.read_2rd()?);
        }
        2 => {
            edge.kind = DwgHatchEdgeKind::CircularArc;
            edge.points = point2(data)?;
            edge.radius = data.read_bd()?;
            edge.start_angle = data.read_bd()?;
            edge.end_angle = data.read_bd()?;
            edge.counter_clockwise = data.read_b()?;
        }
        3 => {
            edge.kind = DwgHatchEdgeKind::EllipticalArc;
            edge.points = point2(data)?;
            edge.points.extend(data.read_2rd()?);
            edge.axis_ratio = data.read_bd()?;
            edge.start_angle = data.read_bd()?;
            edge.end_angle = data.read_bd()?;
            edge.counter_clockwise = data.read_b()?;
        }
        4 => {
            edge.kind = DwgHatchEdgeKind::Spline;
            edge.degree = data.read_bl()?;
            edge.rational = data.read_b()?;
            edge.periodic = data.read_b()?;
            let knots = long_count(data, "hatch knot")?;
            let points = long_count(data, "hatch control point")?;
            for _ in 0..knots {
                edge.knots.push(data.read_bd()?);
            }
            for _ in 0..points {
                edge.control_points.extend(data.read_2rd()?);
                if edge.rational {
                    edge.weights.push(data.read_bd()?);
                }
            }
            if layout >= DwgObjectLayout::R2010 {
                let fits = long_count(data, "hatch fit point")?;
                for _ in 0..fits {
                    edge.fit_points.extend(data.read_2rd()?);
                }
                if fits > 0 {
                    edge.tangents = point2(data)?;
                    edge.tangents.extend(data.read_2rd()?);
                }
            }
        }
        other => return Err(format!("hatch edge type {other} is unknown")),
    }
    Ok(edge)
}

fn hatch_gradient(frame: &mut DwgObjectRecordFrame<'_>) -> Result<DwgHatchGradient, String> {
    let data = &mut frame.data;
    let mut gradient = DwgHatchGradient { enabled: data.read_bl()?, reserved: data.read_bl()?, angle: data.read_bd()?, shift: data.read_bd()?, single_color: data.read_bl()?, tint: data.read_bd()?, ..Default::default() };
    for _ in 0..long_count(data, "hatch gradient colour")? {
        let position = frame.data.read_bd()?;
        gradient.colors.push(DwgHatchGradientColor { position, color: color(frame)? });
    }
    gradient.name = frame.text()?;
    Ok(gradient)
}

fn hatch(frame: &mut DwgObjectRecordFrame<'_>) -> Result<(DwgHatchEntity, Vec<usize>), String> {
    let mut hatch = DwgHatchEntity::default();
    if frame.layout >= DwgObjectLayout::R2004 {
        hatch.gradient = hatch_gradient(frame)?;
    }
    hatch.elevation = frame.data.read_bd()?;
    hatch.extrusion = point3(&mut frame.data)?;
    hatch.pattern_name = frame.text()?;
    let layout = frame.layout;
    let data = &mut frame.data;
    hatch.solid = data.read_b()?;
    hatch.associative = data.read_b()?;
    let mut boundaries = Vec::new();
    for _ in 0..long_count(data, "hatch path")? {
        let mut path = DwgHatchPath { flags: data.read_bl()?, ..Default::default() };
        if path.flags & 2 == 0 {
            for _ in 0..long_count(data, "hatch edge")? {
                path.edges.push(hatch_edge(data, layout)?);
            }
        } else {
            path.has_bulges = data.read_b()?;
            path.closed = data.read_b()?;
            for _ in 0..long_count(data, "hatch vertex")? {
                let point = point2(data)?;
                path.vertices.push(DwgHatchVertex { point, bulge: if path.has_bulges { data.read_bd()? } else { 0.0 } });
            }
        }
        boundaries.push(long_count(data, "hatch boundary")?);
        hatch.paths.push(path);
    }
    hatch.style = data.read_bs()?;
    hatch.pattern_type = data.read_bs()?;
    if !hatch.solid {
        hatch.pattern_angle = data.read_bd()?;
        hatch.pattern_scale = data.read_bd()?;
        hatch.pattern_double = data.read_b()?;
        let lines = usize::from(data.read_bs()?);
        for _ in 0..count(data, lines, "hatch pattern line")? {
            let angle = data.read_bd()?;
            let base = vec![data.read_bd()?, data.read_bd()?];
            let offset = vec![data.read_bd()?, data.read_bd()?];
            let dashes = usize::from(data.read_bs()?);
            let dashes = (0..count(data, dashes, "hatch dash")?).map(|_| data.read_bd()).collect::<Result<Vec<_>, _>>()?;
            hatch.pattern_lines.push(DwgHatchPatternLine { angle, base, offset, dashes });
        }
    }
    if hatch.paths.iter().any(|path| path.flags & 4 != 0) {
        hatch.pixel_size = data.read_bd()?;
    }
    for _ in 0..long_count(data, "hatch seed")? {
        hatch.seeds.extend(data.read_2rd()?);
    }
    Ok((hatch, boundaries))
}

fn leader(data: &mut DwgBitReader<'_>, layout: DwgObjectLayout) -> Result<DwgLeaderEntity, String> {
    let unknown = data.read_b()?;
    let annotation_type = data.read_bs()?;
    let path_type = data.read_bs()?;
    let mut points = Vec::new();
    for _ in 0..long_count(data, "leader point")? {
        points.extend(data.read_3bd()?);
    }
    let origin = point3(data)?;
    let extrusion = point3(data)?;
    let x_direction = point3(data)?;
    let block_offset = point3(data)?;
    let annotation_offset = point3(data)?;
    if layout < DwgObjectLayout::R2010 {
        data.read_bd()?;
        data.read_bd()?;
    }
    let hookline_same_direction = data.read_b()?;
    let arrowhead = data.read_b()?;
    let reserved_short = data.read_bs()?;
    let reserved_bits = vec![u8::from(unknown), u8::from(data.read_b()?), u8::from(data.read_b()?)];
    Ok(DwgLeaderEntity { common: DwgEntityCommon::default(), annotation_type, path_type, points, origin, extrusion, x_direction, block_offset, annotation_offset, hookline_same_direction, arrowhead, reserved_bits, reserved_short, annotation_handle: None, dimension_style_handle: 0 })
}

fn solid(data: &mut DwgBitReader<'_>) -> Result<DwgSolidEntity, String> {
    let thickness = data.read_bt()?;
    let elevation = data.read_bd()?;
    let mut corners = Vec::with_capacity(8);
    for _ in 0..4 {
        corners.extend(data.read_2rd()?);
    }
    Ok(DwgSolidEntity { common: DwgEntityCommon::default(), thickness, elevation, corners, extrusion: data.read_be()?.to_vec() })
}

fn vertex2d(data: &mut DwgBitReader<'_>, layout: DwgObjectLayout) -> Result<DwgVertex2dEntity, String> {
    let flags = data.read_rc()?;
    let point = point3(data)?;
    let mut start_width = data.read_bd()?;
    let end_width = if start_width < 0.0 {
        start_width = -start_width;
        start_width
    } else {
        data.read_bd()?
    };
    let bulge = data.read_bd()?;
    let vertex_id = if layout >= DwgObjectLayout::R2010 { data.read_bl()? } else { 0 };
    Ok(DwgVertex2dEntity { common: DwgEntityCommon::default(), flags, point, start_width, end_width, bulge, vertex_id, tangent: data.read_bd()? })
}

fn minsert(frame: &mut DwgObjectRecordFrame<'_>) -> Result<(DwgMInsertEntity, usize, bool), String> {
    let layout = frame.layout;
    let data = &mut frame.data;
    let insertion = point3(data)?;
    let scale = match data.read_bb()? {
        0 => {
            let x = data.read_rd()?;
            vec![x, data.read_dd(x)?, data.read_dd(x)?]
        }
        1 => vec![1.0, data.read_dd(1.0)?, data.read_dd(1.0)?],
        2 => vec![data.read_rd()?; 3],
        _ => vec![1.0; 3],
    };
    let rotation = data.read_bd()?;
    let extrusion = point3(data)?;
    let has_attributes = data.read_b()?;
    let attributes = if has_attributes && layout >= DwgObjectLayout::R2004 { long_count(data, "attribute")? } else { 0 };
    let columns = data.read_bs()?;
    let rows = data.read_bs()?;
    let insert = DwgInsertEntity { insertion, scale, rotation, extrusion, ..Default::default() };
    Ok((DwgMInsertEntity { insert, columns, rows, column_spacing: data.read_bd()?, row_spacing: data.read_bd()? }, attributes, has_attributes))
}

/// ✏️ Decodes one of the [`extended_entity_name`] entities after its common data: the class main
/// stream, the common handles, then the class handles.
pub fn decode_extended_entity(frame: &mut DwgObjectRecordFrame<'_>, mut decoded: DwgDecodedEntityCommon, class_name: &str) -> Result<(DwgEntityBody, DwgObjectRelations), String> {
    let handle = frame.handle;
    let mut boundaries = Vec::new();
    let mut owned_count = 0usize;
    let mut has_attributes = false;
    let linked = frame.layout == DwgObjectLayout::R2000;
    let mut body = match frame.type_code {
        2 => DwgEntityBody::Attribute(attribute(frame, false)?),
        3 => DwgEntityBody::AttributeDefinition(attribute(frame, true)?),
        8 => {
            let (entity, attributes, present) = minsert(frame)?;
            owned_count = attributes;
            has_attributes = present;
            DwgEntityBody::MInsert(entity)
        }
        10 => DwgEntityBody::Vertex2d(vertex2d(&mut frame.data, frame.layout)?),
        15 => {
            let data = &mut frame.data;
            let entity = DwgPolyline2dEntity { flags: data.read_bs()?, curve_type: data.read_bs()?, start_width: data.read_bd()?, end_width: data.read_bd()?, thickness: data.read_bt()?, elevation: data.read_bd()?, extrusion: data.read_be()?.to_vec(), ..Default::default() };
            owned_count = if linked { 0 } else { long_count(data, "polyline vertex")? };
            DwgEntityBody::Polyline2d(entity)
        }
        20..=26 => dimension(frame)?,
        31 => DwgEntityBody::Solid(solid(&mut frame.data)?),
        32 => DwgEntityBody::Trace(solid(&mut frame.data)?),
        40 => DwgEntityBody::Ray(DwgRayEntity { common: DwgEntityCommon::default(), point: point3(&mut frame.data)?, direction: point3(&mut frame.data)? }),
        41 => DwgEntityBody::XLine(DwgRayEntity { common: DwgEntityCommon::default(), point: point3(&mut frame.data)?, direction: point3(&mut frame.data)? }),
        44 => DwgEntityBody::MText(mtext(frame)?),
        45 => DwgEntityBody::Leader(leader(&mut frame.data, frame.layout)?),
        78 => {
            let (entity, counts) = hatch(frame)?;
            boundaries = counts;
            DwgEntityBody::Hatch(entity)
        }
        other => return Err(format!("entity type {other} is unknown")),
    };
    frame.finish_main(class_name)?;
    let relations = decode_r2010_entity_common_handles(&mut decoded, &mut frame.handles, handle)?;
    match &mut body {
        DwgEntityBody::Attribute(value) | DwgEntityBody::AttributeDefinition(value) => value.style_handle = reference(frame, "text style")?,
        DwgEntityBody::MText(value) => value.style_handle = reference(frame, "text style")?,
        DwgEntityBody::MInsert(value) => {
            value.insert.block_header_handle = reference(frame, "block header")?;
            if linked && has_attributes {
                skip_ends(frame)?;
            }
            value.insert.attribute_handles = owned(frame, owned_count)?;
            value.insert.sequence_end_handle = if has_attributes { Some(reference(frame, "SEQEND")?) } else { None };
        }
        DwgEntityBody::Polyline2d(value) => {
            if linked {
                skip_ends(frame)?;
            }
            value.vertex_handles = owned(frame, owned_count)?;
            value.sequence_end_handle = reference(frame, "SEQEND")?;
        }
        DwgEntityBody::Leader(value) => {
            value.annotation_handle = read_object_handle(&mut frame.handles, handle)?;
            value.dimension_style_handle = reference(frame, "dimension style")?;
        }
        DwgEntityBody::Hatch(value) => {
            for (path, total) in value.paths.iter_mut().zip(boundaries) {
                for _ in 0..total {
                    path.boundary_handles.push(read_object_handle(&mut frame.handles, handle)?.unwrap_or_default());
                }
            }
        }
        DwgEntityBody::DimensionLinear(DwgLinearDimensionEntity { dimension, .. }) | DwgEntityBody::DimensionAligned(DwgAlignedDimensionEntity { dimension, .. }) | DwgEntityBody::DimensionAngular3Point(DwgAngular3PointDimensionEntity { dimension, .. }) | DwgEntityBody::DimensionAngular2Line(DwgAngular2LineDimensionEntity { dimension, .. }) | DwgEntityBody::DimensionRadius(DwgRadialDimensionEntity { dimension, .. }) | DwgEntityBody::DimensionDiameter(DwgRadialDimensionEntity { dimension, .. }) | DwgEntityBody::DimensionOrdinate(DwgOrdinateDimensionEntity { dimension, .. }) => {
            dimension.dimension_style_handle = reference(frame, "dimension style")?;
            dimension.dimension_block_handle = read_object_handle(&mut frame.handles, handle)?;
        }
        _ => {}
    }
    *body.common_mut() = decoded.logical;
    Ok((body, relations))
}
