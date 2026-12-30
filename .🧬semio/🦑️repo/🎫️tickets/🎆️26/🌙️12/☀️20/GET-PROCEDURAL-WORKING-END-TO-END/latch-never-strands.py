"""🔒️ No window latch state may hold work that nobody sends: a settlement never arms what its caller cannot dispatch, giving up a failed answer keeps the debt of inputs that moved while it was in flight: `latch-never-strands.py <tree>...`; refuses a tree that differs."""
import json, os, re, sys

F = "🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/"
LATCH = F + "⏱️eval-session/🔒️window-tick-latch/🦀️.rs"
RECORD = F + "📥️evaluation-source/🔒️window-latch/🦀️.rs"
RETIREMENT = F + "🧹️retirement/🧪️tests/🧹️retirement/🦀️.rs"
LAWS = F + "🧪️tests/🔬️unit/🔁️extension-bridge-and-chain-census-laws/🦀️.rs"
FIXTURE = F + "🧪️tests/🔬️unit/🔁️extension-bridge-and-chain-census-laws/🧫️fixtures/🔒️latch-transitions.json"
A = "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/"
S = "/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️preview-eval/"
D3, D2 = A + "🧊️generation3d" + S, A + "🌀️generation2d" + S

ARMING = """        if latch.in_flight == 0 && latch.owed && !latch.armed {
            latch.armed = true;
            latch.fresh = false;
            latch.owed = false;
"""
OWING = """        if latch.in_flight == 0 && latch.owed {
            latch.unfinished = true;
            latch.fresh = false;
            latch.owed = false;
"""
GIVE_UP = "if give_up{latch.unfinished=false;latch.fresh=false;latch.owed=false;}let armed=latch.in_flight==0&&!latch.armed&&(latch.owed||latch.unfinished);"
KEEP_DEBT = "if give_up{latch.unfinished=latch.owed;latch.fresh=false;latch.owed=false;}let armed=!give_up&&latch.in_flight==0&&!latch.armed&&(latch.owed||latch.unfinished);"
ANCHOR = "    /// 🔁️ Allows an owed, uncancelled continuation only within the caller’s time budget.\n"
MOVED = """    /// 🚚️ The inputs of a window moved: it owes a tick, and an answer still in flight belongs to the old inputs, so the debt
    /// survives even when that answer is given up.
    pub fn note_window_inputs_moved(&mut self, window_id: &str, grant: RetainedCloneGrant) -> Result<RetainedCloneProgress, ValueError> {
        let progress = self.note_window_tick_outcome(window_id, true, grant)?;
        if self.window_extensions_in_flight(window_id) > 0 {
            self.window_tick_key_latch_mut(FlowEvalWindowKey::cold(window_id), grant)?.owed = true;
        }
        Ok(progress)
    }

"""
ROWS = [
    {"name": "inputs move during an evaluation, the answer is accepted", "steps": ["arm", "begin", "send 1", "done", "moved", "settle"], "owed": True, "armed": False, "inFlight": 0},
    {"name": "a tick arrives during an evaluation, the answer is accepted", "steps": ["arm", "begin", "send 1", "done", "arm", "settle"], "owed": True, "armed": False, "inFlight": 0},
    {"name": "inputs move during an evaluation, the answer is given up", "steps": ["arm", "begin", "send 1", "moved", "giveUp"], "owed": True, "armed": False, "inFlight": 0},
    {"name": "a fault for the current inputs stops", "steps": ["arm", "begin", "send 1", "giveUp"], "owed": False, "armed": False, "inFlight": 0},
    {"name": "two answers in flight, inputs move, one given up, one accepted", "steps": ["arm", "begin", "send 2", "moved", "giveUp", "settle"], "owed": True, "armed": False, "inFlight": 0},
    {"name": "two answers in flight, one still out owes nothing yet", "steps": ["arm", "begin", "send 2", "moved", "settle"], "owed": False, "armed": False, "inFlight": 1},
    {"name": "cancel then a late answer", "steps": ["arm", "begin", "send 1", "moved", "cancel", "settle"], "owed": False, "armed": False, "inFlight": 0},
]
LAW = """
#[test]
fn every_latch_transition_leaves_owed_work_with_someone_to_send_it() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔒️latch-transitions.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let mut session = FlowEvalSession::new();
        prepare_fixture_window(&mut session);
        for step in row["steps"].as_array().unwrap() {
            match step.as_str().unwrap() {
                "arm" => drop(session.arm_window_tick("preview-1",FIXTURE_SESSION_GRANT).unwrap()),
                "begin" => drop(session.begin_window_tick("preview-1",FIXTURE_SESSION_GRANT).unwrap()),
                "send 1" => drop((session.note_window_extensions_in_flight("preview-1", 1,FIXTURE_SESSION_GRANT).unwrap(), session.note_window_tick_outcome("preview-1", true,FIXTURE_SESSION_GRANT).unwrap())),
                "send 2" => drop((session.note_window_extensions_in_flight("preview-1", 2,FIXTURE_SESSION_GRANT).unwrap(), session.note_window_tick_outcome("preview-1", true,FIXTURE_SESSION_GRANT).unwrap())),
                "done" => drop(session.note_window_tick_outcome("preview-1", false,FIXTURE_SESSION_GRANT).unwrap()),
                "moved" => drop(session.note_window_inputs_moved("preview-1",FIXTURE_SESSION_GRANT).unwrap()),
                "settle" => drop(session.settle_window_extension("preview-1",FIXTURE_SESSION_GRANT).unwrap()),
                "giveUp" => drop(session.settle_window_reply_key_original(FlowEvalWindowKey::cold("preview-1"), true, FIXTURE_SESSION_GRANT).result.unwrap()),
                "cancel" => {
                    session.cancel_preview_evaluation("preview-1",FIXTURE_SESSION_GRANT).unwrap();
                    drain_fixture_cancellation(&mut session);
                }
                other => panic!("unknown latch step {other}"),
            }
        }
        assert_eq!(session.window_tick_owed("preview-1"), row["owed"].as_bool().unwrap(), "{}: owed", row["name"]);
        assert_eq!(session.window_tick_is_armed("preview-1"), row["armed"].as_bool().unwrap(), "{}: armed", row["name"]);
        assert_eq!(u64::from(session.window_extensions_in_flight("preview-1")), row["inFlight"].as_u64().unwrap(), "{}: in flight", row["name"]);
        session.retire_cold();
    }
}
"""
CALL = re.compile(r"note_window_tick_outcome\(([^,()]+), true, ")


def one(text, old, new, label):
    assert text.count(old) == 1, (label, text.count(old), old[:80])
    return text.replace(old, new)


def moved(text, start, end, label):
    """Rewrites every owing note between the line holding `start` and the next `end` after it."""
    total, position = 0, 0
    while (position := text.find(start, position)) >= 0:
        stop = text.index(end, position + len(start))
        body, count = CALL.subn(r"note_window_inputs_moved(\1, ", text[position:stop])
        text, total, position = text[:position] + body + text[stop:], total + count, position + len(body)
    assert total, (label, start)
    return text


writes = {}
for tree in sys.argv[1:]:
    def read(path):
        return open(f"{tree}/{path}", encoding="utf-8").read()
    latch = read(LATCH)
    assert "note_window_inputs_moved" not in latch and "_owing(" not in latch, tree
    latch = one(one(latch, ARMING, OWING, LATCH), ANCHOR, MOVED + ANCHOR, LATCH)
    writes[f"{tree}/{LATCH}"] = latch
    writes[f"{tree}/{RECORD}"] = one(read(RECORD), GIVE_UP, KEEP_DEBT, RECORD)
    writes[f"{tree}/{RETIREMENT}"] = one(read(RETIREMENT), "assert!(session.window_tick_is_armed(name));", "assert!(!session.window_tick_is_armed(name));assert!(session.window_tick_owed(name));", RETIREMENT)
    writes[f"{tree}/{LAWS}"] = read(LAWS) + LAW
    writes[f"{tree}/{FIXTURE}"] = json.dumps(ROWS, indent=2) + "\n"
    run3 = moved(read(D3 + "⏯️tool-run/🦀️.rs"), "held != document) {", "\n    link.document = Some(document);", "3d stamp")
    run2 = moved(read(D2 + "⏯️tool-run/🦀️.rs"), "fn owe_moved_targets", "\n}\n", "2d stamp")
    for name, text in (("3d", run3), ("2d", run2)):
        lines = text.split("\n")
        lines = [CALL.sub(r"note_window_inputs_moved(\1, ", line) if "content.retain_windows(" in line else line for line in lines]
        writes[f"{tree}/{(D3 if name == '3d' else D2)}⏯️tool-run/🦀️.rs"] = "\n".join(lines)
    writes[f"{tree}/{D3}🪟️window-addressing/🦀️.rs"] = moved(read(D3 + "🪟️window-addressing/🦀️.rs"), "pub fn owe_attached_previews(", "\n}\n", "3d gesture")
    writes[f"{tree}/{D2}🦀️.rs"] = moved(read(D2 + "🦀️.rs"), "pub fn owe_attached_previews(", "\n}\n", "2d gesture")
for path, text in writes.items():
    os.makedirs(os.path.dirname(path), exist_ok=True)
    open(path, "w", encoding="utf-8").write(text)
    print("wrote", path)
