//! 📡️ Finds the first data URI separator and recognizes its encoding in bounded borrowed turns.
const PREFIX: &str = "data:";
const BASE64: &[u8] = b";base64";
const PAGE: usize = 4096;

/// 🌐️ Borrows the contents following the RFC 3986 case-insensitive scheme.
pub fn strip_scheme(uri: &str) -> Option<&str> {
    let (scheme, rest) = uri.split_at_checked(PREFIX.len())?;
    scheme.eq_ignore_ascii_case(PREFIX).then_some(rest)
}

/// 📡️ Recognizes embedded data without inspecting or allocating its payload.
pub fn has_scheme(uri: &str) -> bool { strip_scheme(uri).is_some() }

/// 🏷️ Borrows the media header before a terminal case-insensitive base64 marker.
pub fn strip_base64_marker(header: &str) -> Option<&str> {
    let (media, marker) = header.split_at_checked(header.len().checked_sub(BASE64.len())?)?;
    marker.as_bytes().eq_ignore_ascii_case(BASE64).then_some(media)
}

/// 🔤️ The encoding of bytes following the first comma.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DataUriEncoding { Base64, Percent }

/// 📏️ The payload starts at a UTF-8 boundary of the original URI.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DataUriLayout {
    pub payload_start: usize,
    pub encoding: DataUriEncoding,
}

/// 🚦️ Reports a refused URI without retaining a dynamic diagnostic.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DataUriError { WrongScheme, MissingSeparator, SourceChanged }

impl std::fmt::Display for DataUriError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(match self {
            Self::WrongScheme => "not a data: uri",
            Self::MissingSeparator => "data uri missing ',' separator",
            Self::SourceChanged => "data uri original source changed",
        })
    }
}

/// 🧾️ Reports the exact number of header bytes inspected in this turn.
pub struct DataUriHeaderStep {
    pub scanned: usize,
    pub result: Result<Option<DataUriLayout>, DataUriError>,
}

/// 🧭️ Holds a stable original header position and a constant-size encoding suffix recognizer.
pub struct DataUriHeader {
    pointer: usize,
    length: usize,
    position: usize,
    matched: usize,
    ready: Option<DataUriLayout>,
}

impl DataUriHeader {
    /// 🔗️ Starts after the fixed scheme prefix.
    pub fn start(uri: &str) -> Result<Self, DataUriError> {
        if !has_scheme(uri) {
            return Err(DataUriError::WrongScheme);
        }
        Ok(Self {
            pointer: uri.as_ptr() as usize,
            length: uri.len(),
            position: PREFIX.len(),
            matched: 0,
            ready: None,
        })
    }

    /// ⏱️ Examines at most one page and never revisits the part of the header already scanned.
    pub fn advance(&mut self, uri: &str, maximum: usize) -> DataUriHeaderStep {
        if self.pointer != uri.as_ptr() as usize || self.length != uri.len() {
            return DataUriHeaderStep { scanned: 0, result: Err(DataUriError::SourceChanged) };
        }
        if self.ready.is_some() {
            return DataUriHeaderStep { scanned: 0, result: Ok(self.ready) };
        }
        let start = self.position;
        let end = start + maximum.min(PAGE).min(self.length - start);
        while self.position < end {
            let byte = uri.as_bytes()[self.position];
            self.position += 1;
            if byte == b',' {
                let encoding = if self.matched == BASE64.len() { DataUriEncoding::Base64 } else { DataUriEncoding::Percent };
                self.ready = Some(DataUriLayout { payload_start: self.position, encoding });
                break;
            }
            if BASE64.get(self.matched).is_some_and(|expected| expected.eq_ignore_ascii_case(&byte)) {
                self.matched += 1;
            } else {
                self.matched = usize::from(byte == BASE64[0]);
            }
        }
        let result = if self.ready.is_none() && self.position == self.length {
            Err(DataUriError::MissingSeparator)
        } else {
            Ok(self.ready)
        };
        DataUriHeaderStep { scanned: self.position - start, result }
    }
}

#[path = "🧩️payload/🦀️.rs"]
mod payload;
pub use payload::{DataUriPayloadDecoder, DataUriPayloadError};

pub(super) fn visit_data_payload(text: &str, encoding: DataUriEncoding, mut visit: impl FnMut(u8)) -> Result<(), DataUriPayloadError> {
    let mut decoder = DataUriPayloadDecoder::new(encoding);
    for input in text.bytes() {
        if let Some(byte) = decoder.push(input)? {
            visit(byte);
        }
    }
    decoder.finish()
}

pub(super) fn data_uri_payload(uri: &str) -> Result<(&str, DataUriEncoding), DataUriError> {
    let mut header = DataUriHeader::start(uri)?;
    loop {
        if let Some(layout) = header.advance(uri, usize::MAX).result? {
            return Ok((&uri[layout.payload_start..], layout.encoding));
        }
    }
}

/// 🧪️ Checks the embedded payload syntax without allocating its decoded bytes.
pub fn is_valid_data_uri(uri: &str) -> bool {
    data_uri_payload(uri).is_ok_and(|(payload, encoding)| visit_data_payload(payload, encoding, |_| {}).is_ok())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
/// 🧮️ Identifies why a bounded data URI could not be decoded.
pub enum DataUriLimitError {
    ExceedsLimit,
    AllocationFailed,
}

/// 🧮️ Refuses a valid payload over the package limit before allocating. Malformed payloads remain unresolved.
pub fn decode_data_uri_at_most(uri: &str, maximum: usize) -> Result<Option<Vec<u8>>, DataUriLimitError> {
    let Ok((payload, encoding)) = data_uri_payload(uri) else { return Ok(None); };
    let upper = match encoding {
        DataUriEncoding::Base64 => payload.len() / 4 * 3 + 3,
        DataUriEncoding::Percent => payload.len(),
    };
    let capacity = if upper <= maximum {
        upper
    } else {
        let mut count = 0;
        if visit_data_payload(payload, encoding, |_| count += 1).is_err() {
            return Ok(None);
        }
        if count > maximum {
            return Err(DataUriLimitError::ExceedsLimit);
        }
        count
    };
    let mut output = Vec::new();
    output.try_reserve_exact(capacity).map_err(|_| DataUriLimitError::AllocationFailed)?;
    if visit_data_payload(payload, encoding, |byte| output.push(byte)).is_err() {
        return Ok(None);
    }
    Ok(Some(output))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
