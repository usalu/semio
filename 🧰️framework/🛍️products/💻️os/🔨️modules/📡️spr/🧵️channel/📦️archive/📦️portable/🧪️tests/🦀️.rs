//! 🧪 AP1 ordered closure, authorization and framing checks.
use super::*;
use semio_framework_replication_mutation::{ByteTreeWriter, BYTE_CHUNK_BYTES};
use std::collections::HashMap;

#[test]
fn portable_round_trip_validates_complete_ordered_closure() {
    let mut blobs = HashMap::new();
    let mut tree = ByteTreeWriter::default();
    tree.push(&vec![17; BYTE_CHUNK_BYTES + 31], &mut |hash, bytes| { blobs.insert(hash, bytes); }).unwrap();
    let root = tree.finish(&mut |hash, bytes| { blobs.insert(hash, bytes); }).unwrap();
    let mut encoded = Vec::new();
    write_portable_archive(&mut encoded, b"archive", &[root, root], &mut |hash| Ok(blobs.get(&hash).cloned()), &|| false, &mut |_, _| {}).unwrap();
    if let Some(path) = std::env::var_os("SEMIO_AP1_VECTOR") { std::fs::write(path, &encoded).unwrap(); }
    assert_eq!(&encoded[..16], b"SEMIOAP1\0\0\0\0\0\0\0\x07");
    let incoming = std::env::var_os("SEMIO_AP1_INPUT").map(|path| std::fs::read(path).unwrap()).unwrap_or_else(|| encoded.clone());
    assert_eq!(incoming, encoded);
    let mut input = incoming.as_slice();
    assert_eq!(read_portable_canonical(&mut input, &|| false).unwrap(), b"archive");
    let mut restored = HashMap::new();
    restore_portable_content(&mut input, &[root, root], &mut |hash, bytes| { restored.insert(hash, bytes.to_vec()); Ok(()) }, &mut |hash| Ok(blobs.get(&hash).cloned()), &|| false, &mut |_, _| {}).unwrap();
    assert_eq!(restored, blobs);
    let mut trailing = encoded.clone(); trailing.push(0);
    let mut input = trailing.as_slice(); read_portable_canonical(&mut input, &|| false).unwrap();
    assert!(restore_portable_content(&mut input, &[root], &mut |_, _| Ok(()), &mut |hash| Ok(blobs.get(&hash).cloned()), &|| false, &mut |_, _| {}).is_err());
    let mut damaged = encoded.clone(); damaged[27] ^= 1;
    let mut input = damaged.as_slice(); read_portable_canonical(&mut input, &|| false).unwrap();
    let mut staged = false;
    assert!(restore_portable_content(&mut input, &[root], &mut |_, _| { staged = true; Ok(()) }, &mut |hash| Ok(blobs.get(&hash).cloned()), &|| false, &mut |_, _| {}).is_err());
    assert!(!staged);
    assert_eq!(read_portable_canonical(&mut encoded.as_slice(), &|| true).unwrap_err().kind(), std::io::ErrorKind::Interrupted);
    let mut wrong = root; wrong.byte_size -= 1;
    let mut input = encoded.as_slice(); read_portable_canonical(&mut input, &|| false).unwrap();
    assert!(restore_portable_content(&mut input, &[wrong], &mut |_, _| Ok(()), &mut |hash| Ok(blobs.get(&hash).cloned()), &|| false, &mut |_, _| {}).is_err());
}
