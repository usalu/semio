//! 🧰️ Shared temporary directories and fixture builders for ledger tests.

use std::{fs, path::{Path, PathBuf}, time::{Duration, Instant}};

use serde_json::json;

use super::{AdmissionReceipt, LedgerTransaction, MonitorPolicy};

pub struct Scratch(pub PathBuf);
impl Scratch {
    pub fn new(kind: &str, name: &str) -> Self {
        let artifacts = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        fs::create_dir_all(&artifacts).unwrap();
        let directory = artifacts.canonicalize().unwrap().join(format!("{kind}-{name}-{}", std::process::id()));
        fs::create_dir(&directory).unwrap();
        Self(directory)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
}

pub fn acquire(root: &Path) -> LedgerTransaction {
    let end = Instant::now() + Duration::from_secs(3);
    loop {
        if let Some(tx) = LedgerTransaction::try_acquire(root).unwrap() { return tx; }
        assert!(Instant::now() < end);
        std::thread::sleep(Duration::from_millis(10));
    }
}

pub fn timing() -> MonitorPolicy {
    MonitorPolicy::new(Duration::from_millis(20), Duration::from_millis(10), Duration::from_secs(5), Duration::from_secs(2), Duration::from_secs(4)).unwrap()
}
pub fn wires(pid: u64, start: u64, boot: u64, at: u64) -> (Vec<u8>, Vec<u8>) {
    let row = json!({"revision":1,"id":"held-1234","operation":"command","priority":"batch","jobs":1,"cpu":1,
        "reservedMegabytes":64,"retainReservation":true,"observedMegabytes":null,"pid":pid,"startMs":start,"bootAtMs":boot,"admittedAtMs":at});
    let waiter = json!({"pid":pid,"startMs":start,"arrivedAtMs":at,
        "request":{"id":"held-1234","operation":"command","priority":"batch","minimumJobs":1,"preferredJobs":1,"cpuPerJob":1,
            "fixedMegabytes":0,"perJobMegabytes":64,"minimumMegabytes":64,"retainReservation":true}});
    (serde_json::to_vec(&waiter).unwrap(), serde_json::to_vec(&row).unwrap())
}

pub fn issue(root: &Path, waiter: &[u8], grant: &[u8]) -> AdmissionReceipt {
    let mut tx = acquire(root);
    tx.enqueue(waiter).unwrap();
    tx.admit_held(waiter, grant, None).unwrap()
}
