//! 🗂️ The range and resource ceiling of a browser file represented as base64.

use super::{IMPORT_FILE_BYTES, IMPORT_PAYLOAD_BYTES, Refusal};
pub use semio_framework_io_base64::{Base64Control, Base64ControlError, Base64DecodeCursor, Base64DecodeReceipt, Base64DecodeState, Base64Input};
use semio_framework_io_base64::Base64InputRange;

/// 📐️ A base64 upload retains its original transport and borrows just its encoded body.
pub struct FileBase64<'a> {
    payload: &'a str,
    range: Base64InputRange,
}

impl<'a> FileBase64<'a> {
    /// 🔍️ Classifies a data URL before decoding or allocating its file bytes.
    pub fn from_payload(payload: &'a str) -> Result<Option<Self>, Refusal> {
        if payload.len() > IMPORT_PAYLOAD_BYTES { return Err(Refusal::TooLarge); }
        let Some(rest) = payload.strip_prefix("data:") else { return Ok(None); };
        let (header, body) = rest.split_once(',').ok_or(Refusal::Unreadable)?;
        if !header.ends_with(";base64") { return Ok(None); }
        let unprefixed = body.trim_start();
        let body = unprefixed.trim_end();
        let start = payload.len() - unprefixed.len();
        Ok(Some(Self { payload, range: Base64InputRange { start, end: start + body.len() } }))
    }

    /// 📏️ The decoded extent, with the original terminal quartet and padding checked.
    pub fn decoded_len(&self) -> Result<usize, Refusal> {
        let body = &self.payload.as_bytes()[self.range.start..self.range.end];
        if body.is_empty() { return Ok(0); }
        if !body.len().is_multiple_of(4) { return Err(Refusal::Unreadable); }
        let start = body.len() - 4;
        let (_, tail) = semio_framework_io_base64::decode_standard_quad(
            body[start..].try_into().unwrap(), start, true,
        ).map_err(|_| Refusal::Unreadable)?;
        Ok(start / 4 * 3 + tail)
    }

    /// 📥️ Decodes the requested byte interval from its covering quartets, without reading intervening mesh data.
    pub fn read_range(&self, range: std::ops::Range<usize>) -> Result<Vec<u8>, Refusal> {
        if range.start > range.end || range.end > self.decoded_len()? { return Err(Refusal::Unreadable); }
        let mut output = Vec::new();
        if range.is_empty() { return Ok(output); }
        output.try_reserve_exact(range.len()).map_err(|_| Refusal::TooLarge)?;
        let body = &self.payload.as_bytes()[self.range.start..self.range.end];
        for group in range.start / 3..range.end.div_ceil(3) {
            let at = group * 4;
            let (decoded, count) = semio_framework_io_base64::decode_standard_quad(
                body[at..at + 4].try_into().unwrap(), at, at + 4 == body.len(),
            ).map_err(|_| Refusal::Unreadable)?;
            let base = group * 3;
            let start = range.start.saturating_sub(base);
            let end = (range.end - base).min(count);
            output.extend_from_slice(&decoded[start..end]);
        }
        Ok(output)
    }

    /// 🧾️ Borrows a strict cursor for the selected base64 data URL body.
    pub fn cursor(&self) -> Base64DecodeCursor<'a> {
        Base64DecodeCursor::new_range(Base64Input::Borrowed(self.payload.as_bytes()), self.range)
    }

    /// 🔓️ Drives the strict decoder within the Block file limit.
    pub fn decode(self) -> Result<Vec<u8>, Refusal> {
        let mut cursor = self.cursor();
        let mut control = Base64Control { maximum_output_bytes: IMPORT_FILE_BYTES, progress: &mut |_| true };
        loop {
            let state = cursor.step(cursor.next_work_demand(4096), &mut control).map_err(refusal)?;
            if state == Base64DecodeState::Complete { return cursor.take_output().ok_or(Refusal::Unreadable); }
        }
    }
}

/// 🫴️ Transfers the original ZIP data URL to its retained decoder without copying the payload.
pub fn take_zip_base64(payload: &mut String) -> Result<Option<Base64DecodeCursor<'static>>, Refusal> {
    let Some(file) = FileBase64::from_payload(payload)? else { return Ok(None); };
    if !file.payload.as_bytes()[file.range.start..file.range.end].starts_with(b"UEs") { return Ok(None); }
    let range = file.range;
    Ok(Some(Base64DecodeCursor::new_range(Base64Input::OwnedText(std::mem::take(payload)), range)))
}

/// 🎚️ Preserves the Block byte-limit refusal independently of malformed base64.
pub fn refusal(error: Base64ControlError) -> Refusal {
    if error == Base64ControlError::OutputLimit { Refusal::TooLarge } else { Refusal::Unreadable }
}
