//! 🗂️ The layout of a store below `<root>/v1` and the file operations that every writer needs: directories that are never recreated once seen, atomic replacement of a small file, the list of origins.
//! @see ../🧬️schema/🔣️.json `StorePolicy`

use super::{hlc, policy, Error};
use std::{collections::{HashMap, HashSet}, fs, io::{self, Write}, path::{Path, PathBuf}, sync::{atomic::{AtomicU64, Ordering}, Mutex}, thread, time::{Duration, Instant, SystemTime, UNIX_EPOCH}};

/// 🗂️ The fixed directories of a store.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StorePaths { pub root: PathBuf, pub origins: PathBuf, pub blobs: PathBuf, pub tmp: PathBuf, pub snapshots: PathBuf, pub heads: PathBuf }

/// 🗂️ Resolves the fixed directories of a store below `<store>/v1`.
pub fn store_paths(store: &Path) -> StorePaths {
    let root = store.join("v1");
    StorePaths { origins: root.join("origins"), blobs: root.join("blobs"), tmp: root.join("tmp"), snapshots: root.join("snapshots"), heads: root.join("heads"), root }
}

/// 📄️ The segment file name of a segment number.
pub fn segment_name(segment: u64) -> String { format!("{segment:012}.jsonl") }

static SEEN: Mutex<Option<HashSet<PathBuf>>> = Mutex::new(None);

/// 👁️ Remembers that this process has seen the store root `v1` exist; from then on a missing `v1` is an unmounted share, not a fresh store.
pub fn mark_seen(store: &Path) { SEEN.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).get_or_insert_with(HashSet::new).insert(store_paths(store).root); }

fn seen(root: &Path) -> bool { SEEN.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).as_ref().is_some_and(|set| set.contains(root)) }

/// 📂️ Creates a directory below the store root one level at a time. A root that was seen is never created again: a vanished share fails instead of being rebuilt as a local copy.
pub fn ensure_directory(store: &Path, directory: &Path) -> io::Result<()> {
    let root = store_paths(store).root;
    if directory == root {
        if seen(&root) { fs::metadata(&root)?; } else { fs::create_dir_all(&root)?; mark_seen(store); }
        return Ok(());
    }
    match fs::create_dir(directory) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound && directory.starts_with(&root) => {
            ensure_directory(store, directory.parent().unwrap_or(&root))?;
            match fs::create_dir(directory) { Err(error) if error.kind() != io::ErrorKind::AlreadyExists => Err(error), _ => Ok(()) }
        }
        Err(error) => Err(error),
    }
}

static COUNTER: AtomicU64 = AtomicU64::new(0);

/// 🪪️ A unique staging name `<origin>-<pid>-<start>-<16 hex>` inside `tmp`.
pub fn stage(tmp: &Path, origin: &str) -> PathBuf {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_nanos());
    let pid = u64::from(std::process::id());
    let start = own_start();
    let seed = format!("{origin}:{pid}:{nanos}:{}", COUNTER.fetch_add(1, Ordering::Relaxed));
    tmp.join(format!("{origin}-{pid}-{start}-{}", &semio_framework_hash::sha256_hex(seed.as_bytes())[..16]))
}

fn own_start() -> u64 { static START: std::sync::OnceLock<u64> = std::sync::OnceLock::new(); *START.get_or_init(|| semio_framework_process_identity::process_start(u64::from(std::process::id())).unwrap_or(0)) }

pub(crate) fn rename_with_retry(from: &Path, to: &Path) -> io::Result<()> {
    for attempt in 0.. {
        match fs::rename(from, to) {
            Err(error) if matches!(error.kind(), io::ErrorKind::PermissionDenied) && attempt + 1 < policy("renameAttempts") => thread::sleep(Duration::from_millis(policy("renameDelayMilliseconds") << attempt)),
            other => return other,
        }
    }
    unreachable!()
}

/// 🧹️ Replaces a file of the own origin through tmp + fsync + rename; a target that keeps refusing is first moved into `tmp` and the rename tried once more.
pub fn replace_file(store: &Path, origin: &str, target: &Path, text: &str) -> io::Result<()> {
    let tmp = store_paths(store).tmp;
    ensure_directory(store, &tmp)?;
    let temporary = stage(&tmp, origin);
    let run = || -> io::Result<()> {
        let mut file = fs::File::create(&temporary)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        drop(file);
        match rename_with_retry(&temporary, target) {
            Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
                let displaced = stage(&tmp, origin).with_extension("displaced");
                fs::rename(target, &displaced)?;
                fs::rename(&temporary, target)?;
                let _ = fs::remove_file(&displaced);
                Ok(())
            }
            other => other,
        }
    };
    run().inspect_err(|_| { let _ = fs::remove_file(&temporary); })
}

/// 🪪️ Atomically replaces one small file `<store>/v1/origins/<origin>/<name>` of the own origin.
pub fn replace_origin_file(store: &Path, origin: &str, name: &str, text: &str) -> Result<(), Error> {
    hlc::require_origin(origin)?;
    let directory = store_paths(store).origins.join(origin);
    ensure_directory(store, &directory)?;
    Ok(replace_file(store, origin, &directory.join(name), text)?)
}

struct Listing { signature: String, at: Instant, names: Vec<String> }

static ORIGINS: Mutex<Option<HashMap<PathBuf, Listing>>> = Mutex::new(None);

/// 📇️ Lists the origin directories of a store in sorted order; a missing store has none.
pub fn list_origins(store: &Path) -> io::Result<Vec<String>> {
    let directory = store_paths(store).origins;
    let info = match fs::metadata(&directory) { Ok(info) => info, Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()), Err(error) => return Err(error) };
    let signature = format!("{:?}:{}", info.modified().ok().and_then(|time| time.duration_since(UNIX_EPOCH).ok()).map(|elapsed| elapsed.as_nanos()), info.len());
    let mut cache = ORIGINS.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let cache = cache.get_or_insert_with(HashMap::new);
    if let Some(known) = cache.get(store) { if known.signature == signature && known.at.elapsed() < Duration::from_millis(policy("headRevalidateMilliseconds")) { mark_seen(store); return Ok(known.names.clone()); } }
    let mut names: Vec<String> = fs::read_dir(&directory)?.filter_map(Result::ok).filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir())).filter_map(|entry| entry.file_name().into_string().ok()).filter(|name| hlc::is_origin(name)).collect();
    names.sort();
    mark_seen(store);
    cache.insert(store.to_owned(), Listing { signature, at: Instant::now(), names: names.clone() });
    Ok(names)
}
