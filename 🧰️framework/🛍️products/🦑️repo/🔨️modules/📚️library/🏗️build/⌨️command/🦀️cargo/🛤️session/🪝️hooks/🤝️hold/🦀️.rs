//! 🤝 Holds an inspectable Cargo attempt without consuming a retry's session.

pub(crate) fn serve(requested: bool, disk_full: bool, compiler_temporary: bool) -> bool {
    requested && !disk_full && !compiler_temporary
}

#[cfg(test)]
#[test]
fn hold_waits_for_an_inspectable_attempt() {
    let contract: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
    for row in contract["cases"].as_array().unwrap() {
        let value = |key| row[key].as_bool().unwrap();
        assert_eq!(serve(value("requested"), value("diskFull"), value("compilerTemporary")), value("hold"), "{}", row["name"]);
    }
}
