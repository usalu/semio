//! 🔣️ Reads bounded prefixed UTF-8, decimal text, or standard Base64 directly from its borrowed source.

use super::{TextReadIdentity, ValueError, ValueRefusalKind};

/// 🪪️ Identifies the representation, prefix, and complete original payload of an indexed view.
pub type IndexedTextIdentity = TextReadIdentity;

#[derive(Clone, Copy)]
enum Payload<'a> {
    Text(&'a str),
    Decimal(&'a str),
    Base64(&'a [u8]),
}

/// 🔎️ Projects a serialized byte at its original index without materializing the encoded text.
#[derive(Clone, Copy)]
pub struct IndexedText<'a> {
    prefix: &'a str,
    payload: Payload<'a>,
    length: usize,
}

impl<'a> IndexedText<'a> {
    fn new(prefix: &'a str, payload: Payload<'a>, bytes: usize, limit: usize) -> Result<Self, ValueError> {
        let length = prefix.len().checked_add(bytes).filter(|length| *length <= limit).ok_or_else(text_limit)?;
        Ok(Self { prefix, payload, length })
    }

    /// 🏷️ Joins a prefix and an original UTF-8 payload.
    pub fn prefixed(prefix: &'a str, text: &'a str, limit: usize) -> Result<Self, ValueError> {
        Self::new(prefix, Payload::Text(text), text.len(), limit)
    }

    /// 🔢️ Reads decimal digits with an optional leading minus verified as the bytes are consumed.
    pub fn decimal(prefix: &'a str, text: &'a str, limit: usize) -> Result<Self, ValueError> {
        if text.is_empty() || text == "-" {
            return Err(invalid_decimal());
        }
        Self::new(prefix, Payload::Decimal(text), text.len(), limit)
    }

    /// 📦️ Projects the standard padded Base64 encoding of the original octets.
    pub fn base64(prefix: &'a str, bytes: &'a [u8], limit: usize) -> Result<Self, ValueError> {
        let length = bytes.len().div_ceil(3).checked_mul(4).ok_or_else(text_limit)?;
        Self::new(prefix, Payload::Base64(bytes), length, limit)
    }

    /// 📏️ Reports the full projected byte extent, including the prefix.
    pub fn len(self) -> usize {
        self.length
    }

    /// 🫙️ Reports whether the prefix and payload project zero bytes.
    pub fn is_empty(self) -> bool {
        self.length == 0
    }

    /// 🧾️ Identifies this original view for a resumable cursor.
    pub fn identity(self) -> IndexedTextIdentity {
        let (kind, bytes) = match self.payload {
            Payload::Text(value) => (0, value.as_bytes()),
            Payload::Decimal(value) => (1, value.as_bytes()),
            Payload::Base64(value) => (2, value),
        };
        (4, self.prefix.as_ptr() as usize, self.prefix.len(), bytes.as_ptr() as usize, bytes.len(), kind)
    }

    pub(super) fn view_identity(self) -> TextReadIdentity {
        self.identity()
    }

    /// 📍️ Reads one output byte using at most two payload octets.
    pub fn byte_at(self, index: usize) -> Result<Option<u8>, ValueError> {
        if index >= self.length {
            return Ok(None);
        }
        if let Some(byte) = self.prefix.as_bytes().get(index) {
            return Ok(Some(*byte));
        }
        let offset = index - self.prefix.len();
        let byte = match self.payload {
            Payload::Text(text) => text.as_bytes()[offset],
            Payload::Decimal(text) => {
                let byte = text.as_bytes()[offset];
                if !(byte.is_ascii_digit() || (offset == 0 && byte == b'-')) {
                    return Err(invalid_decimal());
                }
                byte
            }
            Payload::Base64(bytes) => base64_byte(bytes, offset),
        };
        Ok(Some(byte))
    }
}

fn base64_byte(bytes: &[u8], offset: usize) -> u8 {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let group = offset / 4 * 3;
    let sextet = match offset % 4 {
        0 => bytes[group] >> 2,
        1 => (bytes[group] & 3) << 4 | bytes.get(group + 1).copied().unwrap_or(0) >> 4,
        2 => {
            let Some(&next) = bytes.get(group + 1) else { return b'=' };
            (next & 15) << 2 | bytes.get(group + 2).copied().unwrap_or(0) >> 6
        }
        _ => {
            let Some(&last) = bytes.get(group + 2) else { return b'=' };
            last & 63
        }
    };
    ALPHABET[sextet as usize]
}

fn text_limit() -> ValueError {
    ValueError::literal(ValueRefusalKind::InvalidValue, "indexed text exceeds its original byte limit")
}

fn invalid_decimal() -> ValueError {
    ValueError::literal(ValueRefusalKind::InvalidValue, "indexed decimal text contains an invalid byte")
}
