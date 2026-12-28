//! 🧩️ A fixed byte decoder shared by synchronous and retained glTF resource reads.
use super::DataUriEncoding;
use super::super::B64_TABLE;

const B64_VALUES: [u8; 256] = {
    let mut values = [0xffu8; 256];
    let mut index = 0;
    while index < B64_TABLE.len() {
        values[B64_TABLE[index] as usize] = index as u8;
        index += 1;
    }
    values
};

/// 🚦️ Reports a refused data byte with no heap-owned diagnostic.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DataUriPayloadError { Base64(u8), Percent }

impl std::fmt::Display for DataUriPayloadError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(match self {
            Self::Base64(_) => "invalid base64 character",
            Self::Percent => "invalid percent escape",
        })
    }
}

/// 🔤️ Carries a partial base64 group or percent escape across arbitrary source boundaries.
#[derive(Clone, Copy)]
pub struct DataUriPayloadDecoder {
    encoding: DataUriEncoding,
    bits: u8,
    accumulator: u16,
    escape: u8,
}

impl DataUriPayloadDecoder {
    pub const fn new(encoding: DataUriEncoding) -> Self {
        Self { encoding, bits: 0, accumulator: 0, escape: 0 }
    }

    /// 📥️ Consumes one wire byte and yields at most one decoded byte.
    pub fn push(&mut self, byte: u8) -> Result<Option<u8>, DataUriPayloadError> {
        match self.encoding {
            DataUriEncoding::Base64 => self.push_base64(byte),
            DataUriEncoding::Percent => self.push_percent(byte),
        }
    }

    /// 🛬️ Checks the original payload boundary for an incomplete percent triplet.
    pub fn finish(&self) -> Result<(), DataUriPayloadError> {
        if self.escape == 0 { Ok(()) } else { Err(DataUriPayloadError::Percent) }
    }

    fn push_base64(&mut self, byte: u8) -> Result<Option<u8>, DataUriPayloadError> {
        if byte == b'=' || byte.is_ascii_whitespace() {
            return Ok(None);
        }
        let value = B64_VALUES[byte as usize];
        if value == 0xff {
            return Err(DataUriPayloadError::Base64(byte));
        }
        self.accumulator = (self.accumulator << 6) | u16::from(value);
        self.bits += 6;
        if self.bits < 8 {
            return Ok(None);
        }
        self.bits -= 8;
        let output = (self.accumulator >> self.bits) as u8;
        self.accumulator &= (1 << self.bits) - 1;
        Ok(Some(output))
    }

    fn push_percent(&mut self, byte: u8) -> Result<Option<u8>, DataUriPayloadError> {
        if self.escape == 0 {
            if byte == b'%' {
                self.escape = 1;
                return Ok(None);
            }
            return Ok(Some(byte));
        }
        let digit = match byte {
            b'0'..=b'9' => byte - b'0',
            b'a'..=b'f' => byte - b'a' + 10,
            b'A'..=b'F' => byte - b'A' + 10,
            _ => return Err(DataUriPayloadError::Percent),
        };
        if self.escape == 1 {
            self.accumulator = u16::from(digit);
            self.escape = 2;
            Ok(None)
        } else {
            self.escape = 0;
            Ok(Some((self.accumulator as u8) * 16 + digit))
        }
    }
}
