use super::*;

fn tree() -> UiDocumentTree {
    UiDocumentTree::new(UiDocumentLeaseHeader {
        generation: 7, surface: SurfaceId::try_from("window").unwrap(), revision: UiRevision(3),
        root: UiNodeId(0), layout_epoch: 0, node_count: 1,
    }).unwrap()
}

fn record() -> UiNodeRecord {
    serde_json::from_str(r#"{"id":0,"key":"root","component":{"type":"container","role":"plain"},"layout":{"kind":"stack","axis":"horizontal","gap":"md","padding":{"all":"none"},"align":"stretch","justify":"start","grow":true,"wrap":false},"style":{},"activity":"idle","accessibility":{},"children":[]}"#).unwrap()
}

/// 🧪️ A copied lineage never equates a different or reused arena owner.
#[test]
fn source_stamp_rejects_foreign_reused_synthetic_and_changed_input() {
    let mut source = tree();
    assert_eq!(source.source_stamp(), None);
    source.try_upsert_record(record()).unwrap();
    source.source_stamp = Some((4, 9));
    assert!(source.matches_source_stamp(Some((4, 9))));
    assert!(!source.matches_source_stamp(Some((5, 9))));
    assert!(!source.matches_source_stamp(Some((4, 10))));
    assert!(!source.matches_source_stamp(None));
    let mut copy = source.credited_baseline();
    assert!(copy.matches_source_stamp(Some((4, 9))));
    copy.try_copy_credited_record(&source, 0).unwrap();
    assert!(copy.matches_source_stamp(Some((4, 9))));
    copy.try_upsert_record(record()).unwrap();
    assert_eq!(copy.source_stamp(), None);
    assert!(source.matches_source_stamp(Some((4, 9))));
}
