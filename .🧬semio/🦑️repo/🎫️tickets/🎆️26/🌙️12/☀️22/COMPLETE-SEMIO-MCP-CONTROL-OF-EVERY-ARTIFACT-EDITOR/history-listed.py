#!/usr/bin/env python3
"""🧾️ history_get lists only rows that are facts of the document, so live and reloaded give the same list; with its law.
history-listed.py [--check] [<root>]; usable more than once."""
import os, sys, json
check = '--check' in sys.argv
root = next((a for a in sys.argv[1:] if not a.startswith('--')), '/Users/ueli/Documents/semio')
W = os.path.join(root, '🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/')
texts = {}
def read(path):
    if path not in texts:
        texts[path] = open(W + path, encoding='utf8').read() if os.path.exists(W + path) else None
    return texts[path]
def sub(path, old, new):
    s = read(path)
    if new in s: return
    assert s.count(old) == 1, (path, old[:80], s.count(old))
    texts[path] = s.replace(old, new)
A = '🕰️artifact-history/🦀️.rs'
sub(A, '''                let entries = patch.get("upserts").and_then(Value::as_array).cloned().unwrap_or_default();''', '''                let entries: Vec<Value> = patch.get("upserts").and_then(Value::as_array).map(|rows| rows.iter().filter(|row| listed_entry(row)).cloned().collect()).unwrap_or_default();''')
s = read(A)
if 'pub fn listed_entry' not in s:
    at = s.index('fn stamped_head(entries: &[Value])'); at = s.rindex('\n\n', 0, at) + 2
    texts[A] = s[:at] + '''/// 🧾️ Whether a history row is a fact of the document: it names an edit or a history transition, or stands for the edits of
/// composed members. A session's other command rows (undo, redo, checkout, view) are gone after a reload, so no read lists
/// them.
pub fn listed_entry(row: &Value) -> bool {
    row["editId"].is_string() || row["transitionId"].is_string() || row["kind"] == "mutation"
}

''' + s[at:]
FIXTURE = '🧪️tests/🧫️fixtures/history-listed.json'
def row(kind, edit=None, transition=None, applied=True):
    value = {"kind": kind, "applied": applied}
    if edit: value["editId"] = edit
    if transition: value["transitionId"] = transition
    return value
e1, e2, e3 = row("mutation", "edit-1"), row("mutation", "edit-2"), row("mutation", "edit-3")
off = lambda entry: {**entry, "applied": False}
session = row("history")
cases = [
    {"name": "an edit and its undo", "live": [session, off(e1)], "reloaded": [off(e1)]},
    {"name": "undo then redo", "live": [session, session, e1], "reloaded": [e1]},
    {"name": "a checkpoint and a checkout", "live": [session, session, e1], "reloaded": [e1]},
    {"name": "a new alternative with an edit on it", "live": [e2, session, e1], "reloaded": [e2, e1]},
    {"name": "a restore is a new edit", "live": [e3, session, off(e2), e1], "reloaded": [e3, off(e2), e1]},
    {"name": "a history edit keeps its row", "live": [row("history", transition="t-1"), e1], "reloaded": [row("history", transition="t-1"), e1]},
    {"name": "edits of composed members keep their row", "live": [row("view"), row("mutation"), e1], "reloaded": [row("mutation"), e1]},
]
if read(FIXTURE) is None:
    texts[FIXTURE] = '[\n' + ',\n'.join('  ' + json.dumps(case, ensure_ascii=False) for case in cases) + '\n]\n'
Q = '🧪️tests/🔬️quick/🕰️artifact-history/🦀️.rs'
if 'listed_history_is_the_same_live_and_reloaded' not in read(Q):
    texts[Q] = read(Q).replace('''fn history_shape_admits(''', '''#[test]
fn listed_history_is_the_same_live_and_reloaded() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/history-listed.json")).expect("fixture");
    for case in cases.as_array().unwrap() {
        let listed = |side: &str| case[side].as_array().unwrap().iter().filter(|row| semio_os_mcp_workspace::artifact_history::listed_entry(row)).cloned().collect::<Vec<_>>();
        assert_eq!(listed("live"), listed("reloaded"), "{}", case["name"]);
        assert_eq!(listed("reloaded").len(), case["reloaded"].as_array().unwrap().len(), "{}", case["name"]);
    }
}

fn history_shape_admits(''', 1)
    assert 'listed_history_is_the_same_live_and_reloaded' in texts[Q], 'anchor in the artifact-history laws'
for path, text in texts.items():
    old = open(W + path, encoding='utf8').read() if os.path.exists(W + path) else None
    if text != old:
        print('would write' if check else 'wrote', path)
        if not check:
            os.makedirs(os.path.dirname(W + path), exist_ok=True)
            open(W + path, 'w', encoding='utf8').write(text)
