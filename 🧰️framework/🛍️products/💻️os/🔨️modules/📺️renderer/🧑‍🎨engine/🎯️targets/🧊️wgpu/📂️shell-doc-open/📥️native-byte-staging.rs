//! 📥 Stages already validated native model bytes into the shared content-addressed blob folder.

use semio_framework_replication_mutation::{address_text, ByteTreeWriter, BYTE_CHUNK_BYTES};

/// 🧱 Stores a validated, normalized model and returns its canonical byte-file URL only after every blob is durable.
pub fn stage_validated_model(
    bytes: &[u8], maximum: u64, cancelled: &dyn Fn() -> bool, progress: &mut dyn FnMut(u64, u64),
) -> Result<String, String> {
    let folder = semio_framework_blob_folder::guest_staging().ok_or("model.staging-unavailable")?;
    stage_with(bytes, maximum, cancelled, progress, &mut |hash, bytes| folder.write_content(bytes).map_err(|error| error.to_string()).and_then(|address| if address == address_text(&hash) { Ok(()) } else { Err("model.blob-address".into()) }))
}

/// 🚰 Stages a bounded exact stream without retaining the complete model in memory.
pub fn stage_validated_stream(
    reader: &mut dyn std::io::Read, size: u64, maximum: u64, cancelled: &dyn Fn() -> bool, progress: &mut dyn FnMut(u64, u64),
) -> Result<String, String> {
    let folder = semio_framework_blob_folder::guest_staging().ok_or("model.staging-unavailable")?;
    stage_reader_with(reader, size, maximum, cancelled, progress, &mut |hash, bytes| folder.write_content(bytes).map_err(|error| error.to_string()).and_then(|address| if address == address_text(&hash) { Ok(()) } else { Err("model.blob-address".into()) }))
}

/// 📦️ Stages a validated stream in the exact private source owned by a pending import.
pub(super) fn stage_validated_owned_stream(
    source: &semio_framework_blob_folder::OwnedBlobSource, reader: &mut dyn std::io::Read, size: u64, maximum: u64,
    cancelled: &dyn Fn() -> bool, progress: &mut dyn FnMut(u64, u64),
) -> Result<String, String> {
    stage_reader_with(reader, size, maximum, cancelled, progress, &mut |hash, bytes| {
        let address = source.write(bytes).map_err(|error| error.to_string())?;
        if address == hash { Ok(()) } else { Err("model.blob-address".into()) }
    })
}

fn stage_with(
    bytes: &[u8], maximum: u64, cancelled: &dyn Fn() -> bool, progress: &mut dyn FnMut(u64, u64),
    store: &mut dyn FnMut([u8; 32], &[u8]) -> Result<(), String>,
) -> Result<String, String> {
    stage_reader_with(&mut std::io::Cursor::new(bytes), bytes.len() as u64, maximum, cancelled, progress, store)
}

fn stage_reader_with(
    reader: &mut dyn std::io::Read, total: u64, maximum: u64, cancelled: &dyn Fn() -> bool, progress: &mut dyn FnMut(u64, u64),
    store: &mut dyn FnMut([u8; 32], &[u8]) -> Result<(), String>,
) -> Result<String, String> {
    if total == 0 || total > maximum { return Err("model.extent".into()); }
    let mut writer = ByteTreeWriter::default();
    let failure = std::cell::RefCell::new(None);
    let mut sink = |hash, bytes: Vec<u8>| {
        if failure.borrow().is_none() {
            *failure.borrow_mut() = if cancelled() { Some("model.cancelled".into()) } else { store(hash, &bytes).err() };
        }
    };
    let mut buffer = [0u8; BYTE_CHUNK_BYTES];
    let mut done = 0u64;
    while done < total {
        if cancelled() { return Err("model.cancelled".into()); }
        let length = (total - done).min(BYTE_CHUNK_BYTES as u64) as usize;
        let count = match reader.read(&mut buffer[..length]) {
            Ok(0) => return Err("model.truncated".into()),
            Ok(count) => count,
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => return Err("model.read".into()),
        };
        if cancelled() { return Err("model.cancelled".into()); }
        writer.push(&buffer[..count], &mut sink).map_err(|error| format!("model.tree: {error:?}"))?;
        if failure.borrow().is_some() { break; }
        done += count as u64;
        progress(done.min(total - 1), total);
    }
    if let Some(error) = failure.borrow_mut().take() { return Err(error); }
    if cancelled() { return Err("model.cancelled".into()); }
    let reference = writer.finish(&mut sink).map_err(|error| format!("model.tree: {error:?}"))?;
    if let Some(error) = failure.borrow_mut().take() { return Err(error); }
    if cancelled() { return Err("model.cancelled".into()); }
    progress(total, total);
    Ok(format!("semio-blob:{}:{}b", address_text(&reference.root), reference.byte_size))
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_replication_mutation::{parse_byte_file_url, ByteTreeReader};
    use std::{cell::Cell, collections::HashMap};

    #[test]
    fn stages_complete_tree_and_refuses_failure_or_cancellation() {
        let bytes = vec![37; BYTE_CHUNK_BYTES + 17];
        let mut blobs = HashMap::new();
        let mut progress = Vec::new();
        let url = stage_with(&bytes, bytes.len() as u64, &|| false, &mut |done, total| progress.push((done, total)), &mut |hash, bytes| { blobs.insert(hash, bytes.to_vec()); Ok(()) }).unwrap();
        let mut reader = ByteTreeReader::new(&parse_byte_file_url(&url).unwrap()).unwrap();
        while let Some(link) = reader.next() { reader.accept(blobs.get(&link.hash).unwrap()).unwrap(); }
        assert_eq!(reader.into_bytes().unwrap(), bytes);
        assert_eq!(progress.last(), Some(&(bytes.len() as u64, bytes.len() as u64)));
        assert!(stage_with(&bytes, bytes.len() as u64, &|| false, &mut |_, _| {}, &mut |_, _| Err("refused".into())).is_err());
        let calls = Cell::new(0);
        assert!(stage_with(&bytes, bytes.len() as u64, &|| { calls.set(calls.get() + 1); calls.get() > 2 }, &mut |_, _| {}, &mut |_, _| Ok(())).is_err());
        assert!(stage_with(&bytes, 1, &|| false, &mut |_, _| {}, &mut |_, _| Ok(())).is_err());
    }

    #[test]
    fn streams_exact_spans_with_short_reads_and_refuses_truncation() {
        struct Short(std::io::Cursor<Vec<u8>>);
        impl std::io::Read for Short {
            fn read(&mut self, data: &mut [u8]) -> std::io::Result<usize> {
                let size = data.len().min(17); std::io::Read::read(&mut self.0, &mut data[..size])
            }
        }
        let bytes = vec![37; BYTE_CHUNK_BYTES + 19];
        let mut streamed = HashMap::new(); let mut memory = HashMap::new();
        let expected = stage_with(&bytes, bytes.len() as u64, &|| false, &mut |_, _| {}, &mut |hash, data| { memory.insert(hash, data.to_vec()); Ok(()) }).unwrap();
        let actual = stage_reader_with(&mut Short(std::io::Cursor::new(bytes.clone())), bytes.len() as u64, bytes.len() as u64, &|| false, &mut |_, _| {}, &mut |hash, data| { streamed.insert(hash, data.to_vec()); Ok(()) }).unwrap();
        assert_eq!(actual, expected); assert_eq!(streamed, memory);
        let truncated = stage_reader_with(&mut std::io::Cursor::new(bytes.clone()), bytes.len() as u64 + 1, bytes.len() as u64 + 1, &|| false, &mut |_, _| {}, &mut |_, _| Ok(()));
        assert_eq!(truncated.err().as_deref(), Some("model.truncated"));
    }

}
