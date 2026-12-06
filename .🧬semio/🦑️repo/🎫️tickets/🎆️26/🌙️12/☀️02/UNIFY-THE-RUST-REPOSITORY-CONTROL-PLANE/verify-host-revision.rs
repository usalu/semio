//! 🧪️ Exercises the production identity reader with the real path normalizer.
#[path = "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state/🦀️.rs"]
mod machine_state;
#[path = "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🚪️client/🩺️status/🪪️identity/revision.rs"]
mod revision;

fn main() {
    let root = std::path::PathBuf::from(std::env::args_os().nth(1).unwrap());
    let policy: serde_json::Value = serde_json::from_slice(&std::fs::read(root.join("🏡️resident/🧬️schema/🔣️.json")).unwrap()).unwrap();
    let mut reads = std::collections::BTreeSet::new();
    let digest = revision::revision_from(&root, &policy["definitions"]["HostPolicy"]["const"]["serviceRevisionFiles"], |file| {
        assert!(reads.insert(file.to_owned()), "duplicate read {}", file.display());
        std::fs::read(file)
    }).unwrap();
    println!("{}", serde_json::json!({"digest":digest,"reads":reads.len()}));
}
