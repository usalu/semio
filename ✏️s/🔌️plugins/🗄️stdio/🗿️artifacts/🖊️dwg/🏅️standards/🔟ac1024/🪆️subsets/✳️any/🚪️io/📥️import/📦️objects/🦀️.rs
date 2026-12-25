//! 📦️ The object-record walk: frame validation, dispatch per object class, layouts, scales, sort tables, dictionaries and xrecords.

use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::io::binary::snapshot::{DwgBitReader, DwgText};
use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::io::binary::snapshot::dwg_crc16;
use semio_s_artifact_stdio_dwg_read_objects_dynamic_blocks::standards::v_ac1024::subsets::any::io::import::objects::associativity::{decode_assoc_2d_constraint_group_object, decode_assoc_dependency_object, decode_assoc_dimension_dependency_body_object, decode_assoc_geometry_dependency_object, decode_assoc_network_object, decode_assoc_value_dependency_object, decode_assoc_variable_object, decode_evaluation_graph_object};
use semio_s_artifact_stdio_dwg_read_objects_dynamic_blocks::standards::v_ac1024::subsets::any::io::import::objects::blocks::{decode_block_alignment_and_action_object, decode_block_constraint_parameter_object, decode_block_flip_parameter_object, decode_block_grip_location_component_object, decode_block_linear_parameter_object, decode_block_move_action_object, decode_block_parameter_dependency_body_object, decode_block_parameter_grip_object, decode_block_representation_data_object, decode_block_visibility_parameter_object, decode_dynamic_block_proxy_node_object, decode_dynamic_block_purge_preventer_object};
use semio_s_artifact_stdio_dwg_read_records::standards::v_ac1024::subsets::any::io::import::records::container::decode_object_sections;
use semio_s_artifact_stdio_dwg_read_records::standards::v_ac1024::subsets::any::io::import::records::entities::DWG_TYPE_BLOCK;
use semio_s_artifact_stdio_dwg_read_records::standards::v_ac1024::subsets::any::io::import::records::entities::DWG_TYPE_ENDBLK;
use semio_s_artifact_stdio_dwg_read_records::standards::v_ac1024::subsets::any::io::import::records::entities::DWG_TYPE_INSERT;
use semio_s_artifact_stdio_dwg_read_records::standards::v_ac1024::subsets::any::io::import::records::entities::DWG_TYPE_VIEWPORT;
use semio_s_artifact_stdio_dwg_read_records::standards::v_ac1024::subsets::any::io::import::records::entities::DwgObjectLayout;
use semio_s_artifact_stdio_dwg_read_records::standards::v_ac1024::subsets::any::io::import::records::entities::DwgObjectRecordFrame;
use semio_s_artifact_stdio_dwg_read_records::standards::v_ac1024::subsets::any::io::import::records::entities::decode_entity_body;
use semio_s_artifact_stdio_dwg_read_records::standards::v_ac1024::subsets::any::io::import::records::entities::decode_r2010_entity_common_handles;
use semio_s_artifact_stdio_dwg_read_records::standards::v_ac1024::subsets::any::io::import::records::entities::decode_entity_common_main;
use semio_s_artifact_stdio_dwg_read_records::standards::v_ac1024::subsets::any::io::import::records::entities::dimension_attachment_logical;
use semio_s_artifact_stdio_dwg_read_records::standards::v_ac1024::subsets::any::io::import::records::entities::dimension_spacing_logical;
use semio_s_artifact_stdio_dwg_read_records::standards::v_ac1024::subsets::any::io::import::records::entities::validate_entity_terminal_fill;
use semio_s_artifact_stdio_dwg_read_records::standards::v_ac1024::subsets::any::io::import::records::entities::viewport_status_flags;
use semio_s_artifact_stdio_dwg_read_records::standards::v_ac1024::subsets::any::io::import::records::fields::decode_complex_color_value;
use semio_s_artifact_stdio_dwg_read_records::standards::v_ac1024::subsets::any::io::import::records::fields::decode_object_common_relations;
use semio_s_artifact_stdio_dwg_read_records::standards::v_ac1024::subsets::any::io::import::records::fields::decode_r2004_handle_map;
use semio_s_artifact_stdio_dwg_read_records::standards::v_ac1024::subsets::any::io::import::records::fields::decode_eed;
use semio_s_artifact_stdio_dwg_read_records::standards::v_ac1024::subsets::any::io::import::records::fields::decode_xrecord_values;
use semio_s_artifact_stdio_dwg_read_records::standards::v_ac1024::subsets::any::io::import::records::fields::fixed_object_name;
use semio_s_artifact_stdio_dwg_read_records::standards::v_ac1024::subsets::any::io::import::records::fields::object_category;
use semio_s_artifact_stdio_dwg_read_records::standards::v_ac1024::subsets::any::io::import::records::fields::r2010_string_content_end_bit;
use semio_s_artifact_stdio_dwg_read_records::standards::v_ac1024::subsets::any::io::import::records::fields::r2010_string_stream;
use semio_s_artifact_stdio_dwg_read_records::standards::v_ac1024::subsets::any::io::import::records::fields::read_object_handle;
use crate::standards::v_ac1024::subsets::any::io::import::objects::opaque::{preserve_object, OpaqueSource};
use crate::standards::v_ac1024::subsets::any::io::import::objects::prune::{dropped_handles, prune_dropped_references};
use semio_s_artifact_stdio_dwg_snapshot_objects::DwgNotice;
use semio_s_artifact_stdio_dwg_snapshot_objects_entities::DwgOpaqueReason;
use crate::standards::v_ac1024::subsets::any::io::import::objects::styles::{decode_material_object, decode_mleader_style_object, decode_mline_style_object, decode_table_style_object, decode_visual_style_object};
use crate::standards::v_ac1024::subsets::any::io::import::objects::tables::{decode_table_control_object, decode_table_record_object};

#[path = "🖌️styles/🦀️.rs"]
pub mod styles;
#[path = "🫙️opaque/🦀️.rs"]
pub mod opaque;
#[path = "🧹️prune/🦀️.rs"]
pub mod prune;
#[path = "🗃️tables/🦀️.rs"]
pub mod tables;

/// 🗃️ Decoded object records and their common entity mode flags.
pub type DwgObjectRecords = (Vec<semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObject>, Vec<(u8, u8)>);
//#region 🔖️DwgStructuralCodec
//#region DwgRead
/// 📚️ Decoded object records, their xrecord terminal fills and the records too damaged to keep.
pub type DwgObjectDecode = (DwgObjectRecords, Vec<DwgNotice>);

fn decode_r2004_object_records(bytes: &[u8], classes: &[semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgClass]) -> Result<DwgObjectDecode, String> {
    let layout = DwgObjectLayout::of(&String::from_utf8_lossy(bytes.get(0..6).ok_or("DWG file is shorter than its version sentinel")?))?;
    let code_page = bytes.get(0x13..0x15).map_or(30, |value| u16::from_le_bytes([value[0], value[1]]));
    let (handle_section, object_data) = decode_object_sections(bytes)?;
    let mut handle_map = decode_r2004_handle_map(&handle_section)?;
    handle_map.sort_by_key(|(_, address)| *address);
    let mut objects = Vec::with_capacity(handle_map.len().min(4096));
    let mut xrecord_terminal_fills = Vec::new();
    let mut block_names = Vec::new();
    let mut lost = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for (handle, address) in handle_map {
        if handle == 0 || !seen.insert(handle) {
            continue;
        }
        match decode_object_record(layout, code_page, &object_data, handle, address, classes, &mut xrecord_terminal_fills, &mut block_names, &mut lost) {
            Ok(object) => objects.extend(object),
            Err(detail) => lost.push(DwgNotice { handle, class_name: String::new(), reason: DwgOpaqueReason::Damaged, detail, not_loaded: true }),
        }
    }
    if layout < DwgObjectLayout::R2010 {
        link_owned_records(layout, &mut objects);
    }
    for (block_handle, native_name) in block_names {
        let headers = objects
            .iter()
            .enumerate()
            .filter_map(|(index, object)| match object.body.as_ref() {
                Some(semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObjectBody::TableRecord(semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgTableRecordBody::BlockHeader(header))) if header.block_entity_handle == block_handle => Some(index),
                _ => None,
            })
            .collect::<Vec<_>>();
        if headers.len() != 1 {
            continue;
        }
        let header_index = headers[0];
        let marker_owner = objects.iter().find(|object| object.handle == block_handle).and_then(|object| object.owner_handle);
        let header_handle = objects[header_index].handle;
        let ordinary_index = objects.iter().find_map(|object| match object.body.as_ref() {
            Some(semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObjectBody::TableControl(semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgTableControlBody::Block(control))) => control.entry_handles.iter().position(|entry| entry.handle == Some(header_handle)),
            _ => None,
        });
        let Some(semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObjectBody::TableRecord(semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgTableRecordBody::BlockHeader(header))) = objects[header_index].body.as_mut() else { unreachable!() };
        if marker_owner.is_some_and(|owner| owner != header_handle) {
            continue;
        }
        let numbered = |suffix: &str| !suffix.is_empty() && suffix.chars().all(|character| character.is_ascii_digit()) && suffix.parse::<usize>().ok() == ordinary_index;
        if header.anonymous && native_name.strip_prefix(&header.common.name).is_some_and(numbered) {
            header.common.name = native_name;
        }
    }
    let dropped = dropped_handles(&objects, &lost);
    prune_dropped_references(&mut objects, dropped, &mut lost);
    Ok(((objects, xrecord_terminal_fills), lost))
}

/// 📦️ Decodes the record at `address`: typed where this codec models it, preserved verbatim where it
/// does not, and an error only when no record can be read there at all. Bits are preserved only from
/// AC1024 files, whose layout is the written one, and only from records that pass their CRC: every
/// other undecoded record is reported and returns `None`.
#[allow(clippy::too_many_arguments)]
fn decode_object_record(layout: DwgObjectLayout, code_page: u16, object_data: &[u8], handle: u64, address: usize, classes: &[semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgClass], xrecord_terminal_fills: &mut Vec<(u8, u8)>, block_names: &mut Vec<(u64, String)>, lost: &mut Vec<DwgNotice>) -> Result<Option<semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObject>, String> {
    let frame_bytes = object_data.get(address..).ok_or_else(|| format!("object {handle:#x} address {address} exceeds AcDbObjects"))?;
    let mut frame = DwgBitReader::new(frame_bytes);
    let payload_size = frame.read_ms().map(|value| value as usize).map_err(|error| format!("object {handle:#x} payload size: {error}"))?;
    let handle_stream_bits = if layout >= DwgObjectLayout::R2010 { Some(frame.read_umc().map(|value| value as usize).map_err(|error| format!("object {handle:#x} handle-stream size: {error}"))?) } else { None };
    frame.pad_to_byte();
    let payload_end = frame.byte_pos.checked_add(payload_size).ok_or_else(|| format!("object {handle:#x} payload end overflow"))?;
    let payload = frame_bytes.get(frame.byte_pos..payload_end).ok_or_else(|| format!("object {handle:#x} payload is truncated"))?;
    let stored_crc = frame_bytes.get(payload_end..payload_end + 2).map(|bytes| u16::from_le_bytes([bytes[0], bytes[1]])).ok_or_else(|| format!("object {handle:#x} CRC is truncated"))?;
    let payload_bits = payload_size.checked_mul(8).ok_or_else(|| format!("object {handle:#x} bit length overflow"))?;
    let mut data = DwgBitReader::new(payload);
    let type_code = if layout >= DwgObjectLayout::R2010 { data.read_bot() } else { data.read_bs() }.map_err(|error| format!("object {handle:#x} type: {error}"))?;
    let data_end_bit = match handle_stream_bits {
        Some(bits) => payload_bits.checked_sub(bits),
        None => Some(data.read_rl().map_err(|error| format!("object {handle:#x} data size: {error}"))? as usize).filter(|end| *end <= payload_bits),
    }
    .ok_or_else(|| format!("object {handle:#x} handle-stream size exceeds payload"))?;
    let (_, object_handle) = data.read_handle().map_err(|error| format!("object {handle:#x} self handle: {error}"))?;
    if object_handle != handle {
        return Err(format!("object {handle:#x} frame self handle is {object_handle:#x}"));
    }
    let class = classes.iter().find(|class| class.number == type_code && type_code >= 500);
    let fixed = fixed_object_name(type_code);
    let class_name = match class {
        Some(class) => class.dxf_name.clone(),
        None if fixed == "UNKNOWN" => format!("CLASS_{type_code}"),
        None => fixed.to_string(),
    };
    let entity = class.map_or_else(|| object_category(type_code) == semio_s_artifact_stdio_dwg_snapshot_objects_xrecord::DwgObjectCategory::Entity || type_code == 74, |class| class.item_class_id == 0x1f2);
    let category = if entity { semio_s_artifact_stdio_dwg_snapshot_objects_xrecord::DwgObjectCategory::Entity } else { object_category(type_code) };
    let base = semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObject { handle, type_code, class_name, category, ..Default::default() };
    let damaged = stored_crc != dwg_crc16(0xC0C1, &frame_bytes[..payload_end]);
    let code = if class.is_some() { 0 } else { type_code };
    let typed = if damaged {
        Err("CRC mismatch".to_string())
    } else {
        let mut object = base.clone();
        let mut terminal_fills = Vec::new();
        let mut names = Vec::new();
        decode_typed_object(layout, code_page, object_data, handle, address, code, payload, data_end_bit, data, &mut object, &mut terminal_fills, &mut names).and_then(|skipped| {
            if object.body.is_none() {
                return Err(format!("{} is not modelled", object.class_name));
            }
            xrecord_terminal_fills.append(&mut terminal_fills);
            block_names.append(&mut names);
            Ok((object, skipped))
        })
    };
    match typed {
        Ok((object, skipped)) => {
            if let Some(content) = skipped {
                lost.push(DwgNotice { handle, class_name: object.class_name.clone(), reason: DwgOpaqueReason::UnsupportedContent, detail: format!("{content} is not loaded"), not_loaded: true });
            }
            Ok(Some(object))
        }
        Err(detail) => {
            let mut object = base;
            let reason = if damaged {
                DwgOpaqueReason::Damaged
            } else if class.is_some() || fixed == "UNKNOWN" {
                DwgOpaqueReason::UnknownClass
            } else {
                DwgOpaqueReason::UnsupportedContent
            };
            if damaged || layout != DwgObjectLayout::R2010 {
                let empty_in_ac1024 = !damaged && matches!(type_code, 70 | 71);
                let detail = if empty_in_ac1024 { "viewport entity headers have no meaning after AC1015 and are dropped".into() } else { detail };
                lost.push(DwgNotice { handle, class_name: object.class_name, reason, detail, not_loaded: !empty_in_ac1024 });
                return Ok(None);
            }
            preserve_object(&OpaqueSource { layout, handle, payload, data_end_bit }, entity, reason, &detail, &mut object)?;
            Ok(Some(object))
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn decode_typed_object(layout: DwgObjectLayout, code_page: u16, object_data: &[u8], handle: u64, address: usize, code: u16, payload: &[u8], data_end_bit: usize, mut data: DwgBitReader<'_>, object: &mut semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObject, xrecord_terminal_fills: &mut Vec<(u8, u8)>, block_names: &mut Vec<(u64, String)>) -> Result<Option<&'static str>, String> {
    let payload_size = payload.len();
    let type_code = code;
    let mut handle_reader = DwgBitReader::at_bit(payload, data_end_bit).map_err(|error| format!("object {handle:#x} handle-stream start: {error}"))?;
    let coded = (layout < DwgObjectLayout::R2007).then_some(code_page);
    object.extended_data = decode_eed(&mut data, handle, coded).map_err(|error| format!("object {handle:#x} EED: {error}"))?;
    if object.category == semio_s_artifact_stdio_dwg_snapshot_objects_xrecord::DwgObjectCategory::Entity {
        if type_code == DWG_TYPE_BLOCK || type_code == DWG_TYPE_ENDBLK {
            return read_block_object_frame(layout, code_page, handle, payload_size, payload, data_end_bit, &mut data, &mut handle_reader, type_code, object, block_names).map(|()| None);
        }
        if type_code == DWG_TYPE_INSERT {
            return read_insert_object_frame(layout, handle, payload_size, data_end_bit, &mut data, &mut handle_reader, object).map(|()| None);
        }
        if type_code == DWG_TYPE_VIEWPORT {
            return read_viewport_object_frame(layout, code_page, handle, payload_size, payload, data_end_bit, &mut data, &mut handle_reader, object).map(|()| None);
        }
        if code == 0 {
            return Err(format!("{} is not modelled", object.class_name));
        }
        let mut frame = DwgObjectRecordFrame::open(layout, object_data, handle, address)?;
        frame.data = data;
        frame.code_page = code_page;
        if let Some((body, (owner, reactors, extension_dictionary))) = decode_entity_body(&mut frame, true)? {
            validate_entity_terminal_fill(&mut frame.handles, frame.end_bit, handle, &object.class_name)?;
            object.owner_handle = owner;
            object.reactor_handles = reactors;
            object.extension_dictionary_handle = extension_dictionary;
            object.body = Some(semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObjectBody::Entity(body));
        }
        return Ok(None);
    }
    let reactor_count = data.read_bl()? as usize;
    if reactor_count > payload.len() {
        return Err(format!("object {handle:#x} reactor count exceeds its record"));
    }
    let extension_dictionary_missing = layout >= DwgObjectLayout::R2004 && data.read_b()?;
    if layout >= DwgObjectLayout::R2013 {
        data.read_b()?;
    }
    object.owner_handle = read_object_handle(&mut handle_reader, handle)?;
    for _ in 0..reactor_count {
        object.reactor_handles.push(read_object_handle(&mut handle_reader, handle)?.unwrap_or_default());
    }
    object.extension_dictionary_handle = if extension_dictionary_missing { None } else { read_object_handle(&mut handle_reader, handle)? };
    let string_stream = if layout >= DwgObjectLayout::R2007 { r2010_string_stream(payload, data_end_bit).ok() } else { None };
    let main_end_bit = string_stream.as_ref().map_or(data_end_bit, |(_, start)| *start);
    let mut strings = string_stream.map(|(reader, _)| reader);
    let mut text = match &strings {
        Some(reader) => DwgText::Stream(reader.clone()),
        None if layout < DwgObjectLayout::R2007 => DwgText::Inline(code_page),
        None => DwgText::Stream(DwgBitReader::new(&[])),
    };
    let mut skipped = None;

        if type_code == 82 || object.class_name == "LAYOUT" {
            skipped = decode_layout_object(handle, payload, payload_size, data_end_bit, main_end_bit, &mut data, &mut handle_reader, layout, &mut text, object)?;
        } else if code == 527 || object.class_name == "BLOCKLINEARPARAMETER" {
            decode_block_linear_parameter_object(handle, payload, payload_size, data_end_bit, main_end_bit, &mut data, &mut handle_reader, &mut strings, object)?;
        } else if matches!(code, 528 | 530 | 532) || matches!(object.class_name.as_str(), "BLOCKLINEARGRIP" | "BLOCKFLIPGRIP" | "BLOCKVISIBILITYGRIP") {
            decode_block_parameter_grip_object(handle, code, payload, payload_size, data_end_bit, main_end_bit, &mut data, &mut handle_reader, &mut strings, object)?;
        } else if matches!(code, 533..=537) || matches!(object.class_name.as_str(), "BLOCKALIGNMENTPARAMETER" | "BLOCKALIGNMENTGRIP" | "BLOCKSTRETCHACTION" | "BLOCKSCALEACTION" | "BLOCKFLIPACTION") {
            decode_block_alignment_and_action_object(handle, code, payload, payload_size, data_end_bit, main_end_bit, &mut data, &mut handle_reader, &mut strings, object)?;
        } else if matches!(code, 538 | 546 | 548) || matches!(object.class_name.as_str(), "BLOCKBASEPOINTPARAMETER" | "BLOCKVERTICALCONSTRAINTPARAMETER" | "BLOCKHORIZONTALCONSTRAINTPARAMETER") {
            decode_block_constraint_parameter_object(handle, code, payload, payload_size, data_end_bit, main_end_bit, &mut data, &mut handle_reader, &mut strings, object)?;
        } else if code == 539 || object.class_name == "ACDBASSOCNETWORK" {
            decode_assoc_network_object(handle, payload_size, main_end_bit, &mut data, &mut handle_reader, object)?;
        } else if code == 540 || object.class_name == "ACDBASSOC2DCONSTRAINTGROUP" {
            decode_assoc_2d_constraint_group_object(handle, payload, payload_size, data_end_bit, main_end_bit, &mut data, &mut handle_reader, &mut strings, object)?;
        } else if code == 505 || object.class_name == "MATERIAL" {
            decode_material_object(handle, payload, payload_size, data_end_bit, main_end_bit, &mut data, &mut handle_reader, &mut strings, object)?;
        } else if code == 521 || object.class_name == "BLOCKMOVEACTION" {
            decode_block_move_action_object(handle, payload, payload_size, data_end_bit, main_end_bit, &mut data, &mut handle_reader, &mut strings, object)?;
        } else if type_code == 73 || object.class_name == "MLINESTYLE" {
            decode_mline_style_object(handle, payload, payload_size, data_end_bit, main_end_bit, &mut data, &mut handle_reader, layout, &mut text, object)?;
        } else if code == 508 || object.class_name == "MLEADERSTYLE" {
            decode_mleader_style_object(handle, payload, payload_size, data_end_bit, main_end_bit, &mut data, &mut handle_reader, &mut strings, object)?;
        } else if code == 504 || object.class_name == "TABLESTYLE" {
            decode_table_style_object(handle, payload, payload_size, data_end_bit, main_end_bit, &mut data, &mut handle_reader, &mut strings, object)?;
        } else if code == 516 || object.class_name == "SORTENTSTABLE" {
            decode_sort_entities_table_object(handle, payload_size, data_end_bit, main_end_bit, &mut data, &mut handle_reader, object)?;
        } else if code == 507 || object.class_name == "SCALE" {
            decode_scale_object(handle, payload, payload_size, data_end_bit, main_end_bit, &mut data, &mut handle_reader, &mut text, object)?;
        } else if type_code == 80 || object.class_name == "ACDBPLACEHOLDER" {
            decode_placeholder_object(handle, payload_size, data_end_bit, main_end_bit, &mut data, &mut handle_reader, object)?;
        } else if code == 503 || object.class_name == "DICTIONARYVAR" {
            decode_dictionary_variable_object(handle, payload, payload_size, data_end_bit, main_end_bit, &mut data, &mut handle_reader, &mut text, object)?;
        } else if code == 531 || object.class_name == "BLOCKVISIBILITYPARAMETER" {
            decode_block_visibility_parameter_object(handle, payload, payload_size, data_end_bit, main_end_bit, &mut data, &mut handle_reader, &mut strings, object)?;
        } else if code == 529 || object.class_name == "BLOCKFLIPPARAMETER" {
            decode_block_flip_parameter_object(handle, payload, payload_size, data_end_bit, main_end_bit, &mut data, &mut handle_reader, &mut strings, object)?;
        } else if code == 517 || object.class_name == "ACAD_EVALUATION_GRAPH" {
            decode_evaluation_graph_object(handle, payload_size, main_end_bit, &mut data, &mut handle_reader, object)?;
        } else if code == 522 || object.class_name == "ACDB_DYNAMICBLOCKPURGEPREVENTER_VERSION" {
            decode_dynamic_block_purge_preventer_object(handle, payload_size, main_end_bit, &mut data, &mut handle_reader, object)?;
        } else if code == 559 || object.class_name == "ACDB_BLOCKREPRESENTATION_DATA" {
            decode_block_representation_data_object(handle, payload_size, main_end_bit, &mut data, &mut handle_reader, object)?;
        } else if code == 506 || object.class_name == "VISUALSTYLE" {
            decode_visual_style_object(handle, payload, payload_size, data_end_bit, main_end_bit, &mut data, &mut handle_reader, &mut strings, object)?;
        } else if code == 543 || object.class_name == "BLOCKPARAMDEPENDENCYBODY" {
            decode_block_parameter_dependency_body_object(handle, payload, payload_size, data_end_bit, main_end_bit, &mut data, &mut handle_reader, &mut strings, object)?;
        } else if code == 549 || object.class_name == "ASSOCDIMDEPENDENCYBODY" {
            decode_assoc_dimension_dependency_body_object(handle, payload, payload_size, data_end_bit, main_end_bit, &mut data, &mut handle_reader, &mut strings, object)?;
        } else if code == 545 || object.class_name == "ACDBASSOCVARIABLE" {
            decode_assoc_variable_object(handle, payload, payload_size, data_end_bit, main_end_bit, &mut data, &mut handle_reader, &mut strings, object)?;
        } else if code == 547 || object.class_name == "ACDB_DYNAMICBLOCKPROXYNODE" {
            decode_dynamic_block_proxy_node_object(handle, payload, payload_size, data_end_bit, main_end_bit, &mut data, &mut handle_reader, &mut strings, object)?;
        } else if code == 520 || object.class_name == "ACDB_BLOCKGRIPLOCATIONCOMPONENT" {
            decode_block_grip_location_component_object(handle, payload, payload_size, data_end_bit, main_end_bit, &mut data, &mut handle_reader, &mut strings, object)?;
        } else if code == 544 || object.class_name == "ACDBASSOCGEOMDEPENDENCY" {
            decode_assoc_geometry_dependency_object(handle, payload, payload_size, data_end_bit, main_end_bit, &mut data, &mut handle_reader, &mut strings, object)?;
        } else if code == 541 || object.class_name == "ACDBASSOCVALUEDEPENDENCY" {
            decode_assoc_value_dependency_object(handle, payload, payload_size, data_end_bit, main_end_bit, &mut data, &mut handle_reader, &mut strings, object)?;
        } else if code == 542 || object.class_name == "ACDBASSOCDEPENDENCY" {
            decode_assoc_dependency_object(handle, payload_size, main_end_bit, &mut data, &mut handle_reader, &mut strings, object)?;
        } else if type_code == 42 || object.class_name == "ACDBDICTIONARYWDFLT" {
            decode_dictionary_with_default_object(handle, &mut data, &mut handle_reader, &mut text, object)?;
        } else if matches!(type_code, 48 | 50 | 52 | 56 | 60 | 62 | 64 | 66 | 68 | 70) {
            decode_table_control_object(handle, type_code, &mut data, &mut handle_reader, object)?;
        } else if matches!(type_code, 49 | 51 | 53 | 57 | 65 | 67 | 69) {
            skipped = decode_table_record_object(handle, type_code, layout, main_end_bit, &mut data, &mut handle_reader, &mut text, object)?;
        } else if type_code == 79 || object.class_name == "XRECORD" {
            decode_xrecord_object(handle, payload_size, main_end_bit, coded, &mut data, &mut handle_reader, object, xrecord_terminal_fills)?;
        }
        Ok(skipped)
}

/// 🧱️ Reads the string stream, common data and handles of a BLOCK or ENDBLK object frame.
fn read_block_object_frame(
    layout: DwgObjectLayout,
    code_page: u16,
    handle: u64,
    payload_size: usize,
    payload: &[u8],
    data_end_bit: usize,
    data: &mut DwgBitReader<'_>,
    handle_reader: &mut DwgBitReader<'_>,
    type_code: u16,
    object: &mut semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObject,
    block_names: &mut Vec<(u64, String)>,
) -> Result<(), String> {
    let (mut text, class_main_end) = if layout >= DwgObjectLayout::R2007 {
        let (reader, start) = r2010_string_stream(payload, data_end_bit).map_err(|error| format!("{} {handle:#x} string stream: {error}", if type_code == DWG_TYPE_BLOCK { "BLOCK" } else { "ENDBLK" }))?;
        (DwgText::Stream(reader), start)
    } else {
        (DwgText::Inline(code_page), data_end_bit)
    };
    let mut common = decode_entity_common_main(data, layout).map_err(|error| format!("{} {handle:#x} common data: {error}", if type_code == DWG_TYPE_BLOCK { "BLOCK" } else { "ENDBLK" }))?;
    let name = if type_code == DWG_TYPE_BLOCK { Some(text.read(data).map_err(|error| format!("BLOCK {handle:#x} name: {error}"))?) } else { None };
    if data.bit_position() != class_main_end {
        return Err(format!("{} {handle:#x} main stream is not exactly consumed: {} != {class_main_end}", if type_code == DWG_TYPE_BLOCK { "BLOCK" } else { "ENDBLK" }, data.bit_position()));
    }
    if let Some(name) = name {
        if !text_consumed(&text, payload, data_end_bit)? {
            return Err(format!("BLOCK {handle:#x} string stream is not exactly consumed"));
        }
        block_names.push((handle, name));
    } else if !text.is_inline() && class_main_end != data_end_bit.saturating_sub(1) {
        return Err(format!("ENDBLK {handle:#x} unexpectedly declares a string stream"));
    }
    let (owner, reactors, extension_dictionary) =
        decode_r2010_entity_common_handles(&mut common, handle_reader, handle).map_err(|error| format!("{} {handle:#x} common handles: {error}", if type_code == DWG_TYPE_BLOCK { "BLOCK" } else { "ENDBLK" }))?;
    validate_entity_terminal_fill(handle_reader, payload_size * 8, handle, if type_code == DWG_TYPE_BLOCK { "BLOCK" } else { "ENDBLK" })?;
    object.owner_handle = owner;
    object.reactor_handles = reactors;
    object.extension_dictionary_handle = extension_dictionary;
    object.body = Some(semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObjectBody::Entity(if type_code == DWG_TYPE_BLOCK {
        semio_s_artifact_stdio_dwg_snapshot_objects_entities::DwgEntityBody::BlockBegin(semio_s_artifact_stdio_dwg_snapshot_objects_entities::DwgBlockBeginEntity { common: common.logical })
    } else {
        semio_s_artifact_stdio_dwg_snapshot_objects_entities::DwgEntityBody::BlockEnd(semio_s_artifact_stdio_dwg_snapshot_objects_entities::DwgBlockEndEntity { common: common.logical })
    }));
    Ok(())
}

/// 🪵️ Reads the string stream, common data and handles of an INSERT object frame.
fn read_insert_object_frame(
    layout: DwgObjectLayout,
    handle: u64,
    payload_size: usize,
    data_end_bit: usize,
    data: &mut DwgBitReader<'_>,
    handle_reader: &mut DwgBitReader<'_>,
    object: &mut semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObject,
) -> Result<(), String> {
    let mut common = decode_entity_common_main(data, layout).map_err(|error| format!("INSERT {handle:#x} common data: {error}"))?;
    let insertion = data.read_3bd().map_err(|error| format!("INSERT {handle:#x} insertion: {error}"))?;
    let scale = match data.read_bb().map_err(|error| format!("INSERT {handle:#x} scale mode: {error}"))? {
        0 => {
            let x = data.read_rd()?;
            [x, data.read_dd(x)?, data.read_dd(x)?]
        }
        1 => [1.0, data.read_dd(1.0)?, data.read_dd(1.0)?],
        2 => {
            let value = data.read_rd()?;
            [value; 3]
        }
        3 => [1.0; 3],
        _ => unreachable!(),
    };
    let rotation = data.read_bd().map_err(|error| format!("INSERT {handle:#x} rotation: {error}"))?;
    let extrusion = data.read_3bd().map_err(|error| format!("INSERT {handle:#x} extrusion: {error}"))?;
    let has_attributes = data.read_b().map_err(|error| format!("INSERT {handle:#x} attributes flag: {error}"))?;
    let attribute_count = if has_attributes && layout >= DwgObjectLayout::R2004 { data.read_bl().map_err(|error| format!("INSERT {handle:#x} attribute count: {error}"))? as usize } else { 0 };
    if (layout >= DwgObjectLayout::R2007 && data.read_b().map_err(|error| format!("INSERT {handle:#x} string marker: {error}"))?) || data.bit_position() != data_end_bit {
        return Err(format!("INSERT {handle:#x} main/string stream is not exactly consumed"));
    }
    let (owner, reactors, extension_dictionary) = decode_r2010_entity_common_handles(&mut common, handle_reader, handle)?;
    let block_header_handle = read_object_handle(handle_reader, handle).map_err(|error| format!("INSERT {handle:#x} block header: {error}"))?.ok_or_else(|| format!("INSERT {handle:#x} block-header handle is null"))?;
    if layout == DwgObjectLayout::R2000 && has_attributes {
        read_object_handle(handle_reader, handle)?;
        read_object_handle(handle_reader, handle)?;
    }
    let mut attribute_handles = Vec::with_capacity(attribute_count.min(4096));
    for index in 0..attribute_count {
        attribute_handles.push(read_object_handle(handle_reader, handle).map_err(|error| format!("INSERT {handle:#x} attribute {index}: {error}"))?.ok_or_else(|| format!("INSERT {handle:#x} attribute {index} is null"))?);
    }
    let sequence_end_handle = if has_attributes { read_object_handle(handle_reader, handle).map_err(|error| format!("INSERT {handle:#x} SEQEND: {error}"))? } else { None };
    if has_attributes && sequence_end_handle.is_none() {
        return Err(format!("INSERT {handle:#x} attributes have no SEQEND"));
    }
    validate_entity_terminal_fill(handle_reader, payload_size * 8, handle, "INSERT")?;
    object.owner_handle = owner;
    object.reactor_handles = reactors;
    object.extension_dictionary_handle = extension_dictionary;
    object.body = Some(semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObjectBody::Entity(semio_s_artifact_stdio_dwg_snapshot_objects_entities::DwgEntityBody::Insert(semio_s_artifact_stdio_dwg_snapshot_objects_entities::DwgInsertEntity {
        common: common.logical,
        insertion: insertion.to_vec(),
        scale: scale.to_vec(),
        rotation,
        extrusion: extrusion.to_vec(),
        block_header_handle,
        attribute_handles,
        sequence_end_handle,
    })));
    Ok(())
}

/// ⚙️ Reads the string stream, common data and handles of a VIEWPORT object frame.
fn read_viewport_object_frame(
    layout: DwgObjectLayout,
    code_page: u16,
    handle: u64,
    payload_size: usize,
    payload: &[u8],
    data_end_bit: usize,
    data: &mut DwgBitReader<'_>,
    handle_reader: &mut DwgBitReader<'_>,
    object: &mut semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObject,
) -> Result<(), String> {
    use semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgComplexColor;
    use semio_s_artifact_stdio_dwg_snapshot_objects_entities::DwgDefaultLightingType;
    use semio_s_artifact_stdio_dwg_snapshot_objects_entities::DwgEntityBody;
    use semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObjectBody;
    use semio_s_artifact_stdio_dwg_snapshot_objects_entities::DwgOrthographicView;
    use semio_s_artifact_stdio_dwg_snapshot_objects_entities::DwgShadePlotMode;
    use semio_s_artifact_stdio_dwg_snapshot_objects_entities::DwgViewportEntity;
    use semio_s_artifact_stdio_dwg_snapshot_objects_entities::DwgViewportRenderMode;
    let lit = layout >= DwgObjectLayout::R2007;
    let (mut text, class_main_end) = if lit {
        let (reader, start) = r2010_string_stream(payload, data_end_bit).map_err(|error| format!("VIEWPORT {handle:#x} string stream: {error}"))?;
        (DwgText::Stream(reader), start)
    } else {
        (DwgText::Inline(code_page), data_end_bit)
    };
    let mut common = decode_entity_common_main(data, layout).map_err(|error| format!("VIEWPORT {handle:#x} common data: {error}"))?;
    let center = data.read_3bd()?;
    let width = data.read_bd()?;
    let height = data.read_bd()?;
    let view_target = data.read_3bd()?;
    let view_direction = data.read_3bd()?;
    let twist_angle = data.read_bd()?;
    let view_height = data.read_bd()?;
    let lens_length = data.read_bd()?;
    let front_clip = data.read_bd()?;
    let back_clip = data.read_bd()?;
    let snap_angle = data.read_bd()?;
    let view_center = data.read_2rd()?;
    let snap_base = data.read_2rd()?;
    let snap_unit = data.read_2rd()?;
    let grid_unit = data.read_2rd()?;
    let circle_zoom_percent = data.read_bs()?;
    let grid_major = if lit { data.read_bs()? } else { 5 };
    let frozen_count = data.read_bl()? as usize;
    let status = viewport_status_flags(data.read_bl()?)?;
    let style_sheet = text.read(data)?;
    let render_mode = match data.read_rc()? {
        0 => DwgViewportRenderMode::Optimized2d,
        1 => DwgViewportRenderMode::Wireframe,
        2 => DwgViewportRenderMode::HiddenLine,
        3 => DwgViewportRenderMode::FlatShaded,
        4 => DwgViewportRenderMode::GouraudShaded,
        5 => DwgViewportRenderMode::FlatShadedWithWireframe,
        6 => DwgViewportRenderMode::GouraudShadedWithWireframe,
        value => return Err(format!("VIEWPORT {handle:#x} render mode {value} is unsupported")),
    };
    let ucs_at_origin = data.read_b()?;
    let ucs_per_viewport = data.read_b()?;
    let ucs_origin = data.read_3bd()?;
    let ucs_x_axis = data.read_3bd()?;
    let ucs_y_axis = data.read_3bd()?;
    let ucs_elevation = data.read_bd()?;
    let orthographic_view = match data.read_bs()? {
        0 => DwgOrthographicView::None,
        1 => DwgOrthographicView::Top,
        2 => DwgOrthographicView::Bottom,
        3 => DwgOrthographicView::Front,
        4 => DwgOrthographicView::Back,
        5 => DwgOrthographicView::Left,
        6 => DwgOrthographicView::Right,
        value => return Err(format!("VIEWPORT {handle:#x} orthographic view {value} is unsupported")),
    };
    let shade_plot_mode = match if layout >= DwgObjectLayout::R2004 { data.read_bs()? } else { 0 } {
        0 => DwgShadePlotMode::AsDisplayed,
        1 => DwgShadePlotMode::Wireframe,
        2 => DwgShadePlotMode::Hidden,
        3 => DwgShadePlotMode::Rendered,
        value => return Err(format!("VIEWPORT {handle:#x} shade-plot mode {value} is unsupported")),
    };
    let mut use_default_lights = true;
    let mut default_lighting_type = DwgDefaultLightingType::OneDistantLight;
    let mut brightness = 0.0;
    let mut contrast = 0.0;
    let mut ambient_color = DwgComplexColor { index: 0, value: semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgComplexColorValue::ByAci { index: 250 }, name: None, book_name: None };
    if lit {
        use_default_lights = data.read_b()?;
        default_lighting_type = match data.read_rc()? {
            0 => DwgDefaultLightingType::OneDistantLight,
            1 => DwgDefaultLightingType::TwoDistantLights,
            value => return Err(format!("VIEWPORT {handle:#x} lighting type {value} is unsupported")),
        };
        brightness = data.read_bd()?;
        contrast = data.read_bd()?;
        ambient_color = tables::read_record_color(data, &mut text, layout)?;
    }
    if data.bit_position() != class_main_end {
        return Err(format!("VIEWPORT {handle:#x} main stream is not exactly consumed: {} != {class_main_end}", data.bit_position()));
    }
    if !text_consumed(&text, payload, data_end_bit)? {
        return Err(format!("VIEWPORT {handle:#x} string stream is not exactly consumed"));
    }
    let (owner, reactors, extension_dictionary) = decode_r2010_entity_common_handles(&mut common, handle_reader, handle)?;
    let mut frozen_layer_handles = Vec::with_capacity(frozen_count.min(4096));
    for index in 0..frozen_count {
        frozen_layer_handles.push(read_object_handle(handle_reader, handle)?.ok_or_else(|| format!("VIEWPORT {handle:#x} frozen layer {index} is null"))?);
    }
    let clip_boundary_handle = read_object_handle(handle_reader, handle)?;
    if layout == DwgObjectLayout::R2000 {
        read_object_handle(handle_reader, handle)?;
    }
    let named_ucs_handle = read_object_handle(handle_reader, handle)?;
    let base_ucs_handle = read_object_handle(handle_reader, handle)?;
    let background_handle = if lit { read_object_handle(handle_reader, handle)? } else { None };
    let visual_style_handle = if lit { read_object_handle(handle_reader, handle)? } else { None };
    let shade_plot_handle = if lit { read_object_handle(handle_reader, handle)? } else { None };
    let sun_handle = if lit { read_object_handle(handle_reader, handle)? } else { None };
    validate_entity_terminal_fill(handle_reader, payload_size * 8, handle, "VIEWPORT")?;
    object.owner_handle = owner;
    object.reactor_handles = reactors;
    object.extension_dictionary_handle = extension_dictionary;
    object.body = Some(DwgLogicalObjectBody::Entity(DwgEntityBody::Viewport(DwgViewportEntity {
        common: common.logical,
        center: center.to_vec(),
        width,
        height,
        view_target: view_target.to_vec(),
        view_direction: view_direction.to_vec(),
        twist_angle,
        view_height,
        lens_length,
        front_clip,
        back_clip,
        snap_angle,
        view_center: view_center.to_vec(),
        snap_base: snap_base.to_vec(),
        snap_unit: snap_unit.to_vec(),
        grid_unit: grid_unit.to_vec(),
        circle_zoom_percent,
        grid_major,
        frozen_layer_handles,
        status,
        style_sheet,
        render_mode,
        ucs_at_origin,
        ucs_per_viewport,
        ucs_origin: ucs_origin.to_vec(),
        ucs_x_axis: ucs_x_axis.to_vec(),
        ucs_y_axis: ucs_y_axis.to_vec(),
        ucs_elevation,
        orthographic_view,
        shade_plot_mode,
        use_default_lights,
        default_lighting_type,
        brightness,
        contrast,
        ambient_color,
        clip_boundary_handle,
        named_ucs_handle,
        base_ucs_handle,
        background_handle,
        visual_style_handle,
        shade_plot_handle,
        sun_handle,
    })));
    Ok(())
}
/// 🧩️ Decodes one layout object body from its main, string and handle streams.
fn decode_layout_object(handle: u64, payload: &[u8], payload_size: usize, data_end_bit: usize, main_end_bit: usize, data: &mut DwgBitReader<'_>, handle_reader: &mut DwgBitReader<'_>, layout: DwgObjectLayout, text: &mut DwgText<'_>, object: &mut semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObject) -> Result<Option<&'static str>, String> {
    use semio_s_artifact_stdio_dwg_snapshot_objects::DwgLayout;
    use semio_s_artifact_stdio_dwg_snapshot_objects::DwgLayoutOptions;
    use semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObjectBody;
    use semio_s_artifact_stdio_dwg_snapshot_objects_entities::DwgOrthographicView;
    use semio_s_artifact_stdio_dwg_snapshot_objects::DwgPlotArea;
    use semio_s_artifact_stdio_dwg_snapshot_objects::DwgPlotOptions;
    use semio_s_artifact_stdio_dwg_snapshot_objects::DwgPlotPaperUnit;
    use semio_s_artifact_stdio_dwg_snapshot_objects::DwgPlotRotation;
    use semio_s_artifact_stdio_dwg_snapshot_objects::DwgShadePlot;
    use semio_s_artifact_stdio_dwg_snapshot_objects::DwgShadePlotResolution;
    use semio_s_artifact_stdio_dwg_snapshot_objects::DwgStandardScale;
    let newer = layout >= DwgObjectLayout::R2004;
    let page_setup_name = text.read(data)?;
    let printer_configuration = text.read(data)?;
    let flags = data.read_bs()?;
    if flags & !0x2eb0 != 0 {
        return Err(format!("LAYOUT {handle:#x} plot options {flags:#x} are unsupported"));
    }
    let margins = (0..4).map(|_| data.read_bd()).collect::<Result<Vec<_>, _>>()?;
    let paper_size = (0..2).map(|_| data.read_bd()).collect::<Result<Vec<_>, _>>()?;
    let canonical_media_name = text.read(data)?;
    let plot_origin = (0..2).map(|_| data.read_bd()).collect::<Result<Vec<_>, _>>()?;
    let paper_unit = match data.read_bs()? {
        0 => DwgPlotPaperUnit::Inches,
        value => return Err(format!("LAYOUT {handle:#x} paper unit {value} is unsupported")),
    };
    let rotation = match data.read_bs()? {
        1 => DwgPlotRotation::QuarterTurn,
        value => return Err(format!("LAYOUT {handle:#x} rotation {value} is unsupported")),
    };
    let plot_area = match data.read_bs()? {
        0 => DwgPlotArea::Display,
        5 => DwgPlotArea::Layout,
        value => return Err(format!("LAYOUT {handle:#x} plot area {value} is unsupported")),
    };
    let plot_window_lower_left = (0..2).map(|_| data.read_bd()).collect::<Result<Vec<_>, _>>()?;
    let plot_window_upper_right = (0..2).map(|_| data.read_bd()).collect::<Result<Vec<_>, _>>()?;
    let plot_view_name = if newer { String::new() } else { text.read(data)? };
    let plot_view_handle = if newer { read_object_handle(handle_reader, handle)? } else { None };
    let paper_units = data.read_bd()?;
    let drawing_units = data.read_bd()?;
    let stylesheet = text.read(data)?;
    let standard_scale = match data.read_bs()? {
        0 => DwgStandardScale::Custom,
        16 => DwgStandardScale::OneToOne,
        value => return Err(format!("LAYOUT {handle:#x} standard scale {value} is unsupported")),
    };
    let standard_scale_factor = data.read_bd()?;
    let paper_image_origin = (0..2).map(|_| data.read_bd()).collect::<Result<Vec<_>, _>>()?;
    let shade_plot = match if newer { data.read_bs()? } else { 0 } {
        0 => DwgShadePlot::AsDisplayed,
        value => return Err(format!("LAYOUT {handle:#x} shade plot {value} is unsupported")),
    };
    let shade_plot_resolution = match if newer { data.read_bs()? } else { 2 } {
        2 => DwgShadePlotResolution::Normal,
        value => return Err(format!("LAYOUT {handle:#x} shade resolution {value} is unsupported")),
    };
    let shade_plot_dpi = if newer { data.read_bs()? } else { 300 };
    let visual_style_handle = if layout >= DwgObjectLayout::R2007 { read_object_handle(handle_reader, handle)? } else { None };
    let name = text.read(data)?;
    let tab_order = data.read_bs()?;
    let layout_flags = data.read_bs()?;
    if layout_flags & !1 != 0 {
        return Err(format!("LAYOUT {handle:#x} options {layout_flags:#x} are unsupported"));
    }
    let insertion_base = data.read_3bd()?.to_vec();
    let limits_minimum = data.read_2rd()?.to_vec();
    let limits_maximum = data.read_2rd()?.to_vec();
    let ucs_origin = data.read_3bd()?.to_vec();
    let ucs_x_axis = data.read_3bd()?.to_vec();
    let ucs_y_axis = data.read_3bd()?.to_vec();
    let ucs_elevation = data.read_bd()?;
    let orthographic_view = match data.read_bs()? {
        0 => DwgOrthographicView::None,
        1 => DwgOrthographicView::Top,
        2 => DwgOrthographicView::Bottom,
        3 => DwgOrthographicView::Front,
        4 => DwgOrthographicView::Back,
        5 => DwgOrthographicView::Left,
        6 => DwgOrthographicView::Right,
        value => return Err(format!("LAYOUT {handle:#x} orthographic view {value} is unsupported")),
    };
    let extents_minimum = data.read_3bd()?.to_vec();
    let extents_maximum = data.read_3bd()?.to_vec();
    let viewport_count = if newer { data.read_bl()? as usize } else { 0 };
    if viewport_count > 10_000 {
        return Err(format!("LAYOUT {handle:#x} viewport count is invalid"));
    }
    let block_header_handle = read_object_handle(handle_reader, handle)?.ok_or_else(|| format!("LAYOUT {handle:#x} block header is null"))?;
    let active_viewport_handle = read_object_handle(handle_reader, handle)?;
    let base_ucs_handle = read_object_handle(handle_reader, handle)?;
    let named_ucs_handle = read_object_handle(handle_reader, handle)?;
    let viewport_handles = (0..viewport_count).map(|_| read_object_handle(handle_reader, handle)?.ok_or_else(|| format!("LAYOUT {handle:#x} viewport is null"))).collect::<Result<Vec<_>, String>>()?;
    if data.bit_position() != main_end_bit || !text_consumed(text, payload, data_end_bit)? {
        return Err(format!("LAYOUT {handle:#x} stream boundary is invalid"));
    }
    validate_entity_terminal_fill(handle_reader, payload_size * 8, handle, "LAYOUT")?;
    object.body = Some(DwgLogicalObjectBody::Layout(DwgLayout {
        page_setup_name,
        printer_configuration,
        canonical_media_name,
        stylesheet,
        name,
        plot_options: DwgPlotOptions {
            use_standard_scale: flags & 16 != 0,
            plot_viewport_borders: flags & 32 != 0,
            plot_with_lineweights: flags & 128 != 0,
            draw_viewports_first: flags & 512 != 0,
            model_type: flags & 1024 != 0,
            update_paper: flags & 2048 != 0,
            initializing: flags & 8192 != 0,
        },
        margins,
        paper_size,
        plot_origin,
        paper_unit,
        rotation,
        plot_area,
        plot_window_lower_left,
        plot_window_upper_right,
        paper_units,
        drawing_units,
        standard_scale,
        standard_scale_factor,
        paper_image_origin,
        shade_plot,
        shade_plot_resolution,
        shade_plot_dpi,
        tab_order,
        options: DwgLayoutOptions { paper_space_linetype_scaling: layout_flags & 1 != 0 },
        insertion_base,
        limits_minimum,
        limits_maximum,
        ucs_origin,
        ucs_x_axis,
        ucs_y_axis,
        ucs_elevation,
        orthographic_view,
        extents_minimum,
        extents_maximum,
        plot_view_handle,
        visual_style_handle,
        block_header_handle,
        active_viewport_handle,
        base_ucs_handle,
        named_ucs_handle,
        viewport_handles,
    }));

    Ok((!plot_view_name.is_empty()).then_some("plot view name"))
}
/// 🧩️ Decodes one sort entities table object body from its main, string and handle streams.
fn decode_sort_entities_table_object(handle: u64, payload_size: usize, data_end_bit: usize, main_end_bit: usize, data: &mut DwgBitReader<'_>, handle_reader: &mut DwgBitReader<'_>, object: &mut semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObject) -> Result<(), String> {
    use semio_s_artifact_stdio_dwg_snapshot_objects::DwgDrawOrderEntry;
    use semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObjectBody;
    use semio_s_artifact_stdio_dwg_snapshot_objects::DwgSortEntitiesTable;
    let count = data.read_bl()? as usize;
    if count > 50_000 {
        return Err(format!("SORTENTSTABLE {handle:#x} entry count {count} is invalid"));
    }
    let sort_handles = (0..count)
        .map(|_| {
            let (code, value) = data.read_handle()?;
            if code != 0 {
                return Err(format!("SORTENTSTABLE {handle:#x} sort key uses handle code {code}"));
            }
            Ok(value)
        })
        .collect::<Result<Vec<_>, String>>()?;
    if data.bit_position() != main_end_bit || data_end_bit.saturating_sub(main_end_bit) > 1 {
        return Err(format!("SORTENTSTABLE {handle:#x} main/string stream is not exactly consumed"));
    }
    let block_header_handle = read_object_handle(handle_reader, handle)?.ok_or_else(|| format!("SORTENTSTABLE {handle:#x} block header is null"))?;
    let entity_handles = (0..count).map(|_| read_object_handle(handle_reader, handle)?.ok_or_else(|| format!("SORTENTSTABLE {handle:#x} entity reference is null"))).collect::<Result<Vec<_>, String>>()?;
    let entries = entity_handles.into_iter().zip(sort_handles).map(|(entity_handle, sort_handle)| DwgDrawOrderEntry { entity_handle, sort_handle }).collect::<Vec<_>>();
    let unique_entities = entries.iter().map(|entry| entry.entity_handle).collect::<std::collections::BTreeSet<_>>();
    let unique_sorts = entries.iter().map(|entry| entry.sort_handle).collect::<std::collections::BTreeSet<_>>();
    if unique_entities.len() != entries.len() || unique_sorts.len() != entries.len() {
        return Err(format!("SORTENTSTABLE {handle:#x} contains duplicate entity or sort keys"));
    }
    validate_entity_terminal_fill(handle_reader, payload_size * 8, handle, "SORTENTSTABLE")?;
    object.body = Some(DwgLogicalObjectBody::SortEntitiesTable(DwgSortEntitiesTable { block_header_handle, entries }));

    Ok(())
}
/// 🧩️ Decodes one scale object body from its main, string and handle streams.
fn decode_scale_object(handle: u64, payload: &[u8], payload_size: usize, data_end_bit: usize, main_end_bit: usize, data: &mut DwgBitReader<'_>, handle_reader: &mut DwgBitReader<'_>, text: &mut DwgText<'_>, object: &mut semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObject) -> Result<(), String> {
    use semio_s_artifact_stdio_dwg_snapshot_objects::DwgAnnotationScale;
    use semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObjectBody;
    if data.read_bs()? != 0 {
        return Err(format!("SCALE {handle:#x} native format flag is unsupported"));
    }
    let name = text.read(data)?;
    let paper_units = data.read_bd()?;
    let drawing_units = data.read_bd()?;
    let is_unit_scale = data.read_b()?;
    if data.bit_position() != main_end_bit {
        return Err(format!("SCALE {handle:#x} main stream is not exactly consumed"));
    }
    if !text_consumed(text, payload, data_end_bit)?
        || name.is_empty()
        || !paper_units.is_finite()
        || paper_units <= 0.0
        || !drawing_units.is_finite()
        || drawing_units <= 0.0
        || is_unit_scale && (name != "1:1" || paper_units != 1.0 || drawing_units != 1.0)
    {
        return Err(format!("SCALE {handle:#x} logical value or string boundary is invalid"));
    }
    validate_entity_terminal_fill(handle_reader, payload_size * 8, handle, "SCALE")?;
    object.body = Some(DwgLogicalObjectBody::AnnotationScale(DwgAnnotationScale { name, paper_units, drawing_units, is_unit_scale }));

    Ok(())
}
/// 🧩️ Decodes one placeholder object body from its main, string and handle streams.
fn decode_placeholder_object(handle: u64, payload_size: usize, data_end_bit: usize, main_end_bit: usize, data: &mut DwgBitReader<'_>, handle_reader: &mut DwgBitReader<'_>, object: &mut semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObject) -> Result<(), String> {
    use semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObjectBody;
    use semio_s_artifact_stdio_dwg_snapshot_objects::DwgPlaceholder;
    if data.bit_position() != main_end_bit
        || data_end_bit.saturating_sub(main_end_bit) > 1 {
        return Err(format!("ACDBPLACEHOLDER {handle:#x} logical stream or common state is invalid"));
    }
    validate_entity_terminal_fill(handle_reader, payload_size * 8, handle, "ACDBPLACEHOLDER")?;
    object.body = Some(DwgLogicalObjectBody::Placeholder(DwgPlaceholder {}));

    Ok(())
}
/// 🧩️ Decodes one dictionary variable object body from its main, string and handle streams.
fn decode_dictionary_variable_object(handle: u64, payload: &[u8], payload_size: usize, data_end_bit: usize, main_end_bit: usize, data: &mut DwgBitReader<'_>, handle_reader: &mut DwgBitReader<'_>, text: &mut DwgText<'_>, object: &mut semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObject) -> Result<(), String> {
    use semio_s_artifact_stdio_dwg_snapshot_objects_xrecord::DwgDictionaryVariable;
    use semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObjectBody;
    let revision = data.read_rc()?;
    let value = text.read(data)?;
    if revision != 0 || data.bit_position() != main_end_bit {
        return Err(format!("DICTIONARYVAR {handle:#x} schema revision or main boundary is invalid"));
    }
    if !text_consumed(text, payload, data_end_bit)? {
        return Err(format!("DICTIONARYVAR {handle:#x} string stream is not exactly consumed"));
    }
    validate_entity_terminal_fill(handle_reader, payload_size * 8, handle, "DICTIONARYVAR")?;
    object.body = Some(DwgLogicalObjectBody::DictionaryVariable(DwgDictionaryVariable { value }));

    Ok(())
}
/// 🧩️ Decodes one dictionary with default object body from its main, string and handle streams.
fn decode_dictionary_with_default_object(handle: u64, data: &mut DwgBitReader<'_>, handle_reader: &mut DwgBitReader<'_>, text: &mut DwgText<'_>, object: &mut semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObject) -> Result<(), String> {
    let item_count = data.read_bl().map_err(|error| format!("dictionary {handle:#x} item count: {error}"))? as usize;
    let cloning_flag = data.read_bs().map_err(|error| format!("dictionary {handle:#x} cloning flag: {error}"))?;
    let hard_owner = data.read_rc().map_err(|error| format!("dictionary {handle:#x} hard-owner flag: {error}"))? != 0;
    if item_count > data.bytes.len().saturating_mul(8) {
        return Err(format!("dictionary {handle:#x} item count {item_count} exceeds its record"));
    }
    let names = (0..item_count).map(|_| text.read(data).map_err(|error| format!("dictionary {handle:#x} entry name: {error}"))).collect::<Result<Vec<_>, String>>()?;
    let mut entries = Vec::with_capacity(item_count.min(4096));
    for name in names {
        let reference = read_object_handle(handle_reader, handle).map_err(|error| format!("dictionary {handle:#x} entry {name} handle: {error}"))?.ok_or_else(|| format!("dictionary {handle:#x} entry {name} has a null handle"))?;
        entries.push(semio_s_artifact_stdio_dwg_snapshot_objects_xrecord::DwgNamedReference { name, handle: reference });
    }
    let default_entry_handle = if object.class_name == "ACDBDICTIONARYWDFLT" { read_object_handle(handle_reader, handle).map_err(|error| format!("dictionary {handle:#x} default entry handle: {error}"))? } else { None };
    object.body = Some(semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObjectBody::Dictionary(semio_s_artifact_stdio_dwg_snapshot_objects_xrecord::DwgDictionaryBody { entries, cloning_flag, hard_owner, default_entry_handle }));

    Ok(())
}
/// 🧩️ Decodes one xrecord object body from its main, string and handle streams.
fn decode_xrecord_object(handle: u64, payload_size: usize, main_end_bit: usize, code_page: Option<u16>, data: &mut DwgBitReader<'_>, handle_reader: &mut DwgBitReader<'_>, object: &mut semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObject, xrecord_terminal_fills: &mut Vec<(u8, u8)>) -> Result<(), String> {
    let data_byte_count = data.read_bl().map_err(|error| format!("XRECORD {handle:#x} value byte count: {error}"))? as usize;
    let values = decode_xrecord_values(data, data_byte_count, main_end_bit, code_page).map_err(|error| format!("XRECORD {handle:#x}: {error}"))?;
    let cloning_flag = data.read_bs().map_err(|error| format!("XRECORD {handle:#x} cloning flag: {error}"))?;
    if data.bit_position() != main_end_bit {
        return Err(format!("XRECORD {handle:#x} class-main stream is not exactly consumed: {} != {main_end_bit}", data.bit_position()));
    }
    let handle_end_bit = payload_size.saturating_mul(8);
    let mut object_id_handles = Vec::new();
    while handle_end_bit.saturating_sub(handle_reader.bit_position()) >= 8 {
        let checkpoint = handle_reader.clone();
        match read_object_handle(handle_reader, handle) {
            Ok(reference) => object_id_handles.push(reference.unwrap_or_default()),
            Err(_) => {
                *handle_reader = checkpoint;
                break;
            }
        }
    }
    let terminal_padding = handle_end_bit.saturating_sub(handle_reader.bit_position());
    if terminal_padding > 7 {
        return Err(format!("XRECORD {handle:#x} has {terminal_padding} trailing handle-stream bits"));
    }
    let mut padding_value = 0u8;
    for _ in 0..terminal_padding {
        padding_value = (padding_value << 1) | u8::from(handle_reader.read_b().map_err(|error| format!("XRECORD {handle:#x} terminal fill: {error}"))?);
    }
    xrecord_terminal_fills.push((terminal_padding as u8, padding_value));
    object.body = Some(semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObjectBody::XRecord(semio_s_artifact_stdio_dwg_snapshot_objects_xrecord::DwgXRecordBody { values, object_id_handles, cloning_flag }));

    Ok(())
}
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn decode_r2004_object_identities(bytes: &[u8], classes: &[semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgClass]) -> Result<Vec<semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObject>, String> {
    decode_r2004_object_records(bytes, classes).map(|((objects, _), _)| objects)
}
/// 🔔️ Every object record of the file plus one notice for each record too damaged to keep.
pub fn decode_r2004_objects_reporting(bytes: &[u8], classes: &[semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgClass]) -> Result<(Vec<semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObject>, Vec<DwgNotice>), String> {
    decode_r2004_object_records(bytes, classes).map(|((objects, _), lost)| (objects, lost))
}
//#endregion DwgRead
//#endregion 🔖️DwgStructuralCodec
/// ✅️ Whether a record's string stream was read to its end; inline strings have no stream to close.
pub(crate) fn text_consumed(text: &DwgText<'_>, payload: &[u8], data_end_bit: usize) -> Result<bool, String> {
    match text {
        DwgText::Stream(strings) => Ok(strings.bit_position() == r2010_string_content_end_bit(payload, data_end_bit)?),
        DwgText::Inline(_) => Ok(true),
    }
}
/// 🔗️ AC1015 names only the first and last record a polyline, insert or block owns, so each takes the
/// records that name it as their owner, the two spaces also those that carry no owner but their mode,
/// all in handle order. Owned handles of records that were not loaded are dropped.
fn link_owned_records(layout: DwgObjectLayout, objects: &mut [semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObject]) {
    use semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObjectBody;
    use semio_s_artifact_stdio_dwg_snapshot_objects_entities::{DwgEntityBody, DwgEntityMode};
    use semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgTableRecordBody;
    let loaded: std::collections::BTreeSet<u64> = objects.iter().map(|object| object.handle).collect();
    let mut owned = std::collections::BTreeMap::<u64, (Vec<u64>, Option<u64>)>::new();
    let (mut model, mut paper) = (Vec::new(), Vec::new());
    for object in objects.iter() {
        let Some(DwgLogicalObjectBody::Entity(body)) = object.body.as_ref() else { continue };
        let top_level = !matches!(object.type_code, 2 | 4 | 5 | 6 | 10..=14);
        match (object.type_code, object.owner_handle) {
            (6, Some(owner)) => owned.entry(owner).or_default().1 = Some(object.handle),
            (2 | 10..=14, Some(owner)) => owned.entry(owner).or_default().0.push(object.handle),
            (_, Some(owner)) if top_level => owned.entry(owner).or_default().0.push(object.handle),
            (_, None) if top_level && body.common().mode == DwgEntityMode::ModelSpace => model.push(object.handle),
            (_, None) if top_level && body.common().mode == DwgEntityMode::PaperSpace => paper.push(object.handle),
            _ => {}
        }
    }
    for list in owned.values_mut() {
        list.0.sort_unstable();
    }
    model.sort_unstable();
    paper.sort_unstable();
    for object in objects {
        let linked = layout == DwgObjectLayout::R2000;
        match object.body.as_mut() {
            Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::BlockHeader(header))) => {
                if linked {
                    header.owned_entity_handles = if header.common.name.eq_ignore_ascii_case("*model_space") {
                        std::mem::take(&mut model)
                    } else if header.common.name.eq_ignore_ascii_case("*paper_space") {
                        std::mem::take(&mut paper)
                    } else {
                        owned.remove(&object.handle).map(|list| list.0).unwrap_or_default()
                    };
                } else {
                    header.owned_entity_handles.retain(|handle| loaded.contains(handle));
                }
            }
            Some(DwgLogicalObjectBody::Entity(body)) if linked => {
                let Some((children, end)) = owned.remove(&object.handle) else { continue };
                match body {
                    DwgEntityBody::Polyline2d(value) => (value.vertex_handles, value.sequence_end_handle) = (children, end.unwrap_or_default()),
                    DwgEntityBody::Polyline3d(value) => (value.vertex_handles, value.sequence_end_handle) = (children, end.unwrap_or_default()),
                    DwgEntityBody::PolyfaceMesh(value) => (value.vertex_handles, value.sequence_end_handle) = (children, end.unwrap_or_default()),
                    DwgEntityBody::Insert(value) => (value.attribute_handles, value.sequence_end_handle) = (children, end),
                    DwgEntityBody::MInsert(value) => (value.insert.attribute_handles, value.insert.sequence_end_handle) = (children, end),
                    _ => {}
                }
            }
            _ => {}
        }
    }
}
