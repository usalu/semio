//! 🧪️ Face-aligned preview values retain their logical index order.

use super::PreviewValues;

#[test]
fn face_chunks_match_language_neutral_order() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("preview-values.json")).unwrap();
    let chunks: Vec<Vec<u32>> = serde_json::from_value(fixture["chunks"].clone()).unwrap();
    let expected: Vec<u32> = serde_json::from_value(fixture["expected"].clone()).unwrap();
    let mut values = PreviewValues::default();
    for chunk in chunks { values.push_chunk(chunk); }
    let mut same = PreviewValues::default();
    same.push_chunk(expected.clone());
    assert_eq!(values, same);
    assert_eq!(values.len(), expected.len());
    assert_eq!(values.iter().copied().collect::<Vec<_>>(), expected);
    for (index, expected) in expected.iter().enumerate() {
        assert_eq!(values.get(index), Some(expected));
        assert_eq!(&values[index], expected);
    }
    assert_eq!(values.get(expected.len()), None);
}
