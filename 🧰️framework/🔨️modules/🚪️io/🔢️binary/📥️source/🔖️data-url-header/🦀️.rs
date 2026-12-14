//! 🔖️ Incremental media type and data URL parameter recognition.
use super::{BinarySourceError, hex, invalid, mime, safe};

pub const DATA_URL_HEADER_MAX_BYTES: usize = 4096;

#[derive(Clone, Copy, semio_framework_value::RetireOwned)]
enum HeaderPart { Mime, Parameter, Value, Escape(u8), Done }

/// 📑️ Checks bytes following an already recognized `data:` prefix against a declared MIME type.
#[derive(semio_framework_value::RetireOwned)]
pub struct DataUrlHeader {
    mime: [u8; 128],
    mime_length: usize,
    part: HeaderPart,
    index: usize,
    base64_prefix: bool,
}

impl DataUrlHeader {
    pub fn new(declared_mime: &str) -> Result<Self, BinarySourceError> {
        if declared_mime.len() > 128 || !mime(declared_mime) { return Err(invalid("Invalid binary source contract")); }
        let mut mime = [0; 128];
        mime[..declared_mime.len()].copy_from_slice(declared_mime.as_bytes());
        Ok(Self { mime, mime_length: declared_mime.len(), part: HeaderPart::Mime, index: 0, base64_prefix: true })
    }

    /// ➡️ Advances one admitted byte. The comma returns whether the body is Base64.
    pub fn push(&mut self, byte: u8) -> Result<Option<bool>, BinarySourceError> {
        if !(33..=126).contains(&byte) || byte == b'#' { return Err(invalid("Invalid data URL header")); }
        match self.part {
            HeaderPart::Mime => {
                if matches!(byte, b';' | b',') {
                    if self.index != self.mime_length { return Err(invalid("Data URL media type does not match its declared MIME")); }
                    return Ok(self.end_field(byte, false));
                }
                if !self.mime[..self.mime_length].get(self.index).is_some_and(|wanted| wanted.eq_ignore_ascii_case(&byte)) {
                    return Err(invalid("Data URL media type does not match its declared MIME"));
                }
                self.index += 1;
            }
            HeaderPart::Parameter => {
                if byte == b'=' {
                    if self.index == 0 { return Err(invalid("Invalid data URL parameter")); }
                    self.part = HeaderPart::Value;
                    self.index = 0;
                } else if matches!(byte, b';' | b',') {
                    if !self.base64_prefix || self.index != 6 { return Err(invalid("Invalid data URL parameter")); }
                    if byte != b',' { return Err(invalid("Invalid base64 flag placement")); }
                    return Ok(self.end_field(byte, true));
                } else {
                    if !parameter_key(byte) { return Err(invalid("Invalid data URL parameter")); }
                    self.base64_prefix &= b"base64".get(self.index).is_some_and(|wanted| wanted.eq_ignore_ascii_case(&byte));
                    self.index += 1;
                }
            }
            HeaderPart::Value => {
                if matches!(byte, b';' | b',') {
                    if self.index == 0 { return Err(invalid("Invalid data URL parameter")); }
                    return Ok(self.end_field(byte, false));
                }
                if byte == b'%' { self.part = HeaderPart::Escape(2); }
                else if safe(byte) { self.index = 1; }
                else { return Err(invalid("Invalid parameter value")); }
            }
            HeaderPart::Escape(left) => {
                if hex(byte).is_none() { return Err(invalid("Invalid parameter escape")); }
                if left == 1 { self.part = HeaderPart::Value; self.index = 1; }
                else { self.part = HeaderPart::Escape(left - 1); }
            }
            HeaderPart::Done => return Err(invalid("Data URL header completed")),
        }
        Ok(None)
    }

    fn end_field(&mut self, byte: u8, base64: bool) -> Option<bool> {
        if byte == b',' {
            self.part = HeaderPart::Done;
            Some(base64)
        } else {
            self.part = HeaderPart::Parameter;
            self.index = 0;
            self.base64_prefix = true;
            None
        }
    }
}

fn parameter_key(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == 96 || b"!$&'*+.^_|~-".contains(&byte)
}
