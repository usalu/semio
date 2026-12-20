"""🧪️ Check the catch-up probe against the policy and an independent SQLite decision."""
import json
from pathlib import Path
import sqlite3
import sys

HERE = Path(__file__).parent
OUTPUT = HERE / "🗑️generated"
COMPACTION = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗜️compaction")
LAG = COMPACTION / "🧲️lag-snapshot"


def definition(file, name):
    text = file.read_text()
    start = text.index("pub fn " + name + "(")
    return text[start:text.index("\n}\n", start) + 2]


policy = json.loads((LAG / "🧬️schema/🔣️.json").read_text())
delay = policy["definitions"]["Policy"]["const"]["jumpRetryMilliseconds"]
jump = definition(LAG / "🦀️.rs", "joiner_jump")
compaction = OUTPUT / "probe-compaction.rs" if "--candidate" in sys.argv[1:] else COMPACTION / "🦀️.rs"
probe = definition(compaction, "joiner_jump_of")
connection = sqlite3.connect(":memory:")
cases = json.loads((HERE / "catch-up-probe.json").read_text())
rust = [
    "use std::{cell::Cell,collections::BTreeMap,path::Path};",
    "type Cursor=u64; pub struct Settings { automatic:bool, catch_up_events:u64 }",
    "struct Snapshot { cursors:BTreeMap<String,Cursor> }",
    "thread_local! { static BEHIND:Cell<u64>=Cell::new(0); static SNAPSHOT:Cell<bool>=Cell::new(false); }",
    "fn list_origins(_: &Path)->Vec<String>{ vec![String::from(\"peer\")] }",
    "fn read_head(_: &Path,_: &str)->Result<Option<u64>,()>{ Ok(Some(0)) }",
    "fn estimate_events_behind(c:&BTreeMap<String,Cursor>,_:&BTreeMap<String,Option<u64>>,_:Option<&str>)->u64{if c.contains_key(\"covered\"){0}else{BEHIND.get()}}",
    "fn list_snapshots(_: &Path)->Vec<Snapshot>{ SNAPSHOT.set(true); vec![Snapshot{cursors:BTreeMap::from([(String::from(\"covered\"),0)])}] }",
    f"mod lag_snapshot {{ fn policy(_: &str)->u64{{{delay}}} {jump} }}",
    probe,
    "fn main() {",
]
for case in cases:
    actual = connection.execute(
        """WITH c AS (SELECT :automatic AND
                 (:last IS NULL OR :now - :last >= :delay) AS probe)
           SELECT probe, probe AND :behind >= :minimum, probe AND :behind >= :minimum FROM c""",
        dict(case, delay=delay),
    ).fetchone()
    expected = tuple(case[key] for key in ("probed", "snapshot", "jump"))
    assert actual == expected, (case["name"], actual)
    enabled, snapshot, result_probe, result_jump = (
        str(case[key]).lower() for key in ("automatic", "snapshot", "probed", "jump")
    )
    tried = "None" if case["last"] is None else f"Some({case['last']})"
    rust += [
        f"BEHIND.set({case['behind']}); SNAPSHOT.set(false);",
        f"let result=joiner_jump_of(Path::new(\".\"),\"self\",&BTreeMap::new(),{tried},"
        f"{case['now']},&Settings{{automatic:{enabled},catch_up_events:{case['minimum']}}});",
        f"assert_eq!(result,({result_probe},{result_jump}),{json.dumps(case['name'])});",
        f"assert_eq!(SNAPSHOT.get(),{snapshot});",
    ]
print(f"SQLite reproduced all {len(cases)} catch-up expectations.")
(OUTPUT / ("catch-up-candidate.rs" if "--candidate" in sys.argv[1:] else "catch-up-probe.rs")).write_text("\n".join(rust + ["}"]))
