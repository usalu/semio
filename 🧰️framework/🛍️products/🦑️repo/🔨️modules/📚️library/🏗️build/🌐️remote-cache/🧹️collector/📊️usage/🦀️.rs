//! 📊️ Counts local remote-cache entries in their namespace, kind and shard directories.
use std::{fs, io, path::Path};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Usage {
    pub entries: u64,
    pub bytes: u64,
}

/// 📂️ Streams store usage with bounded cancellation checkpoints.
pub fn scan(root: &Path, mut checkpoint: impl FnMut(Usage) -> io::Result<()>) -> io::Result<Option<Usage>> {
    let mut usage = Usage::default();
    checkpoint(usage)?;
    match fs::metadata(root) {
        Ok(info) if info.is_dir() => {}
        Ok(_) => return Ok(None),
        Err(error) if matches!(error.kind(), io::ErrorKind::NotFound | io::ErrorKind::NotADirectory) => return Ok(None),
        Err(error) => return Err(error),
    }
    let mut visited = 0;
    walk(root, 0, &mut usage, &mut visited, &mut checkpoint)?;
    checkpoint(usage)?;
    Ok(Some(usage))
}

fn walk(
    path: &Path,
    depth: usize,
    usage: &mut Usage,
    visited: &mut usize,
    checkpoint: &mut impl FnMut(Usage) -> io::Result<()>,
) -> io::Result<()> {
    let rows = match fs::read_dir(path) {
        Ok(rows) => rows,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    for row in rows {
        *visited += 1;
        if *visited == 64 {
            checkpoint(*usage)?;
            *visited = 0;
        }
        let row = match row {
            Ok(row) => row,
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error),
        };
        if depth == 0 && row.file_name().as_encoded_bytes().starts_with(b".") {
            continue;
        }
        let kind = match row.file_type() {
            Ok(kind) => kind,
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error),
        };
        if depth < 3 {
            if kind.is_dir() {
                walk(&row.path(), depth + 1, usage, visited, checkpoint)?;
            }
        } else if kind.is_file() {
            match row.metadata() {
                Ok(info) if info.is_file() => {
                    usage.bytes = usage.bytes.checked_add(info.len()).ok_or_else(|| io::Error::other("cache byte count overflow"))?;
                    usage.entries += 1;
                }
                Ok(_) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                Err(error) => return Err(error),
            }
        }
    }
    Ok(())
}
