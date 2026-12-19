use super::*;

#[test]
fn store_index_tracks_handles_and_bumps_its_epoch_on_every_removal() {
    let mut store = DrawingStore::new();
    let first = store.rect(0.0, 0.0, 1.0, 1.0).unwrap();
    let second = store.circle(0.0, 0.0, 1.0).unwrap();
    assert_eq!(store.registry_len(), 2);
    let epoch = store.epoch;
    store.dispose_sync(&first);
    assert_eq!((store.registry_len(), store.epoch), (1, epoch + 1));
    store.retain_sync(&std::iter::once(second.as_str().to_string()).collect());
    assert_eq!((store.registry_len(), store.epoch), (1, epoch + 2));
    assert!(store.rectangle_projection(&first).is_none());
}
