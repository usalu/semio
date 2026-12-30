#!/usr/bin/env python3
"""🚦️ A 2D window with an evaluation call in flight does not evaluate again (all trees, exact anchors)."""
import sys
from pathlib import Path

HOME = Path.home()
TREES = [HOME / ".l/3f08/release27", HOME / ".l/3f08/import27", HOME / "Documents/semio"]
ROOT = "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️preview-eval"
SOURCE = f"{ROOT}/🦀️.rs"
UNIT = f"{ROOT}/🧪️tests/🔬️unit/🦀️.rs"

HEAD = "    session.begin_window_tick(window_id, retained_grant)?;\n    let mut host = match host_with_session(host_snapshot, session, retained_grant) {\n"
GUARDED = """    session.begin_window_tick(window_id, retained_grant)?;
    if session.window_extensions_in_flight(window_id) > 0 {
        session.note_window_inputs_moved(window_id, retained_grant)?;
        return Ok((Vec::new(), false));
    }
    let mut host = match host_with_session(host_snapshot, session, retained_grant) {
"""

KEY_HEAD = HEAD.replace("begin_window_tick(window_id,", "begin_window_tick_key(key,")
KEY_GUARDED = KEY_HEAD.replace("    let mut host = match", """    if session.tick_key_extensions_in_flight(key) > 0 {
        session.note_tick_key_outcome(key, true, retained_grant)?;
        return Ok((Vec::new(), false));
    }
    let mut host = match""")

LAW = '''
/// ⚖️ LAW: a tick that reaches a window whose evaluation call is still in flight sends no second call, and the window owes one tick once the reply settles.
#[test]
fn a_window_with_a_call_in_flight_waits_for_its_reply() {
    let mut session = FlowEvalSession::new();
    assert!(session.arm_window_tick("left", tick_grant()).expect("the window tick arms").0);
    session.begin_window_tick("left", tick_grant()).expect("the window tick begins");
    session.note_window_tick_outcome("left", true, tick_grant()).expect("the window tick outcome is noted");
    session.note_window_extensions_in_flight("left", 1, tick_grant()).expect("one call is in flight");
    let snapshot = semio_framework_artifact_flow_flow::FlowHostSnapshot::default();
    let outcome = evaluate_tick("left", "generation2d-preview", &snapshot, &mut session, None, tick_grant()).expect("the second tick runs");
    assert!(outcome.extension_invocations.is_empty(), "no second call leaves while one is in flight");
    assert_eq!(session.window_extensions_in_flight("left"), 1);
    assert!(!session.window_tick_owed("left"), "the window waits");
    session.settle_window_extension("left", tick_grant()).expect("the reply settles");
    assert!(session.window_tick_owed("left"), "the reply owes the window its tick");
    close_flow_session(&mut session);
}
'''


def main():
    check = "--check" in sys.argv
    for tree in [Path(a) for a in sys.argv[1:] if a != "--check"] or TREES:
        source, unit = tree / SOURCE, tree / UNIT
        text = source.read_text()
        if GUARDED not in text and KEY_GUARDED not in text:
            forms = [(head, guarded) for head, guarded in ((HEAD, GUARDED), (KEY_HEAD, KEY_GUARDED)) if text.count(head) == 1]
            if len(forms) != 1:
                sys.exit(f"anchor {tree.name}.guard: found {len(forms)} forms")
            text = text.replace(*forms[0], 1)
        laws = unit.read_text()
        if "a_window_with_a_call_in_flight_waits_for_its_reply" not in laws:
            laws = laws.rstrip("\n") + "\n" + LAW
        for target, new in ((source, text), (unit, laws)):
            if target.read_text() == new:
                continue
            print(f"{tree.name}: {'would write' if check else 'wrote'} {str(target).split('preview-eval/')[1]}")
            if not check:
                if str(tree).startswith(str(HOME / ".l/3f08/c")):
                    sys.exit("sealed captures are read only")
                target.write_text(new)


main()
