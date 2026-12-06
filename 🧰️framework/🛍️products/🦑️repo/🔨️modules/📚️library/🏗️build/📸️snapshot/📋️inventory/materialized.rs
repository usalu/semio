//! 🔎 Checks the physical extent and executable mode of a bounded set of regular snapshot files.

use serde::Deserialize;
use std::{ffi::OsStr, fs, io, path::{Component, Path, PathBuf}, sync::LazyLock, thread};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request { version: u8, root: PathBuf, rows: Vec<(String, u64, bool)> }

static POLICY: LazyLock<serde_json::Value> = LazyLock::new(|| {
    let schema: serde_json::Value = serde_json::from_str(include_str!("materialized.json")).expect("snapshot materialization schema");
    schema["definitions"]["Protocol"]["const"].clone()
});

fn regular(root: &Path, row: &(String, u64, bool)) -> Result<bool, i32> {
    let (path, size, execute) = row;
    let metadata = match fs::symlink_metadata(root.join(path)) {
        Ok(value) => value,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(_) => return Err(75),
    };
    #[cfg(unix)]
    let executable = { use std::os::unix::fs::PermissionsExt; metadata.permissions().mode() & 0o111 != 0 };
    #[cfg(not(unix))]
    let executable = false;
    Ok(metadata.is_file() && metadata.len() == *size && executable == *execute)
}

fn check(request: &Request, cancelled: &(dyn Fn() -> bool + Sync)) -> Result<Vec<usize>, i32> {
    if request.version != 1 || !request.root.is_absolute() || request.rows.is_empty()
        || request.rows.len() > POLICY["maximumFiles"].as_u64().unwrap() as usize { return Err(2); }
    for (path, size, _) in &request.rows {
        if *size > 9_007_199_254_740_991 || path.contains(['\0', '\\']) ||
            path.split('/').any(|p| p.is_empty() || p == "." || p == "..") ||
            !Path::new(path).components().all(|p| matches!(p, Component::Normal(_))) { return Err(2); }
    }
    let stride = request.rows.len().div_ceil(POLICY["workers"].as_u64().unwrap() as usize);
    thread::scope(|scope| {
        let mut readers = Vec::new();
        for (index, group) in request.rows.chunks(stride).enumerate() {
            readers.push(thread::Builder::new().spawn_scoped(scope, move || {
                let mut missing = Vec::new();
                for (offset, row) in group.iter().enumerate() {
                    if cancelled() { return Err(130); }
                    if !regular(&request.root, row)? { missing.push(index * stride + offset); }
                }
                Ok(missing)
            }).map_err(|_| 75)?);
        }
        let mut missing = Vec::new();
        for reader in readers { missing.extend(reader.join().map_err(|_| 75)??); }
        Ok(missing)
    })
}

pub(super) fn try_run(argument: &OsStr, cancelled: &(dyn Fn() -> bool + Sync)) -> Option<i32> {
    if argument != POLICY["argument"].as_str()? { return None; }
    Some((|| {
        let limit = POLICY["maximumRequestBytes"].as_u64().ok_or(2)?;
        let bytes = super::snapshot_request_bytes(limit, POLICY["maximumMilliseconds"].as_u64().ok_or(2)?, cancelled)?;
        let request: Request = serde_json::from_slice(&bytes).map_err(|_| 2)?;
        let missing = check(&request, cancelled)?;
        if cancelled() { return Err(130); }
        serde_json::to_writer(io::stdout().lock(), &serde_json::json!({"version":1,"checked":request.rows.len(),"missing":missing})).map_err(|_| 1)?;
        Ok(())
    })().err().unwrap_or(0))
}
