use super::*;
use ui_contract::{SurfaceId, UiDocumentAssemblyIdentity, UiDocumentLease, UiNodeId, UiNodeRecord, UiRevision};

fn lease() -> UiDocumentLease {
    let node: UiNodeRecord = serde_json::from_str(r#"{"id":0,"key":"root","component":{"type":"container","role":"plain"},"layout":{"kind":"stack","axis":"horizontal","gap":"md","padding":{"all":"none"},"align":"stretch","justify":"start","grow":true,"wrap":false},"style":{},"activity":"idle","accessibility":{},"children":[]}"#).unwrap();
    UiDocumentLease::try_publish(SurfaceId::try_from("window").unwrap(), UiDocumentAssemblyIdentity {
        generation: 7, revision: UiRevision(3), root: Some(UiNodeId(0)), layout_epoch: 0,
    }, vec![node]).unwrap()
}

/// 🧪️ Identical generations do not make credited pages from another arena owner the same source.
#[test]
fn source_stamp_follows_exact_page_owner_and_synthetic_input_stays_unstamped() {
    let first = lease();
    let foreign = lease();
    assert_ne!(first.slot_epoch(), foreign.slot_epoch());
    let mut exact = UiDocumentTree::new(first.header().unwrap()).unwrap();
    assert!(exact.bind_source(&first));
    exact.try_push_page(first.read_node_page(0).unwrap().unwrap(), 0).unwrap();
    assert!(exact.matches_source_stamp(first.slot_epoch()));
    let mut mixed = UiDocumentTree::new(first.header().unwrap()).unwrap();
    assert!(mixed.bind_source(&first));
    mixed.try_push_page(foreign.read_node_page(0).unwrap().unwrap(), 0).unwrap();
    assert_eq!(mixed.source_stamp(), None);
    let mut synthetic = UiDocumentTree::new(first.header().unwrap()).unwrap();
    synthetic.try_push_page(first.read_node_page(0).unwrap().unwrap(), 0).unwrap();
    assert_eq!(synthetic.source_stamp(), None);
    std::mem::swap(&mut exact, &mut synthetic);
    assert!(synthetic.matches_source_stamp(first.slot_epoch()));
    assert_eq!(exact.source_stamp(), None);
}
