//! 🖼️ Fixed-buffer encoding for one admitted SVG contour step.
use std::fmt::{self, Write};

pub const CONTOUR_STEP_BYTES: usize = 1024;

pub enum ContourStep {
    BeginPath,
    BeginRing([f64; 2]),
    Point([f64; 2]),
    EndRing,
    EndPath,
}

struct Buffer { bytes: [u8; CONTOUR_STEP_BYTES], len: usize }
impl Write for Buffer {
    fn write_str(&mut self, value: &str) -> fmt::Result {
        let end = self.len.checked_add(value.len()).ok_or(fmt::Error)?;
        let destination = self.bytes.get_mut(self.len..end).ok_or(fmt::Error)?;
        destination.copy_from_slice(value.as_bytes());
        self.len = end;
        Ok(())
    }
}

/// ✍️ Encodes one operation to a fixed buffer before a single bounded output write.
pub fn write_step(output: &mut impl Write, step: ContourStep) -> fmt::Result {
    let mut buffer = Buffer { bytes: [0; CONTOUR_STEP_BYTES], len: 0 };
    match step {
        ContourStep::BeginPath => buffer.write_str("<path fill-rule=\"evenodd\" d=\"")?,
        ContourStep::BeginRing([x, y]) | ContourStep::Point([x, y]) if !x.is_finite() || !y.is_finite() || x.abs() > 1_000_000.0 || y.abs() > 1_000_000.0 => return Err(fmt::Error),
        ContourStep::BeginRing([x, y]) => write!(buffer, "M {x} {y}")?,
        ContourStep::Point([x, y]) => write!(buffer, " L {x} {y}")?,
        ContourStep::EndRing => buffer.write_str(" Z ")?,
        ContourStep::EndPath => buffer.write_str("\"/>")?,
    }
    let encoded = std::str::from_utf8(&buffer.bytes[..buffer.len]).map_err(|_| fmt::Error)?;
    output.write_str(encoded)
}
