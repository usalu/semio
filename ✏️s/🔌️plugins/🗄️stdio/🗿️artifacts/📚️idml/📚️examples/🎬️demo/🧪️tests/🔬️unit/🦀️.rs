use super::*;
use crate::{IdmlPackage, IdmlSnapshot, DOCUMENT_SCHEMA};
use semio_framework_pack_json::{from_json_str, to_json_string, JsonMemberPolicy};

#[test]
fn the_demo_package_decodes_and_round_trips() {
    let package = IdmlPackage::decode(NATIVE_BYTES).expect("the demo package admits");
    assert!(!package.dom_version().is_empty());
    assert_eq!(IdmlPackage::decode(&package.encode().expect("the package encodes")).expect("the encoding admits"), package);
}

#[test]
fn the_example_names_itself() {
    assert_eq!(ID, "demo");
    let _ = label();
}

#[test]
fn the_snapshot_carries_and_protects_its_document_schema() {
    let snapshot = IdmlSnapshot::from_package(IdmlPackage::decode(NATIVE_BYTES).expect("the demo package admits"));
    assert_eq!(snapshot.schema, DOCUMENT_SCHEMA);
    let text = to_json_string(&snapshot);
    assert!(text.contains("\"schema\":\"stdio.idml\""));
    assert_eq!(from_json_str::<IdmlSnapshot>(&text, JsonMemberPolicy::Reject).expect("the snapshot admits"), snapshot);
    assert!(from_json_str::<IdmlSnapshot>(&text.replace("stdio.idml", "stdio.other"), JsonMemberPolicy::Reject).is_err());
    let mut forged = snapshot;
    forged.schema = "stdio.other".into();
    assert!(forged.package().is_err());
}
