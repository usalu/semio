use super::*;
use std::fs;
use std::io::Write;
use std::os::unix::fs::symlink;
use std::sync::atomic::{AtomicU64, Ordering};

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!("repo-blocks-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
}

fn bounds() -> AllocationBounds {
    AllocationBounds { maximum_entries: 30, maximum_depth: 4, maximum_bytes: 64 * 1024 * 1024, maximum_links: 10 }
}

#[test]
fn allocation_counts_allocated_blocks_once_and_never_follows_symlinks() {
    let scratch = Scratch::new();
    let root = scratch.0.join("root");
    fs::create_dir_all(root.join("sub")).unwrap();
    fs::write(root.join("sub/regular"), [1_u8; 8192]).unwrap();
    fs::hard_link(root.join("sub/regular"), root.join("twin")).unwrap();
    let mut sparse = File::create(root.join("sparse")).unwrap();
    sparse.write_all(&[1_u8; 4096]).unwrap();
    sparse.set_len(8 * 1024 * 1024).unwrap();
    drop(sparse);
    fs::write(scratch.0.join("outside"), [1_u8; 32768]).unwrap();
    fs::create_dir(scratch.0.join("outside-dir")).unwrap();
    fs::write(scratch.0.join("outside-dir/content"), [1_u8; 32768]).unwrap();
    symlink("../outside", root.join("external")).unwrap();
    symlink("../outside-dir", root.join("linked-dir")).unwrap();
    symlink("../missing", root.join("dangling")).unwrap();
    let measured = Workspace::new(&root).unwrap().observe_allocation(bounds(), &|| false, &mut |_| {}).unwrap();
    let bytes = ["", "sub", "sub/regular", "sparse", "external", "linked-dir", "dangling"].iter()
        .map(|path| fs::symlink_metadata(root.join(path)).unwrap().blocks() * 512).sum();
    assert_eq!(measured, Allocation { bytes, entries: 8 });
    let workspace = Workspace::new(&root).unwrap();
    assert_eq!(workspace.observe_allocation(AllocationBounds { maximum_entries: 7, ..bounds() }, &|| false, &mut |_| {}).unwrap_err().kind, ErrorKind::TooManyEntries);
    assert_eq!(workspace.observe_allocation(AllocationBounds { maximum_links: 0, ..bounds() }, &|| false, &mut |_| {}).unwrap_err().kind, ErrorKind::TooLarge);
    assert_eq!(workspace.observe_allocation(bounds(), &|| true, &mut |_| {}).unwrap_err().kind, ErrorKind::Cancelled);
}

#[test]
fn allocation_refuses_publication_when_the_directory_changes_mid_scan() {
    let scratch = Scratch::new();
    let workspace = Workspace::new(&scratch.0).unwrap();
    let observed = workspace.observe_allocation(bounds(), &|| false, &mut |entries| {
        if entries == 1 {
            std::thread::sleep(std::time::Duration::from_millis(2));
            fs::write(scratch.0.join("changed"), b"new").unwrap();
        }
    });
    assert_eq!(observed.unwrap_err().kind, ErrorKind::Conflict);
}
