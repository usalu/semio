//! 🪟️ Gives the actual page ZIP producer a file-backed output seam for isolated testing.
use semio_framework_value::{RetainedCloneGrant, ValueError};
use std::io::Write;

pub struct OutputWork(pub RetainedCloneGrant);
impl OutputWork {
    pub fn remaining(&self) -> RetainedCloneGrant { self.0 }
    pub fn copy(&mut self, length: usize, depth: usize) -> Result<(), String> {
        if self.0.maximum_items == 0 || depth > self.0.maximum_depth { return Err("unfunded ZIP step".into()); }
        self.0.maximum_items -= 1;
        self.0.maximum_copy_bytes = self.0.maximum_copy_bytes.checked_sub(length).ok_or("unfunded ZIP copy")?;
        Ok(())
    }
}

pub struct ChunkRope {
    file: std::io::BufWriter<std::fs::File>,
    member: Option<(u32, u32)>,
    pub len: usize,
}
impl ChunkRope {
    pub fn new(file: std::fs::File) -> Self {
        Self {file: std::io::BufWriter::new(file), member: None, len: 0}
    }
    pub fn has_room(&self, length: usize) -> bool { length <= crate::MAX_LAYOUT_EXPORT_OUTPUT_BYTES - self.len }
    pub fn write_depth(&self) -> Result<usize, ValueError> { Ok(1) }
    pub fn begin_member(&mut self) { assert!(self.member.replace((0,0)).is_none()); }
    pub fn end_member(&mut self) -> Result<(u32,u32), &'static str> { self.member.take().ok_or("no open ZIP entry") }
    pub fn append(&mut self, bytes: &[u8], work: &mut OutputWork) -> Result<(), String> {
        assert!(self.has_room(bytes.len()));
        work.copy(bytes.len() + 3 * std::mem::size_of::<usize>(), 1)?;
        self.file.write_all(bytes).map_err(|error| error.to_string())?;
        self.len += bytes.len();
        if let Some((crc, size)) = self.member.as_mut() {
            *crc = crate::crc32_update(*crc, bytes);
            *size += bytes.len() as u32;
        }
        Ok(())
    }
    pub fn finish(mut self) { assert!(self.member.is_none()); self.file.flush().unwrap(); }
}
