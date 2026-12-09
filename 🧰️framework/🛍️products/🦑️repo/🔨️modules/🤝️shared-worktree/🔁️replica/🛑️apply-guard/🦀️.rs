//! 🛑️ The disk rule of the apply: a file from the store is written only while the volume keeps the reserve free; deletions are never held back.
//! @see ./🧬️schema/🔣️.json

use serde_json::Value;
use std::{path::Path, sync::LazyLock};

const SCHEMA: &str = include_str!("🧬️schema/🔣️.json");

static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(SCHEMA).expect("apply guard schema")["definitions"]["Policy"]["const"].clone());

/// 📐️ One number of the `Policy` of the schema.
pub fn policy(key: &str) -> f64 { POLICY[key].as_f64().unwrap_or_else(|| panic!("apply guard policy {key}")) }

/// 📐️ The volume as the file system reports it: the bytes available to this user and the size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Space { pub free: f64, pub total: f64 }

/// 🩺️ One verdict: `short` when the write must wait, the reading and the reserve that judged it, and the words in both languages.
#[derive(Clone, Debug, PartialEq)]
pub struct Verdict { pub short: bool, pub free: f64, pub total: f64, pub reserve: f64, pub message: String }

fn gib(bytes: f64) -> String {
    let scaled = (bytes.max(0.0) as u128 * 10 + (1 << 29)) >> 30;
    format!("{}.{}", scaled / 10, scaled % 10)
}

/// 🧮️ The reserve that must stay free after a write on a volume of `total` bytes: the fixed bytes plus a share of the volume, the share at most the maximum.
pub fn apply_reserve(total: f64) -> f64 { policy("reserveBytes") + policy("maximumShareBytes").min((total * policy("reserveBasisPoints") / 10000.0).ceil()) }

/// 🚦️ Judges a write of `incoming` bytes: it waits when the volume would keep less than the reserve free; a volume that cannot be measured never holds a write back.
pub fn judge_apply(space: Option<Space>, incoming: f64) -> Verdict {
    let Some(space) = space.filter(|space| space.total > 0.0 && space.free.is_finite()) else {
        let (free, total) = space.map_or((0.0, 0.0), |space| (space.free, space.total));
        return Verdict { short: false, free, total, reserve: 0.0, message: String::new() };
    };
    let reserve = apply_reserve(space.total);
    let short = space.free - incoming.max(0.0) < reserve;
    let message = if short { format!("Disk short: {} GiB free, {} GiB must stay free; files from the store wait, deletions go on. / Platte knapp: {} GiB frei, {} GiB müssen frei bleiben; Dateien aus dem Store warten, Löschungen laufen weiter.", gib(space.free), gib(reserve), gib(space.free), gib(reserve)) } else { String::new() };
    Verdict { short, free: space.free, total: space.total, reserve, message }
}

/// 🔌️ The reading of the volume of a directory (`statfs`: the blocks available to this user and all blocks, times the block size), `None` when it cannot be read.
#[cfg(unix)]
pub fn read_apply_space(directory: &Path) -> Option<Space> {
    use std::{ffi::{c_char, c_int, CString}, os::unix::ffi::OsStrExt};
    #[cfg(target_os = "macos")]
    #[repr(C)]
    struct Statfs { bsize: u32, iosize: i32, blocks: u64, bfree: u64, bavail: u64, rest: [u64; 300] }
    #[cfg(not(target_os = "macos"))]
    #[repr(C)]
    struct Statfs { kind: i64, bsize: i64, blocks: u64, bfree: u64, bavail: u64, rest: [u64; 300] }
    unsafe extern "C" {
        #[cfg_attr(all(target_os = "macos", target_arch = "x86_64"), link_name = "statfs$INODE64")]
        fn statfs(path: *const c_char, buffer: *mut Statfs) -> c_int;
    }
    let path = CString::new(directory.as_os_str().as_bytes()).ok()?;
    let mut buffer: Statfs = unsafe { std::mem::zeroed() };
    if unsafe { statfs(path.as_ptr(), &mut buffer) } != 0 { return None; }
    let size = buffer.bsize as f64;
    Some(Space { free: buffer.bavail as f64 * size, total: buffer.blocks as f64 * size })
}

/// 🔌️ The reading of the volume of a directory, `None` when it cannot be read.
#[cfg(not(unix))]
pub fn read_apply_space(directory: &Path) -> Option<Space> {
    #[link(name = "kernel32")]
    unsafe extern "system" { fn GetDiskFreeSpaceExW(root: *const u16, free: *mut u64, total: *mut u64, total_free: *mut u64) -> i32; }
    use std::os::windows::ffi::OsStrExt;
    let wide: Vec<u16> = directory.as_os_str().encode_wide().chain(Some(0)).collect();
    let (mut free, mut total, mut any) = (0u64, 0u64, 0u64);
    if unsafe { GetDiskFreeSpaceExW(wide.as_ptr(), &mut free, &mut total, &mut any) } == 0 { return None; }
    Some(Space { free: free as f64, total: total as f64 })
}

/// 🛡️ The guard of one replica: asks the volume at most once per `cacheMilliseconds` and judges every write of the turn by that reading; `read` and `now` are injectable.
pub struct Guard<'a> { directory: std::path::PathBuf, now: Box<dyn FnMut() -> f64 + 'a>, read: Box<dyn FnMut(&Path) -> Option<Space> + 'a>, at: f64, space: Option<Space> }

impl<'a> Guard<'a> {
    /// 🛡️ A guard of `directory` reading the real volume.
    pub fn new(directory: &Path, now: impl FnMut() -> f64 + 'a) -> Self { Self::with_reader(directory, now, read_apply_space) }

    /// 🛡️ A guard with an injected reader.
    pub fn with_reader(directory: &Path, now: impl FnMut() -> f64 + 'a, read: impl FnMut(&Path) -> Option<Space> + 'a) -> Self { Self { directory: directory.to_owned(), now: Box::new(now), read: Box::new(read), at: f64::NEG_INFINITY, space: None } }

    /// 🚦️ Judges a write of `incoming` bytes by the cached reading.
    pub fn check(&mut self, incoming: f64) -> Verdict {
        let now = (self.now)();
        if now - self.at >= policy("cacheMilliseconds") { self.space = (self.read)(&self.directory); self.at = (self.now)(); }
        judge_apply(self.space, incoming)
    }
}
