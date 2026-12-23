use super::*;
use semio_plugin_instance_members::{member_address_v1, split_mutation_address_v1};

#[test]
fn reads_the_declared_members_of_the_shared_fixtures() {
    let fixtures = parse(include_str!("🧫️fixtures/🔣️.json")).expect("fixture JSON");
    for case in fixtures.get("cases").and_then(DslValue::as_array).expect("cases") {
        let snapshot = semio_framework_pack_json::to_json_string(case.get("snapshot").expect("snapshot"));
        let members = snapshot_members_v1(&snapshot, &|id| case.get("documents").and_then(|documents| documents.get(id)).cloned());
        assert_eq!(semio_framework_pack_json::to_json_string(&members), semio_framework_pack_json::to_json_string(case.get("members").expect("members")), "{:?}", case.get("name"));
        let initial = creatable_members_v1(&snapshot, &|id| case.get("documents").and_then(|documents| documents.get(id)).cloned());
        assert_eq!(semio_framework_pack_json::to_json_string(&initial), semio_framework_pack_json::to_json_string(case.get("initial").expect("initial")), "{:?}", case.get("name"));
    }
}

#[test]
fn labels_a_mutation_in_every_declared_language() {
    let fixtures = parse(include_str!("🧫️fixtures/🔣️.json")).expect("fixture JSON");
    for case in fixtures.get("labels").and_then(DslValue::as_array).expect("labels") {
        let schema = semio_framework_pack_json::to_json_string(case.get("schema").expect("schema"));
        let label = mutation_label_v1(Some(&schema), case.get("displayName").and_then(DslValue::as_str).expect("display name"));
        assert_eq!(semio_framework_pack_json::to_json_string(&label), semio_framework_pack_json::to_json_string(case.get("label").expect("label")), "{:?}", case.get("name"));
    }
}

#[test]
fn addresses_composed_children_as_the_shared_fixtures_say() {
    let fixtures = parse(include_str!("🧫️fixtures/🔣️.json")).expect("fixture JSON");
    for case in fixtures.get("addresses").and_then(DslValue::as_array).expect("addresses") {
        let word = |key: &str| case.get(key).and_then(DslValue::as_str);
        let address = member_address_v1(word("slot").expect("slot"), word("childId").expect("child"), case.get("inSlot").and_then(DslValue::as_u64).expect("count") as usize);
        assert_eq!(Some(address.as_str()), word("address"));
        let name = format!("{address}/{}", word("kind").expect("kind"));
        assert_eq!(split_mutation_address_v1(&name), Some((word("slot").expect("slot"), Some(word("childId").expect("child")).filter(|_| address.contains(':')), word("kind").expect("kind"))));
    }
    assert_eq!(split_mutation_address_v1("rename-note"), None);
}
