//! 🧵️ Fixed-memory coordination of GLB triangles and binary STL records.
use std::ops::Range;
use crate::glb_triangles::GlbTriangleCursor;
use crate::stream_stl::BinaryStlWriter;

/// 🔄️ One ordered primitive at a time; the caller owns source and output pages.
pub struct StreamingStlPump {
    writer: BinaryStlWriter,
    cursor: Option<GlbTriangleCursor>,
    declared: u32,
    admitted: u32,
    failed: bool,
}

impl StreamingStlPump {
    /// 🌱️ Binds the exact face count and positive conversion from metres to STL units.
    pub fn new(total_faces: u32, units_per_metre: f64) -> Result<Self, &'static str> {
        if !units_per_metre.is_finite() || units_per_metre <= 0.0 { return Err("invalid-stl-units-per-metre"); }
        Ok(Self { writer: BinaryStlWriter::new(total_faces, units_per_metre)?, cursor: None, declared: total_faces, admitted: 0, failed: false })
    }

    /// 📏️ Exact binary output size for the admitted face count.
    pub fn total_bytes(&self) -> u64 { self.writer.total_bytes() }

    /// 📤️ Whether output must be drained before a source read or new primitive.
    pub fn has_output(&self) -> bool { self.writer.has_pending() }

    /// 📬️ Whether the next ordered primitive can be admitted.
    pub fn needs_primitive(&self) -> bool { !self.failed && !self.has_output() && self.cursor.is_none() && self.admitted < self.declared }

    /// 🔺️ Admits one cursor without exceeding the exact declared face count.
    pub fn begin_primitive(&mut self, cursor: GlbTriangleCursor) -> Result<(), &'static str> {
        if !self.needs_primitive() { return Err("stl-pump-not-ready-for-primitive"); }
        let count = u32::try_from(cursor.triangle_count()).map_err(|_| "stl-pump-face-count-exceeded")?;
        let admitted = self.admitted.checked_add(count).filter(|count| *count <= self.declared).ok_or("stl-pump-face-count-exceeded")?;
        self.admitted = admitted;
        self.cursor = Some(cursor);
        Ok(())
    }

    /// 📍️ Next exact source-file range, unavailable while output awaits draining.
    pub fn next_range(&self) -> Option<Range<usize>> {
        if self.failed || self.has_output() { return None; }
        self.cursor.as_ref()?.next_range()
    }

    /// 📥️ Consumes one source fragment; output is available after a triangle completes.
    pub fn advance(&mut self, offset: usize, input: &[u8]) -> Result<usize, &'static str> {
        if self.failed || self.has_output() { return Err("stl-pump-not-ready-for-input"); }
        let result = self.cursor.as_mut().ok_or("stl-pump-primitive-missing")?.advance(offset, input);
        let (consumed, triangle) = match result { Ok(value) => value, Err(error) => { self.failed = true; return Err(error); } };
        if let Some(triangle) = triangle {
            if let Err(error) = self.writer.push_triangle(triangle) { self.failed = true; return Err(error); }
        }
        if self.cursor.as_ref().is_some_and(|cursor| cursor.next_range().is_none()) { self.cursor = None; }
        Ok(consumed)
    }

    /// 📦️ Drains at most the supplied output slice capacity.
    pub fn drain(&mut self, output: &mut [u8]) -> usize { self.writer.drain(output) }

    /// ✅️ Confirms every declared face and output byte has been consumed.
    pub fn finish(&self) -> Result<(), &'static str> {
        if self.failed || self.cursor.is_some() || self.admitted != self.declared { return Err("stl-pump-incomplete"); }
        self.writer.finish()
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️pump-stl/🦀️.rs"]
mod tests;
