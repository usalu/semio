//! 📜️ Compares bounded scheduler contract documents before serving a native query.

use semio_framework_schema_validator::{JsonBufferBounds, parse_bounded_buffer};
use serde_json::Value;
use std::{fs, io::Read, path::Path};

pub(super) fn read(path: &Path, maximum: usize) -> Option<Vec<u8>> {
    let metadata = fs::metadata(path).ok()?;
    if !metadata.is_file() || metadata.len() > maximum as u64 { return None; }
    let mut buffer = Vec::with_capacity(metadata.len() as usize);
    fs::File::open(path).ok()?.take(maximum as u64 + 1).read_to_end(&mut buffer).ok()?;
    (buffer.len() <= maximum).then_some(buffer)
}

pub(super) fn equivalent(authored: &[u8], compiled: &Value) -> Option<()> {
    let text = std::str::from_utf8(authored).ok()?;
    parse_bounded_buffer(text, JsonBufferBounds::for_bytes(authored.len()), &|| false).ok()?;
    let value = serde_json::from_slice::<Value>(authored).ok()?;
    (value == *compiled).then_some(())
}
