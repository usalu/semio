use super::*;
use std::fs;

struct Scratch(PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
}

#[test]
fn ntfs_census_counts_the_allocated_streams_of_hard_links_once() {
    let path = std::env::temp_dir().join(format!("repo-ntfs-allocation-{}", std::process::id()));
    fs::create_dir(&path).unwrap();
    let root = Scratch(path);
    let workspace = Workspace::new(&root.0).unwrap();
    assert!(workspace.allocation_available(), "An NTFS test artifact directory is required");

    fs::write(root.0.join("file"), b"primary stream").unwrap();
    let original = native::open_in(&root.0, &workspace.anchor, "file").unwrap();
    let mut probe = Probe::default();
    let before = probe.facts(&original).unwrap().bytes;
    drop(original);
    let mut random = 0x9b48_4f27_u32;
    let content: Vec<_> = (0..256 * 1024).map(|_| {
        random ^= random << 13;
        random ^= random >> 17;
        random ^= random << 5;
        random as u8
    }).collect();
    fs::write(root.0.join("file:allocation-proof"), &content).unwrap();
    fs::hard_link(root.0.join("file"), root.0.join("alias")).unwrap();
    let original = native::open_in(&root.0, &workspace.anchor, "file").unwrap();
    let file = probe.facts(&original).unwrap();
    assert_eq!(file.links, 2);
    assert!(file.bytes > before);
    let directory = probe.facts(&workspace.anchor).unwrap();
    let bounds = AllocationBounds { maximum_entries: 3, maximum_depth: 2, maximum_bytes: u64::MAX, maximum_links: 1 };
    let allocation = workspace.observe_allocation(bounds, &|| false, &mut |_| {}).unwrap();
    assert_eq!(allocation, Allocation { bytes: directory.bytes + file.bytes, entries: 3 });
}
