"""🪟️ A window the preview run link has seen keeps its tick latch through an empty or partial roster, so it does not owe again: `preview-eval-latched.py <tree>...`; refuses a tree that differs."""
import json, os, sys

A = "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/"
TAIL = "/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️preview-eval/"
LAWS = [
    {"name": "an empty roster keeps every window", "polls": [["a", "b"], []], "latched": ["a", "b"]},
    {"name": "a partial roster keeps the absent window", "polls": [["a", "b"], ["a"], ["a", "b"]], "latched": ["a", "b"]},
    {"name": "a new window joins", "polls": [["a"], ["a", "c"]], "latched": ["a", "c"]},
    {"name": "the longest unseen window leaves first", "polls": [[f"w{index}" for index in range(16)], ["new"]], "latched": ["new"] + [f"w{index}" for index in range(1, 16)]},
]
HELPER = '''/// 🪟️ How many windows a run link keeps tick latches for.
pub const PREVIEW_EVAL_LATCHED_WINDOWS: usize = 16;

/// 🪟️ The windows whose tick latches stay: every window the link has seen, the most recently seen last. A missing latch
/// owes a tick, so pruning a window that one poll merely left out would restart a finished run again and again.
pub fn remember_latched_windows<'a>(latched: &mut Vec<String>, roster: impl Iterator<Item = &'a str>) {
    for id in roster {
        if let Some(index) = latched.iter().position(|held| held == id) {
            latched.remove(index);
        }
        latched.push(id.to_string());
    }
    let excess = latched.len().saturating_sub(PREVIEW_EVAL_LATCHED_WINDOWS);
    latched.drain(..excess);
}

'''
LAW = '''
#[test]
fn a_window_the_link_has_seen_stays_latched_through_an_empty_or_partial_roster() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🪟️latched-windows.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let mut latched = Vec::new();
        for poll in row["polls"].as_array().unwrap() {
            remember_latched_windows(&mut latched, poll.as_array().unwrap().iter().map(|id| id.as_str().unwrap()));
        }
        let mut expected = row["latched"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_string()).collect::<Vec<_>>();
        latched.sort();
        expected.sort();
        assert_eq!(latched, expected, "{}", row["name"]);
    }
}
'''
FINISHED = '''
/// ⚖️ After a finished run neither a roster that is empty or partial for one poll nor an unchanged document stamp may
/// ask for another run; a moved stamp asks for exactly one. Rows: `🧫️fixtures/🏁️finished-evaluation.json`.
#[test]
fn a_finished_evaluation_starts_again_only_when_its_document_moved() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🏁️finished-evaluation.json")).unwrap();
    let stamp = |poll: &serde_json::Value| PreviewEvalDocumentStamp { content_revision: [poll["content"].as_u64().unwrap() as u8; 32], provisional_generation: 0 };
    for row in rows.as_array().unwrap() {
        let windows: Vec<(&str, &'static str)> = row["windows"].as_array().unwrap().iter().map(|window| (text(window), "procedural-preview")).collect();
        let mut session = FlowEvalSession::new();
        let mut link = PreviewEvalRunLink::default();
        preview_eval_run_effects(&mut session, &mut link, &windows, None, true, stamp(&serde_json::json!({ "content": 1 })));
        link.requested = None;
        for (window, _) in &windows {
            session.note_window_tick_outcome(window, false, tick_grant()).expect("the window is paid");
        }
        let finished = run_view(&serde_json::json!({ "run": 1, "generation": 0, "state": "finalized" })).expect("a finished run");
        for (index, poll) in row["polls"].as_array().unwrap().iter().enumerate() {
            let roster: Vec<(&str, &'static str)> = poll["windows"].as_array().unwrap().iter().map(|window| (text(window), "procedural-preview")).collect();
            let effects = preview_eval_run_effects(&mut session, &mut link, &roster, Some(finished.poll_view()), true, stamp(poll));
            assert_eq!(effects.len() as u64, poll["starts"].as_u64().unwrap(), "{}#{index}: {effects:?}", row["name"]);
        }
        retire_run(finished);
        session.retire_cold();
    }
}
'''
FINISHED_ROWS = [{'name': 'an empty roster between two full polls', 'windows': ['edit', 'generate'], 'polls': [{'windows': ['edit', 'generate'], 'content': 1, 'starts': 0}, {'windows': [], 'content': 1, 'starts': 0}, {'windows': ['edit', 'generate'], 'content': 1, 'starts': 0}]}, {'name': 'a partial roster between two full polls', 'windows': ['edit', 'generate'], 'polls': [{'windows': ['edit'], 'content': 1, 'starts': 0}, {'windows': ['edit', 'generate'], 'content': 1, 'starts': 0}]}, {'name': 'an unchanged document stamp', 'windows': ['edit', 'generate'], 'polls': [{'windows': ['edit', 'generate'], 'content': 1, 'starts': 0}, {'windows': ['edit', 'generate'], 'content': 1, 'starts': 0}, {'windows': ['edit', 'generate'], 'content': 1, 'starts': 0}]}, {'name': 'a moved document stamp', 'windows': ['edit', 'generate'], 'polls': [{'windows': ['edit', 'generate'], 'content': 2, 'starts': 1}, {'windows': ['edit', 'generate'], 'content': 2, 'starts': 0}]}]


def one(text, old, new, label):
    assert text.count(old) == 1, (label, text.count(old), old[:90])
    return text.replace(old, new)


writes = {}
for tree in sys.argv[1:]:
    for artifact, field, kind in (("🧊️generation3d", "Vec<String>", "3d"), ("🌀️generation2d", "[Vec<String>; 2]", "2d")):
        base = f"{tree}/{A}{artifact}{TAIL}"
        run, unit = base + "⏯️tool-run/🦀️.rs", base + "🧪️tests/🔬️unit/🦀️.rs"
        text = open(run, encoding="utf-8").read()
        assert "remember_latched_windows" not in text, run
        text = one(text, "pub struct PreviewEvalRunLink {\n", f"pub struct PreviewEvalRunLink {{\n    /// 🪟️ The windows whose tick latches are kept ([`remember_latched_windows`]).\n    pub(crate) latched: {field},\n", run)
        anchor = text.rfind("\n/// ", 0, text.index("pub fn preview_eval_run_effects(")) + 1
        text = text[:anchor] + HELPER + text[anchor:]
        if kind == "3d":
            text = one(text, "    let identifiers = windows.iter().map(|(window_id, _)| *window_id).collect::<Vec<_>>();\n    let mut cursor = 0;\n", "    let identifiers = windows.iter().map(|(window_id, _)| *window_id).collect::<Vec<_>>();\n    remember_latched_windows(&mut link.latched, identifiers.iter().copied());\n    let latched = link.latched.iter().map(String::as_str).collect::<Vec<_>>();\n    let mut cursor = 0;\n", run)
        else:
            text = one(text, "window_target == target).map(|(window_id, _, _)| *window_id).collect::<Vec<_>>();\n        let mut cursor = 0;\n", "window_target == target).map(|(window_id, _, _)| *window_id).collect::<Vec<_>>();\n        remember_latched_windows(&mut link.latched[target as usize], identifiers.iter().copied());\n        let latched = link.latched[target as usize].iter().map(String::as_str).collect::<Vec<_>>();\n        let mut cursor = 0;\n", run)
        text = one(text, "retain_window_tick_latches(&identifiers, ", "retain_window_tick_latches(&latched, ", run)
        start = text.index("pub fn preview_eval_run_effects(")
        head, body = text[:start], text[start:]
        body = body.replace("0..=identifiers.len().saturating_mul(4).saturating_add(8)", "0..=latched.len().saturating_mul(4).saturating_add(8)", 1)
        writes[run] = head + body
        tests = open(unit, encoding="utf-8").read()
        writes[unit] = tests + LAW + (FINISHED if kind == "3d" else "")
        if kind == "3d":
            writes[base + "🧪️tests/🧫️fixtures/🏁️finished-evaluation.json"] = json.dumps(FINISHED_ROWS, indent=2) + "\n"
        writes[base + "🧪️tests/🧫️fixtures/🪟️latched-windows.json"] = json.dumps(LAWS, ensure_ascii=False, indent=2) + "\n"
for path, text in writes.items():
    os.makedirs(os.path.dirname(path), exist_ok=True)
    open(path, "w", encoding="utf-8").write(text)
    print("wrote", path)
