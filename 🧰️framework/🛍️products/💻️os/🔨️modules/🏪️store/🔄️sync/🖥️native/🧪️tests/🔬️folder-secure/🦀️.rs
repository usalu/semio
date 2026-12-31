//! 🔬️ Folder byte references retain verified backing across publication.

use std::collections::HashSet;
use semio_os_store_sync_native::native_actor::secure_folder_references;
use semio_framework_replication_mutation::{ByteTreeReader, ByteTreeWriter, StoredReference};

#[test]
fn byte_trees_are_secured_before_folder_publication_and_reopen() {
    let root = std::env::temp_dir().join(format!("semio-actor-byte-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    let staging = semio_framework_blob_folder::BlobFolder::at(root.join("staging"));
    let document = semio_framework_blob_folder::BlobFolder::at(root.join("document"));
    let bytes = vec![37; 144_038];
    let mut writer = ByteTreeWriter::default();
    let mut chunks = Vec::new();
    let mut write = |hash: [u8; 32], bytes: Vec<u8>| { staging.write_content(&bytes).unwrap(); chunks.push((hash, bytes)); };
    writer.push(&bytes, &mut write).unwrap();
    let reference = writer.finish(&mut write).unwrap();
    let mut images = HashSet::new();
    let mut files = HashSet::new();
    let missing = semio_framework_replication_mutation::ByteReference { root: [9; 32], byte_size: 1 };
    assert!(secure_folder_references(&document, &[&staging], &[StoredReference::Bytes(missing)], &mut images, &mut files).is_err());
    assert!(files.is_empty());
    std::fs::remove_file(staging.path(&chunks[0].0)).unwrap();
    assert!(secure_folder_references(&document, &[&staging], &[StoredReference::Bytes(reference)], &mut images, &mut files).is_err());
    assert!(files.is_empty());
    staging.write_content(&chunks[0].1).unwrap();
    secure_folder_references(&document, &[&staging], &[StoredReference::Bytes(reference)], &mut images, &mut files).unwrap();
    let reopened = semio_framework_blob_folder::BlobFolder::at(root.join("document"));
    let mut reader = ByteTreeReader::new(&reference).unwrap();
    while let Some(link) = reader.next() {
        let data = semio_framework_blob_folder::BlobFolder::read_content(&[&reopened], &link.hash).unwrap();
        reader.accept(&data).unwrap();
    }
    assert_eq!(reader.into_bytes().unwrap(), bytes);
    std::fs::remove_dir_all(root).unwrap();
}
