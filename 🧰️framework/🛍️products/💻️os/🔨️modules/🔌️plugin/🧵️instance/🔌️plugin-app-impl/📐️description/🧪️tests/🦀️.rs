use super::*;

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
