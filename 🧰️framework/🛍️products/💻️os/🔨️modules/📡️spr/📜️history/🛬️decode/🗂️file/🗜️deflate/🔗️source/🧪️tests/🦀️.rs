//! 🔗️ Standalone original compressed source range law.
#[path="../🦀️.rs"]
mod original_range;
use protocol::codec::RetainedWireByteSource;

#[test]
fn original_range_keeps_authority_and_excludes_neighbor_bytes() {
 let bytes=[0xaa,0x01,0x02,0xbb]; let original=bytes.as_slice();
 let range=original_range::OriginalDeflateRange::new(original,(1,3)).unwrap();
 assert_eq!(range.original_source_identity(),original.original_source_identity());
 assert_eq!(range.byte_at(0),None); assert_eq!(range.byte_at(1),Some(1)); assert_eq!(range.byte_at(3),None);
 assert_eq!(range.contiguous(1,2),Some(&bytes[1..3])); assert!(range.contiguous(2,2).is_none());
 assert!(original_range::OriginalDeflateRange::new(original,(1,5)).is_none());
}
