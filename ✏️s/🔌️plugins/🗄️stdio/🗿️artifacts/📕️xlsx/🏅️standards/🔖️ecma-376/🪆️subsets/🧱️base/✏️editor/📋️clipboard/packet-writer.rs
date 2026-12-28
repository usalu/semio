//! 📤️ The byte-capped native clipboard packet writer.

use super::{CLIPBOARD_TEXT_MAX_BYTES, ClipboardError, XlsxCellValue, invalid};
use std::io::{self, Write};

#[derive(Default)]
pub(super) struct PacketWriter(Vec<u8>);

impl Write for PacketWriter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let end = self.0.len().saturating_add(bytes.len());
        if end > CLIPBOARD_TEXT_MAX_BYTES {
            return Err(io::Error::other("the selection exceeds the clipboard capacity"));
        }
        if end > self.0.capacity() {
            let capacity = end.max(self.0.capacity().saturating_mul(2)).min(CLIPBOARD_TEXT_MAX_BYTES);
            self.0.try_reserve_exact(capacity - self.0.len()).map_err(io::Error::other)?;
        }
        self.0.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl PacketWriter {
    pub(super) fn frame(&mut self, syntax: &[u8]) -> Result<(), ClipboardError> {
        self.write_all(syntax).map_err(invalid)
    }

    pub(super) fn string(&mut self, text: &str) -> Result<(), ClipboardError> {
        serde_json::to_writer(self, text).map_err(invalid)
    }

    pub(super) fn coordinate(&mut self, value: u32) -> Result<(), ClipboardError> {
        serde_json::to_writer(self, &value).map_err(invalid)
    }

    pub(super) fn array(&mut self, [top, left, bottom, right]: [u32; 4], expression: &str) -> Result<(), ClipboardError> {
        self.frame(b"{\"bottom\":")?;
        self.coordinate(bottom)?;
        self.frame(b",\"formula\":")?;
        self.string(expression)?;
        self.frame(b",\"left\":")?;
        self.coordinate(left)?;
        self.frame(b",\"right\":")?;
        self.coordinate(right)?;
        self.frame(b",\"top\":")?;
        self.coordinate(top)?;
        self.frame(b"}")
    }

    fn tagged_text(&mut self, prefix: &[u8], text: &str) -> Result<(), ClipboardError> {
        self.frame(prefix)?;
        self.string(text)?;
        self.frame(b"}")
    }

    pub(super) fn cell(&mut self, value: &XlsxCellValue, shared: &[String]) -> Result<(), ClipboardError> {
        match value {
            XlsxCellValue::Empty => self.frame(b"null"),
            XlsxCellValue::Boolean(flag) => serde_json::to_writer(self, flag).map_err(invalid),
            XlsxCellValue::Number(number) if number.is_finite() => serde_json::to_writer(self, number).map_err(invalid),
            XlsxCellValue::Number(_) => Err(invalid("invalid clipboard number")),
            XlsxCellValue::InlineString(text) => self.string(text),
            XlsxCellValue::IsoDate(text) => self.tagged_text(b"{\"isoDate\":", text),
            XlsxCellValue::SharedString(index) => self.string(shared.get(*index).ok_or_else(|| invalid("invalid clipboard shared string"))?),
            XlsxCellValue::Error(error) => self.tagged_text(b"{\"error\":", error),
            XlsxCellValue::Formula { expr, .. } => self.tagged_text(b"{\"formula\":", expr),
        }
    }

    pub(super) fn finish(self) -> Vec<u8> {
        self.0
    }
}
