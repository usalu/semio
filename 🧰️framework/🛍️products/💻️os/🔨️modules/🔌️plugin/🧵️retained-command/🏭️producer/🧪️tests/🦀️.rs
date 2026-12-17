//! 🧪️ Boxed retained work must reserve its actual frame release before admission.
use super::*;
#[test]
fn producer_frame_release_is_included_in_original_admission() {
    for row in include_str!("🔣️.tsv").lines().skip(1) {
        let values: Vec<usize> = row.split('\t').map(|value| value.parse().unwrap()).collect();
        let quote = producer_frame_release(values[0], values[1], values[2]).unwrap();
        assert_eq!(quote <= values[3], values[4] == 1);
    }
    assert_eq!(producer_frame_release(100, 20, std::mem::size_of::<[u8; 16]>()).unwrap(), 136);
    assert!(producer_frame_release(usize::MAX, 0, 1).is_err());
}
