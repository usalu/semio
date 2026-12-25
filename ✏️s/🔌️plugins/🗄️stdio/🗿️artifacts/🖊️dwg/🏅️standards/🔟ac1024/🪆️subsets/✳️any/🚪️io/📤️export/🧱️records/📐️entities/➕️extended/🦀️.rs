//! ➕️ Text, dimension, fill, construction and preserved entity writers, the inverses of the
//! `➕️extended` decoders (ODA §20.4, R2010).

use semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObject;
use semio_s_artifact_stdio_dwg_snapshot_objects_entities::{DwgAttributeEntity, DwgDimensionEntityCommon, DwgEntityBody, DwgHatchColor, DwgHatchEdge, DwgHatchEdgeKind, DwgHatchEntity, DwgInsertEntity, DwgLeaderEntity, DwgMTextEntity, DwgOpaqueEntity, DwgOpaqueRecord};

use super::{dimension_attachment_wire, dimension_spacing_wire, encode_r2010_entity_common_handles, encode_r2010_entity_common_main, encode_r2010_entity_frame};
use crate::standards::v_ac1024::subsets::any::io::export::records::bits::DwgBitWriter;
use crate::standards::v_ac1024::subsets::any::io::export::records::fields::{append_r2010_string_stream, encode_r2010_eed, finish_r2010_object_frame};

/// 📏️ `values` as exactly `length` finite numbers.
fn numbers<'a>(values: &'a [f64], length: usize, what: &str) -> Result<&'a [f64], String> {
    if values.len() != length || values.iter().any(|value| !value.is_finite()) {
        return Err(format!("{what} must contain exactly {length} finite numbers"));
    }
    Ok(values)
}

fn point2(data: &mut DwgBitWriter, values: &[f64], what: &str) -> Result<(), String> {
    let values = numbers(values, 2, what)?;
    data.write_2rd([values[0], values[1]]);
    Ok(())
}

fn point3(data: &mut DwgBitWriter, values: &[f64], what: &str) -> Result<(), String> {
    let values = numbers(values, 3, what)?;
    data.write_3bd([values[0], values[1], values[2]]);
    Ok(())
}

fn extrusion(values: &[f64], what: &str) -> Result<[f64; 3], String> {
    let values = numbers(values, 3, what)?;
    Ok([values[0], values[1], values[2]])
}

fn length(value: usize) -> Result<u32, String> {
    u32::try_from(value).map_err(|_| "entity list exceeds the format".into())
}

/// ✍️ Appends the first `count` bits of `bytes`.
fn raw(writer: &mut DwgBitWriter, bytes: &[u8], count: u64) -> Result<(), String> {
    if count > (bytes.len() as u64) * 8 {
        return Err("preserved bit stream is shorter than its declared length".into());
    }
    for bit in 0..count as usize {
        writer.write_b(bytes[bit / 8] & (0x80 >> (bit % 8)) != 0);
    }
    Ok(())
}

fn color(data: &mut DwgBitWriter, strings: &mut DwgBitWriter, color: &DwgHatchColor) {
    data.write_bs(color.index);
    data.write_bl(color.rgb);
    data.write_rc(u8::from(color.name.is_some()) | (u8::from(color.book_name.is_some()) << 1));
    if let Some(name) = &color.name {
        strings.write_tu(name);
    }
    if let Some(book) = &color.book_name {
        strings.write_tu(book);
    }
}

fn attribute(data: &mut DwgBitWriter, strings: &mut DwgBitWriter, value: &DwgAttributeEntity, definition: bool) -> Result<(), String> {
    let insertion = numbers(&value.insertion, 2, "attribute insertion")?;
    let alignment = value.alignment.as_deref().map(|alignment| numbers(alignment, 2, "attribute alignment")).transpose()?;
    let flags = u8::from(value.elevation == 0.0)
        | (u8::from(alignment.is_none()) << 1)
        | (u8::from(value.oblique_angle == 0.0) << 2)
        | (u8::from(value.rotation == 0.0) << 3)
        | (u8::from(value.width_factor == 1.0) << 4)
        | (u8::from(value.generation == 0) << 5)
        | (u8::from(value.horizontal_alignment == 0) << 6)
        | (u8::from(value.vertical_alignment == 0) << 7);
    data.write_rc(flags);
    if flags & 0x01 == 0 {
        data.write_rd(value.elevation);
    }
    data.write_2rd([insertion[0], insertion[1]]);
    if let Some(alignment) = alignment {
        data.write_dd(alignment[0], insertion[0]);
        data.write_dd(alignment[1], insertion[1]);
    }
    data.write_be(extrusion(&value.extrusion, "attribute extrusion")?);
    data.write_bt(value.thickness);
    if flags & 0x04 == 0 {
        data.write_rd(value.oblique_angle);
    }
    if flags & 0x08 == 0 {
        data.write_rd(value.rotation);
    }
    data.write_rd(value.height);
    if flags & 0x10 == 0 {
        data.write_rd(value.width_factor);
    }
    strings.write_tu(&value.value);
    for (bit, field) in [(0x20, value.generation), (0x40, value.horizontal_alignment), (0x80, value.vertical_alignment)] {
        if flags & bit == 0 {
            data.write_bs(field);
        }
    }
    data.write_rc(0);
    strings.write_tu(&value.tag);
    data.write_bs(value.field_length);
    data.write_rc(value.flags);
    data.write_b(value.lock_position);
    if definition {
        data.write_rc(0);
        strings.write_tu(&value.prompt);
    }
    Ok(())
}

fn mtext(data: &mut DwgBitWriter, strings: &mut DwgBitWriter, value: &DwgMTextEntity) -> Result<(), String> {
    point3(data, &value.insertion, "MTEXT insertion")?;
    point3(data, &value.extrusion, "MTEXT extrusion")?;
    point3(data, &value.x_axis_direction, "MTEXT x axis")?;
    data.write_bd(value.rectangle_width);
    data.write_bd(value.rectangle_height);
    data.write_bd(value.height);
    data.write_bs(value.attachment);
    data.write_bs(value.drawing_direction);
    data.write_bd(value.extents_height);
    data.write_bd(value.extents_width);
    strings.write_tu(&value.value);
    data.write_bs(value.line_spacing_style);
    data.write_bd(value.line_spacing_factor);
    data.write_b(value.reserved_flag);
    if (value.background_flags & 1 != 0) != value.background.is_some() {
        return Err("MTEXT background flag and background disagree".into());
    }
    data.write_bl(value.background_flags);
    if let Some(background) = &value.background {
        data.write_bd(background.scale);
        color(data, strings, &background.color);
        data.write_bl(background.transparency);
    }
    Ok(())
}

fn hatch_edge(data: &mut DwgBitWriter, edge: &DwgHatchEdge) -> Result<(), String> {
    match edge.kind {
        DwgHatchEdgeKind::Line => {
            data.write_rc(1);
            let points = numbers(&edge.points, 4, "hatch line")?;
            data.write_2rd([points[0], points[1]]);
            data.write_2rd([points[2], points[3]]);
        }
        DwgHatchEdgeKind::CircularArc => {
            data.write_rc(2);
            point2(data, &edge.points, "hatch arc centre")?;
            data.write_bd(edge.radius);
            data.write_bd(edge.start_angle);
            data.write_bd(edge.end_angle);
            data.write_b(edge.counter_clockwise);
        }
        DwgHatchEdgeKind::EllipticalArc => {
            data.write_rc(3);
            let points = numbers(&edge.points, 4, "hatch ellipse")?;
            data.write_2rd([points[0], points[1]]);
            data.write_2rd([points[2], points[3]]);
            data.write_bd(edge.axis_ratio);
            data.write_bd(edge.start_angle);
            data.write_bd(edge.end_angle);
            data.write_b(edge.counter_clockwise);
        }
        DwgHatchEdgeKind::Spline => {
            let count = edge.control_points.len() / 2;
            if edge.control_points.len() % 2 != 0 || edge.fit_points.len() % 2 != 0 || (edge.rational && edge.weights.len() != count) {
                return Err("hatch spline points are inconsistent".into());
            }
            data.write_rc(4);
            data.write_bl(edge.degree);
            data.write_b(edge.rational);
            data.write_b(edge.periodic);
            data.write_bl(length(edge.knots.len())?);
            data.write_bl(length(count)?);
            for knot in &edge.knots {
                data.write_bd(*knot);
            }
            for index in 0..count {
                data.write_2rd([edge.control_points[index * 2], edge.control_points[index * 2 + 1]]);
                if edge.rational {
                    data.write_bd(edge.weights[index]);
                }
            }
            data.write_bl(length(edge.fit_points.len() / 2)?);
            for point in edge.fit_points.chunks_exact(2) {
                data.write_2rd([point[0], point[1]]);
            }
            if !edge.fit_points.is_empty() {
                let tangents = numbers(&edge.tangents, 4, "hatch spline tangents")?;
                data.write_2rd([tangents[0], tangents[1]]);
                data.write_2rd([tangents[2], tangents[3]]);
            }
        }
    }
    Ok(())
}

fn hatch(data: &mut DwgBitWriter, strings: &mut DwgBitWriter, value: &DwgHatchEntity) -> Result<(), String> {
    let gradient = &value.gradient;
    data.write_bl(gradient.enabled);
    data.write_bl(gradient.reserved);
    data.write_bd(gradient.angle);
    data.write_bd(gradient.shift);
    data.write_bl(gradient.single_color);
    data.write_bd(gradient.tint);
    data.write_bl(length(gradient.colors.len())?);
    for stop in &gradient.colors {
        data.write_bd(stop.position);
        color(data, strings, &stop.color);
    }
    strings.write_tu(&gradient.name);
    data.write_bd(value.elevation);
    point3(data, &value.extrusion, "HATCH extrusion")?;
    strings.write_tu(&value.pattern_name);
    data.write_b(value.solid);
    data.write_b(value.associative);
    data.write_bl(length(value.paths.len())?);
    for path in &value.paths {
        data.write_bl(path.flags);
        if path.flags & 2 == 0 {
            data.write_bl(length(path.edges.len())?);
            for edge in &path.edges {
                hatch_edge(data, edge)?;
            }
        } else {
            data.write_b(path.has_bulges);
            data.write_b(path.closed);
            data.write_bl(length(path.vertices.len())?);
            for vertex in &path.vertices {
                point2(data, &vertex.point, "hatch vertex")?;
                if path.has_bulges {
                    data.write_bd(vertex.bulge);
                }
            }
        }
        data.write_bl(length(path.boundary_handles.len())?);
    }
    data.write_bs(value.style);
    data.write_bs(value.pattern_type);
    if !value.solid {
        data.write_bd(value.pattern_angle);
        data.write_bd(value.pattern_scale);
        data.write_b(value.pattern_double);
        data.write_bs(u16::try_from(value.pattern_lines.len()).map_err(|_| "too many hatch pattern lines")?);
        for line in &value.pattern_lines {
            data.write_bd(line.angle);
            for value in numbers(&line.base, 2, "hatch line base")?.iter().chain(numbers(&line.offset, 2, "hatch line offset")?) {
                data.write_bd(*value);
            }
            data.write_bs(u16::try_from(line.dashes.len()).map_err(|_| "too many hatch dashes")?);
            for dash in &line.dashes {
                data.write_bd(*dash);
            }
        }
    }
    if value.paths.iter().any(|path| path.flags & 4 != 0) {
        data.write_bd(value.pixel_size);
    }
    if value.seeds.len() % 2 != 0 {
        return Err("HATCH seeds must be coordinate pairs".into());
    }
    data.write_bl(length(value.seeds.len() / 2)?);
    for seed in value.seeds.chunks_exact(2) {
        data.write_2rd([seed[0], seed[1]]);
    }
    Ok(())
}

/// 🚩️ The flag byte keeps only the two states AC1024 readers define; the unnamed bit before the flip
/// arrows is written clear.
fn dimension_common(data: &mut DwgBitWriter, strings: &mut DwgBitWriter, value: &DwgDimensionEntityCommon) -> Result<(), String> {
    if value.dimension_style_handle == 0 {
        return Err("dimension style is missing".into());
    }
    let flags = 0x08 | (if value.status.block_reference_is_exclusive { 0x20 | 0x02 } else { 0 }) | (if value.status.user_positioned_text { 0x80 } else { 0x01 });
    data.write_rc(0);
    point3(data, &value.extrusion, "dimension extrusion")?;
    point2(data, &value.text_midpoint, "dimension text midpoint")?;
    data.write_bd(value.elevation);
    data.write_rc(flags);
    strings.write_tu(&value.user_text);
    data.write_bd(value.text_rotation);
    data.write_bd(value.horizontal_direction);
    point3(data, &value.insertion_scale, "dimension insertion scale")?;
    data.write_bd(value.insertion_rotation);
    data.write_bs(dimension_attachment_wire(value.attachment));
    data.write_bs(dimension_spacing_wire(value.line_spacing_style));
    data.write_bd(value.line_spacing_factor);
    data.write_bd(value.actual_measurement);
    data.write_b(false);
    data.write_b(value.flip_arrow_1);
    data.write_b(value.flip_arrow_2);
    point2(data, &value.clone_insertion_point, "dimension clone insertion point")
}

/// 📐️ The text box height and width that files before AC1024 store have no field in AC1024 and are dropped.
fn leader(data: &mut DwgBitWriter, value: &DwgLeaderEntity) -> Result<(), String> {
    let bit = |index: usize| value.reserved_bits.get(index).is_some_and(|bit| *bit != 0);
    if value.points.len() % 3 != 0 {
        return Err("LEADER points must be coordinate triples".into());
    }
    data.write_b(bit(0));
    data.write_bs(value.annotation_type);
    data.write_bs(value.path_type);
    data.write_bl(length(value.points.len() / 3)?);
    for point in value.points.chunks_exact(3) {
        data.write_3bd([point[0], point[1], point[2]]);
    }
    for (point, what) in [(&value.origin, "LEADER origin"), (&value.extrusion, "LEADER extrusion"), (&value.x_direction, "LEADER x direction"), (&value.block_offset, "LEADER block offset"), (&value.annotation_offset, "LEADER annotation offset")] {
        point3(data, point, what)?;
    }
    data.write_b(value.hookline_same_direction);
    data.write_b(value.arrowhead);
    data.write_bs(value.reserved_short);
    data.write_b(bit(1));
    data.write_b(bit(2));
    Ok(())
}

fn insert(data: &mut DwgBitWriter, value: &DwgInsertEntity) -> Result<(), String> {
    point3(data, &value.insertion, "MINSERT insertion")?;
    let scale = numbers(&value.scale, 3, "MINSERT scale")?;
    data.write_bb(0);
    data.write_rd(scale[0]);
    data.write_dd(scale[1], scale[0]);
    data.write_dd(scale[2], scale[0]);
    data.write_bd(value.rotation);
    point3(data, &value.extrusion, "MINSERT extrusion")?;
    data.write_b(value.sequence_end_handle.is_some());
    if value.sequence_end_handle.is_some() {
        data.write_bl(length(value.attribute_handles.len())?);
    }
    Ok(())
}

/// 🫙️ Writes a preserved non-entity object back.
pub fn encode_r2010_opaque_object_frame(object: &DwgLogicalObject, record: &DwgOpaqueRecord) -> Result<Vec<u8>, String> {
    if record.verbatim {
        return verbatim(record);
    }
    let mut data = DwgBitWriter::new();
    data.write_bot(object.type_code);
    data.write_handle(0, object.handle);
    encode_r2010_eed(&mut data, object.handle, &object.extended_data)?;
    data.write_bl(length(object.reactor_handles.len())?);
    data.write_b(object.extension_dictionary_handle.is_none());
    raw(&mut data, &record.data, record.data_bits)?;
    let mut strings = DwgBitWriter::new();
    raw(&mut strings, &record.strings, record.string_bits)?;
    append_r2010_string_stream(&mut data, &strings, &object.class_name, object.handle)?;
    let mut handles = DwgBitWriter::new();
    handles.write_handle(4, object.owner_handle.unwrap_or_default());
    for reactor in &object.reactor_handles {
        handles.write_handle(4, *reactor);
    }
    if let Some(dictionary) = object.extension_dictionary_handle {
        handles.write_handle(3, dictionary);
    }
    raw(&mut handles, &record.handles, record.handle_bits)?;
    finish_r2010_object_frame(&data, handles)
}

fn verbatim(record: &DwgOpaqueRecord) -> Result<Vec<u8>, String> {
    let mut data = DwgBitWriter::new();
    raw(&mut data, &record.data, record.data_bits)?;
    let mut handles = DwgBitWriter::new();
    raw(&mut handles, &record.handles, record.handle_bits)?;
    finish_r2010_object_frame(&data, handles)
}

fn opaque(object: &DwgLogicalObject, entity: &DwgOpaqueEntity) -> Result<Vec<u8>, String> {
    let mut data = DwgBitWriter::new();
    data.write_bot(object.type_code);
    data.write_handle(0, object.handle);
    encode_r2010_eed(&mut data, object.handle, &object.extended_data)?;
    let mut common = DwgBitWriter::new();
    encode_r2010_entity_common_main(&mut common, object, &entity.common)?;
    if entity.graphic.is_empty() {
        data.append_bits(&common);
    } else {
        data.write_b(true);
        let size = entity.graphic.len() as u64;
        let bytes = (64 - size.leading_zeros()).div_ceil(8) as u8;
        for bit in [4u8, 2, 1] {
            data.write_b(bytes & bit != 0);
        }
        for shift in 0..bytes {
            data.write_rc((size >> (shift * 8)) as u8);
        }
        for byte in &entity.graphic {
            data.write_rc(*byte);
        }
        data.append_after(&common, 1);
    }
    raw(&mut data, &entity.record.data, entity.record.data_bits)?;
    let mut strings = DwgBitWriter::new();
    raw(&mut strings, &entity.record.strings, entity.record.string_bits)?;
    append_r2010_string_stream(&mut data, &strings, &object.class_name, object.handle)?;
    let mut handles = DwgBitWriter::new();
    encode_r2010_entity_common_handles(&mut handles, object, &entity.common)?;
    raw(&mut handles, &entity.record.handles, entity.record.handle_bits)?;
    finish_r2010_object_frame(&data, handles)
}

/// ✏️ Writes every entity kind of this module.
pub fn encode_r2010_extended_entity_frame(object: &DwgLogicalObject, body: &DwgEntityBody) -> Result<Vec<u8>, String> {
    use DwgEntityBody as Body;
    let common = body.common();
    let mut references: Vec<(u8, u64)> = Vec::new();
    match body {
        Body::Opaque(value) => return if value.record.verbatim { verbatim(&value.record) } else { opaque(object, value) },
        Body::Attribute(value) | Body::AttributeDefinition(value) => references.push((5, value.style_handle)),
        Body::MText(value) => references.push((5, value.style_handle)),
        Body::MInsert(value) => {
            references.push((5, value.insert.block_header_handle));
            references.extend(value.insert.attribute_handles.iter().map(|handle| (4, *handle)));
            match value.insert.sequence_end_handle {
                Some(end) => references.push((3, end)),
                None if !value.insert.attribute_handles.is_empty() => return Err(format!("MINSERT {:#x} has attributes without a SEQEND", object.handle)),
                None => {}
            }
        }
        Body::Polyline2d(value) => {
            references.extend(value.vertex_handles.iter().map(|handle| (3, *handle)));
            references.push((3, value.sequence_end_handle));
        }
        Body::Leader(value) => references.extend([(5, value.annotation_handle.unwrap_or_default()), (5, value.dimension_style_handle)]),
        Body::Hatch(value) => references.extend(value.paths.iter().flat_map(|path| path.boundary_handles.iter().map(|handle| (4, *handle)))),
        Body::DimensionLinear(value) => references.extend([(5, value.dimension.dimension_style_handle), (5, value.dimension.dimension_block_handle.unwrap_or_default())]),
        Body::DimensionAligned(value) => references.extend([(5, value.dimension.dimension_style_handle), (5, value.dimension.dimension_block_handle.unwrap_or_default())]),
        Body::DimensionAngular3Point(value) => references.extend([(5, value.dimension.dimension_style_handle), (5, value.dimension.dimension_block_handle.unwrap_or_default())]),
        Body::DimensionAngular2Line(value) => references.extend([(5, value.dimension.dimension_style_handle), (5, value.dimension.dimension_block_handle.unwrap_or_default())]),
        Body::DimensionRadius(value) | Body::DimensionDiameter(value) => references.extend([(5, value.dimension.dimension_style_handle), (5, value.dimension.dimension_block_handle.unwrap_or_default())]),
        Body::DimensionOrdinate(value) => references.extend([(5, value.dimension.dimension_style_handle), (5, value.dimension.dimension_block_handle.unwrap_or_default())]),
        _ => {}
    }
    encode_r2010_entity_frame(
        object,
        common,
        |data, strings| {
            match body {
                Body::Attribute(value) => attribute(data, strings, value, false)?,
                Body::AttributeDefinition(value) => attribute(data, strings, value, true)?,
                Body::MInsert(value) => {
                    insert(data, &value.insert)?;
                    data.write_bs(value.columns);
                    data.write_bs(value.rows);
                    data.write_bd(value.column_spacing);
                    data.write_bd(value.row_spacing);
                }
                Body::Vertex2d(value) => {
                    data.write_rc(value.flags);
                    point3(data, &value.point, "VERTEX_2D position")?;
                    if value.start_width < 0.0 || value.end_width < 0.0 {
                        return Err(format!("VERTEX_2D {:#x} widths must not be negative", object.handle));
                    }
                    if value.start_width != 0.0 && value.start_width == value.end_width {
                        data.write_bd(-value.start_width);
                    } else {
                        data.write_bd(value.start_width);
                        data.write_bd(value.end_width);
                    }
                    data.write_bd(value.bulge);
                    data.write_bl(value.vertex_id);
                    data.write_bd(value.tangent);
                }
                Body::Polyline2d(value) => {
                    data.write_bs(value.flags);
                    data.write_bs(value.curve_type);
                    data.write_bd(value.start_width);
                    data.write_bd(value.end_width);
                    data.write_bt(value.thickness);
                    data.write_bd(value.elevation);
                    data.write_be(extrusion(&value.extrusion, "POLYLINE_2D extrusion")?);
                    data.write_bl(length(value.vertex_handles.len())?);
                }
                Body::DimensionLinear(value) => {
                    dimension_common(data, strings, &value.dimension)?;
                    point3(data, &value.extension_line_1, "extension line 1")?;
                    point3(data, &value.extension_line_2, "extension line 2")?;
                    point3(data, &value.definition_point, "definition point")?;
                    data.write_bd(value.oblique_angle);
                    data.write_bd(value.dimension_rotation);
                }
                Body::DimensionAligned(value) => {
                    dimension_common(data, strings, &value.dimension)?;
                    point3(data, &value.extension_line_1, "extension line 1")?;
                    point3(data, &value.extension_line_2, "extension line 2")?;
                    point3(data, &value.definition_point, "definition point")?;
                    data.write_bd(value.oblique_angle);
                }
                Body::DimensionAngular3Point(value) => {
                    dimension_common(data, strings, &value.dimension)?;
                    point3(data, &value.definition_point, "definition point")?;
                    point3(data, &value.extension_line_1, "extension line 1")?;
                    point3(data, &value.extension_line_2, "extension line 2")?;
                    point3(data, &value.vertex, "angle vertex")?;
                }
                Body::DimensionAngular2Line(value) => {
                    dimension_common(data, strings, &value.dimension)?;
                    point2(data, &value.arc_point, "arc point")?;
                    point3(data, &value.line_1_start, "line 1 start")?;
                    point3(data, &value.line_1_end, "line 1 end")?;
                    point3(data, &value.line_2_start, "line 2 start")?;
                    point3(data, &value.definition_point, "definition point")?;
                }
                Body::DimensionRadius(value) => {
                    dimension_common(data, strings, &value.dimension)?;
                    point3(data, &value.definition_point, "definition point")?;
                    point3(data, &value.chord_point, "chord point")?;
                    data.write_bd(value.leader_length);
                }
                Body::DimensionDiameter(value) => {
                    dimension_common(data, strings, &value.dimension)?;
                    point3(data, &value.chord_point, "chord point")?;
                    point3(data, &value.definition_point, "definition point")?;
                    data.write_bd(value.leader_length);
                }
                Body::DimensionOrdinate(value) => {
                    dimension_common(data, strings, &value.dimension)?;
                    point3(data, &value.definition_point, "definition point")?;
                    point3(data, &value.feature_location, "feature location")?;
                    point3(data, &value.leader_endpoint, "leader endpoint")?;
                    data.write_rc(value.flags);
                }
                Body::Solid(value) | Body::Trace(value) => {
                    let corners = numbers(&value.corners, 8, "SOLID corners")?;
                    data.write_bt(value.thickness);
                    data.write_bd(value.elevation);
                    for corner in corners.chunks_exact(2) {
                        data.write_2rd([corner[0], corner[1]]);
                    }
                    data.write_be(extrusion(&value.extrusion, "SOLID extrusion")?);
                }
                Body::Ray(value) | Body::XLine(value) => {
                    point3(data, &value.point, "ray point")?;
                    point3(data, &value.direction, "ray direction")?;
                }
                Body::MText(value) => mtext(data, strings, value)?,
                Body::Leader(value) => leader(data, value)?,
                Body::Hatch(value) => hatch(data, strings, value)?,
                _ => return Err(format!("{} {:#x} has no writer", object.class_name, object.handle)),
            }
            Ok(())
        },
        |handles| {
            for (code, handle) in &references {
                handles.write_handle(*code, *handle);
            }
        },
    )
}
