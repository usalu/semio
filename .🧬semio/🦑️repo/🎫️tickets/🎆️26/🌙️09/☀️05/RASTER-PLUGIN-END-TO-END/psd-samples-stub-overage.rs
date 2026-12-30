//! 🧪️ Test-only access to the unchanged sample cursor's allocation frontier.
use super::*;

/// 🧮️ Exercises a denied grant, a charged overage, zero-charge retry and source handback.
pub fn run(small: usize, reserve: usize, staged: usize, retry: usize) {
    let document = PsdDocument { depth: 8, width: 2, height: 1, color_mode: PsdColorMode::Grayscale, composite: vec![] };
    let layer = PsdLayer { rect: PsdRect { top: 0, left: 0, bottom: 1, right: 2 }, planes: vec![crate::PsdPlane { id: 0, data: vec![1, 2] }], mask: None };
    let mut cursor = PsdRasterSamples::layer(&document, &layer).unwrap();
    let grant = |capacity| RetainedCloneGrant { maximum_items: 16, maximum_copy_bytes: 32768, maximum_capacity_bytes: capacity, maximum_release_bytes: 1 << 20, maximum_depth: 16 };
    match cursor.advance(grant(small), 1).unwrap() { RetainedCloneStep::Progress(progress) => assert_eq!(progress, RetainedCloneProgress::default()), RetainedCloneStep::Complete(_) => panic!("small grant completed") }
    let bytes = Vec::with_capacity(staged); let actual = bytes.capacity(); assert!(actual > reserve); cursor.bytes = Some(bytes);
    let first = cursor.advance(grant(reserve), 1).err().expect("overage must fail");
    assert_eq!(first.kind, ValueRefusalKind::InvariantViolated); assert_eq!(first.retained_progress().retained_capacity_bytes, actual);
    assert!(!cursor.done()); assert!(cursor.take().is_none());
    let second = cursor.advance(grant(retry), 1).err().expect("failure must remain terminal");
    assert_eq!(second.kind, first.kind); assert_eq!(second.retained_progress(), RetainedCloneProgress::default());
    let returned = cursor.retire().expect("source must be returned"); assert_eq!(returned.0.capacity(), actual); assert!(cursor.retire().is_none());
}
