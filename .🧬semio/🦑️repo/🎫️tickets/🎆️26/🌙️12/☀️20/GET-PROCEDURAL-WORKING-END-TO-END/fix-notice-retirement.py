"""Notices own heap text, so they retire as records; writes the changed files of <source root> below <target root>."""
import sys, pathlib
src, dst = map(pathlib.Path, sys.argv[1:3])
N = "🧰️framework/🔨️modules/⚠️diagnostic/📣️notice/"
V = "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/💎️value/🦀️.rs"
OLD = "#[derive(Clone, Debug, PartialEq, Eq, ToValue, FromValue)]\npub struct "
NEW = "#[derive(Clone, Debug, PartialEq, Eq, ToValue, FromValue, semio_framework_value::RetireOwned)]\npub struct "
TEST = '''
#[test]
fn notices_retire_all_their_text_in_bounded_steps() {
    use semio_framework_value::retained_clone::RetainedCloneGrant;
    use semio_framework_value::retirement::controlled::ControlledRetirement;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for case in fixture["appends"].as_array().unwrap() {
        let mut closing = ControlledRetirement::retain(notices(&case["add"]));
        for _ in 0..4096 {
            if closing.terminal_is_empty() {
                break;
            }
            let demand = closing.next_demand(8192).unwrap();
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
            crate::fault_wire_cursor_tests::controlled_step(&mut closing, 8192, grant).unwrap();
        }
        assert!(closing.terminal_is_empty(), "{}", case["id"]);
    }
}
'''
def change(path, edit):
    text = edit((src / path).read_text(encoding="utf-8"))
    (dst / path).parent.mkdir(parents=True, exist_ok=True)
    (dst / path).write_text(text, encoding="utf-8")
def swap(text, old, new):
    assert text.count(old) == 1, (text.count(old), old)
    return text.replace(old, new)
def notice(text):
    for name in ("NoticeText {", "Notice {"):
        text = swap(text, OLD + name, NEW + name)
    return text
def value(text):
    text = swap(text, "semio_framework_value::artifact_retire_leaf!(WidgetNotices);\n\n", "")
    return swap(text, "#[derive(Clone, Debug, Default, PartialEq)]\npub struct WidgetNotices", "#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::RetireOwned)]\npub struct WidgetNotices")
change(N + "🦀️.rs", notice)
change(N + "🧪️tests/🦀️.rs", lambda text: text.rstrip("\n") + "\n" + TEST)
change(V, value)
