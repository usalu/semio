//! 🐧️ Observes Linux directory exchange and the workspace's actual case behavior.

use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io;
use std::os::{fd::AsRawFd, unix::fs::{DirBuilderExt, MetadataExt}};
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, atomic::{AtomicU64, Ordering}};

static CASE_PROBE: LazyLock<[String; 2]> = LazyLock::new(|| {
    let schema: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🧬️schema/🔣️.json")).expect("directory protocol");
    serde_json::from_value(schema["definitions"]["Protocol"]["const"]["probe"].clone()).expect("authored case probe")
});

struct Scratch(PathBuf);

impl Scratch {
    fn new(root: &Path) -> io::Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        for _ in 0..32 {
            let path = root.join(format!(".p-{:x}-{:x}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
            match DirBuilder::new().mode(0o700).create(&path) {
                Ok(()) => return Ok(Self(path)),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error),
            }
        }
        Err(io::Error::other("could not create preflight probe directory"))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        for item in &*CASE_PROBE { let _ = fs::remove_file(self.0.join(item)); }
        for item in ["a", "b"] { let _ = fs::remove_dir(self.0.join(item)); }
        let _ = fs::remove_dir(&self.0);
    }
}

pub(in super::super) fn exchange(root: &Path) -> io::Result<()> {
    let scratch = Scratch::new(root)?;
    let first = scratch.0.join("a");
    let second = scratch.0.join("b");
    fs::create_dir(&first)?;
    fs::create_dir(&second)?;
    let identify = |path| fs::metadata(path).map(|metadata| (metadata.dev(), metadata.ino()));
    let expected = (identify(&second)?, identify(&first)?);
    let directory = File::open(&scratch.0)?;
    let fd = directory.as_raw_fd();
    if unsafe { libc::syscall(libc::SYS_renameat2, fd, c"a".as_ptr(), fd, c"b".as_ptr(), libc::RENAME_EXCHANGE) } != 0 {
        return Err(io::Error::last_os_error());
    }
    if (identify(&first)?, identify(&second)?) != expected { return Err(io::Error::other("preflight directory identities did not exchange")); }
    directory.sync_all()
}

pub(in super::super) fn case_sensitive(root: &Path) -> io::Result<bool> {
    let scratch = Scratch::new(root)?;
    let create = |name| OpenOptions::new().write(true).create_new(true).open(scratch.0.join(name));
    create(&CASE_PROBE[0])?;
    match create(&CASE_PROBE[1]) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(false),
        Err(error) => Err(error),
    }
}
