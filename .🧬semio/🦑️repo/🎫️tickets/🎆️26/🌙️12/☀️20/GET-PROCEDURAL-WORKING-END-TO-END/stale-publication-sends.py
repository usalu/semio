"""📮️ A publication overtaken by a newer document that writes no state still sends its extension requests, so the request its job counted as in flight is answered and settled: `stale-publication-sends.py <tree>...`; refuses a tree that differs."""
import json, os, sys

P = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/"
ROOT = P + "🧵️instance/📄️docs/📥️staging/🧵️instance-root/🦀️.rs"
EXPORT = P + "🧵️instance/🦀️.rs"
PUBLICATION = P + "🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🦀️.rs"
UNIT = P + "🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs"
TESTS = P + "🧪️tests/🔬️app-typed-command-full-operation/🦀️.rs"
FIXTURE = P + "🧪️tests/🔬️app-typed-command-full-operation/🧫️fixtures/📮️stale-publication.json"
ROWS = [
    {"name": "a fresh publication", "fresh": True, "writesState": True, "sendsRequests": False, "rejected": False},
    {"name": "an overtaken evaluation tick that asks an extension", "fresh": False, "writesState": False, "sendsRequests": True, "rejected": False},
    {"name": "an overtaken publication that writes the document", "fresh": False, "writesState": True, "sendsRequests": True, "rejected": True},
    {"name": "an overtaken publication that asks nothing", "fresh": False, "writesState": False, "sendsRequests": False, "rejected": True},
]
HELPER = '''/// 📮️ Whether a publication is rejected because a newer commit superseded its root. One that writes no state and carries
/// extension requests still sends them: its job already counted them as in flight, and only their answers settle that count.
pub fn overtaken_publication_is_rejected(fresh: bool, writes_state: bool, sends_requests: bool) -> bool {
    !fresh && (writes_state || !sends_requests)
}

'''
LAW = '''
#[test]
fn an_overtaken_publication_that_writes_nothing_still_sends_its_requests() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/📮️stale-publication.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let flag = |key: &str| row[key].as_bool().unwrap();
        assert_eq!(semio_plugin_instance_app::overtaken_publication_is_rejected(flag("fresh"), flag("writesState"), flag("sendsRequests")), flag("rejected"), "{}", row["name"]);
    }
}
'''
OLD = "        if !typed_operation_document_is_fresh(&mounted.operation, mounted.canonical_revision, live_revision, live_generation) || stale_window_config {\n"
NEW = '''        let (writes_state, sends_requests) = match mounted.publication.as_ref() {
            Some(ArtifactToolCompletionValue::Emit(Ok(emit), _)) => (
                mounted.pending_artifact_publication.is_some() || emit.has_artifact_mutations() || !emit.config_mutations.is_empty() || !emit.draft_mutations.is_empty() || !emit.window_config_mutations.is_empty(),
                !emit.extension_invocations.is_empty(),
            ),
            _ => (true, false),
        };
        if overtaken_publication_is_rejected(typed_operation_document_is_fresh(&mounted.operation, mounted.canonical_revision, live_revision, live_generation), writes_state, sends_requests) || stale_window_config {
'''


def one(text, old, new, label):
    assert text.count(old) == 1, (label, text.count(old), old[:90])
    return text.replace(old, new)


writes = {}
for tree in sys.argv[1:]:
    def read(path):
        return open(f"{tree}/{path}", encoding="utf-8").read()
    root = read(ROOT)
    assert "overtaken_publication_is_rejected" not in root, tree
    anchor = root.index("pub fn typed_operation_document_is_fresh(")
    anchor = root.rfind("\n\n", 0, anchor) + 2
    writes[f"{tree}/{ROOT}"] = root[:anchor] + HELPER + root[anchor:]
    writes[f"{tree}/{EXPORT}"] = one(read(EXPORT), "typed_operation_document_is_fresh};", "typed_operation_document_is_fresh, overtaken_publication_is_rejected};", EXPORT)
    writes[f"{tree}/{PUBLICATION}"] = one(read(PUBLICATION), "use semio_plugin_instance_docs::docs_instance_root::typed_operation_document_is_fresh;\n", "use semio_plugin_instance_docs::docs_instance_root::typed_operation_document_is_fresh;\nuse semio_plugin_instance_docs::docs_instance_root::overtaken_publication_is_rejected;\n", PUBLICATION)
    writes[f"{tree}/{UNIT}"] = one(read(UNIT), OLD, NEW, UNIT)
    tests = read(TESTS)
    assert tests.rstrip().endswith("}"), TESTS
    writes[f"{tree}/{TESTS}"] = tests + LAW
    writes[f"{tree}/{FIXTURE}"] = json.dumps(ROWS, indent=2) + "\n"
for path, text in writes.items():
    os.makedirs(os.path.dirname(path), exist_ok=True)
    open(path, "w", encoding="utf-8").write(text)
    print("wrote", path)
