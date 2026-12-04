//! 📬️ Bounded high-water marks for starts issued by attached views.

use super::ipc::{fresh_id, LaunchReceipt};
use std::collections::{BTreeMap, VecDeque};
use std::sync::LazyLock;
use std::time::{Duration, Instant};

struct Bounds {
    detached: Duration,
    maximum_detached: usize,
}

static POLICY: LazyLock<Bounds> = LazyLock::new(|| {
    let schema: serde_json::Value = serde_json::from_str(include_str!("../../🧬️schema/🌀️daemon/🔣️.json")).expect("daemon contract");
    let policy = &schema["definitions"]["LaunchRecoveryPolicy"]["const"];
    Bounds {
        detached: Duration::from_millis(policy["detachedMilliseconds"].as_u64().unwrap()),
        maximum_detached: policy["maximumDetachedEpochs"].as_u64().unwrap() as usize,
    }
});

struct Epoch {
    owner: String,
    sequence: u64,
    expires: Option<Instant>,
}

#[derive(Default)]
pub(super) struct Delivery {
    epochs: BTreeMap<String, Epoch>,
    detached: VecDeque<String>,
}

impl Delivery {
    pub(super) fn attach(&mut self, owner: &str) -> String {
        let epoch = fresh_id("launch");
        self.epochs.insert(epoch.clone(), Epoch { owner: owner.to_owned(), sequence: 0, expires: None });
        epoch
    }

    pub(super) fn detach(&mut self, epoch: String, now: Instant) {
        if let Some(record) = self.epochs.get_mut(&epoch) {
            record.expires = Some(now + POLICY.detached);
            self.detached.push_back(epoch);
        }
        while let Some(old) = self.detached.front() {
            if self.detached.len() <= POLICY.maximum_detached && self.epochs[old].expires.is_some_and(|expires| expires > now) { break; }
            if let Some(old) = self.detached.pop_front() { self.epochs.remove(&old); }
        }
    }

    pub(super) fn claim(&mut self, owner: &str, receipt: &LaunchReceipt, now: Instant) -> bool {
        let Some(record) = self.epochs.get_mut(&receipt.epoch) else { return false; };
        if record.owner != owner || receipt.sequence <= record.sequence || record.expires.is_some_and(|expires| expires <= now) { return false; }
        record.sequence = receipt.sequence;
        true
    }

    pub(super) fn may_stop(&self, owner: &str, receipt: &LaunchReceipt, current: Option<&LaunchReceipt>, now: Instant) -> bool {
        current == Some(receipt) && self.epochs.get(&receipt.epoch).is_some_and(|epoch| {
            epoch.owner == owner && epoch.sequence >= receipt.sequence && epoch.expires.is_none_or(|expires| expires > now)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_disconnected_launch_is_recovered_only_before_its_receipt_was_observed() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🌀️control-plane/📨️launch-recovery.json")).unwrap();
        let owner = fixture["owner"].as_str().unwrap();
        let now = Instant::now();
        for case in fixture["cases"].as_array().unwrap() {
            let mut delivery = Delivery::default();
            let epoch = delivery.attach(owner);
            for sequence in case["observed"].as_array().unwrap() {
                assert!(delivery.claim(owner, &LaunchReceipt { epoch: epoch.clone(), sequence: sequence.as_u64().unwrap() }, now));
            }
            let state = case["state"].as_str().unwrap();
            if matches!(state, "detached" | "expired") { delivery.detach(epoch.clone(), now); }
            if state == "missing" { delivery = Delivery::default(); }
            let at = if state == "expired" { now + POLICY.detached } else { now };
            let receipt = LaunchReceipt { epoch, sequence: case["sequence"].as_u64().unwrap() };
            let admitted = delivery.claim(case["owner"].as_str().unwrap(), &receipt, at);
            assert_eq!(admitted, case["admit"].as_bool().unwrap(), "{}", case["name"]);
        }
    }

    #[test]
    fn detached_delivery_epochs_remain_bounded() {
        let now = Instant::now();
        let mut delivery = Delivery::default();
        let first = delivery.attach("view");
        delivery.detach(first.clone(), now);
        for _ in 0..POLICY.maximum_detached {
            let epoch = delivery.attach("view");
            delivery.detach(epoch, now);
        }
        assert_eq!(delivery.epochs.len(), POLICY.maximum_detached);
        assert!(!delivery.claim("view", &LaunchReceipt { epoch: first, sequence: 1 }, now));
    }

    #[test]
    fn a_stop_only_reaches_the_current_attempt_of_its_original_view() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🌀️control-plane/📨️launch-recovery.json")).unwrap();
        let owner = fixture["owner"].as_str().unwrap();
        let now = Instant::now();
        for case in fixture["stopCases"].as_array().unwrap() {
            let mut delivery = Delivery::default();
            let epoch = delivery.attach(owner);
            let receipt = LaunchReceipt { epoch: epoch.clone(), sequence: 1 };
            assert!(delivery.claim(owner, &receipt, now));
            let current = LaunchReceipt { epoch: epoch.clone(), sequence: case["attempt"].as_u64().unwrap() };
            let state = case["state"].as_str().unwrap();
            if matches!(state, "detached" | "expired") { delivery.detach(epoch, now); }
            if state == "missing" { delivery = Delivery::default(); }
            let at = if state == "expired" { now + POLICY.detached } else { now };
            assert_eq!(delivery.may_stop(case["owner"].as_str().unwrap(), &receipt, Some(&current), at), case["stop"].as_bool().unwrap(), "{}", case["name"]);
        }
    }
}
