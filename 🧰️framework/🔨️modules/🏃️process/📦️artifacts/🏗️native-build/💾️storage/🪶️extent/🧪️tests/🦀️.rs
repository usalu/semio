use super::*;
use std::io::Write;

#[test]
fn the_pinned_allocation_of_a_backing_is_its_declared_extent() {
    assert_eq!(backing_allocated_bytes(7), 7);
}

#[test]
fn a_sparse_file_keeps_its_pinned_allocation_while_its_content_changes() {
    let directory = std::fs::canonicalize(std::env::temp_dir()).unwrap().join(format!("semio-extent-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let path = directory.join("backing");
    let file = std::fs::File::create(&path).unwrap();
    file.set_len(64 << 20).unwrap();
    let hole = backing_allocated_bytes(std::fs::metadata(&path).unwrap().len());
    let mut file = std::fs::OpenOptions::new().write(true).open(&path).unwrap();
    file.write_all(&vec![1u8; 4 << 20]).unwrap();
    file.sync_all().unwrap();
    let written = backing_allocated_bytes(std::fs::metadata(&path).unwrap().len());
    assert_eq!((hole, written), (64 << 20, 64 << 20));
    std::fs::remove_dir_all(directory).unwrap();
}
