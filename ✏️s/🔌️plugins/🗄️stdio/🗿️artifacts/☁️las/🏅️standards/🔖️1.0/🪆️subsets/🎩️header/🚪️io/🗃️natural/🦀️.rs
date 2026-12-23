//! 🗃️ Native LAS bytes depend only on the typed snapshot owner.
//#region 🔖️Codec
// Real las codec for LAS 1.0-1.4: the public header block (227, 235 or 375 bytes), VLRs, EVLRs
// and point data record formats 0-10. The point records hold what `LasPoint` models; everything
// else a source carries is named in a notice. LAZ is refused.
use crate::schema::snapshot::{LasHeader, LasPoint, LasVlr};
use crate::{LasSnapshot, STDIO_LAS_DOCUMENT_SCHEMA};
use semio_framework_diagnostic::notice::{Notice, Noticed};

//#region 🔖️ByteHelpers
/// 🔍 Reads a null/space-padded fixed-width ASCII field, trimmed of trailing padding.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn read_fixed_str(bytes: &[u8]) -> String {
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    String::from_utf8_lossy(&bytes[..end]).trim_end().to_string()
}

/// 🏗️ Writes `s` into a fixed-width field, truncated to `buf.len()` bytes, the rest left as
/// whatever `buf` already held (callers zero-init the output buffer up front).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn write_fixed_str(buf: &mut [u8], s: &str) {
    let bytes = s.as_bytes();
    let n = bytes.len().min(buf.len());
    buf[..n].copy_from_slice(&bytes[..n]);
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn read_u16(bytes: &[u8], off: usize) -> Result<u16, String> {
    bytes.get(off..off + 2).and_then(|s| s.try_into().ok()).map(u16::from_le_bytes).ok_or_else(|| format!("las: truncated u16 at offset {off}"))
}
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn read_u32(bytes: &[u8], off: usize) -> Result<u32, String> {
    bytes.get(off..off + 4).and_then(|s| s.try_into().ok()).map(u32::from_le_bytes).ok_or_else(|| format!("las: truncated u32 at offset {off}"))
}
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn read_u64(bytes: &[u8], off: usize) -> Result<u64, String> {
    bytes.get(off..off + 8).and_then(|s| s.try_into().ok()).map(u64::from_le_bytes).ok_or_else(|| format!("las: truncated u64 at offset {off}"))
}
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn read_f64(bytes: &[u8], off: usize) -> Result<f64, String> {
    bytes.get(off..off + 8).and_then(|s| s.try_into().ok()).map(f64::from_le_bytes).ok_or_else(|| format!("las: truncated f64 at offset {off}"))
}
//#endregion 🔖️ByteHelpers

//#region 🔖️RecordLayout
/// 📏 Fixed byte width of point data record formats 0-10 (LAS 1.4 R15, tables 7-17), without extra bytes.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn point_record_min_len(fmt: u8) -> usize {
    [20, 28, 26, 34, 57, 63, 30, 36, 38, 59, 67].get(usize::from(fmt)).copied().unwrap_or(0)
}

/// 📐 Degrees per step of the 16-bit scan angle of formats 6-10.
const SCAN_ANGLE_STEP: f64 = 0.006;
//#endregion 🔖️RecordLayout

//#region 🔖️HeaderLayout
/// 📐 Public header block byte offsets (LAS 1.4 R15, table 3). The span [4..24) (file source id,
/// global encoding, project id GUID) has no place in `LasHeader`.
mod off {
    pub const IDENTIFIERS: std::ops::Range<usize> = 4..24;
    pub const GLOBAL_ENCODING: usize = 6;
    pub const VERSION_MAJOR: usize = 24;
    pub const VERSION_MINOR: usize = 25;
    pub const SYSTEM_IDENTIFIER: std::ops::Range<usize> = 26..58;
    pub const GENERATING_SOFTWARE: std::ops::Range<usize> = 58..90;
    pub const CREATION_DAY: usize = 90;
    pub const CREATION_YEAR: usize = 92;
    pub const HEADER_SIZE: usize = 94;
    pub const OFFSET_TO_POINT_DATA: usize = 96;
    pub const NUMBER_OF_VLRS: usize = 100;
    pub const POINT_DATA_FORMAT_ID: usize = 104;
    pub const POINT_DATA_RECORD_LENGTH: usize = 105;
    pub const NUMBER_OF_POINT_RECORDS: usize = 107;
    pub const POINTS_BY_RETURN: usize = 111; // 5x u32, 111..131
    pub const X_SCALE: usize = 131;
    pub const Y_SCALE: usize = 139;
    pub const Z_SCALE: usize = 147;
    pub const X_OFFSET: usize = 155;
    pub const Y_OFFSET: usize = 163;
    pub const Z_OFFSET: usize = 171;
    pub const MAX_X: usize = 179;
    pub const MIN_X: usize = 187;
    pub const MAX_Y: usize = 195;
    pub const MIN_Y: usize = 203;
    pub const MAX_Z: usize = 211;
    pub const MIN_Z: usize = 219;
    pub const FIXED_HEADER_LEN: usize = 227;
    pub const WAVEFORM_HEADER_LEN: usize = 235;
    pub const EVLR_START: usize = 235;
    pub const EVLR_COUNT: usize = 243;
    pub const EXTENDED_POINT_COUNT: usize = 247;
    pub const EXTENDED_POINTS_BY_RETURN: usize = 255; // 15x u64, 255..375
    pub const EXTENDED_HEADER_LEN: usize = 375;
}

/// 📐 VLR header byte layout (§2.4, 54-byte header + `record_length_after_header` data bytes).
mod vlr_off {
    pub const RESERVED: usize = 0;
    pub const USER_ID: std::ops::Range<usize> = 2..18;
    pub const RECORD_ID: usize = 18;
    pub const RECORD_LENGTH: usize = 20;
    pub const DESCRIPTION: std::ops::Range<usize> = 22..54;
    pub const DESCRIPTION_LEN: usize = 32;
    pub const HEADER_LEN: usize = 54;
    pub const EXTENDED_HEADER_LEN: usize = 60;
}
//#endregion 🔖️HeaderLayout

//#region 🔖️Decode
/// 🕳️ What a source holds beyond the snapshot, counted while its points are read.
#[derive(Default)]
struct Dropped {
    scanner_channel: bool,
    classification_flags: bool,
    scan_angle: bool,
    near_infrared: bool,
    waveform: bool,
}

/// 🔍 Decodes one point record at fixed byte offsets for the given point data format,
/// applying the header's scale/offset to reconstruct real-world `x/y/z`.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn decode_point(rec: &[u8], fmt: u8, scale: (f64, f64, f64), offset: (f64, f64, f64), dropped: &mut Dropped) -> LasPoint {
    let word = |at: usize| u16::from_le_bytes([rec[at], rec[at + 1]]);
    let long = |at: usize| i32::from_le_bytes([rec[at], rec[at + 1], rec[at + 2], rec[at + 3]]);
    let time = |at: usize| f64::from_le_bytes(std::array::from_fn(|i| rec[at + i]));
    let color = |at: usize| (word(at), word(at + 2), word(at + 4));
    let flags = rec[14];
    let mut point = LasPoint {
        x: f64::from(long(0)) * scale.0 + offset.0,
        y: f64::from(long(4)) * scale.1 + offset.1,
        z: f64::from(long(8)) * scale.2 + offset.2,
        intensity: word(12),
        ..LasPoint::default()
    };
    if fmt < 6 {
        point.return_number = flags & 0x07;
        point.number_of_returns = (flags >> 3) & 0x07;
        point.scan_direction_flag = flags & 0x40 != 0;
        point.edge_of_flight_line = flags & 0x80 != 0;
        point.classification = rec[15];
        point.scan_angle_rank = rec[16] as i8;
        point.user_data = rec[17];
        point.point_source_id = word(18);
        point.gps_time = matches!(fmt, 1 | 3 | 4 | 5).then(|| time(20));
        point.rgb = match fmt {
            2 => Some(color(20)),
            3 | 5 => Some(color(28)),
            _ => None,
        };
    } else {
        point.return_number = flags & 0x0F;
        point.number_of_returns = flags >> 4;
        point.scan_direction_flag = rec[15] & 0x40 != 0;
        point.edge_of_flight_line = rec[15] & 0x80 != 0;
        point.classification = rec[16];
        point.user_data = rec[17];
        let angle = word(18) as i16;
        point.scan_angle_rank = (f64::from(angle) * SCAN_ANGLE_STEP).round().clamp(-128.0, 127.0) as i8;
        point.point_source_id = word(20);
        point.gps_time = Some(time(22));
        point.rgb = matches!(fmt, 7 | 8 | 10).then(|| color(30));
        dropped.classification_flags |= rec[15] & 0x0F != 0;
        dropped.scanner_channel |= rec[15] & 0x30 != 0;
        dropped.scan_angle |= scan_angle_units(point.scan_angle_rank) != angle;
    }
    dropped.near_infrared |= matches!(fmt, 8 | 10);
    dropped.waveform |= matches!(fmt, 4 | 5 | 9 | 10);
    point
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn scan_angle_units(degrees: i8) -> i16 {
    (f64::from(degrees) / SCAN_ANGLE_STEP).round() as i16
}

/// 🔍 Reads one VLR (`wide` false) or EVLR (`wide` true) at `pos`, ending no later than `end`.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn decode_vlr(bytes: &[u8], pos: usize, end: usize, wide: bool) -> Option<(LasVlr, usize)> {
    let header_len = if wide { vlr_off::EXTENDED_HEADER_LEN } else { vlr_off::HEADER_LEN };
    let data_start = pos.checked_add(header_len).filter(|at| *at <= end)?;
    let data_len = if wide { usize::try_from(read_u64(bytes, pos + vlr_off::RECORD_LENGTH).ok()?).ok()? } else { usize::from(read_u16(bytes, pos + vlr_off::RECORD_LENGTH).ok()?) };
    let data_end = data_start.checked_add(data_len).filter(|at| *at <= end)?;
    let user_id = read_fixed_str(&bytes[pos + vlr_off::USER_ID.start..pos + vlr_off::USER_ID.end]);
    let record_id = read_u16(bytes, pos + vlr_off::RECORD_ID).ok()?;
    let description = read_fixed_str(&bytes[data_start - vlr_off::DESCRIPTION_LEN..data_start]);
    Some((LasVlr { user_id, record_id, description, data: bytes[data_start..data_end].to_vec() }, data_end))
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn decode_vlrs(bytes: &[u8], mut pos: usize, end: usize, count: u32, wide: bool, vlrs: &mut Vec<LasVlr>) {
    let end = end.min(bytes.len());
    for _ in 0..count {
        let Some((vlr, next)) = decode_vlr(bytes, pos, end, wide) else { break };
        vlrs.push(vlr);
        pos = next;
    }
}

/// 🔍 Decodes a full LAS 1.0-1.4 buffer; [`decode_las_noticed`] also names what was not held.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn decode_las(bytes: &[u8]) -> Result<LasSnapshot, String> {
    decode_las_noticed(bytes).map(|noticed| noticed.value)
}

/// 🔍 Decodes a full LAS 1.0-1.4 buffer (point data formats 0-10, EVLRs, 64-bit point counts),
/// trusting `offset_to_point_data`/`header_size`, and reports every part the snapshot cannot hold.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn decode_las_noticed(bytes: &[u8]) -> Result<Noticed<LasSnapshot>, String> {
    if bytes.len() < 4 || &bytes[0..4] != b"LASF" {
        return Err("las: signature missing".into());
    }
    if bytes.len() < off::FIXED_HEADER_LEN {
        return Err("las: header too short".into());
    }

    let version_major = bytes[off::VERSION_MAJOR];
    let version_minor = bytes[off::VERSION_MINOR];
    let system_identifier = read_fixed_str(&bytes[off::SYSTEM_IDENTIFIER]);
    let generating_software = read_fixed_str(&bytes[off::GENERATING_SOFTWARE]);
    let creation_day_of_year = read_u16(bytes, off::CREATION_DAY)?;
    let creation_year = read_u16(bytes, off::CREATION_YEAR)?;
    let header_size = read_u16(bytes, off::HEADER_SIZE)? as usize;
    let offset_to_point_data = read_u32(bytes, off::OFFSET_TO_POINT_DATA)?;
    let point_offset = offset_to_point_data as usize;
    if point_offset < header_size {
        return Err(format!("las: offset_to_point_data {point_offset} precedes declared header_size {header_size}"));
    }
    let number_of_vlrs = read_u32(bytes, off::NUMBER_OF_VLRS)?;
    let point_format = bytes[off::POINT_DATA_FORMAT_ID];
    if point_format & 0x80 != 0 {
        return Err("las: LAZ (LASzip compressed) point data is not supported; decompress the file to LAS first".into());
    }
    let record_len = read_u16(bytes, off::POINT_DATA_RECORD_LENGTH)? as usize;
    if record_len == 0 {
        return Err("las: point data record length is zero".into());
    }
    let extended = version_minor >= 4 && header_size >= off::EXTENDED_HEADER_LEN && bytes.len() >= off::EXTENDED_HEADER_LEN;
    let mut point_count = u64::from(read_u32(bytes, off::NUMBER_OF_POINT_RECORDS)?);
    let mut by_return = [0u64; 15];
    for (i, slot) in by_return.iter_mut().take(5).enumerate() {
        *slot = u64::from(read_u32(bytes, off::POINTS_BY_RETURN + i * 4)?);
    }
    if extended {
        let count = read_u64(bytes, off::EXTENDED_POINT_COUNT)?;
        if count != 0 {
            point_count = count;
            for (i, slot) in by_return.iter_mut().enumerate() {
                *slot = read_u64(bytes, off::EXTENDED_POINTS_BY_RETURN + i * 8)?;
            }
        }
    }
    let x_scale = read_f64(bytes, off::X_SCALE)?;
    let y_scale = read_f64(bytes, off::Y_SCALE)?;
    let z_scale = read_f64(bytes, off::Z_SCALE)?;
    let x_offset = read_f64(bytes, off::X_OFFSET)?;
    let y_offset = read_f64(bytes, off::Y_OFFSET)?;
    let z_offset = read_f64(bytes, off::Z_OFFSET)?;
    let max_x = read_f64(bytes, off::MAX_X)?;
    let min_x = read_f64(bytes, off::MIN_X)?;
    let max_y = read_f64(bytes, off::MAX_Y)?;
    let min_y = read_f64(bytes, off::MIN_Y)?;
    let max_z = read_f64(bytes, off::MAX_Z)?;
    let min_z = read_f64(bytes, off::MIN_Z)?;

    let min_len = point_record_min_len(point_format);
    if min_len == 0 {
        return Err(format!("las: unsupported point data format {point_format}"));
    }
    if record_len < min_len {
        return Err(format!("las: record length {record_len} too small for point data format {point_format} (needs >= {min_len})"));
    }

    let mut vlrs = Vec::new();
    decode_vlrs(bytes, header_size, point_offset, number_of_vlrs, false, &mut vlrs);
    if vlrs.iter().any(|vlr| vlr.user_id == "laszip encoded" && vlr.record_id == 22204) {
        return Err("las: LAZ (LASzip compressed) point data is not supported; decompress the file to LAS first".into());
    }
    let mut extended_vlrs = 0;
    if extended {
        let start = usize::try_from(read_u64(bytes, off::EVLR_START)?).map_err(|_| "las: extended VLR offset exceeds address space")?;
        let count = read_u32(bytes, off::EVLR_COUNT)?;
        if start != 0 {
            let before = vlrs.len();
            decode_vlrs(bytes, start, bytes.len(), count, true, &mut vlrs);
            extended_vlrs = vlrs.len() - before;
        }
    }

    let mut notices = Vec::new();
    let mut dropped = Dropped::default();
    let stored = (bytes.len().saturating_sub(point_offset) / record_len) as u64;
    if stored < point_count {
        notices.push(Notice::new("las.points.truncated", &[("declared", point_count.to_string()), ("read", stored.to_string())], format!("The file declares {point_count} points but holds only {stored}."), format!("Die Datei nennt {point_count} Punkte, enthält aber nur {stored}.")));
    }
    let count = point_count.min(stored);
    let mut points = Vec::with_capacity(count as usize);
    for index in 0..count as usize {
        let pos = point_offset + index * record_len;
        points.push(decode_point(&bytes[pos..pos + record_len], point_format, (x_scale, y_scale, z_scale), (x_offset, y_offset, z_offset), &mut dropped));
    }

    if record_len > min_len {
        let extra = record_len - min_len;
        vlrs.retain(|vlr| !(vlr.user_id == "LASF_Spec" && vlr.record_id == 4));
        notices.push(Notice::new("las.points.extraBytes", &[("bytes", extra.to_string())], format!("{extra} extra bytes per point and their description were not imported."), format!("{extra} zusätzliche Bytes je Punkt und ihre Beschreibung wurden nicht importiert.")));
    }
    if dropped.near_infrared {
        notices.push(Notice::new("las.points.nearInfrared", &[], "Near-infrared values were not imported.", "Nahinfrarotwerte wurden nicht importiert."));
    }
    if dropped.waveform {
        notices.push(Notice::new("las.points.waveform", &[], "Waveform packets were not imported.", "Wellenformpakete wurden nicht importiert."));
    }
    if dropped.scanner_channel {
        notices.push(Notice::new("las.points.scannerChannel", &[], "Scanner channels were not imported.", "Scannerkanäle wurden nicht importiert."));
    }
    if dropped.classification_flags {
        notices.push(Notice::new("las.points.classificationFlags", &[], "Classification flags (synthetic, key point, withheld, overlap) were not imported.", "Klassifikationsmarken (synthetisch, Schlüsselpunkt, zurückgehalten, Überlappung) wurden nicht importiert."));
    }
    if dropped.scan_angle {
        notices.push(Notice::new("las.points.scanAngle", &[], "Scan angles were rounded to whole degrees.", "Scanwinkel wurden auf ganze Grad gerundet."));
    }
    let wkt = if point_format >= 6 { 16 } else { 0 };
    if bytes[off::IDENTIFIERS].iter().enumerate().any(|(i, byte)| if off::IDENTIFIERS.start + i == off::GLOBAL_ENCODING { *byte & !wkt != 0 } else { *byte != 0 }) {
        notices.push(Notice::new("las.header.identifiers", &[], "File source ID, global encoding and project ID were not imported.", "Dateiquellen-ID, globale Kodierung und Projekt-ID wurden nicht importiert."));
    }
    if extended_vlrs != 0 {
        notices.push(Notice::new("las.vlr.extended", &[("count", extended_vlrs.to_string())], format!("{extended_vlrs} extended variable length records became ordinary ones."), format!("{extended_vlrs} erweiterte Datensätze variabler Länge wurden zu gewöhnlichen.")));
    }
    if by_return[5..].iter().any(|value| *value != 0) || by_return[..5].iter().any(|value| *value > u64::from(u32::MAX)) || point_count > u64::from(u32::MAX) {
        notices.push(Notice::new("las.header.counts", &[], "Point counts beyond five returns or 32 bits were not imported.", "Punktanzahlen jenseits von fünf Rückläufen oder 32 Bit wurden nicht importiert."));
    }

    let header = LasHeader {
        version_major,
        version_minor,
        system_identifier,
        generating_software,
        creation_day_of_year,
        creation_year,
        header_size: header_size as u16,
        offset_to_point_data,
        number_of_vlrs,
        point_data_format_id: point_format,
        point_data_record_length: record_len as u16,
        number_of_point_records: point_count.min(u64::from(u32::MAX)) as u32,
        points_by_return: std::array::from_fn(|i| by_return[i].min(u64::from(u32::MAX)) as u32),
        x_scale,
        y_scale,
        z_scale,
        x_offset,
        y_offset,
        z_offset,
        max_x,
        min_x,
        max_y,
        min_y,
        max_z,
        min_z,
    };

    Ok(Noticed { value: LasSnapshot { schema: STDIO_LAS_DOCUMENT_SCHEMA.into(), header, vlrs, points }, notices })
}
//#endregion 🔖️Decode

//#region 🔖️Encode
/// 🎯️ Writes the header its version declares (227 bytes, 235 for 1.3, 375 for 1.4), the VLRs and
/// the points. Header size, offsets, counts, point format and record length are recomputed from the
/// content; every other header field is written verbatim. LAS 1.4 uses point formats 6 and 7 when the
/// snapshot was read from them or needs more than seven returns, else the legacy formats 0-3.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn choose_point_format(points: &[LasPoint]) -> u8 {
    let has_gps = points.iter().any(|p| p.gps_time.is_some());
    let has_rgb = points.iter().any(|p| p.rgb.is_some());
    match (has_gps, has_rgb) {
        (true, true) => 3,
        (false, true) => 2,
        (true, false) => 1,
        (false, false) => 0,
    }
}

/// 🏗️ Encodes `snap` into a real LAS binary buffer: header + VLRs + point records.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn encode_las(snap: &LasSnapshot) -> Result<Vec<u8>, String> {
    let header_size = match snap.header.version_minor {
        3 => off::WAVEFORM_HEADER_LEN,
        4.. => off::EXTENDED_HEADER_LEN,
        _ => off::FIXED_HEADER_LEN,
    };
    let many_returns = snap.points.iter().any(|p| p.return_number > 7 || p.number_of_returns > 7);
    if snap.points.iter().any(|p| p.return_number > 15 || p.number_of_returns > 15) {
        return Err("las: more than 15 returns per pulse cannot be written".into());
    }
    let extended = header_size == off::EXTENDED_HEADER_LEN;
    if many_returns && !extended {
        return Err("las: more than 7 returns per pulse need LAS 1.4".into());
    }
    let format = match extended && (snap.header.point_data_format_id >= 6 || many_returns) {
        true => 6 + u8::from(snap.points.iter().any(|p| p.rgb.is_some())),
        false => choose_point_format(&snap.points),
    };
    let record_len = point_record_min_len(format) as u16;
    let point_count = snap.points.len();
    if point_count as u64 > u64::from(u32::MAX) && !extended {
        return Err("las: more than 4294967295 points need LAS 1.4".into());
    }
    if snap.vlrs.len() as u64 > u64::from(u32::MAX) {
        return Err("las: vlr count exceeds u32 header field".into());
    }
    for v in &snap.vlrs {
        if v.data.len() > u16::MAX as usize {
            return Err("las: vlr data exceeds u16 record_length_after_header field".into());
        }
    }
    let vlr_bytes: usize = snap.vlrs.iter().map(|v| vlr_off::HEADER_LEN + v.data.len()).sum();
    let offset_to_point_data = header_size + vlr_bytes;
    let total_len = offset_to_point_data + point_count * record_len as usize;
    let mut out = vec![0u8; total_len];

    out[0..4].copy_from_slice(b"LASF");
    out[off::VERSION_MAJOR] = snap.header.version_major;
    out[off::VERSION_MINOR] = snap.header.version_minor;
    write_fixed_str(&mut out[off::SYSTEM_IDENTIFIER], &snap.header.system_identifier);
    write_fixed_str(&mut out[off::GENERATING_SOFTWARE], &snap.header.generating_software);
    let mut put = |at: usize, bytes: &[u8]| out[at..at + bytes.len()].copy_from_slice(bytes);
    put(off::CREATION_DAY, &snap.header.creation_day_of_year.to_le_bytes());
    put(off::CREATION_YEAR, &snap.header.creation_year.to_le_bytes());
    put(off::HEADER_SIZE, &(header_size as u16).to_le_bytes());
    put(off::OFFSET_TO_POINT_DATA, &(offset_to_point_data as u32).to_le_bytes());
    put(off::NUMBER_OF_VLRS, &(snap.vlrs.len() as u32).to_le_bytes());
    put(off::POINT_DATA_FORMAT_ID, &[format]);
    put(off::POINT_DATA_RECORD_LENGTH, &record_len.to_le_bytes());
    if format < 6 {
        put(off::NUMBER_OF_POINT_RECORDS, &u32::try_from(point_count).unwrap_or(0).to_le_bytes());
        for (i, count) in snap.header.points_by_return.iter().enumerate() {
            put(off::POINTS_BY_RETURN + i * 4, &count.to_le_bytes());
        }
    } else {
        put(off::GLOBAL_ENCODING, &16u16.to_le_bytes());
    }
    if extended {
        put(off::EXTENDED_POINT_COUNT, &(point_count as u64).to_le_bytes());
        for (i, count) in snap.header.points_by_return.iter().enumerate() {
            put(off::EXTENDED_POINTS_BY_RETURN + i * 8, &u64::from(*count).to_le_bytes());
        }
    }
    let bounds = [snap.header.x_scale, snap.header.y_scale, snap.header.z_scale, snap.header.x_offset, snap.header.y_offset, snap.header.z_offset, snap.header.max_x, snap.header.min_x, snap.header.max_y, snap.header.min_y, snap.header.max_z, snap.header.min_z];
    for (i, value) in bounds.iter().enumerate() {
        put(off::X_SCALE + i * 8, &value.to_le_bytes());
    }

    let mut pos = header_size;
    for v in &snap.vlrs {
        write_fixed_str(&mut out[pos + vlr_off::USER_ID.start..pos + vlr_off::USER_ID.end], &v.user_id);
        out[pos + vlr_off::RECORD_ID..pos + vlr_off::RECORD_ID + 2].copy_from_slice(&v.record_id.to_le_bytes());
        out[pos + vlr_off::RECORD_LENGTH..pos + vlr_off::RECORD_LENGTH + 2].copy_from_slice(&(v.data.len() as u16).to_le_bytes());
        write_fixed_str(&mut out[pos + vlr_off::DESCRIPTION.start..pos + vlr_off::DESCRIPTION.end], &v.description);
        let data_start = pos + vlr_off::HEADER_LEN;
        out[data_start..data_start + v.data.len()].copy_from_slice(&v.data);
        pos = data_start + v.data.len();
    }
    debug_assert_eq!(pos, offset_to_point_data, "vlr walk must land exactly on offset_to_point_data");

    for (rec, p) in out[offset_to_point_data..].chunks_exact_mut(usize::from(record_len)).zip(&snap.points) {
        encode_point(rec, p, format, &snap.header);
    }
    Ok(out)
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn encode_point(rec: &mut [u8], p: &LasPoint, format: u8, header: &LasHeader) {
    let mut put = |at: usize, bytes: &[u8]| rec[at..at + bytes.len()].copy_from_slice(bytes);
    for (i, (value, offset, scale)) in [(p.x, header.x_offset, header.x_scale), (p.y, header.y_offset, header.y_scale), (p.z, header.z_offset, header.z_scale)].into_iter().enumerate() {
        put(i * 4, &(((value - offset) / scale).round() as i32).to_le_bytes());
    }
    put(12, &p.intensity.to_le_bytes());
    let line = (u8::from(p.scan_direction_flag) << 6) | (u8::from(p.edge_of_flight_line) << 7);
    let time = p.gps_time.unwrap_or(0.0).to_le_bytes();
    let color = |put: &mut dyn FnMut(usize, &[u8]), at: usize| {
        let (r, g, b) = p.rgb.unwrap_or((0, 0, 0));
        for (i, channel) in [r, g, b].into_iter().enumerate() {
            put(at + i * 2, &channel.to_le_bytes());
        }
    };
    if format < 6 {
        put(14, &[(p.return_number & 0x07) | ((p.number_of_returns & 0x07) << 3) | line, p.classification, p.scan_angle_rank as u8, p.user_data]);
        put(18, &p.point_source_id.to_le_bytes());
        if matches!(format, 1 | 3) {
            put(20, &time);
        }
        if format >= 2 {
            color(&mut put, if format == 2 { 20 } else { 28 });
        }
    } else {
        put(14, &[p.return_number | (p.number_of_returns << 4), line, p.classification, p.user_data]);
        put(18, &scan_angle_units(p.scan_angle_rank).to_le_bytes());
        put(20, &p.point_source_id.to_le_bytes());
        put(22, &time);
        if format == 7 {
            color(&mut put, 30);
        }
    }
}
//#endregion 🔖️Encode
//#endregion 🔖️Codec

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
