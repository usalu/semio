//! 🪪️ Process-owned activation generation for mounted native actor instances.

use std::sync::atomic::{AtomicU64, Ordering};
use semio_framework::kernel::ActorInstanceOpenRequest;

struct ActivationIssuer(AtomicU64);

impl ActivationIssuer {
    const fn new(last: u64) -> Self { Self(AtomicU64::new(last)) }

    fn issue(&self) -> Option<u64> {
        self.0.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |last| last.checked_add(1)).ok().and_then(|last| last.checked_add(1))
    }

    fn open_request(&self, instance_id: u32) -> Option<ActorInstanceOpenRequest> {
        Some(ActorInstanceOpenRequest { activation_generation: self.issue()?, instance_id, request_sequence: 1 })
    }
}

static MOUNTED_ACTIVATIONS: ActivationIssuer = ActivationIssuer::new(0);

pub(super) fn mounted_open_request(instance_id: u32) -> Option<ActorInstanceOpenRequest> {
    MOUNTED_ACTIVATIONS.open_request(instance_id)
}

pub(super) fn take_mounted_instance(next: &mut u32) -> Option<u32> {
    let current = *next;
    *next = current.checked_add(1)?;
    Some(current)
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework::kernel::{ActorInstanceLifecycleReceipt, ActorInstanceLifetime};

    #[test]
    fn checked_generations_match_neutral_fixture() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("activation-generation.json")).unwrap();
        let instance = fixture["instanceId"].as_u64().unwrap() as u32;
        for case in fixture["cases"].as_array().unwrap() {
            let issuer = ActivationIssuer::new(case["last"].as_str().unwrap().parse().unwrap());
            for expected in case["expected"].as_array().unwrap() {
                let request = issuer.open_request(instance);
                assert_eq!(request.map(|r| r.activation_generation.to_string()), expected.as_str().map(str::to_owned), "{}", case["name"]);
                if let Some(request) = request {
                    let wire = serde_json::to_value(request).unwrap();
                    let decoded: ActorInstanceOpenRequest = serde_json::from_value(wire).unwrap();
                    assert_eq!(decoded, request);
                    let lifetime = ActorInstanceLifetime { activation_generation: decoded.activation_generation, instance_id: decoded.instance_id, guest_lifetime: 1 };
                    let receipt = ActorInstanceLifecycleReceipt::Captured { lifetime, request_sequence: decoded.request_sequence };
                    let roundtrip: ActorInstanceLifecycleReceipt = serde_json::from_value(serde_json::to_value(receipt).unwrap()).unwrap();
                    assert_eq!(roundtrip, receipt);
                }
            }
        }
    }

    #[test]
    fn mounted_open_factory_keeps_issuing_across_recreated_pool_callers() {
        let first = mounted_open_request(1).unwrap();
        let after_pool_recreation = mounted_open_request(1).unwrap();
        assert_ne!(first.activation_generation, after_pool_recreation.activation_generation);
        assert!(first.is_valid() && after_pool_recreation.is_valid());
    }

    #[test]
    fn simultaneous_open_requests_are_unique() {
        let threads: Vec<_> = (0..8).map(|_| std::thread::spawn(|| (0..64).map(|_| mounted_open_request(1).unwrap().activation_generation).collect::<Vec<_>>())).collect();
        let generations: std::collections::BTreeSet<_> = threads.into_iter().flat_map(|thread| thread.join().unwrap()).collect();
        assert_eq!(generations.len(), 512);
    }

    #[test]
    fn mounted_instance_ids_never_wrap() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("instance-issuer.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let mut next = case["next"].as_u64().unwrap() as u32;
            let actual = case["expected"].as_array().unwrap().iter().map(|_| take_mounted_instance(&mut next).map(u64::from)).collect::<Vec<_>>();
            let expected = case["expected"].as_array().unwrap().iter().map(|value| value.as_u64()).collect::<Vec<_>>();
            assert_eq!(actual, expected, "{}", case["id"]);
        }
    }
}
