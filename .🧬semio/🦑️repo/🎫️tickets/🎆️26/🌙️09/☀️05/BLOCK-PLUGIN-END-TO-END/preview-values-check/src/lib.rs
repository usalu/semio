#[path = "../../../../../../../../../✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep/📋️preview-values/🦀️.rs"]
mod preview_values;

#[test]
fn ordered_chunks() {
    let mut values = preview_values::PreviewValues::default();
    for chunk in [vec![0, 1, 2], vec![], vec![3, 4]] { values.push_chunk(chunk); }
    assert_eq!(values.iter().copied().collect::<Vec<_>>(), vec![0, 1, 2, 3, 4]);
    assert_eq!(values.len(), 5);
    assert_eq!(values.get(3), Some(&3));
    assert_eq!(values.get(5), None);
    assert_eq!(values[4], 4);
}
