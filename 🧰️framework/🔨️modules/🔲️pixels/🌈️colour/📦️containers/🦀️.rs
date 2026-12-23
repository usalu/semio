//! 📦️ Where PNG (`iCCP`), JPEG (`APP2`), TIFF (tag 34675) and WebP (`ICCP`) keep a profile.

use crate::{ColourRefusal, MAXIMUM_PROFILE_BYTES};

/// 🧾️ A profile and whether the image it belongs to stores grey samples.
#[derive(Debug, PartialEq, Eq)]
pub struct Embedded {
    pub profile: Vec<u8>,
    pub grey: bool,
}

/// 🔎️ The profile embedded in a PNG, JPEG, TIFF or WebP file; other bytes carry none.
pub fn embedded_profile(file: &[u8]) -> Result<Option<Embedded>, ColourRefusal> {
    let found = if file.starts_with(&[137, 80, 78, 71, 13, 10, 26, 10]) {
        png(file)?
    } else if file.starts_with(&[255, 216, 255]) {
        jpeg(file)?
    } else if file.starts_with(b"II*\0") || file.starts_with(b"MM\0*") {
        tiff(file)?
    } else if file.starts_with(b"RIFF") && file.get(8..12) == Some(b"WEBP") {
        webp(file)?
    } else {
        None
    };
    match found {
        Some(embedded) if embedded.profile.len() > MAXIMUM_PROFILE_BYTES => Err(ColourRefusal::Damaged),
        other => Ok(other),
    }
}

fn png(file: &[u8]) -> Result<Option<Embedded>, ColourRefusal> {
    let (mut at, mut grey) = (8, false);
    while let Some(header) = file.get(at..at + 8) {
        let length = u32::from_be_bytes([header[0], header[1], header[2], header[3]]) as usize;
        let Some(data) = file.get(at + 8..(at + 8).saturating_add(length)) else { break };
        match &header[4..] {
            b"IHDR" => grey = matches!(data.get(9), Some(0 | 4)),
            b"iCCP" => {
                let name = data.iter().take(80).position(|&byte| byte == 0).ok_or(ColourRefusal::Damaged)?;
                let stream = data.get(name + 2..).filter(|stream| data[name + 1] == 0 && stream.len() > 6 && stream[0] & 15 == 8).ok_or(ColourRefusal::Damaged)?;
                let profile = semio_framework_deflate::inflate(&stream[2..stream.len() - 4], MAXIMUM_PROFILE_BYTES).map_err(|_| ColourRefusal::Damaged)?;
                return Ok(Some(Embedded { profile, grey }));
            }
            b"IDAT" => break,
            _ => {}
        }
        at += length + 12;
    }
    Ok(None)
}

fn jpeg(file: &[u8]) -> Result<Option<Embedded>, ColourRefusal> {
    let (mut at, mut grey, mut total) = (2, false, 0);
    let mut parts: Vec<Option<&[u8]>> = Vec::new();
    while file.get(at) == Some(&255) {
        let Some(&marker) = file.get(at + 1) else { break };
        if marker == 255 {
            at += 1;
            continue;
        }
        if marker == 1 || (208..=216).contains(&marker) {
            at += 2;
            continue;
        }
        if marker == 217 || marker == 218 {
            break;
        }
        let Some(length) = file.get(at + 2..at + 4).map(|b| usize::from(u16::from_be_bytes([b[0], b[1]]))) else { break };
        let Some(data) = file.get(at + 4..at + 2 + length.max(2)) else { break };
        if (192..=207).contains(&marker) && !matches!(marker, 196 | 200 | 204) {
            grey = data.get(5) == Some(&1);
        }
        if let Some(part) = data.strip_prefix(b"ICC_PROFILE\0").filter(|part| marker == 226 && part.len() >= 2) {
            let (index, count) = (usize::from(part[0]), usize::from(part[1]));
            if index == 0 || index > count || (total != 0 && total != count) {
                return Err(ColourRefusal::Damaged);
            }
            total = count;
            parts.resize(count, None);
            parts[index - 1] = Some(&part[2..]);
        }
        at += 2 + length.max(2);
    }
    if total == 0 {
        return Ok(None);
    }
    let parts: Vec<&[u8]> = parts.into_iter().collect::<Option<_>>().ok_or(ColourRefusal::Damaged)?;
    Ok(Some(Embedded { profile: parts.concat(), grey }))
}

fn tiff(file: &[u8]) -> Result<Option<Embedded>, ColourRefusal> {
    let little = file[0] == b'I';
    let short = |at: usize| file.get(at..at + 2).map(|b| if little { u16::from_le_bytes([b[0], b[1]]) } else { u16::from_be_bytes([b[0], b[1]]) });
    let long = |at: usize| file.get(at..at + 4).map(|b| if little { u32::from_le_bytes([b[0], b[1], b[2], b[3]]) } else { u32::from_be_bytes([b[0], b[1], b[2], b[3]]) });
    let Some(directory) = long(4).map(|at| at as usize) else { return Ok(None) };
    let (mut grey, mut place) = (false, None);
    for index in 0..usize::from(short(directory).unwrap_or(0)) {
        let at = directory.saturating_add(2 + index * 12);
        match short(at) {
            Some(262) => grey = matches!(short(at + 8), Some(0 | 1)),
            Some(34675) => place = Some((long(at + 4).ok_or(ColourRefusal::Damaged)? as usize, long(at + 8).ok_or(ColourRefusal::Damaged)? as usize)),
            _ => {}
        }
    }
    let Some((count, offset)) = place else { return Ok(None) };
    let profile = offset.checked_add(count).filter(|_| count <= MAXIMUM_PROFILE_BYTES).and_then(|end| file.get(offset..end)).ok_or(ColourRefusal::Damaged)?;
    Ok(Some(Embedded { profile: profile.to_vec(), grey }))
}

fn webp(file: &[u8]) -> Result<Option<Embedded>, ColourRefusal> {
    let mut at = 12;
    while let Some(header) = file.get(at..at + 8) {
        let length = u32::from_le_bytes([header[4], header[5], header[6], header[7]]) as usize;
        if &header[..4] == b"ICCP" {
            let profile = file.get(at + 8..(at + 8).saturating_add(length)).ok_or(ColourRefusal::Damaged)?;
            return Ok(Some(Embedded { profile: profile.to_vec(), grey: false }));
        }
        at = at.saturating_add(8 + length + (length & 1));
    }
    Ok(None)
}
