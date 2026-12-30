#!/usr/bin/env python3
"""🏎️ A small reply folds in its delivery turn: the receiver keeps stepping while the slice is open (all trees, exact anchors)."""
import sys
from pathlib import Path

HOME = Path.home()
TREES = [HOME / ".l/3f08/release27", HOME / ".l/3f08/import27", HOME / "Documents/semio"]
HOST = "🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation"
RECEIVER = f"{HOST}/🦀️.rs"
LAW = f"{HOST}/🧪️tests/🔁️math-resume.rs"
ANY = "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/{}/🏅️standards/🔖️1/🪆️subsets/✳️any"
CALLERS = [
    ANY.format("🌀️generation2d") + "/🧵️preview-eval/🦀️.rs",
    ANY.format("🌀️generation2d") + "/✏️editor/🧵️retained-commands/🦀️.rs",
    ANY.format("🧊️generation3d") + "/🧵️preview-eval/⏱️tick-and-resolve/🦀️.rs",
    ANY.format("🧊️generation3d") + "/🧵️preview-eval/📥️tessellation/🦀️.rs",
]

METHOD = ''' /// ⏱️ How long one turn keeps folding a reply before it hands the thread back.
 pub const FOLD_SLICE_US:u64=8_000;
 /// 🏎️ Steps while the fold advances, the grant admits and the slice is open, so a small reply folds in its delivery turn and a large one stays stepped.
 pub fn step_slice(&mut self,session:&mut FlowEvalSession,address:&FlowEvaluationReplyAddress<'_>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let started=cx.now_us();
  loop{
   let before=(cx.fuel_remaining(),cx.retained_progress());
   if self.step(session,address,cx)?{return Ok(true)}
   if (cx.fuel_remaining(),cx.retained_progress())==before||cx.should_yield()||cx.is_cancelled()||started.zip(cx.now_us()).is_none_or(|(started,now)|now.saturating_sub(started)>=Self::FOLD_SLICE_US){return Ok(false)}
  }
 }
'''

LAW_TEXT = '''
/// 🏎️ LAW: a small reply under a turn's whole grant is folded, settled and owing its window after that one turn.
#[test]
fn a_small_reply_folds_in_its_delivery_turn() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔁️math.json")).unwrap();
    let request = &fixture["request"];
    let window = request["windowId"].as_str().unwrap().to_owned();
    let kind = request["windowKindId"].as_str().unwrap().to_owned();
    let address = FlowEvaluationReplyAddress { node_hash: request["nodeHash"].as_u64().unwrap(), window_id: &window, window_kind_id: &kind };
    let hex = fixture["wireHex"].as_str().unwrap();
    let wire: Vec<u8> = (0..hex.len()).step_by(2).map(|index| u8::from_str_radix(&hex[index..index + 2], 16).unwrap()).collect();
    let source = semio_os_kernel::os_pack::pack_rt::decode_wire_value(&wire).unwrap();
    let stock = RetainedCloneGrant { maximum_items: 65_536, maximum_copy_bytes: 128 << 20, maximum_capacity_bytes: 256 << 20, maximum_release_bytes: 512 << 20, maximum_depth: 4096 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(707), Generation(9), stock, fixed_clock, 1500, 65_536);
    let admission = RetainedCloneGrant { maximum_items: 16, maximum_copy_bytes: 4096, maximum_capacity_bytes: 1 << 16, maximum_release_bytes: 1 << 16, maximum_depth: 32 };
    let mut session = FlowEvalSession::new();
    session.arm_window_tick(&window, admission).unwrap();
    session.begin_window_tick(&window, admission).unwrap();
    session.note_window_tick_outcome(&window, true, admission).unwrap();
    session.note_window_extensions_in_flight(&window, 1, admission).unwrap();
    let mut receiver = caller.turn(bounded_grant(FlowEvaluationReplyReceiver::native_intake_demands()), |cx| Ok(FlowEvaluationReplyReceiver::new(source, cx).unwrap_or_else(|_| panic!("captured reply intake")))).unwrap();
    let folded = caller.turn(stock, |cx| receiver.step_slice(&mut session, &address, cx)).unwrap();
    assert!(folded, "the captured partial reply folds in one turn");
    assert!(caller.receipt().fits(stock));
    assert_eq!(session.window_extensions_in_flight(&window), 0);
    assert!(session.window_tick_owed(&window));
    assert!(receiver.terminal_is_empty());
    close_session(&mut session, &mut caller);
    caller.retire(stock);
}
'''


def main():
    check = "--check" in sys.argv
    for tree in [Path(a) for a in sys.argv[1:] if a != "--check"] or TREES:
        outputs = {}
        receiver = (tree / RECEIVER).read_text()
        if "fn step_slice" not in receiver:
            head = " pub fn begin_close(&mut self){self.closing=true;"
            if receiver.count(head) != 1:
                sys.exit(f"anchor {tree.name}.method: found {receiver.count(head)} times")
            receiver = receiver.replace(head, METHOD + head, 1)
        outputs[RECEIVER] = receiver
        for path in CALLERS:
            text = (tree / path).read_text()
            if "receiver.step_slice(" not in text:
                if text.count("receiver.step(") != 1:
                    sys.exit(f"anchor {tree.name}.{path[-40:]}: found {text.count('receiver.step(')} times")
                text = text.replace("receiver.step(", "receiver.step_slice(", 1)
            outputs[path] = text
        law = (tree / LAW).read_text()
        outputs[LAW] = law if "a_small_reply_folds_in_its_delivery_turn" in law else law.rstrip("\n") + "\n" + LAW_TEXT
        for path, text in outputs.items():
            target = tree / path
            if target.read_text() == text:
                continue
            print(f"{tree.name}: {'would write' if check else 'wrote'} {path[-90:]}")
            if not check:
                if str(tree).startswith(str(HOME / ".l/3f08/c")):
                    sys.exit("sealed captures are read only")
                target.write_text(text)


main()
