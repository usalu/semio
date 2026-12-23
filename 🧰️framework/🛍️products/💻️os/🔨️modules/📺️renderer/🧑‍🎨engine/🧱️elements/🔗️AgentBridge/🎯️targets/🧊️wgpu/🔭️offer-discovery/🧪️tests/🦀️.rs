//! 🧪️ Native offer discovery against the real rendezvous layout under a temporary root.

use super::*;
use semio_os_mcp_foundation::rendezvous::{mint_admission_proof, publish_offer_in, BridgeOffer, BridgeOfferScope, RENDEZVOUS_SCHEMA_VERSION};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

fn taken(discovery: &OfferDiscovery) -> Option<BridgeOffer> {
    let deadline = Instant::now() + DISCOVERY_MAX_INTERVAL;
    loop {
        if let Some(change) = discovery.take() {
            return change;
        }
        assert!(Instant::now() < deadline, "no change was discovered");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn a_running_discovery_reports_a_published_offer_and_its_withdrawal() {
    let root = std::env::temp_dir().join(format!("semio-wgpu-discovery-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let published = publish_offer_in(&root, BridgeOffer {
        schema_version: RENDEZVOUS_SCHEMA_VERSION,
        url: "ws://127.0.0.1:6300/bridge".to_owned(),
        admission_proof: mint_admission_proof(),
        principal: "agent:local".to_owned(),
        pid: std::process::id(),
        published_at_ms: u64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).expect("clock").as_millis()).expect("clock fits"),
        scope: BridgeOfferScope::Local,
    })
    .expect("offer published");
    let discovery = OfferDiscovery::start(root.clone()).expect("discovery starts");
    let offer = taken(&discovery).expect("the offer is discovered");
    assert_eq!(&offer, published.offer());
    let renewed = publish_offer_in(&root, BridgeOffer { admission_proof: mint_admission_proof(), ..published.offer().clone() }).expect("offer renewed");
    discovery.rescan();
    assert_eq!(taken(&discovery).as_ref(), Some(renewed.offer()));
    drop(renewed);
    discovery.follow_scope("null");
    assert!(taken(&discovery).is_none());
    drop(discovery);
    let _ = std::fs::remove_dir_all(&root);
}
