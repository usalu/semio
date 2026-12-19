//! 🗜️ The Rust twin reads the backing-store pressure like the TypeScript function and takes back what admission charges with `pressureCharge.backingBasisPoints` like the independent Python oracle: the compressed memory plus the swap in use, and the excess above the share of the physical memory.
//! @see ./🐍️.py
//! @see ./🔣️.json
use semio_framework_capacity_decision::{admission_host, backing_pressure};
use serde_json::{json, Value};
use std::process::Command;

#[test]
fn the_gate_charges_the_backing_pressure_above_the_share() {
    let vectors: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let build: Value = serde_json::from_str(include_str!("../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json")).unwrap();
    let script = format!("{}/../../../🧪️tests/🗜️backing-model/🐍️.py", env!("CARGO_MANIFEST_DIR"));
    let done = Command::new("python3").args(["-I", &script]).output().expect("python3");
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    let rows: Vec<Value> = serde_json::from_slice(&done.stdout).unwrap();
    assert_eq!(rows.len(), vectors["cases"].as_array().unwrap().len());
    for row in rows {
        let mut policy = build["hostCapacity"].clone();
        policy["memory"]["pressureCharge"]["backingBasisPoints"] = row["share"].clone();
        let host = json!({"version": 1, "atMs": 1, "platform": "darwin", "cores": 10, "totalMegabytes": vectors["total"], "availableMegabytes": vectors["available"], "pressure": "normal", "swapUsedMegabytes": row["swap"], "swapOutMegabytesPerSecond": 100, "compressedMegabytes": row["compressed"], "load": 0, "openFiles": 1000, "openFilesMaximum": 245760,"attachedImages": null});
        assert_eq!(backing_pressure(&host), row["backing"].as_f64().unwrap(), "{row}");
        let charged = admission_host(&policy, &host);
        assert_eq!(vectors["available"].as_f64().unwrap() - charged["availableMegabytes"].as_f64().unwrap(), row["taken"].as_f64().unwrap(), "{row}");
    }
}
