//! 🛰️ Where, when and in which direction a picture or video was captured: EXIF GPS and time, drone XMP attitude, and the
//! location, time and focal length of MP4 and MOV containers. <https://www.cipa.jp/std/documents/e/DC-008-2012_E.pdf>
//! <https://developer.apple.com/documentation/quicktime-file-format> <https://developer.dji.com/>

use super::*;

/// 📦️ Container boxes descended into; deeper nesting is ignored.
const MAX_BOX_DEPTH: u8 = 6;
/// 🗂️ Boxes visited in one container before the walk gives up.
const MAX_BOXES: usize = 4096;
/// 🕰️ Seconds between the QuickTime epoch 1904-01-01 and the Unix epoch.
const QUICKTIME_EPOCH_OFFSET_S: f64 = 2_082_844_800.0;

/// 🧭️ Capture facts; every value is `None` when the file does not state it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CaptureMetadata {
    pub latitude_deg: Option<f64>,
    pub longitude_deg: Option<f64>,
    pub altitude_m: Option<f64>,
    pub horizontal_sigma_m: Option<f64>,
    /// 🧭️ Camera heading clockwise from north, pitch above the horizon (-90 looks straight down) and roll, in degrees.
    pub yaw_deg: Option<f64>,
    pub pitch_deg: Option<f64>,
    pub roll_deg: Option<f64>,
    /// ⏱️ Unix milliseconds; a camera clock without a stated offset is taken as UTC, which keeps the capture order.
    pub captured_at_ms: Option<f64>,
    pub focal_length_35mm: Option<f64>,
}

/// 📅️ Unix milliseconds of a civil UTC date (Howard Hinnant, `days_from_civil`).
fn unix_ms(year: i64, month: i64, day: i64, hour: i64, minute: i64, second: f64) -> Option<f64> {
    (((1..=12).contains(&month)) && (1..=31).contains(&day) && (0..24).contains(&hour) && (0..60).contains(&minute) && (0.0..61.0).contains(&second) && (1..=9999).contains(&year)).then_some(())?;
    let shifted = if month <= 2 { year - 1 } else { year };
    let era = shifted.div_euclid(400);
    let year_of_era = shifted - era * 400;
    let day_of_year = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    let days = era * 146_097 + day_of_era - 719_468;
    Some(((days * 86_400 + hour * 3_600 + minute * 60) as f64 + second) * 1000.0)
}

/// 🔢️ `YYYY:MM:DD HH:MM:SS` (EXIF) or `YYYY-MM-DDTHH:MM:SS` (ISO 8601) with an optional `Z` or `±HH[:]MM` offset.
pub fn parse_capture_time(text: &str) -> Option<f64> {
    let text = text.trim();
    let digits = |from: usize, length: usize| -> Option<i64> {
        let part = text.get(from..from + length)?;
        part.bytes().all(|byte| byte.is_ascii_digit()).then(|| part.parse().ok())?
    };
    let base = unix_ms(digits(0, 4)?, digits(5, 2)?, digits(8, 2)?, digits(11, 2)?, digits(14, 2)?, digits(17, 2)? as f64)?;
    let mut rest = text.get(19..)?;
    let mut fraction = 0.0;
    if let Some(after) = rest.strip_prefix('.') {
        let count = after.bytes().take_while(u8::is_ascii_digit).count();
        fraction = format!("0.{}", after.get(..count.min(9))?).parse::<f64>().unwrap_or(0.0) * 1000.0;
        rest = after.get(count..)?;
    }
    let offset = match rest.bytes().next() {
        Some(sign @ (b'+' | b'-')) => {
            let compact: String = rest.get(1..)?.chars().filter(|character| *character != ':').collect();
            let hours: f64 = compact.get(..2)?.parse().ok()?;
            let minutes: f64 = compact.get(2..4).map_or(Some(0.0), |part| part.parse().ok())?;
            (hours * 60.0 + minutes) * 60_000.0 * if sign == b'+' { 1.0 } else { -1.0 }
        }
        _ => 0.0,
    };
    Some(base + fraction - offset)
}

/// 🌍️ `±DD.DDDD±DDD.DDDD[±AAA.A]/`, the ISO 6709 point QuickTime stores.
pub fn parse_iso6709(text: &str) -> Option<(f64, f64, Option<f64>)> {
    let text = text.trim().trim_end_matches('/');
    let starts: Vec<usize> = text.char_indices().filter(|(_, character)| matches!(character, '+' | '-')).map(|(at, _)| at).collect();
    (starts.len() >= 2 && starts.first() == Some(&0)).then_some(())?;
    let part = |index: usize| -> Option<f64> { text.get(starts[index]..*starts.get(index + 1).unwrap_or(&text.len()))?.parse::<f64>().ok() };
    let (latitude, longitude) = (part(0)?, part(1)?);
    (latitude.abs() <= 90.0 && longitude.abs() <= 180.0).then_some((latitude, longitude, (starts.len() > 2).then(|| part(2)).flatten()))
}

/// 🏷️ The value of `prefix:name` in an XMP packet, written as an attribute or as an element.
fn xmp_value<'a>(packet: &'a str, name: &str) -> Option<&'a str> {
    let at = packet.find(name)?;
    let rest = packet.get(at + name.len()..)?;
    if let Some(attribute) = rest.strip_prefix('=') {
        let quote = attribute.chars().next().filter(|quote| matches!(quote, '"' | '\''))?;
        attribute.get(1..)?.split(quote).next()
    } else {
        rest.strip_prefix('>')?.split('<').next()
    }
}

/// 🚁️ Drone position and gimbal attitude of the XMP packet (DJI keys, then the EXIF XMP keys).
fn read_xmp(photo: &[u8], metadata: &mut CaptureMetadata) {
    let Some(start) = photo.windows(10).position(|window| window == b"<x:xmpmeta") else { return };
    let tail = photo.get(start..).unwrap_or_default();
    let end = tail.windows(12).position(|window| window == b"</x:xmpmeta>").map_or(tail.len().min(65_536), |at| at + 12);
    let Ok(packet) = std::str::from_utf8(tail.get(..end).unwrap_or_default()) else { return };
    let number = |name: &str| xmp_value(packet, name).and_then(|value| value.trim().parse::<f64>().ok()).filter(|value| value.is_finite());
    metadata.yaw_deg = number("drone-dji:GimbalYawDegree");
    metadata.pitch_deg = number("drone-dji:GimbalPitchDegree");
    metadata.roll_deg = number("drone-dji:GimbalRollDegree");
    metadata.latitude_deg = metadata.latitude_deg.or_else(|| number("drone-dji:GpsLatitude").filter(|value| value.abs() <= 90.0));
    metadata.longitude_deg = metadata.longitude_deg.or_else(|| number("drone-dji:GpsLongitude").or_else(|| number("drone-dji:GpsLongtitude")).filter(|value| value.abs() <= 180.0));
    metadata.altitude_m = number("drone-dji:AbsoluteAltitude").or(metadata.altitude_m);
}

/// 📥️ GPS, time and attitude of a JPEG or PNG; damaged input yields what could be read.
pub fn read_capture_metadata(photo: &[u8]) -> CaptureMetadata {
    let mut metadata = CaptureMetadata::default();
    if let Some(tiff) = exif_payload(photo).or_else(|| png_exif_payload(photo)).and_then(Tiff::open) {
        read_exif_capture(&tiff, &mut metadata);
    }
    read_xmp(photo, &mut metadata);
    metadata
}

fn read_exif_capture(tiff: &Tiff<'_>, metadata: &mut CaptureMetadata) {
    let Some(first) = tiff.u32(4) else { return };
    let (mut exif, mut gps) = (None, None);
    for (tag, kind, _, value) in tiff.directory(first as usize) {
        match tag {
            0x8769 => exif = tiff.integer(kind, value),
            0x8825 => gps = tiff.integer(kind, value),
            _ => {}
        }
    }
    if let Some(exif) = exif {
        let (mut time, mut fraction, mut offset) = (None, None, None);
        for (tag, _, count, value) in tiff.directory(exif as usize) {
            match tag {
                0x9003 => time = tiff.text(count, value),
                0x9291 => fraction = tiff.text(count, value),
                0x9011 => offset = tiff.text(count, value),
                _ => {}
            }
        }
        metadata.captured_at_ms = time.and_then(|time| {
            let fraction = fraction.map_or_else(String::new, |digits| format!(".{digits}"));
            parse_capture_time(&format!("{time}{fraction}{}", offset.unwrap_or_default()))
        });
    }
    let Some(gps) = gps else { return };
    let (mut latitude, mut longitude, mut altitude) = (None, None, None);
    let (mut south, mut west, mut below) = (false, false, false);
    let degrees = |count: usize, at: usize| -> Option<f64> {
        (count == 3).then_some(())?;
        let mut total = 0.0;
        for (index, scale) in [1.0, 60.0, 3600.0].into_iter().enumerate() {
            total += tiff.ratio(at.checked_add(index * 8)?)? / scale;
        }
        Some(total)
    };
    for (tag, _, count, value) in tiff.directory(gps as usize) {
        match tag {
            1 => south = tiff.text(count, value).as_deref() == Some("S"),
            2 => latitude = degrees(count, value),
            3 => west = tiff.text(count, value).as_deref() == Some("W"),
            4 => longitude = degrees(count, value),
            5 => below = tiff.bytes.get(value) == Some(&1),
            6 => altitude = tiff.ratio(value),
            0x001F => metadata.horizontal_sigma_m = tiff.ratio(value).filter(|sigma| *sigma > 0.0),
            _ => {}
        }
    }
    let position = latitude.zip(longitude).filter(|(latitude, longitude)| *latitude <= 90.0 && *longitude <= 180.0 && (*latitude, *longitude) != (0.0, 0.0));
    metadata.latitude_deg = position.map(|(value, _)| if south { -value } else { value });
    metadata.longitude_deg = position.map(|(_, value)| if west { -value } else { value });
    metadata.altitude_m = altitude.map(|value| if below { -value } else { value });
}

/// 📦️ The `(kind, payload)` boxes of an ISO base media or QuickTime container.
fn boxes(bytes: &[u8]) -> impl Iterator<Item = ([u8; 4], &[u8])> {
    let mut rest = bytes;
    std::iter::from_fn(move || {
        let header = rest.get(..8)?;
        let mut size = u64::from(u32::from_be_bytes(header[..4].try_into().ok()?));
        let kind: [u8; 4] = header[4..8].try_into().ok()?;
        let mut skip = 8usize;
        if size == 1 {
            size = u64::from_be_bytes(rest.get(8..16)?.try_into().ok()?);
            skip = 16;
        } else if size == 0 {
            size = rest.len() as u64;
        }
        let size = usize::try_from(size).ok().filter(|size| *size >= skip)?;
        let payload = rest.get(skip..size.min(rest.len()))?;
        rest = rest.get(size..).unwrap_or_default();
        Some((kind, payload))
    })
}

#[derive(Default)]
struct Movie {
    keys: Vec<String>,
    values: Vec<(usize, String)>,
    budget: usize,
}

impl Movie {
    fn walk(&mut self, bytes: &[u8], depth: u8, metadata: &mut CaptureMetadata) {
        for (kind, payload) in boxes(bytes) {
            if self.budget == 0 {
                return;
            }
            self.budget -= 1;
            match &kind {
                b"moov" | b"udta" | b"trak" if depth < MAX_BOX_DEPTH => self.walk(payload, depth + 1, metadata),
                b"meta" if depth < MAX_BOX_DEPTH => {
                    let full = payload.get(4..8) != Some(b"hdlr");
                    self.walk(if full { payload.get(4..).unwrap_or_default() } else { payload }, depth + 1, metadata);
                }
                b"mvhd" => {
                    let seconds = match payload.first() {
                        Some(1) => payload.get(4..12).and_then(|raw| raw.try_into().ok()).map(u64::from_be_bytes),
                        _ => payload.get(4..8).and_then(|raw| raw.try_into().ok()).map(|raw| u64::from(u32::from_be_bytes(raw))),
                    };
                    let unix = seconds.map(|seconds| seconds as f64 - QUICKTIME_EPOCH_OFFSET_S).filter(|seconds| *seconds > 0.0);
                    metadata.captured_at_ms = metadata.captured_at_ms.or(unix.map(|seconds| seconds * 1000.0));
                }
                [0xA9, b'x', b'y', b'z'] => {
                    if let Some(text) = payload.get(4..).and_then(|raw| std::str::from_utf8(raw).ok()) {
                        apply_location(text, metadata);
                    }
                }
                b"keys" => {
                    let mut entries = payload.get(8..).unwrap_or_default();
                    while entries.len() >= 8 && self.keys.len() < 256 {
                        let size = u32::from_be_bytes([entries[0], entries[1], entries[2], entries[3]]) as usize;
                        let Some(name) = entries.get(8..size) else { break };
                        self.keys.push(String::from_utf8_lossy(name).into_owned());
                        entries = entries.get(size..).unwrap_or_default();
                    }
                }
                b"ilst" => {
                    for (index, item) in boxes(payload).take(256) {
                        let data = boxes(item).find(|(kind, _)| kind == b"data").map(|(_, data)| data);
                        let Some((class, value)) = data.and_then(|data| Some((data.get(..4)?, data.get(8..)?))) else { continue };
                        let text = match class {
                            [0, 0, 0, 1] => String::from_utf8_lossy(value).into_owned(),
                            [0, 0, 0, 23] => value.try_into().map(|raw| f32::from_be_bytes(raw).to_string()).unwrap_or_default(),
                            [0, 0, 0, 21 | 22] => value.iter().fold(0u64, |total, byte| (total << 8) | u64::from(*byte)).to_string(),
                            _ => continue,
                        };
                        self.values.push((u32::from_be_bytes(index) as usize, text));
                    }
                }
                _ => {}
            }
        }
    }
}

fn apply_location(text: &str, metadata: &mut CaptureMetadata) {
    if let Some((latitude, longitude, altitude)) = parse_iso6709(text) {
        metadata.latitude_deg = Some(latitude);
        metadata.longitude_deg = Some(longitude);
        metadata.altitude_m = altitude.or(metadata.altitude_m);
    }
}

/// 🎥️ Location, creation time and 35 mm equivalent focal length of an MP4 or MOV file.
pub fn read_video_capture_metadata(video: &[u8]) -> CaptureMetadata {
    let mut metadata = CaptureMetadata::default();
    let mut movie = Movie { budget: MAX_BOXES, ..Movie::default() };
    movie.walk(video, 0, &mut metadata);
    for (index, value) in &movie.values {
        match index.checked_sub(1).and_then(|at| movie.keys.get(at)).map(String::as_str) {
            Some("com.apple.quicktime.location.ISO6709") => apply_location(value, &mut metadata),
            Some("com.apple.quicktime.location.accuracy.horizontal") => metadata.horizontal_sigma_m = value.parse().ok(),
            Some("com.apple.quicktime.creationdate") => metadata.captured_at_ms = parse_capture_time(value).or(metadata.captured_at_ms),
            Some("com.apple.quicktime.camera.focal_length.35mm_equivalent") => metadata.focal_length_35mm = value.parse().ok().filter(|millimetres| *millimetres > 0.0),
            _ => {}
        }
    }
    metadata
}

/// 🚫️ Name of a still format no decoder here reads, from its signature.
pub fn unsupported_still_format(bytes: &[u8]) -> Option<&'static str> {
    let brand = bytes.get(4..12).unwrap_or_default();
    match bytes {
        _ if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") => Some("WebP"),
        _ if brand.starts_with(b"ftyp") && [b"heic", b"heix", b"hevc", b"mif1", b"msf1"].iter().any(|tag| brand.ends_with(*tag)) => Some("HEIC"),
        _ if brand.starts_with(b"ftyp") && brand.ends_with(b"avif") => Some("AVIF"),
        _ if bytes.starts_with(b"II*\0") || bytes.starts_with(b"MM\0*") => Some("TIFF"),
        _ if bytes.starts_with(b"GIF8") => Some("GIF"),
        _ if bytes.starts_with(b"BM") => Some("BMP"),
        _ => None,
    }
}

#[cfg(test)]
#[path = "../../🧪️tests/🔬️capture-metadata/🦀️.rs"]
mod tests;
