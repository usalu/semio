//! 🖼️ Which values of an audited call are pictures, and the record that stands in their place. Nothing else is left out.
//!
//! 🧭️ A picture is a PNG or JPEG file that is complete, decodes, and has nothing behind its end except further JPEG
//! pictures (multi-picture photos), given as a whole `data:image/…;base64,` URL or as a byte list. Everything else stays.

use semio_framework_io_base64::base64_standard_decode;
use semio_framework_pixels::image_decoding::{decode_encoded_blocking, EncodedDecodeLimits};
use semio_os_kernel::{ByteTreeJob, BYTE_CHUNK_BYTES};
use serde_json::Value;

use super::{redact_input, GatewayError};

const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";
const JPEG_SIGNATURE: &[u8] = &[0xff, 0xd8, 0xff];
const DATA_URL_HEADERS: [(&str, &str); 2] = [("image/png", "data:image/png;base64,"), ("image/jpeg", "data:image/jpeg;base64,")];

/// 🏁️ Where the PNG at the start of `bytes` ends: behind its empty `IEND` chunk.
fn png_end(bytes: &[u8]) -> Option<usize> {
    let mut at = PNG_SIGNATURE.len();
    loop {
        let size = u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?) as usize;
        let end = at.checked_add(12)?.checked_add(size)?;
        if end > bytes.len() {
            return None;
        }
        if &bytes[at + 4..at + 8] == b"IEND" {
            return (size == 0).then_some(end);
        }
        at = end;
    }
}

/// 🏁️ Where the JPEG at the start of `bytes` ends: behind its first end-of-image marker.
fn jpeg_end(bytes: &[u8]) -> Option<usize> {
    let mut at = 2;
    loop {
        if *bytes.get(at)? != 0xff {
            return None;
        }
        match *bytes.get(at + 1)? {
            0xff => at += 1,
            0xd9 => return Some(at + 2),
            0x01 | 0xd0..=0xd7 => at += 2,
            0x00 | 0xd8 => return None,
            marker => {
                let size = usize::from(u16::from_be_bytes([*bytes.get(at + 2)?, *bytes.get(at + 3)?]));
                if size < 2 {
                    return None;
                }
                at += 2 + size;
                if marker == 0xda {
                    at += bytes.get(at..)?.windows(2).position(|pair| pair[0] == 0xff && !matches!(pair[1], 0x00 | 0xd0..=0xd7))?;
                }
            }
        }
    }
}

fn decodes(bytes: &[u8]) -> bool {
    decode_encoded_blocking(bytes.to_vec(), EncodedDecodeLimits::MAXIMUM, &|| false).is_ok()
}

/// 🔎️ The media type of bytes that are a picture and nothing else; a matching signature alone is not enough.
fn picture_media_type(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(PNG_SIGNATURE) {
        return (png_end(bytes) == Some(bytes.len()) && decodes(bytes)).then_some("image/png");
    }
    let mut rest = bytes;
    loop {
        if !rest.starts_with(JPEG_SIGNATURE) {
            return None;
        }
        let end = jpeg_end(rest)?;
        if !rest.get(..end).is_some_and(decodes) {
            return None;
        }
        rest = &rest[end..];
        if rest.is_empty() {
            return Some("image/jpeg");
        }
    }
}

/// 🔗️ The reference of a byte file, the `root` a document names it by.
fn file_reference(bytes: &[u8]) -> Option<(String, u64)> {
    let mut tree = ByteTreeJob::new(bytes.len() as u64).ok()?;
    for chunk in bytes.chunks(BYTE_CHUNK_BYTES) {
        tree.push(chunk).ok()?;
    }
    let (reference, _) = tree.finish().ok()?;
    Some((reference.root_hex(), reference.byte_size))
}

struct Picture {
    media_type: &'static str,
    byte_size: usize,
    hash: String,
    clean_root: String,
    clean_byte_size: u64,
}

impl Picture {
    fn read(bytes: &[u8]) -> Option<Self> {
        let media_type = picture_media_type(bytes)?;
        let (clean_root, clean_byte_size) = file_reference(&semio_framework_pixels::remove_image_metadata(bytes))?;
        Some(Self { media_type, byte_size: bytes.len(), hash: framework_hash::hash_bytes(bytes), clean_root, clean_byte_size })
    }

    fn from_data_url(text: &str) -> Option<Self> {
        let (media_type, payload) = DATA_URL_HEADERS.iter().find_map(|(media_type, header)| Some((*media_type, text.strip_prefix(header)?)))?;
        Self::read(&base64_standard_decode(payload).ok()?).filter(|picture| picture.media_type == media_type)
    }

    fn from_byte_list(items: &[Value]) -> Option<Self> {
        let bytes = items.iter().map(|item| item.as_u64().and_then(|number| u8::try_from(number).ok())).collect::<Option<Vec<u8>>>()?;
        Self::read(&bytes)
    }

    fn record(&self, form: &str) -> Value {
        serde_json::json!({ "omittedPicture": { "form": form, "mediaType": self.media_type, "byteSize": self.byte_size, "blake3": self.hash, "privateMetadata": "leftOut", "cleanCopy": { "root": self.clean_root, "byteSize": self.clean_byte_size } } })
    }

    fn note(&self) -> String {
        format!("«picture {}, {} bytes, blake3 {}, private metadata left out, clean copy {} of {} bytes»", self.media_type, self.byte_size, self.hash, self.clean_root, self.clean_byte_size)
    }
}

/// 🧾️ The record for a value that is a picture as a whole; `None` for everything else.
pub(super) fn picture_record(value: &Value) -> Option<Value> {
    match value {
        Value::String(text) => Picture::from_data_url(text).map(|picture| picture.record("dataUrl")),
        Value::Array(items) => Picture::from_byte_list(items).map(|picture| picture.record("byteList")),
        _ => None,
    }
}

/// ✂️ Length and note of the picture a text quotes at its start, as a data URL or as a byte list.
fn quoted_picture(text: &str) -> Option<(usize, String)> {
    if let Some((_, header)) = DATA_URL_HEADERS.iter().find(|(_, header)| text.starts_with(header)) {
        let payload = &text.as_bytes()[header.len()..];
        let mut length = payload.iter().take_while(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'/')).count();
        length += payload[length..].iter().take(2).take_while(|byte| **byte == b'=').count();
        let end = header.len() + length;
        return Some((end, Picture::from_data_url(&text[..end])?.note()));
    }
    let list = text.strip_prefix('[')?;
    let end = list.bytes().position(|byte| !matches!(byte, b'0'..=b'9' | b',' | b' '))?;
    if list.as_bytes()[end] != b']' {
        return None;
    }
    let items = serde_json::from_str::<Vec<Value>>(&text[..end + 2]).ok()?;
    Some((end + 2, Picture::from_byte_list(&items)?.note()))
}

/// 🤐️ An error message that may quote the refused input: only the quoted pictures are replaced.
pub fn redact_message(message: String) -> String {
    let mut redacted = String::new();
    let mut kept = 0;
    let mut at = 0;
    while at < message.len() {
        if matches!(message.as_bytes()[at], b'd' | b'[') {
            if let Some((length, note)) = quoted_picture(&message[at..]) {
                redacted.push_str(&message[kept..at]);
                redacted.push_str(&note);
                at += length;
                kept = at;
                continue;
            }
        }
        at += 1;
    }
    if kept == 0 {
        return message;
    }
    redacted.push_str(&message[kept..]);
    redacted
}

fn redact_quotes(value: Value) -> Value {
    match value {
        Value::String(text) => Value::String(redact_message(text)),
        Value::Array(items) => Value::Array(items.into_iter().map(redact_quotes).collect()),
        Value::Object(map) => Value::Object(map.into_iter().map(|(key, value)| (key, redact_quotes(value))).collect()),
        other => other,
    }
}

/// 🚧️ A gateway error as the audit lane stores it: pictures in its message and details replaced, all else in full.
pub fn redact_error(mut error: GatewayError) -> GatewayError {
    error.message = redact_message(error.message);
    error.details = redact_quotes(redact_input(&error.details, &[]));
    error
}
