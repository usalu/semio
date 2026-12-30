#!/usr/bin/env python3
"""⚖️ A preview window settles only when no node of its current inputs is queued or computing (flow host, 2D and 3D)."""
import json, re, sys
from pathlib import Path

HOME = Path.home()
TREES = [HOME / ".l/3f08/release27", HOME / ".l/3f08/import27", HOME / "Documents/semio"]
HOST = "🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host"
LATCH = f"{HOST}/📥️evaluation-source/🔒️window-latch/🦀️.rs"
SESSION = f"{HOST}/⏱️eval-session/🔒️window-tick-latch/🦀️.rs"
RECEIVER = f"{HOST}/📥️evaluation/🦀️.rs"
LAW = f"{HOST}/🧪️tests/🔬️unit/🧮️settle-only-computed-laws/🦀️.rs"
CASES = f"{HOST}/🧪️tests/🔬️unit/🧮️settle-only-computed-laws/🔣️.json"
ANY = "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/{}/🏅️standards/🔖️1/🪆️subsets/✳️any"


def fail(label, found):
    sys.exit(f"anchor {label}: found {found} times")


def once(text, old, new, label):
    if new in text:
        return text
    if text.count(old) != 1:
        fail(label, text.count(old))
    return text.replace(old, new, 1)


def sub_once(text, pattern, replacement, label, flags=0):
    text, count = re.subn(pattern, replacement, text, flags=flags)
    if count != 1:
        fail(label, count)
    return text


def latch(text):
    if "stalls" in text:
        return text
    text = once(text, "    pub fresh: bool,\n}\n", "    pub fresh: bool,\n    /// ⏸️ Ticks in a row that left nodes pending and changed nothing.\n    pub stalls: u8,\n    /// 🔎️ Digest of the node states the last such tick left.\n    pub seen: u64,\n}\n\n/// 🚧️ How many unchanged re-arms a window gets before its preview is refused.\npub const FLOW_WINDOW_STALL_LIMIT: u8 = 3;\n", "latch.fields")
    return once(text, "latch.in_flight=latch.in_flight.saturating_sub(1);if give_up{", "latch.in_flight=latch.in_flight.saturating_sub(1);latch.stalls=if give_up{u8::MAX}else{0};if give_up{", "latch.settle")


METHODS = '''impl FlowEvalSession{
 /// ⏳️ Whether a node of the current inputs is still queued or computing; computed, faulted, blocked and disabled nodes are not.
 pub fn nodes_pending(&self)->bool{let status=self.status_json();status.contains(r#""status":"queued""#)||status.contains(r#""status":"computing""#)}
 /// 🛑️ Whether the window used up its unchanged re-arms while nodes are still pending, so its preview is refused instead of settling silently.
 pub fn preview_window_stalled(&self,window_id:&str)->bool{self.nodes_pending()&&self.window_tick_latches.get(&flow_eval_window_key(window_id)).is_some_and(|latch|latch.stalls==semio_os_flow_host_source::window_latch::FLOW_WINDOW_STALL_LIMIT)}
 /// 🧮️ Counts a tick that left pending nodes exactly as it found them; a call, unfinished work or a changed node state starts over.
 fn account_window_stall(&mut self,fingerprint:u64,unfinished:bool){
  let pending=self.nodes_pending();
  let mut hasher=std::collections::hash_map::DefaultHasher::new();std::hash::Hash::hash(self.status_json(),&mut hasher);let seen=std::hash::Hasher::finish(&hasher);
  let Some(latch)=self.state.window_tick_latches.get_mut(&fingerprint)else{return};
  if unfinished||!pending{latch.stalls=0;latch.seen=0}else if latch.seen!=seen{latch.seen=seen;latch.stalls=0}else if latch.stalls<semio_os_flow_host_source::window_latch::FLOW_WINDOW_STALL_LIMIT{latch.stalls+=1}
 }
}
'''


def session(text):
    if "account_window_stall" in text:
        return text
    text = once(text, "            Some(latch) => (latch.fresh || latch.unfinished) && !latch.armed && latch.in_flight == 0,\n", "            Some(latch) => (latch.fresh || latch.unfinished || (latch.stalls < semio_os_flow_host_source::window_latch::FLOW_WINDOW_STALL_LIMIT && self.nodes_pending())) && !latch.armed && latch.in_flight == 0,\n", "session.owed")
    text = once(text, "        latch.unfinished = false;\n        latch.fresh = false;\n        latch.owed = false;\n", "        latch.unfinished = false;\n        latch.fresh = false;\n        latch.owed = false;\n        latch.stalls = u8::MAX;\n", "session.abandon")
    text = once(text, "        latch.in_flight = latch.in_flight.saturating_sub(1);\n        if latch.in_flight == 0 && latch.owed {\n", "        latch.in_flight = latch.in_flight.saturating_sub(1);\n        latch.stalls = 0;\n        if latch.in_flight == 0 && latch.owed {\n", "session.settle")
    text = once(text, "let latch=self.window_tick_key_latch_mut(key,grant)?;latch.unfinished=unfinished;latch.fresh=false;\n", "let latch=self.window_tick_key_latch_mut(key,grant)?;latch.unfinished=unfinished;latch.fresh=false;\n        self.account_window_stall(key.fingerprint(),unfinished);\n", "session.outcome")
    return text.rstrip("\n") + "\n" + METHODS + '\n#[cfg(test)]\n#[path = "../../🧪️tests/🔬️unit/🧮️settle-only-computed-laws/🦀️.rs"]\nmod settle_only_computed_laws;\n'


def receiver(text):
    mark = 'record_run(|session|format!(r#"{{"folded"'
    if mark in text or "record_run" not in (ROOT / SESSION).read_text():
        return text
    return once(text, "self.fields.take();self.received=true;", 'self.fields.take();self.received=true;session.record_run(|session|format!(r#"{{"folded":{},"progress":{},"window":{}}}"#,address.node_hash,session.has_evaluation_progress(address.node_hash),session.window_tick_reason(address.window_id)));', "receiver.diagnostics")


ROWS = [
    {"name": "flags clear with a queued node owe a tick", "status": "queued", "steps": ["tick"], "owed": True, "stalled": False},
    {"name": "flags clear with a computing node and no call owe a tick", "status": "computing", "steps": ["tick"], "owed": True, "stalled": False},
    {"name": "three unchanged re-arms end in the refusal", "status": "queued", "steps": ["tick", "tick", "tick", "tick"], "owed": False, "stalled": True},
    {"name": "a changed node state starts the count over", "status": "queued", "steps": ["tick", "tick", "tick", "computing", "tick"], "owed": True, "stalled": False},
    {"name": "a sent call starts the count over and waits", "status": "queued", "steps": ["tick", "tick", "tick", "call"], "owed": False, "stalled": False},
    {"name": "the folded reply owes the next tick", "status": "queued", "steps": ["call", "reply"], "owed": True, "stalled": False},
    {"name": "a computed graph is never armed again", "status": "ok", "steps": ["tick"], "owed": False, "stalled": False},
    {"name": "a faulted node settles", "status": "error", "steps": ["tick"], "owed": False, "stalled": False},
    {"name": "a blocked node settles", "status": "blocked", "steps": ["tick"], "owed": False, "stalled": False},
    {"name": "a disabled node settles", "status": "disabled", "steps": ["tick"], "owed": False, "stalled": False},
    {"name": "a halted evaluation is not armed again", "status": "queued", "steps": ["tick", "halt"], "owed": False, "stalled": False},
    {"name": "an abandoned window stays quiet", "status": "queued", "steps": ["tick", "abandon"], "owed": False, "stalled": False},
]

LAW_TEXT = '''use super::*;

/// 🎟️ A grant no latch transition runs short of.
fn grant() -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 26, maximum_capacity_bytes: 1 << 28, maximum_release_bytes: 1 << 28, maximum_depth: 4_096 }
}

/// 🧾️ The status text of seven computed nodes and one node in `state`.
fn status(state: &str) -> String {
    let mut nodes: Vec<String> = (0..7).map(|index| format!(r#""n{index}":{{"status":"ok"}}"#)).collect();
    nodes.push(format!(r#""last":{{"status":"{state}"}}"#));
    format!("{{{}}}", nodes.join(","))
}

/// ⚖️ LAW: a window settles only when no node of its current inputs is pending, and unchanged re-arms are bounded.
#[test]
fn a_window_settles_only_when_its_nodes_are_computed() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        let mut session = FlowEvalSession::new();
        session.state.status_json = status(row["status"].as_str().unwrap());
        assert!(session.arm_window_tick("left", grant()).unwrap().0, "{name}");
        for step in row["steps"].as_array().unwrap() {
            match step.as_str().unwrap() {
                "tick" => {
                    session.begin_window_tick("left", grant()).unwrap();
                    session.note_window_tick_outcome("left", false, grant()).unwrap();
                }
                "call" => {
                    session.begin_window_tick("left", grant()).unwrap();
                    session.note_window_tick_outcome("left", true, grant()).unwrap();
                    session.note_window_extensions_in_flight("left", 1, grant()).unwrap();
                }
                "reply" => {
                    session.settle_window_extension("left", grant()).unwrap();
                }
                "halt" => session.halt_evaluation(1),
                "abandon" => {
                    session.abandon_window_tick("left", grant()).unwrap();
                }
                state => session.state.status_json = status(state),
            }
        }
        assert_eq!(session.window_tick_owed("left"), row["owed"].as_bool().unwrap(), "{name}: owed");
        assert_eq!(session.preview_window_stalled("left"), row["stalled"].as_bool().unwrap(), "{name}: refused");
        session.retire_cold();
    }
}
'''

REFUSAL_EN = "The preview could not be computed. Change the graph to try again."
REFUSAL_DE = "Die Vorschau konnte nicht berechnet werden. Ändern Sie den Graphen, um es erneut zu versuchen."


def notices_2d(text):
    if "PREVIEW_EVAL_REFUSED" in text:
        return text
    text = once(text, 'pub const PREVIEW_EVAL_SESSION_CLOSING: &str = "generation2d.preview.session-closing";\n', 'pub const PREVIEW_EVAL_SESSION_CLOSING: &str = "generation2d.preview.session-closing";\n\n/// 🚧️ The refusal code of a preview whose nodes stopped advancing.\npub const PREVIEW_EVAL_REFUSED: &str = "generation2d.preview.refused";\n', "notice2d.code")
    text = once(text, "LazyLock<[(&str, LocalizedLabel); 2]> = std::sync::LazyLock::new(|| {\n        [\n", f'LazyLock<[(&str, LocalizedLabel); 3]> = std::sync::LazyLock::new(|| {{\n        [\n            (PREVIEW_EVAL_REFUSED, LocalizedLabel::native("{REFUSAL_EN}", "{REFUSAL_DE}")),\n', "notice2d.list")
    return text


def editor_2d(text):
    if "preview_window_stalled" in text:
        return text
    head = "            link.note_evaluated(target, generation2d_preview_digest(target, committed.snapshot, cfg, provisional_generation));\n"
    return once(text, head, head + f'''            if session.preview_window_stalled(&payload.window_id) {{
                return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(semio_s_artifact_procedural_2d_preview_eval::PREVIEW_EVAL_REFUSED), "{REFUSAL_EN}"));
            }}
''', "editor2d.raise")


def editor_3d(text):
    if "preview_window_stalled" in text:
        return text
    return once(text, "    let (outcome, progress) = outcome?;\n    Ok((outcome.map(|outcome| (\n", '''    let (outcome, progress) = outcome?;
    if outcome.as_ref().is_some_and(|outcome| outcome.extension_invocations.is_empty()) && session.preview_window_stalled(window_id) {
        return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "the preview nodes stopped advancing"));
    }
    Ok((outcome.map(|outcome| (
''', "editor3d.raise")


def literals(text):
    return re.sub(r"(FlowEvalWindowTickLatch ?\{(?:(?!\.\.|\}).)*?fresh: ?(?:false|true))\}", r"\1,..Default::default()}", text)


ROOT = None


def main():
    global ROOT
    check = "--check" in sys.argv
    for tree in [Path(a) for a in sys.argv[1:] if a != "--check"] or TREES:
        ROOT = tree
        outputs = {}
        for path, edit in ((LATCH, latch), (SESSION, session), (RECEIVER, receiver)):
            outputs[tree / path] = edit((tree / path).read_text())
        d2, d3 = tree / ANY.format("🌀️generation2d"), tree / ANY.format("🧊️generation3d")
        for target, edit in ((d2 / "🧵️preview-eval/⏯️tool-run/🦀️.rs", notices_2d), (d2 / "✏️editor/🧵️retained-commands/🦀️.rs", editor_2d), (d3 / "✏️editor/🎮️commands/⏱️flow-eval-tick/🦀️.rs", editor_3d)):
            outputs[target] = edit(target.read_text())
        artifact = tree / "✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained"
        for path in [*(tree / HOST).rglob("*.rs"), *artifact.rglob("*.rs")]:
            if path in outputs:
                continue
            text = path.read_text()
            if "FlowEvalWindowTickLatch" in text and literals(text) != text:
                outputs[path] = literals(text)
        outputs[tree / LAW] = LAW_TEXT
        outputs[tree / CASES] = json.dumps(ROWS, indent=2) + "\n"
        for target, text in outputs.items():
            if target.exists() and target.read_text() == text:
                continue
            print(f"{tree.name}: {'would write' if check else 'wrote'} {str(target).split(str(tree) + '/')[1][-110:]}")
            if not check:
                if str(tree).startswith(str(HOME / ".l/3f08/c")):
                    sys.exit("sealed captures are read only")
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_text(text)


main()
