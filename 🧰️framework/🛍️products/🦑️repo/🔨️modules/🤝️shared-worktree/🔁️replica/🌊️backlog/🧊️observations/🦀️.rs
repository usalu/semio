//! 🧊️ Persists a bounded local projection of observed journal segment revisions.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::{File, Metadata, OpenOptions};
use std::io::{self, Write};
use std::path::Path;
use std::time::UNIX_EPOCH;

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Revision {
    id: [u64; 4],
    modified: [u64; 2],
    bytes: u64,
}

/// 🪪️ Observes identity, modification and change time from the physical segment.
pub fn revision(file: Option<&File>, facts: &Metadata) -> Option<Revision> {
    let modified = facts.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
    Some(Revision { id: file_revision(file, facts)?, modified: [modified.as_secs(), modified.subsec_nanos().into()], bytes: facts.len() })
}

#[cfg(unix)]
fn file_revision(_file: Option<&File>, facts: &Metadata) -> Option<[u64; 4]> {
    use std::os::unix::fs::MetadataExt;
    Some([facts.dev(), facts.ino(), facts.ctime() as u64, facts.ctime_nsec() as u64])
}

#[cfg(windows)]
fn file_revision(file: Option<&File>, _facts: &Metadata) -> Option<[u64; 4]> {
    let file = file?;
    use std::ffi::c_void;
    use std::os::windows::io::AsRawHandle;
    use std::mem::{MaybeUninit, size_of};
    #[repr(C)]
    struct Basic { creation: i64, access: i64, write: i64, change: i64, attributes: u32 }
    #[repr(C)]
    struct Identity { volume: u64, id: [u64; 2] }
    #[link(name = "Kernel32")]
    unsafe extern "system" {
        fn GetFileInformationByHandleEx(file: *mut c_void, kind: u32, information: *mut c_void, bytes: u32) -> i32;
    }
    let mut basic = MaybeUninit::<Basic>::uninit();
    let mut id = MaybeUninit::<Identity>::uninit();
    if unsafe { GetFileInformationByHandleEx(file.as_raw_handle(), 0, basic.as_mut_ptr().cast(), size_of::<Basic>() as u32) } == 0
        || unsafe { GetFileInformationByHandleEx(file.as_raw_handle(), 18, id.as_mut_ptr().cast(), size_of::<Identity>() as u32) } == 0 {
        return None;
    }
    let (basic, id) = unsafe { (basic.assume_init(), id.assume_init()) };
    (basic.attributes & 0x400 == 0).then_some([id.volume, id.id[0], id.id[1], basic.change as u64])
}

#[cfg(not(any(unix, windows)))]
fn file_revision(_: Option<&File>, _: &Metadata) -> Option<[u64; 4]> { None }

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Event {
    pub path: String,
    pub at: u64,
    #[serde(default, skip_serializing_if="Option::is_none")]
    pub bytes: Option<u64>,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Segment {
    pub revision: Revision,
    pub since: u64,
    pub events: Vec<Event>,
}

pub type Segments = BTreeMap<String, Segment>;
pub type Origins = BTreeMap<String, Segments>;

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Observation {
    version: u8,
    source: String,
    policy: String,
    origins: Origins,
}

/// 🔎️ Reuses only observations of the same store and journal policy.
pub fn load(path: &Path, source: &str, policy: &str, maximum: u64) -> Origins {
    if !std::fs::symlink_metadata(path).is_ok_and(|metadata| metadata.is_file()) { return Origins::new(); }
    let Some(record) = crate::store::read_record(path, maximum)
        .and_then(|bytes| serde_json::from_slice::<Observation>(&bytes).ok()) else { return Origins::new() };
    if record.version == 1 && record.source == source && record.policy == policy { record.origins } else { Origins::new() }
}

/// 📥️ Publishes a complete local projection with an atomic replacement.
pub fn save(path: &Path, source: String, policy: String, origins: Origins, maximum: usize) -> io::Result<()> {
    struct Bounded(Vec<u8>, usize);
    impl Write for Bounded {
        fn write(&mut self, data: &[u8]) -> io::Result<usize> {
            if data.len() > self.1.saturating_sub(self.0.len()) { return Err(io::Error::other("journal observation exceeds bound")); }
            self.0.extend_from_slice(data);
            Ok(data.len())
        }
        fn flush(&mut self) -> io::Result<()> { Ok(()) }
    }
    let mut bytes = Bounded(Vec::new(), maximum);
    serde_json::to_writer(&mut bytes, &Observation { version: 1, source, policy, origins })?;
    let directory = path.parent().ok_or_else(|| io::Error::other("journal observation directory"))?;
    std::fs::create_dir_all(directory)?;
    let temporary = directory.join(format!(".backlog-{}.tmp",std::process::id()));
    let mut file = OpenOptions::new().create_new(true).write(true).open(&temporary)?;
    let result = (|| {
        file.write_all(&bytes.0)?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(&temporary, path)
    })();
    if result.is_err() { let _ = std::fs::remove_file(temporary); }
    result
}
