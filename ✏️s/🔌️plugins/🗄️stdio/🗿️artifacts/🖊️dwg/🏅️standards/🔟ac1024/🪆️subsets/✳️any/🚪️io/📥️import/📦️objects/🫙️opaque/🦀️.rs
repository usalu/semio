//! 🫙️ Preservation of the objects this codec does not decode: their class-specific stream bits are
//! kept verbatim so that saving writes them back with every handle reference intact.

use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::io::binary::snapshot::DwgBitReader;
use semio_s_artifact_stdio_dwg_snapshot_objects::{DwgLogicalObject, DwgLogicalObjectBody};
use semio_s_artifact_stdio_dwg_snapshot_objects_entities::{DwgEntityBody, DwgOpaqueEntity, DwgOpaqueReason, DwgOpaqueRecord};
use semio_s_artifact_stdio_dwg_read_records::standards::v_ac1024::subsets::any::io::import::records::entities::{decode_entity_common_fields, decode_r2010_entity_common_handles, DwgObjectLayout};
use semio_s_artifact_stdio_dwg_read_records::standards::v_ac1024::subsets::any::io::import::records::fields::{decode_r2010_eed, r2010_string_content_end_bit, r2010_string_stream, read_object_handle};

/// 📦️ One authenticated object record as the dispatcher sees it.
pub struct OpaqueSource<'a> {
    pub layout: DwgObjectLayout,
    pub handle: u64,
    pub payload: &'a [u8],
    pub data_end_bit: usize,
}

/// ✂️ Copies the bits `start..end` of `bytes` into an owned, zero-padded buffer.
fn bits(bytes: &[u8], start: usize, end: usize) -> Result<(Vec<u8>, u64), String> {
    if end < start || end > bytes.len().saturating_mul(8) {
        return Err("opaque bit range is out of bounds".into());
    }
    let mut output = vec![0u8; (end - start).div_ceil(8)];
    for (target, source) in (start..end).enumerate() {
        output[target / 8] |= ((bytes[source / 8] >> (7 - source % 8)) & 1) << (7 - target % 8);
    }
    Ok((output, (end - start) as u64))
}

/// 🧵️ The content bits of the trailing string stream and the bit where the main stream ends.
fn strings(source: &OpaqueSource<'_>) -> Result<(Vec<u8>, u64, usize), String> {
    let (_, start) = r2010_string_stream(source.payload, source.data_end_bit)?;
    let content_end = r2010_string_content_end_bit(source.payload, source.data_end_bit)?;
    let (content, count) = bits(source.payload, start, content_end)?;
    Ok((content, count, start))
}

fn record(source: &OpaqueSource<'_>, reason: DwgOpaqueReason, detail: &str, data_start: usize, handle_start: usize) -> Result<DwgOpaqueRecord, String> {
    let (strings, string_bits, main_end) = strings(source)?;
    let (data, data_bits) = bits(source.payload, data_start, main_end)?;
    let (handles, handle_bits) = bits(source.payload, handle_start, source.payload.len() * 8)?;
    Ok(DwgOpaqueRecord { reason, detail: detail.into(), verbatim: false, data, data_bits, strings, string_bits, handles, handle_bits })
}

fn split_entity(source: &OpaqueSource<'_>, reason: DwgOpaqueReason, detail: &str, object: &mut DwgLogicalObject) -> Result<(), String> {
    let mut data = DwgBitReader::new(source.payload);
    data.read_bot()?;
    data.read_handle()?;
    let extended_data = decode_r2010_eed(&mut data, source.handle)?;
    let mut graphic = Vec::new();
    if data.read_b()? {
        let length = usize::try_from(data.read_bll()?).map_err(|_| "entity graphic length overflow")?;
        if length > source.payload.len() {
            return Err("entity graphic exceeds its record".into());
        }
        for _ in 0..length {
            graphic.push(data.read_rc()?);
        }
    }
    let mut decoded = decode_entity_common_fields(&mut data, source.layout)?;
    let data_start = data.bit_position();
    let mut handles = DwgBitReader::at_bit(source.payload, source.data_end_bit)?;
    let (owner, reactors, extension_dictionary) = decode_r2010_entity_common_handles(&mut decoded, &mut handles, source.handle)?;
    let record = record(source, reason, detail, data_start, handles.bit_position())?;
    object.extended_data = extended_data;
    object.owner_handle = owner;
    object.reactor_handles = reactors;
    object.extension_dictionary_handle = extension_dictionary;
    object.body = Some(DwgLogicalObjectBody::Entity(DwgEntityBody::Opaque(DwgOpaqueEntity { common: decoded.logical, graphic, record })));
    Ok(())
}

fn split_object(source: &OpaqueSource<'_>, reason: DwgOpaqueReason, detail: &str, object: &mut DwgLogicalObject) -> Result<(), String> {
    let mut data = DwgBitReader::new(source.payload);
    data.read_bot()?;
    data.read_handle()?;
    let extended_data = decode_r2010_eed(&mut data, source.handle)?;
    let reactor_count = data.read_bl()? as usize;
    if reactor_count > source.payload.len() {
        return Err("reactor count exceeds its record".into());
    }
    let extension_dictionary_missing = data.read_b()?;
    let data_start = data.bit_position();
    let mut handles = DwgBitReader::at_bit(source.payload, source.data_end_bit)?;
    let owner = read_object_handle(&mut handles, source.handle)?;
    let mut reactors = Vec::new();
    for _ in 0..reactor_count {
        reactors.push(read_object_handle(&mut handles, source.handle)?.unwrap_or_default());
    }
    let extension_dictionary = if extension_dictionary_missing { None } else { read_object_handle(&mut handles, source.handle)? };
    let record = record(source, reason, detail, data_start, handles.bit_position())?;
    object.extended_data = extended_data;
    object.owner_handle = owner;
    object.reactor_handles = reactors;
    object.extension_dictionary_handle = extension_dictionary;
    object.body = Some(DwgLogicalObjectBody::Opaque(record));
    Ok(())
}

/// 🫙️ Keeps the AC1024 record `source` in `object`: with its common data decoded where that succeeds,
/// otherwise the whole record bit for bit.
pub fn preserve_object(source: &OpaqueSource<'_>, entity: bool, reason: DwgOpaqueReason, detail: &str, object: &mut DwgLogicalObject) -> Result<(), String> {
    let split = if entity {
        split_entity(source, reason, detail, object)
    } else {
        split_object(source, reason, detail, object)
    };
    if split.is_ok() {
        return Ok(());
    }
    let (data, data_bits) = bits(source.payload, 0, source.data_end_bit)?;
    let (handles, handle_bits) = bits(source.payload, source.data_end_bit, source.payload.len() * 8)?;
    object.body = Some(DwgLogicalObjectBody::Opaque(DwgOpaqueRecord { reason, detail: detail.into(), verbatim: true, data, data_bits, strings: Vec::new(), string_bits: 0, handles, handle_bits }));
    Ok(())
}
