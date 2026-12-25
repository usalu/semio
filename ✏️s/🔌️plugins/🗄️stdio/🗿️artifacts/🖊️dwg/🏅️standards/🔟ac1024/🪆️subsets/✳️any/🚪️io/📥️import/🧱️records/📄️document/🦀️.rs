//! 📄️ File-level sections: header variables, classes, summary, application, dependencies, template, auxiliary header, revision history and preview.

use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::io::binary::snapshot::DWG_HEADER_BEGIN;
use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::io::binary::snapshot::DWG_HEADER_END;
use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::io::binary::snapshot::DWG_PREVIEW_BEGIN;
use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::io::binary::snapshot::DWG_PREVIEW_END;
use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::io::binary::snapshot::DWG_SENTINEL_CLASSES_BEGIN;
use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::io::binary::snapshot::DwgBitReader;
use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::io::binary::snapshot::{dwg_code_page_text, DwgText};
use crate::standards::v_ac1024::subsets::any::io::import::records::entities::DwgObjectLayout;
use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::io::binary::snapshot::dwg_crc16;
use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::schema::snapshot::DwgSnapshot;
use crate::standards::v_ac1024::subsets::any::io::import::records::container::{decode_named_sections, locate_r2000_record, r2004_section_data};
use crate::standards::v_ac1024::subsets::any::io::import::records::fields::{r2010_string_stream};

//#region 🔖️DwgStructuralCodec
//#region DwgRead
struct DwgSectionCursor<'a> {
    bytes: &'a [u8],
    position: usize,
    code_page: Option<u16>,
}
impl<'a> DwgSectionCursor<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, position: 0, code_page: None }
    }

    fn take(&mut self, length: usize) -> Result<&'a [u8], String> {
        let end = self.position.checked_add(length).ok_or("DWG section cursor overflow")?;
        let bytes = self.bytes.get(self.position..end).ok_or_else(|| format!("DWG section value at {} needs {length} bytes, only {} remain", self.position, self.bytes.len().saturating_sub(self.position)))?;
        self.position = end;
        Ok(bytes)
    }

    fn u16(&mut self) -> Result<u16, String> {
        Ok(u16::from_le_bytes(self.take(2)?.try_into().unwrap()))
    }

    fn u8(&mut self) -> Result<u8, String> {
        Ok(self.take(1)?[0])
    }

    fn i32(&mut self) -> Result<i32, String> {
        Ok(i32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }

    fn u32(&mut self) -> Result<u32, String> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }

    fn u64(&mut self) -> Result<u64, String> {
        Ok(u64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }

    /// 🔤️ A cursor over a section of a file whose strings are code-page bytes when `code_page` is set.
    fn text_coded(bytes: &'a [u8], code_page: Option<u16>) -> Self {
        Self { bytes, position: 0, code_page }
    }

    fn utf16_z(&mut self) -> Result<String, String> {
        if let Some(code_page) = self.code_page {
            let count = usize::from(self.u16()?);
            return Ok(dwg_code_page_text(code_page, self.take(count)?));
        }
        let count = usize::from(self.u16()?);
        let units = self.take(count.checked_mul(2).ok_or("DWG UTF-16 length overflow")?)?.as_chunks::<2>().0.iter().map(|unit| u16::from_le_bytes([unit[0], unit[1]])).take_while(|unit| *unit != 0).collect::<Vec<_>>();
        String::from_utf16(&units).map_err(|error| format!("invalid DWG UTF-16 string: {error}"))
    }

    fn utf16_bytes(&mut self) -> Result<String, String> {
        let byte_count = self.u32()? as usize;
        if let Some(code_page) = self.code_page {
            return Ok(dwg_code_page_text(code_page, self.take(byte_count)?));
        }
        if !byte_count.is_multiple_of(2) {
            return Err("DWG UTF-16 byte string has an odd length".into());
        }
        let units = self.take(byte_count)?.as_chunks::<2>().0.iter().map(|unit| u16::from_le_bytes([unit[0], unit[1]])).collect::<Vec<_>>();
        String::from_utf16(&units).map_err(|error| format!("invalid DWG UTF-16 byte string: {error}"))
    }

    fn bytes_z(&mut self) -> Result<String, String> {
        let count = usize::from(self.u16()?);
        let bytes = self.take(count)?;
        Ok(String::from_utf8_lossy(bytes.strip_suffix(&[0]).unwrap_or(bytes)).into_owned())
    }

    fn has_more(&self) -> bool {
        self.position < self.bytes.len()
    }

    fn finish(self, section: &str) -> Result<(), String> {
        if self.position == self.bytes.len() {
            Ok(())
        } else {
            Err(format!("{section} has {} trailing bytes", self.bytes.len() - self.position))
        }
    }
}
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn checksum_text(bytes: &[u8]) -> String {
    bytes.iter().enumerate().map(|(index, byte)| format!("{}{:02x}", if [4, 6, 8, 10].contains(&index) { "-" } else { "" }, byte)).collect::<Vec<_>>().join("")
}
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn decode_summary_info(bytes: &[u8], code_page: Option<u16>) -> Result<semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgSummaryInfo, String> {
    use semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgCustomProperty;
    use semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgJulianDate;
    use semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgSummaryInfo;
    let mut cursor = DwgSectionCursor::text_coded(bytes, code_page);
    let title = cursor.utf16_z()?;
    let subject = cursor.utf16_z()?;
    let author = cursor.utf16_z()?;
    let keywords = cursor.utf16_z()?;
    let comments = cursor.utf16_z()?;
    let last_saved_by = cursor.utf16_z()?;
    let revision_number = cursor.utf16_z()?;
    let hyperlink_base = cursor.utf16_z()?;
    let total_editing_time = cursor.u64()?;
    let created_at = DwgJulianDate { days: cursor.u32()?, milliseconds: cursor.u32()? };
    let modified_at = DwgJulianDate { days: cursor.u32()?, milliseconds: cursor.u32()? };
    let property_count = usize::from(cursor.u16()?);
    let mut custom_properties = Vec::with_capacity(property_count.min(4096));
    for _ in 0..property_count {
        custom_properties.push(DwgCustomProperty { key: cursor.utf16_z()?, value: cursor.utf16_z()? });
    }
    let _reserved_one = cursor.u32()?;
    let _reserved_two = cursor.u32()?;
    Ok(DwgSummaryInfo { title, subject, author, keywords, comments, last_saved_by, revision_number, hyperlink_base, total_editing_time, created_at, modified_at, custom_properties })
}
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn decode_application_info(bytes: &[u8]) -> Result<semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgApplicationInfo, String> {
    let mut cursor = DwgSectionCursor::new(bytes);
    let _format = cursor.u32()?;
    let name = cursor.utf16_z()?;
    let _field_count = cursor.u32()?;
    let version_checksum = checksum_text(cursor.take(16)?);
    let version = cursor.utf16_z()?;
    let comment_checksum = checksum_text(cursor.take(16)?);
    let comment = cursor.utf16_z()?;
    let product_checksum = checksum_text(cursor.take(16)?);
    let product = cursor.utf16_z()?;
    let application_version = if cursor.has_more() { cursor.bytes_z()? } else { String::new() };
    Ok(semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgApplicationInfo { name, version_checksum, version, comment_checksum, comment, product_checksum, product, application_version })
}
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn decode_dependencies(bytes: &[u8], code_page: Option<u16>) -> Result<Vec<semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgDependency>, String> {
    let mut cursor = DwgSectionCursor::text_coded(bytes, code_page);
    let feature_count = cursor.u32()? as usize;
    let mut features = Vec::with_capacity(feature_count.min(4096));
    for _ in 0..feature_count {
        features.push(cursor.utf16_bytes()?);
    }
    let file_count = cursor.u32()? as usize;
    let mut dependencies = Vec::with_capacity(file_count.min(4096));
    for _ in 0..file_count {
        let full_path = cursor.utf16_bytes()?;
        let relative_path = cursor.utf16_bytes()?;
        let fingerprint = cursor.utf16_bytes()?;
        let version = cursor.utf16_bytes()?;
        let feature_index = cursor.u32()? as usize;
        let timestamp = cursor.u32()?;
        let file_size = cursor.u32()?;
        let affects_graphics = cursor.u16()? != 0;
        let reference_count = cursor.u32()?;
        let feature = features.get(feature_index).cloned().ok_or("DWG dependency feature index is out of bounds")?;
        dependencies.push(semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgDependency { feature, full_path, relative_path, fingerprint, version, timestamp, file_size, affects_graphics, reference_count });
    }
    Ok(dependencies)
}
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn decode_template(bytes: &[u8], code_page: Option<u16>) -> Result<semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgTemplate, String> {
    let mut cursor = DwgSectionCursor::text_coded(bytes, code_page);
    let description = cursor.utf16_z()?;
    let measurement = match cursor.u16()? {
        0 => semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgMeasurement::English,
        1 => semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgMeasurement::Metric,
        value => return Err(format!("unsupported DWG measurement value {value}")),
    };
    Ok(semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgTemplate { description, measurement })
}
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn decode_auxiliary_header(bytes: &[u8]) -> Result<semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgAuxiliaryHeader, String> {
    use semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgAuxiliaryHeader;
    use semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgCompatibilityProfile;
    use semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgJulianDate;
    use semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgVersionStamp;
    let mut cursor = DwgSectionCursor::new(bytes);
    if [cursor.u8()?, cursor.u8()?, cursor.u8()?] != [255, 119, 1] {
        return Err("unsupported auxiliary-header intro".into());
    }
    let version = cursor.u16()?;
    let maintenance = cursor.u16()?;
    if version != 29 || maintenance != 2 {
        return Err(format!("unsupported auxiliary-header target {version}.{maintenance}"));
    }
    let total_saves = cursor.u32()?;
    if cursor.i32()? != -1 {
        return Err("auxiliary-header minus-one marker changed".into());
    }
    let save_partition_one = cursor.u16()?;
    let save_partition_two = cursor.u16()?;
    let save_generation = cursor.u32()?;
    let legacy_stamp_one = DwgVersionStamp { version: cursor.u16()?, maintenance: cursor.u16()? };
    let legacy_stamp_two = DwgVersionStamp { version: cursor.u16()?, maintenance: cursor.u16()? };
    let profile_shorts = [cursor.u16()?, cursor.u16()?, cursor.u16()?, cursor.u16()?, cursor.u16()?, cursor.u16()?];
    let profile_longs = [cursor.u32()?, cursor.u32()?, cursor.u32()?, cursor.u32()?, cursor.u32()?];
    if profile_shorts != [4, 1381, 261, 2600, 0, 1] || profile_longs != [0, 0, 0, 16_908_544, 65_538] {
        return Err("unsupported auxiliary-header compatibility profile".into());
    }
    let created_at = DwgJulianDate { days: cursor.u32()?, milliseconds: cursor.u32()? };
    let updated_at = DwgJulianDate { days: cursor.u32()?, milliseconds: cursor.u32()? };
    let handle_seed = cursor.u64()?;
    if cursor.u16()? != 0 {
        return Err("auxiliary-header reserved handle marker changed".into());
    }
    let terminal_save_generation = cursor.u16()?;
    let terminal = [cursor.u32()?, cursor.u32()?, cursor.u32()?, cursor.u32()?, cursor.u32()?, cursor.u32()?, cursor.u32()?, cursor.u32()?];
    if terminal != [0, 0, 0, total_saves, 0, 0, 0, 0] {
        return Err("auxiliary-header terminal profile changed".into());
    }
    cursor.finish("AcDb:AuxHeader")?;
    Ok(DwgAuxiliaryHeader {
        total_saves,
        save_partition_one,
        save_partition_two,
        save_generation,
        legacy_stamp_one,
        legacy_stamp_two,
        compatibility_profile: DwgCompatibilityProfile::Autocad2009,
        created_at,
        updated_at,
        handle_seed,
        terminal_save_generation,
    })
}
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn decode_revision_history(bytes: &[u8]) -> Result<semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgRevisionHistory, String> {
    let mut cursor = DwgSectionCursor::new(bytes);
    let format_major = cursor.u32()?;
    let format_minor = cursor.u32()?;
    let count = cursor.u32()? as usize;
    let mut revisions = Vec::with_capacity(count.min(4096));
    for _ in 0..count {
        revisions.push(cursor.u32()?);
    }
    cursor.finish("AcDb:RevHistory")?;
    Ok(semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgRevisionHistory { format_major, format_minor, revisions })
}
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn decode_indexed_preview(bytes: &[u8]) -> Result<semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgIndexedPreview, String> {
    use semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgIndexedPreview;
    use semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgPreviewOrigin;
    use semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgRgba;
    let mut cursor = DwgSectionCursor::new(bytes);
    if cursor.take(16)? != DWG_PREVIEW_BEGIN {
        return Err("preview start sentinel changed".into());
    }
    if cursor.u32()? as usize != bytes.len().saturating_sub(36) || cursor.u8()? != 2 {
        return Err("preview record envelope changed".into());
    }
    let (code_one, start_one, size_one) = (cursor.u8()?, cursor.u32()?, cursor.u32()?);
    let (code_two, start_two, size_two) = (cursor.u8()?, cursor.u32()?, cursor.u32()?);
    if (code_one, size_one, code_two) != (1, 80, 2) || Some(start_two) != start_one.checked_add(80) || size_two as usize != bytes.len().saturating_sub(16 + 4 + 1 + 18 + 80 + 16) {
        return Err("unsupported preview record table".into());
    }
    if cursor.take(80)?.iter().any(|byte| *byte != 0) {
        return Err("preview header record changed".into());
    }
    let header_size = cursor.u32()?;
    let width = cursor.i32()?;
    let height = cursor.i32()?;
    let planes = cursor.u16()?;
    let depth = cursor.u16()?;
    let compression = cursor.u32()?;
    let image_size = cursor.u32()?;
    let x_resolution = cursor.i32()?;
    let y_resolution = cursor.i32()?;
    let colors = cursor.u32()?;
    let important = cursor.u32()?;
    if header_size != 40 || (width == 0 && height != 0) || width < 0 || height < 0 || planes != 1 || depth != 8 || compression != 0 || x_resolution != 0 || y_resolution != 0 || colors != 256 || important != 0 {
        return Err("unsupported indexed preview bitmap header".into());
    }
    let mut palette = Vec::with_capacity(256);
    for _ in 0..256 {
        let blue = cursor.u8()?;
        let green = cursor.u8()?;
        let red = cursor.u8()?;
        let alpha = cursor.u8()?;
        palette.push(DwgRgba { red, green, blue, alpha });
    }
    let width = width as usize;
    let height = height as usize;
    let stride = (width + 3) & !3;
    if stride.checked_mul(height) != Some(image_size as usize) {
        return Err("preview image size disagrees with dimensions".into());
    }
    let mut pixel_indices = Vec::with_capacity(width.saturating_mul(height).min(1 << 16));
    let mut background_palette_index = None;
    for _ in 0..height {
        pixel_indices.extend_from_slice(cursor.take(width)?);
        let padding = cursor.take(stride - width)?;
        if let Some(index) = padding.first().copied() {
            if padding.iter().any(|value| *value != index) {
                return Err("preview row padding is inconsistent".into());
            }
            if background_palette_index.get_or_insert(index) != &index {
                return Err("preview background palette index changed between rows".into());
            }
        }
    }
    if cursor.take(16)? != DWG_PREVIEW_END {
        return Err("preview end sentinel changed".into());
    }
    cursor.finish("AcDb:Preview")?;
    Ok(DwgIndexedPreview { width: width as u32, height: height as u32, origin: DwgPreviewOrigin::BottomUp, palette, pixel_indices, background_palette_index: background_palette_index.unwrap_or(0) })
}
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn decode_digest128(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}
/// 🧾️ The inverse of [`render_application_properties`]: the property-set format identifier and its
/// `<prop id="…"><string|datetime>…</…></prop>` entries.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn parse_application_properties(rendered: &str) -> Result<(String, Vec<semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgApplicationProperty>), String> {
    use semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgApplicationProperty;
    use semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgApplicationPropertyKind;
    let body = rendered.strip_prefix("<prop_set fmt_id=\"{").and_then(|rest| rest.strip_suffix("</prop_set>")).ok_or("application property set is not a <prop_set>")?;
    let (format_identifier, mut rest) = body.split_once("}\">").ok_or("application property set has no format identifier")?;
    let mut properties = Vec::new();
    while !rest.is_empty() {
        let entry = rest.strip_prefix("<prop id=\"").ok_or("application property is not a <prop>")?;
        let (id, entry) = entry.split_once("\"><").ok_or("application property has no id")?;
        let (tag, entry) = entry.split_once('>').ok_or("application property has no value tag")?;
        let kind = match tag {
            "string" => DwgApplicationPropertyKind::String,
            "datetime" => DwgApplicationPropertyKind::DateTime,
            other => return Err(format!("application property value tag {other:?} is unknown")),
        };
        let (value, entry) = entry.split_once(&format!("</{tag}></prop>")).ok_or("application property is not closed")?;
        properties.push(DwgApplicationProperty { id: id.parse().map_err(|_| format!("application property id {id:?} is not a number"))?, kind, value: value.into() });
        rest = entry;
    }
    Ok((format_identifier.into(), properties))
}
/// 🧾️ The inverse of [`render_product_information`].
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn parse_product_information(rendered: &str) -> Result<semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgProductInformation, String> {
    let mut values = Vec::new();
    let mut rest = rendered.strip_prefix("\"<ProductInformation name =\\\"").and_then(|rest| rest.strip_suffix("\\\"/>\"")).ok_or("product information is not a <ProductInformation>")?;
    for key in ["build_version", "registry_version", "install_id_string", "registry_localeID"] {
        let (value, next) = rest.split_once(&format!("\\\" {key}=\\\"")).ok_or_else(|| format!("product information has no {key}"))?;
        values.push(value.to_string());
        rest = next;
    }
    values.push(rest.to_string());
    let [name, build_version, registry_version, install_id, locale_id]: [String; 5] = values.try_into().map_err(|_| "product information field count")?;
    Ok(semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgProductInformation { name, build_version, registry_version, install_id, locale_id })
}
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn decode_application_history(bytes: &[u8]) -> Result<semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgApplicationHistory, String> {
    use semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgApplicationHistory;
    let mut cursor = DwgSectionCursor::new(bytes);
    let history_identifier_one = decode_digest128(cursor.take(16)?);
    let history_identifier_two = decode_digest128(cursor.take(16)?);
    let class_version = cursor.u32()?;
    if cursor.utf16_z()? != "AppInfoDataList" || cursor.u32()? != 4 {
        return Err("unsupported application-history list".into());
    }
    let application_version_digest = decode_digest128(cursor.take(16)?);
    let application_version = cursor.utf16_z()?;
    let trust_comment_digest = decode_digest128(cursor.take(16)?);
    let trust_comment = cursor.utf16_z()?;
    let property_set_digest = decode_digest128(cursor.take(16)?);
    let rendered_properties = cursor.utf16_z()?;
    let product_digest = decode_digest128(cursor.take(16)?);
    let rendered_product = cursor.utf16_z()?;
    cursor.finish("AcDb:AppInfoHistory")?;
    let (property_format_identifier, properties) = parse_application_properties(&rendered_properties)?;
    let product = parse_product_information(&rendered_product)?;
    Ok(DwgApplicationHistory {
        history_identifier_one,
        history_identifier_two,
        class_version,
        application_version_digest,
        application_version,
        trust_comment_digest,
        trust_comment,
        property_set_digest,
        property_format_identifier,
        properties,
        product_digest,
        product,
    })
}
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn read_header_time(reader: &mut DwgBitReader<'_>) -> Result<semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgJulianDate, String> {
    Ok(semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgJulianDate { days: reader.read_bl()?, milliseconds: reader.read_bl()? })
}
/// 🧵️ The streams of a header section: AC1021 and later keep strings and handles apart from the values,
/// earlier files write everything into one stream in the order of the specification.
struct DwgHeaderStreams<'a> {
    layout: DwgObjectLayout,
    main: DwgBitReader<'a>,
    handles: Option<DwgBitReader<'a>>,
    text: DwgText<'a>,
}
impl DwgHeaderStreams<'_> {
    fn relation(&mut self) -> Result<u64, String> {
        Ok(self.handles.as_mut().unwrap_or(&mut self.main).read_handle()?.1)
    }

    fn optional_relation(&mut self) -> Result<Option<u64>, String> {
        Ok(Some(self.relation()?).filter(|value| *value != 0))
    }

    fn string(&mut self) -> Result<String, String> {
        self.text.read(&mut self.main)
    }

    /// 🎨️ The colour index of a header colour: a bare index in AC1015, a CMC colour later.
    fn color(&mut self) -> Result<u16, String> {
        let index = self.main.read_bs()?;
        if self.layout >= DwgObjectLayout::R2004 {
            self.main.read_bl()?;
            let flags = self.main.read_rc()?;
            for bit in [1, 2] {
                if flags & bit != 0 {
                    self.string()?;
                }
            }
        }
        Ok(index)
    }

    /// 📐️ One space's geometry with its UCS name, orthographic reference and base relations.
    fn space(&mut self) -> Result<(semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::header::DwgHeaderSpaceGeometry, [Option<u64>; 3]), String> {
        use semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::header::DwgHeaderSpaceGeometry;
        let insertion_base = self.main.read_3bd()?.to_vec();
        let extents_minimum = self.main.read_3bd()?.to_vec();
        let extents_maximum = self.main.read_3bd()?.to_vec();
        let limits_minimum = self.main.read_2rd()?.to_vec();
        let limits_maximum = self.main.read_2rd()?.to_vec();
        let elevation = self.main.read_bd()?;
        let ucs_origin = self.main.read_3bd()?.to_vec();
        let ucs_x_axis = self.main.read_3bd()?.to_vec();
        let ucs_y_axis = self.main.read_3bd()?.to_vec();
        let name = self.optional_relation()?;
        let reference = self.optional_relation()?;
        let ucs_orthographic_view = self.main.read_bs()?;
        let base = self.optional_relation()?;
        let geometry = DwgHeaderSpaceGeometry {
            insertion_base,
            extents_minimum,
            extents_maximum,
            limits_minimum,
            limits_maximum,
            elevation,
            ucs_origin,
            ucs_x_axis,
            ucs_y_axis,
            ucs_orthographic_view,
            ucs_origin_top: self.main.read_3bd()?.to_vec(),
            ucs_origin_bottom: self.main.read_3bd()?.to_vec(),
            ucs_origin_left: self.main.read_3bd()?.to_vec(),
            ucs_origin_right: self.main.read_3bd()?.to_vec(),
            ucs_origin_front: self.main.read_3bd()?.to_vec(),
            ucs_origin_back: self.main.read_3bd()?.to_vec(),
        };
        Ok((geometry, [name, reference, base]))
    }
}
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn decode_header_section(bytes: &[u8], layout: DwgObjectLayout, code_page: u16, fallback: &semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::header::DwgHeaderVariables) -> Result<semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::header::DwgHeaderVariables, String> {
    use semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::header::DwgHeaderVariables;
    let required_versions = layout == DwgObjectLayout::R2013;
    let split_streams = layout >= DwgObjectLayout::R2007;
    if bytes.len() < 42 || bytes[..16] != DWG_HEADER_BEGIN {
        return Err("AC1024 Header begin sentinel is missing".into());
    }
    let size = u32::from_le_bytes(bytes[16..20].try_into().unwrap()) as usize;
    let bit_size = u32::from_le_bytes(bytes[20..24].try_into().unwrap()) as usize;
    let crc_end = size.checked_add(20).filter(|end| *end >= 24 && end.checked_add(18).is_some_and(|sentinel| sentinel <= bytes.len())).ok_or("AC1024 Header size exceeds its section")?;
    if bytes[crc_end + 2..crc_end + 18] != DWG_HEADER_END {
        return Err("AC1024 Header end sentinel is missing".into());
    }
    let expected_crc = u16::from_le_bytes(bytes[crc_end..crc_end + 2].try_into().unwrap());
    if dwg_crc16(0xc0c1, &bytes[16..crc_end]) != expected_crc {
        return Err("AC1024 Header CRC mismatch".into());
    }
    let (mut streams, strings_start) = if split_streams {
        let stream = bytes.get(24..crc_end).ok_or("DWG Header is shorter than its bit size")?;
        let boundary = bit_size.checked_sub(32).filter(|bits| *bits <= stream.len() * 8).ok_or("DWG Header bit size exceeds its stream")?;
        let (strings, start) = r2010_string_stream(stream, boundary)?;
        (DwgHeaderStreams { layout, main: DwgBitReader::new(stream), handles: Some(DwgBitReader::at_bit(stream, boundary)?), text: DwgText::Stream(strings) }, Some(start))
    } else {
        (DwgHeaderStreams { layout, main: DwgBitReader::new(&bytes[20..crc_end]), handles: None, text: DwgText::Inline(code_page) }, None)
    };
    let mut value = if split_streams { DwgHeaderVariables::default() } else { fallback.clone() };
    value.relations = Default::default();
    if required_versions {
        streams.main.read_bll()?;
    }
    let u = &mut value.units;
    u.unit1_conversion = streams.main.read_bd()?;
    u.unit2_conversion = streams.main.read_bd()?;
    u.unit3_conversion = streams.main.read_bd()?;
    u.unit4_conversion = streams.main.read_bd()?;
    u.unit1_name = streams.string()?;
    u.unit2_name = streams.string()?;
    u.unit3_name = streams.string()?;
    u.unit4_name = streams.string()?;
    streams.main.read_bl()?;
    streams.main.read_bl()?;
    if layout < DwgObjectLayout::R2004 {
        streams.relation()?;
    }
    let m = &mut value.modes;
    m.dimension_associative = streams.main.read_b()?;
    m.dimension_show = streams.main.read_b()?;
    m.polyline_generation = streams.main.read_b()?;
    m.orthographic_mode = streams.main.read_b()?;
    m.regeneration_mode = streams.main.read_b()?;
    m.fill_mode = streams.main.read_b()?;
    m.quick_text_mode = streams.main.read_b()?;
    m.paper_space_linetype_scale = streams.main.read_b()?;
    m.limits_check = streams.main.read_b()?;
    if layout >= DwgObjectLayout::R2004 {
        streams.main.read_b()?;
    }
    m.user_timer = streams.main.read_b()?;
    m.sketch_polyline = streams.main.read_b()?;
    m.angle_direction = streams.main.read_b()?;
    m.spline_frame = streams.main.read_b()?;
    m.mirror_text = streams.main.read_b()?;
    m.world_view = streams.main.read_b()?;
    m.tile_mode = streams.main.read_b()?;
    m.paper_limits_check = streams.main.read_b()?;
    m.visual_retain = streams.main.read_b()?;
    m.display_silhouette = streams.main.read_b()?;
    m.polyline_ellipse = streams.main.read_b()?;
    let i = &mut value.integers;
    i.proxy_graphics = streams.main.read_bs()?;
    i.tree_depth = streams.main.read_bs()? as i16;
    i.linear_units = streams.main.read_bs()?;
    i.linear_precision = streams.main.read_bs()?;
    i.angular_units = streams.main.read_bs()?;
    i.angular_precision = streams.main.read_bs()?;
    i.attribute_mode = streams.main.read_bs()?;
    i.point_display_mode = streams.main.read_bs()?;
    if layout >= DwgObjectLayout::R2004 {
        for _ in 0..3 {
            streams.main.read_bl()?;
        }
    }
    i.user_integer1 = streams.main.read_bs()? as i16;
    i.user_integer2 = streams.main.read_bs()? as i16;
    i.user_integer3 = streams.main.read_bs()? as i16;
    i.user_integer4 = streams.main.read_bs()? as i16;
    i.user_integer5 = streams.main.read_bs()? as i16;
    i.spline_segments = streams.main.read_bs()?;
    i.surface_u = streams.main.read_bs()?;
    i.surface_v = streams.main.read_bs()?;
    i.surface_type = streams.main.read_bs()?;
    i.surface_tab1 = streams.main.read_bs()?;
    i.surface_tab2 = streams.main.read_bs()?;
    i.spline_type = streams.main.read_bs()?;
    i.shade_edge = streams.main.read_bs()?;
    i.shade_difference = streams.main.read_bs()?;
    i.unit_mode = streams.main.read_bs()?;
    i.maximum_active_viewports = streams.main.read_bs()?;
    i.isolines = streams.main.read_bs()?;
    i.multiline_justification = streams.main.read_bs()?;
    i.text_quality = streams.main.read_bs()?;
    let s = &mut value.scalars;
    s.linetype_scale = streams.main.read_bd()?;
    s.text_size = streams.main.read_bd()?;
    s.trace_width = streams.main.read_bd()?;
    s.sketch_increment = streams.main.read_bd()?;
    s.fillet_radius = streams.main.read_bd()?;
    s.thickness = streams.main.read_bd()?;
    s.angle_base = streams.main.read_bd()?;
    s.point_display_size = streams.main.read_bd()?;
    s.polyline_width = streams.main.read_bd()?;
    s.user_real1 = streams.main.read_bd()?;
    s.user_real2 = streams.main.read_bd()?;
    s.user_real3 = streams.main.read_bd()?;
    s.user_real4 = streams.main.read_bd()?;
    s.user_real5 = streams.main.read_bd()?;
    s.chamfer_a = streams.main.read_bd()?;
    s.chamfer_b = streams.main.read_bd()?;
    s.chamfer_c = streams.main.read_bd()?;
    s.chamfer_d = streams.main.read_bd()?;
    s.facet_resolution = streams.main.read_bd()?;
    s.multiline_scale = streams.main.read_bd()?;
    s.current_entity_linetype_scale = streams.main.read_bd()?;
    value.strings.menu = streams.string()?;
    value.time.created_at = read_header_time(&mut streams.main)?;
    value.time.updated_at = read_header_time(&mut streams.main)?;
    if layout >= DwgObjectLayout::R2004 {
        for _ in 0..3 {
            streams.main.read_bl()?;
        }
    }
    value.time.editing_duration = read_header_time(&mut streams.main)?;
    value.time.user_timer_duration = read_header_time(&mut streams.main)?;
    s.current_entity_color_index = streams.color()?;
    value.relations.handle_seed = streams.main.read_handle()?.1;
    value.relations.current_layer = streams.relation()?;
    value.relations.text_style = streams.relation()?;
    value.relations.current_linetype = streams.relation()?;
    if layout >= DwgObjectLayout::R2007 {
        value.relations.current_material = streams.relation()?;
    }
    value.relations.dimension_style = streams.relation()?;
    value.relations.multiline_style = streams.relation()?;
    s.paper_space_viewport_scale = streams.main.read_bd()?;
    let (space, [name, reference, base]) = streams.space().map_err(|error| format!("paper-space Header geometry: {error}"))?;
    value.paper_space = space;
    value.relations.paper_ucs_name = name;
    value.relations.paper_ucs_orthographic_reference = reference;
    value.relations.paper_ucs_base = base;
    let (space, [name, reference, base]) = streams.space().map_err(|error| format!("model-space Header geometry: {error}"))?;
    value.model_space = space;
    value.relations.model_ucs_name = name;
    value.relations.model_ucs_orthographic_reference = reference;
    value.relations.model_ucs_base = base;
    value.strings.dimension_postfix = streams.string()?;
    value.strings.dimension_alternate_postfix = streams.string()?;
    let d = &mut value.dimensions;
    d.scale = streams.main.read_bd()?;
    d.arrow_size = streams.main.read_bd()?;
    d.extension_offset = streams.main.read_bd()?;
    d.line_increment = streams.main.read_bd()?;
    d.extension = streams.main.read_bd()?;
    d.rounding = streams.main.read_bd()?;
    d.line_extension = streams.main.read_bd()?;
    d.tolerance_plus = streams.main.read_bd()?;
    d.tolerance_minus = streams.main.read_bd()?;
    if layout >= DwgObjectLayout::R2007 {
        d.fixed_extension_length = streams.main.read_bd()?;
        d.jog_angle = streams.main.read_bd()?;
        d.text_fill = streams.main.read_bs()?;
        d.text_fill_color_index = streams.color()?;
    }
    d.tolerance = streams.main.read_b()?;
    d.limits = streams.main.read_b()?;
    d.text_inside_horizontal = streams.main.read_b()?;
    d.text_outside_horizontal = streams.main.read_b()?;
    d.suppress_extension1 = streams.main.read_b()?;
    d.suppress_extension2 = streams.main.read_b()?;
    d.text_above = streams.main.read_bs()?;
    d.zero_suppression = streams.main.read_bs()?;
    d.angular_zero_suppression = streams.main.read_bs()?;
    if layout >= DwgObjectLayout::R2007 {
        d.arc_symbol = streams.main.read_bs()?;
    }
    d.text_height = streams.main.read_bd()?;
    d.center_mark = streams.main.read_bd()?;
    d.tick_size = streams.main.read_bd()?;
    d.alternate_scale = streams.main.read_bd()?;
    d.linear_factor = streams.main.read_bd()?;
    d.text_vertical_position = streams.main.read_bd()?;
    d.text_factor = streams.main.read_bd()?;
    d.gap = streams.main.read_bd()?;
    d.alternate_rounding = streams.main.read_bd()?;
    d.alternate_units = streams.main.read_b()?;
    d.alternate_decimal_places = streams.main.read_bs()?;
    d.text_outside_force_line = streams.main.read_b()?;
    d.separate_arrows = streams.main.read_b()?;
    d.text_inside = streams.main.read_b()?;
    d.suppress_outside = streams.main.read_b()?;
    d.line_color_index = streams.color()?;
    d.extension_color_index = streams.color()?;
    d.text_color_index = streams.color()?;
    d.angular_decimal_places = streams.main.read_bs()?;
    d.decimal_places = streams.main.read_bs()?;
    d.tolerance_decimal_places = streams.main.read_bs()?;
    d.alternate_units_format = streams.main.read_bs()?;
    d.alternate_tolerance_decimal_places = streams.main.read_bs()?;
    d.angular_unit_format = streams.main.read_bs()?;
    d.fractional_format = streams.main.read_bs()?;
    d.linear_unit_format = streams.main.read_bs()?;
    d.decimal_separator = streams.main.read_bs()?;
    d.text_movement = streams.main.read_bs()?;
    d.justification = streams.main.read_bs()?;
    d.suppress_dimension1 = streams.main.read_b()?;
    d.suppress_dimension2 = streams.main.read_b()?;
    d.tolerance_justification = streams.main.read_bs()?;
    d.tolerance_zero_suppression = streams.main.read_bs()?;
    d.alternate_zero_suppression = streams.main.read_bs()?;
    d.alternate_tolerance_zero_suppression = streams.main.read_bs()?;
    d.user_positioned_text = streams.main.read_b()?;
    d.fit = streams.main.read_bs()?;
    if layout >= DwgObjectLayout::R2007 {
        d.fixed_extension_enabled = streams.main.read_b()?;
    }
    if layout >= DwgObjectLayout::R2010 {
        d.text_direction = streams.main.read_b()?;
        d.alternate_measurement_scale = streams.main.read_bd()?;
        value.strings.dimension_alternate_measurement_zero_suffix = streams.string()?;
        d.measurement_scale = streams.main.read_bd()?;
        value.strings.dimension_measurement_zero_suffix = streams.string()?;
    }
    value.relations.dimension_text_style = streams.relation()?;
    value.relations.dimension_leader_block = streams.optional_relation()?;
    value.relations.dimension_block = streams.optional_relation()?;
    value.relations.dimension_block1 = streams.optional_relation()?;
    value.relations.dimension_block2 = streams.optional_relation()?;
    if layout >= DwgObjectLayout::R2007 {
        value.relations.dimension_linetype = streams.optional_relation()?;
        value.relations.dimension_extension_linetype1 = streams.optional_relation()?;
        value.relations.dimension_extension_linetype2 = streams.optional_relation()?;
    }
    d.dimension_line_weight = streams.main.read_bs()? as i16;
    d.extension_line_weight = streams.main.read_bs()? as i16;
    macro_rules! relation {
        ($field:ident) => {
            value.relations.$field = streams.relation().map_err(|error| format!("{}: {error}", stringify!($field)))?;
        };
    }
    relation!(block_control);
    relation!(layer_control);
    relation!(style_control);
    relation!(linetype_control);
    relation!(view_control);
    relation!(ucs_control);
    relation!(viewport_control);
    relation!(appid_control);
    relation!(dimension_style_control);
    if layout == DwgObjectLayout::R2000 {
        streams.relation()?;
    }
    relation!(group_dictionary);
    relation!(multiline_style_dictionary);
    relation!(named_objects_dictionary);
    value.policy.text_stack_alignment = streams.main.read_bs()?;
    value.policy.text_stack_size = streams.main.read_bs()?;
    value.strings.hyperlink_base = streams.string()?;
    value.strings.stylesheet = streams.string()?;
    relation!(layout_dictionary);
    relation!(plot_settings_dictionary);
    relation!(plot_style_name_dictionary);
    if layout >= DwgObjectLayout::R2004 {
        relation!(material_dictionary);
        relation!(color_dictionary);
    }
    if layout >= DwgObjectLayout::R2007 {
        relation!(visual_style_dictionary);
    }
    if required_versions {
        streams.relation()?;
    }
    streams.main.read_bl()?;
    let p = &mut value.policy;
    p.current_entity_lineweight = -1;
    p.end_caps = 0;
    p.join_style = 0;
    p.lineweight_display = false;
    p.external_reference_editing = true;
    p.extended_names = true;
    p.plot_style_mode = true;
    p.ole_startup = false;
    p.insertion_units = streams.main.read_bs()?;
    p.current_plot_style_type = streams.main.read_bs()?;
    if p.current_plot_style_type == 3 && layout < DwgObjectLayout::R2010 {
        streams.relation()?;
    }
    value.strings.fingerprint_guid = streams.string()?;
    value.strings.version_guid = streams.string()?;
    if layout >= DwgObjectLayout::R2004 {
        p.sort_entities = streams.main.read_rc()?;
    p.index_control = streams.main.read_rc()?;
    p.hide_text = streams.main.read_rc()?;
    p.xclip_frame = streams.main.read_rc()?;
    p.dimension_association = streams.main.read_rc()?;
    p.halo_gap = streams.main.read_rc()?;
    p.obscured_color = streams.main.read_bs()?;
    p.intersection_color = streams.main.read_bs()?;
    p.obscured_linetype = streams.main.read_rc()?;
    p.intersection_display = streams.main.read_rc()?;
    value.strings.project_name = streams.string()?;
    }
    relation!(paper_space_block_record);
    relation!(model_space_block_record);
    relation!(by_layer_linetype);
    relation!(by_block_linetype);
    relation!(continuous_linetype);
    if layout >= DwgObjectLayout::R2007 {
    p.camera_display = streams.main.read_b()?;
    streams.main.read_bl()?;
    streams.main.read_bl()?;
    streams.main.read_bd()?;
    p.steps_per_second = streams.main.read_bd()?;
    p.step_size = streams.main.read_bd()?;
    p.dwf_3d_precision = streams.main.read_bd()?;
    p.lens_length = streams.main.read_bd()?;
    p.camera_height = streams.main.read_bd()?;
    p.solid_history = streams.main.read_rc()?;
    p.show_history = streams.main.read_rc()?;
    p.polysolid_width = streams.main.read_bd()?;
    p.polysolid_height = streams.main.read_bd()?;
    p.loft_angle1 = streams.main.read_bd()?;
    p.loft_angle2 = streams.main.read_bd()?;
    p.loft_magnitude1 = streams.main.read_bd()?;
    p.loft_magnitude2 = streams.main.read_bd()?;
    p.loft_parameter = streams.main.read_bs()?;
    p.loft_normals = streams.main.read_rc()?;
    p.latitude = streams.main.read_bd()?;
    p.longitude = streams.main.read_bd()?;
    p.north_direction = streams.main.read_bd()?;
    p.timezone = streams.main.read_bl()? as i32;
    p.light_glyph_display = streams.main.read_rc()?;
    p.tile_mode_light_sync = streams.main.read_rc()?;
    p.dwf_frame = streams.main.read_rc()?;
    p.dgn_frame = streams.main.read_rc()?;
    p.real_world_scale = streams.main.read_b()?;
    streams.color()?;
    p.interfere_color_index = 256;
    value.relations.interfere_object_visual_style = streams.optional_relation()?;
    value.relations.interfere_viewport_visual_style = streams.optional_relation()?;
    value.relations.drag_visual_style = streams.optional_relation()?;
    p.shadow_mode = streams.main.read_rc()?;
    p.shadow_plane_location = streams.main.read_bd()?;
    }
    if strings_start.is_some_and(|start| streams.main.bit_position() != start) {
        return Err(format!("DWG Header values do not close their stream at bit {}", streams.main.bit_position()));
    }
    Ok(value)
}
/// 📑️ The typed R2004 document sections a round trip reads back: header, dependencies, summary, application, template, revisions and preview.
pub struct DwgDocumentSections {
    pub header: semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::header::DwgHeaderVariables,
    pub dependencies: Vec<semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgDependency>,
    pub summary: semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgSummaryInfo,
    pub application: semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgApplicationInfo,
    pub template: semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgTemplate,
    pub auxiliary_header: semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgAuxiliaryHeader,
    pub revision_history: semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgRevisionHistory,
    pub preview: semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgIndexedPreview,
    pub application_history: semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgApplicationHistory,
}
/// 📑️ Decodes the R2004 document sections (summary, preview, application history) that the round-trip laws read back.
pub fn decode_r2004_document_sections(bytes: &[u8]) -> Result<DwgDocumentSections, String> {
    let fallback = DwgSnapshot::default();
    let (sections, faults) = read_document_sections(bytes, fallback)?;
    match faults.into_iter().next() {
        Some((section, fault)) => Err(format!("{section}: {fault}")),
        None => Ok(sections),
    }
}
/// 🛟️ The document sections of `bytes`, each unreadable one replaced by its value in `fallback` and
/// reported by name.
pub fn read_document_sections(bytes: &[u8], fallback: DwgSnapshot) -> Result<(DwgDocumentSections, Vec<(&'static str, String)>), String> {
    let layout = DwgObjectLayout::of(&String::from_utf8_lossy(bytes.get(0..6).ok_or("DWG file is shorter than its version sentinel")?))?;
    let code_page = bytes.get(0x13..0x15).map_or(30, |value| u16::from_le_bytes([value[0], value[1]]));
    let coded = (layout < DwgObjectLayout::R2007).then_some(code_page);
    let sections = if layout == DwgObjectLayout::R2000 { Vec::new() } else { decode_named_sections(bytes)? };
    let data = |name: &str| -> Result<Option<Vec<u8>>, String> {
        if layout == DwgObjectLayout::R2000 {
            let number = match name {
                "AcDb:Header" => Some(0),
                "AcDb:Template" => Some(4),
                _ => None,
            };
            return Ok(number.and_then(|number| locate_r2000_record(bytes, number)).filter(|record| !record.is_empty()).map(<[u8]>::to_vec));
        }
        match sections.iter().find(|section| section.name == name) {
            Some(section) => r2004_section_data(section).map(Some),
            None if layout >= DwgObjectLayout::R2010 || name == "AcDb:Header" => Err(format!("DWG {name} section missing")),
            None => Ok(None),
        }
    };
    let mut faults = Vec::new();
    macro_rules! section {
        ($name:literal, $decode:expr, $fallback:expr) => {
            match data($name).and_then(|bytes| bytes.map($decode).transpose()) {
                Ok(Some(value)) => value,
                Ok(None) => $fallback,
                Err(fault) => {
                    faults.push(($name, fault));
                    $fallback
                }
            }
        };
    }
    let decoded = DwgDocumentSections {
        header: section!("AcDb:Header", |bytes: Vec<u8>| decode_header_section(&bytes, layout, code_page, &fallback.header), fallback.header.clone()),
        dependencies: section!("AcDb:FileDepList", |bytes: Vec<u8>| decode_dependencies(&bytes, coded), fallback.dependencies),
        summary: section!("AcDb:SummaryInfo", |bytes: Vec<u8>| decode_summary_info(&bytes, coded), fallback.summary),
        application: section!("AcDb:AppInfo", |bytes: Vec<u8>| decode_application_info(&bytes), fallback.application),
        template: section!("AcDb:Template", |bytes: Vec<u8>| decode_template(&bytes, coded), fallback.template),
        auxiliary_header: section!("AcDb:AuxHeader", |bytes: Vec<u8>| decode_auxiliary_header(&bytes), fallback.auxiliary_header),
        revision_history: section!("AcDb:RevHistory", |bytes: Vec<u8>| decode_revision_history(&bytes), fallback.revision_history),
        preview: section!("AcDb:Preview", |bytes: Vec<u8>| decode_indexed_preview(&bytes), fallback.preview),
        application_history: section!("AcDb:AppInfoHistory", |bytes: Vec<u8>| decode_application_history(&bytes), fallback.application_history),
    };
    Ok((decoded, faults))
}
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn decode_r2010_classes_section(bytes: &[u8]) -> Result<Vec<semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgClass>, String> {
    if bytes.len() < 24 || bytes[..16] != DWG_SENTINEL_CLASSES_BEGIN {
        return Err("R2010 classes section sentinel is missing".into());
    }
    let total_bits = u32::from_le_bytes(bytes[20..24].try_into().unwrap()) as usize;
    let end_bit = 20usize.checked_mul(8).and_then(|value| value.checked_add(total_bits)).ok_or("R2010 classes end overflow")?;
    let (mut strings, data_end_bit) = r2010_string_stream(bytes, end_bit)?;
    let mut data = DwgBitReader::at_bit(bytes, 24 * 8)?;
    let maximum_class = data.read_bl()? as u16;
    if !data.read_b()? {
        return Err("R2010 classes section standard marker is unset".into());
    }
    let expected = maximum_class.saturating_sub(499) as usize;
    let mut classes = Vec::with_capacity(expected.min(4096));
    while classes.len() < expected && data.bit_position() < data_end_bit {
        let number = data.read_bs()?;
        let proxy_flags = u32::from(data.read_bs()?);
        let application_name = strings.read_tu()?;
        let cpp_class_name = strings.read_tu()?;
        let dxf_name = strings.read_tu()?;
        let was_zombie = data.read_b()?;
        let item_class_id = data.read_bs()?;
        let object_count = data.read_bl()?;
        let dwg_version = data.read_bl()?;
        let maintenance_version = data.read_bl()?;
        let reserved_values = vec![data.read_bl()?, data.read_bl()?];
        classes.push(semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgClass { number, proxy_flags, application_name, cpp_class_name, dxf_name, was_zombie, item_class_id, object_count, dwg_version, maintenance_version, reserved_values });
    }
    Ok(classes)
}
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn decode_r2004_classes(bytes: &[u8]) -> Result<Vec<semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgClass>, String> {
    let layout = DwgObjectLayout::of(&String::from_utf8_lossy(bytes.get(0..6).ok_or("DWG file is shorter than its version sentinel")?))?;
    let code_page = bytes.get(0x13..0x15).map_or(30, |value| u16::from_le_bytes([value[0], value[1]]));
    if layout == DwgObjectLayout::R2000 {
        return decode_inline_classes_section(locate_r2000_record(bytes, 1).ok_or("AC1015 classes are not located")?, layout, code_page);
    }
    let sections = decode_named_sections(bytes)?;
    let classes = sections.iter().find(|section| section.name == "AcDb:Classes").ok_or("DWG Classes section missing")?;
    let classes = r2004_section_data(classes)?;
    if layout == DwgObjectLayout::R2004 {
        decode_inline_classes_section(&classes, layout, code_page)
    } else {
        decode_r2010_classes_section(&classes)
    }
}
/// 🏷️ The classes of an AC1015 or AC1018 file, whose names are inline code-page strings. ODA §10.
fn decode_inline_classes_section(bytes: &[u8], layout: DwgObjectLayout, code_page: u16) -> Result<Vec<semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgClass>, String> {
    if bytes.len() < 20 || bytes[..16] != DWG_SENTINEL_CLASSES_BEGIN {
        return Err("DWG classes section sentinel is missing".into());
    }
    let size = u32::from_le_bytes(bytes[16..20].try_into().unwrap()) as usize;
    let data = bytes.get(20..).and_then(|rest| rest.get(..size)).ok_or("DWG classes section is truncated")?;
    let mut data = DwgBitReader::new(data);
    if layout >= DwgObjectLayout::R2004 {
        data.read_bs()?;
        data.read_rc()?;
        data.read_rc()?;
        data.read_b()?;
    }
    let mut classes = Vec::new();
    while data.bytes.len() * 8 - data.bit_position() >= 8 {
        let number = data.read_bs()?;
        let proxy_flags = u32::from(data.read_bs()?);
        let application_name = data.read_text(code_page)?;
        let cpp_class_name = data.read_text(code_page)?;
        let dxf_name = data.read_text(code_page)?;
        let was_zombie = data.read_b()?;
        let item_class_id = data.read_bs()?;
        let (object_count, dwg_version, maintenance_version, reserved_values) = if layout >= DwgObjectLayout::R2004 {
            (data.read_bl()?, data.read_bl()?, data.read_bl()?, vec![data.read_bl()?, data.read_bl()?])
        } else {
            (0, 0, 0, vec![0, 0])
        };
        classes.push(semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgClass { number, proxy_flags, application_name, cpp_class_name, dxf_name, was_zombie, item_class_id, object_count, dwg_version, maintenance_version, reserved_values });
    }
    Ok(classes)
}
//#endregion DwgRead
//#endregion 🔖️DwgStructuralCodec
