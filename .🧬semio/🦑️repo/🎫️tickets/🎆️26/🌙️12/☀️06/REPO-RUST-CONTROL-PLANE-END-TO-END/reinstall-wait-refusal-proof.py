"""✈️ Compare exact reinstall wait decisions with a neutral fixture and SQLite."""
import json
from pathlib import Path
import re
import sqlite3
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
owner = Path(sys.argv[1])
compiler = Path(sys.argv[2]).resolve(strict=True)
parent = (owner / "🦀️.rs").read_text()
flight = (owner / "✈️flight/🦀️.rs").read_text()
policy = json.loads((owner.parent / "🧬️schema/🔁️reinstall.json").read_text())
cases = json.loads((owner.parent / "🧪️tests/🔁️reinstall/🔣️.json").read_text())["refusalCases"]


def definition(source, name):
    start = source.index(name)
    return source[start:source.index("\n}", start) + 2]


with sqlite3.connect(":memory:") as db:
    observed = [db.execute("""
        SELECT CASE WHEN :holder IS NULL THEN NULL
                    WHEN :presence = 'ancestor' THEN 'ancestor'
                    WHEN :presence = 'gone' THEN 'no longer exists'
                    WHEN :idle >= :stuck AND NOT :queued THEN 'stuck' END
    """, {
        **case, "idle": case.get("idleSeconds"), "queued": case.get("queued", False),
        "stuck": policy["stuckSeconds"]
    }).fetchone()[0] for case in cases]
assert observed == [case["refuses"] for case in cases]

terms = re.findall(r"^const (?:ANCESTOR|GONE|STUCK|CANCELLED):.*$", parent, re.MULTILINE)
assert len(terms) == 4
outcome = re.search(r"^pub\(super\) enum Outcome.*$", parent, re.MULTILINE)[0]
progress = re.search(r"^(?:pub\(super\) )?struct Progress[^\n]*$", flight, re.MULTILINE)[0]
assert len(progress) > len("struct Progress") and progress.endswith("}")
numbers = " ".join(
    json.dumps(name) + " => " + str(policy[name]) + ","
    for name in ("progressSampleSeconds", "stuckSeconds", "timedOutExitCode", "refusedExitCode")
)
lines = []
for case, expected in zip(cases, observed, strict=True):
    holder = "None" if case["holder"] is None else f"Some(Holder {{ pid: {case['holder']} }})"
    presence = "Presence::" + case["presence"].capitalize()
    queued = str(case.get("queued", False)).lower()
    idle = case.get("idleSeconds")
    progress_value = "None" if idle is None else f"Some((Progress {{ since_ms: now - {idle} * 1000, cpu_ms: 1 }}, now, {queued}))"
    state = f"refusal({holder}, &|_| {presence}, {progress_value}, now)"
    if expected is None:
        lines.append(f"assert!({state}.is_none());")
    else:
        lines.append(f"assert!({state}.unwrap().contains({json.dumps(expected)}));")

main = """
use std::path::PathBuf;
struct Holder { pid: u64 }
enum Presence { Ancestor, Alive, Gone }
#[derive(PartialEq, Eq)]
enum HolderState { Quiet, Stalled, Queued }
""" + "\n".join(terms + [
    outcome.replace("pub(super) ", ""),
    "#[derive(Clone, Copy)]\n" + progress.replace("pub(super) ", ""),
    definition(flight, "impl Progress").replace("pub(super) ", ""),
    "fn number(k: &str) -> u64 { match k { " + numbers + " _ => panic!() } }",
    definition(flight, "pub(super) fn judge_holder").replace("pub(super) ", ""),
    definition(flight, "pub(super) fn refusal").replace("pub(super) ", "").replace("super::", ""),
    definition(parent, "pub(super) fn exit_code").replace("pub(super) ", ""),
    "fn main() { let now = 10_000_000; " + " ".join(lines) +
    " let mut message = String::new(); let code = exit_code(Outcome::Refused(\"held\".into()), &mut |line| message = line.into());" +
    f' assert_eq!(code, {policy["refusedExitCode"]}); assert_eq!(message, "held"); }}'
])
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="reinstall-wait-", dir=generated) as work:
    source = Path(work) / "probe.rs"
    source.write_text(main)
    output = Path(work) / ("probe.exe" if sys.platform == "win32" else "probe")
    subprocess.run([compiler, "--edition=2021", "-Awarnings", source, "-o", output], check=True, timeout=20)
    subprocess.run([output], check=True, timeout=5)
print(f"{len(cases)} Rust/SQLite decisions agree. The native refusal preserves its declared exit code and message.")
