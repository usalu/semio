#!/usr/bin/env python3
"""🏁️ An extension call answers when it has the result or after its wall budget (all trees, exact anchors)."""
import json, re, sys
from pathlib import Path

HOME = Path.home()
TREES = [HOME / ".l/3f08/release27", HOME / ".l/3f08/import27", HOME / "Documents/semio"]
W = "🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm"
DRIVE = f"{W}/🎫️evaluate-request-admission-and-drive/🦀️.rs"
TWIN = f"{W}/🧪️tests/🔬️unit/🟦️.ts"
CASES = f"{W}/🧪️tests/🧫️fixtures/⏱️reply-cadence/🔣️.json"
LAWS = f"{W}/🧪️tests/🔬️unit/♻️evaluation-capacity.rs"


def once(text, old, new, label):
    if new in text:
        return text
    if text.count(old) != 1:
        sys.exit(f"anchor {label}: found {text.count(old)} times")
    return text.replace(old, new, 1)


def sub_once(text, pattern, new, label):
    text, count = re.subn(pattern, lambda _: new, text, flags=re.S)
    if count != 1:
        sys.exit(f"anchor {label}: found {count} times")
    return text


def drive(text):
    if "by_units" in text:
        return text
    text = once(text, "pub const EVALUATE_STEP_WALL_MICROS: u64 = 2_000_000;\n", "pub const EVALUATE_STEP_WALL_MICROS: u64 = 250_000;\n", "drive.wall")
    text = once(text, "    remaining: u64,\n    started_us: Option<u64>,\n}\n", "    remaining: u64,\n    by_units: bool,\n    started_us: Option<u64>,\n}\n", "drive.field")
    text = once(text, "        Self { remaining, started_us: None }\n", "        Self { remaining, by_units: requested_units != 0 && requested_units < MAXIMUM_ROUND_UNITS, started_us: None }\n", "drive.new")
    text = sub_once(text, r"        self\.remaining == 0 \|\| self\.started_us\.is_some_and\(\|started\| \{\n.*?\n        \}\)\n", """        let spent = self.remaining == 0;
        match self.started_us.and_then(|started| now_us().map(|now| now.saturating_sub(started))) {
            Some(elapsed) => (self.by_units && spent) || elapsed >= EVALUATE_STEP_WALL_MICROS,
            None => spent,
        }
""", "drive.publish")
    text = sub_once(text, r"/// ☎️ A job about to block.*?\nfn announces\(phase: &str, completed_reply_pending: bool\) -> bool \{\n.*?\n\}\n", "", "drive.announces")
    text = sub_once(text, r"    #\[test\]\n    fn a_running_announcement_is_published_at_once\(\) \{\n.*?\n    \}\n\n", "", "drive.announce-law")
    return once(text, "                let publish=announces(progress.phase,parked)||round.is_some_and(|round|round.should_publish(work as u64,parked,||cx.now_us()));\n", "                let publish=round.is_some_and(|round|round.should_publish(work as u64,parked,||cx.now_us()));\n", "drive.use")


def twin(text):
    if "unitBound" in text:
        return text
    text = sub_once(text, r"      SELECT CASE WHEN json_extract\(value, '\$\[3\]'\) THEN 0 ELSE\n.*?END AS due\n", """      SELECT CASE WHEN json_extract(value, '$[3]') THEN 0 ELSE
        (?5 OR ?3 IS NULL) AND SUM(json_extract(value, '$[0]')) OVER (ORDER BY CAST(key AS INTEGER)) >= ?2
        OR COALESCE(json_extract(value, '$[1]') - ?3 >= ?4, 0) END AS due
""", "twin.query")
    text = once(text, "[string, number, number | null, number]", "[string, number, number | null, number, number]", "twin.type")
    return once(text, "      const actual = query.all(JSON.stringify(row.polls), budget, row.startedUs, replyCadence.maximumElapsedUs);\n", """      const unitBound = row.requestedUnits > 0 && row.requestedUnits < replyCadence.maximumUnits;
      const actual = query.all(JSON.stringify(row.polls), budget, row.startedUs, replyCadence.maximumElapsedUs, Number(unitBound));
""", "twin.call")


def cases(text):
    law = json.loads(text)
    if law["maximumElapsedUs"] == 250000:
        return text
    law["maximumElapsedUs"] = 250000
    law["cases"] = [
        {"name": "a request without a bound ends with its wall budget, not with its work", "requestedUnits": 0, "startedUs": 100000, "polls": [[16, 105000, False], [239, 150000, False], [1, 160000, False], [1, 350000, True]]},
        {"name": "a one-unit request publishes after one unit", "requestedUnits": 1, "startedUs": 50, "polls": [[1, 51, True]]},
        {"name": "an explicit bound below the maximum holds", "requestedUnits": 1024, "startedUs": 100000, "polls": [[256, 110000, False], [767, 120000, False], [1, 130000, True]]},
        {"name": "the work ceiling holds without a wall sample", "requestedUnits": 9000, "startedUs": None, "polls": [[4095, None, False], [1, None, True]]},
        {"name": "admitting a small request never ends the maximum round", "requestedUnits": 4096, "startedUs": 100000, "polls": [[5000, 101000, False], [100000, 108000, False]]},
        {"name": "recorded wall time ends the maximum round", "requestedUnits": 4096, "startedUs": 50, "polls": [[1, 250049, False], [1, 250050, True]]},
        {"name": "a parked terminal result keeps its own invocation during identity retirement", "requestedUnits": 2, "startedUs": 50, "polls": [[1, 51, False], [1, 52, False, True], [8, 250051, False, True]]},
    ]
    return json.dumps(law, indent=2, ensure_ascii=False) + "\n"


LAW = '''
/// 🏁️ A small node is one round trip: the first answer of a call that asks for the maximum carries the result.
#[test]
fn a_small_node_answers_done_in_its_first_reply() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/♻️evaluation-capacity/🔣️.json")).unwrap();
    let (mut owner, mut caller, request) = stepped_owner(&fixture, 3, &Arc::default());
    let reply = wire_reply(&mut owner, &mut caller, &request);
    assert_eq!(reply["done"], true, "{reply}");
    assert_eq!(reply["output"], fixture["output"]);
    close_admitted(owner, caller, GRANT.maximum_copy_bytes);
}

/// 🐘️ A node that outlasts the wall budget still answers with its progress, so it can be shown and cancelled.
#[test]
fn a_node_past_the_wall_budget_yields_its_progress() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/♻️evaluation-capacity/🔣️.json")).unwrap();
    let (mut owner, mut caller, request) = stepped_owner(&fixture, 100_000, &Arc::default());
    let mut ticks = 0u64;
    let bytes = loop {
        let step = caller.turn(DRIVE, |cx| evaluate_invoke_clocked(&mut owner, &request, cx, |_| { ticks += 1000; Some(ticks) }).map_err(Into::into)).unwrap();
        assert!(step.refusal.is_none(), "{:?}", step.refusal);
        if let Some(bytes) = step.payload { break bytes; }
        assert!(ticks < 500_000, "no progress reply within the wall budget");
    };
    let limits = pack::record::DecodeOptions::default().limits;
    let reply = pack::record::decode_value_record_body_exact(&bytes, 1, &limits).unwrap();
    assert_eq!(serde_json::Value::from(&reply)["done"], false);
    evaluation_retire_cold(reply);
    evaluation_retire_cold(bytes);
    close_admitted(owner, caller, DRIVE.maximum_copy_bytes);
}
'''


def laws(text):
    if "a_small_node_answers_done_in_its_first_reply" in text:
        return text
    return text.rstrip("\n") + "\n" + LAW


def main():
    check = "--check" in sys.argv
    for tree in [Path(a) for a in sys.argv[1:] if a != "--check"] or TREES:
        outputs = {path: edit((tree / path).read_text()) for path, edit in ((DRIVE, drive), (TWIN, twin), (CASES, cases), (LAWS, laws))}
        for path, text in outputs.items():
            target = tree / path
            if target.read_text() == text:
                continue
            print(f"{tree.name}: {'would write' if check else 'wrote'} {path.split('🕸️wasm/')[1]}")
            if not check:
                if str(tree).startswith(str(HOME / ".l/3f08/c")):
                    sys.exit("sealed captures are read only")
                target.write_text(text)


main()
