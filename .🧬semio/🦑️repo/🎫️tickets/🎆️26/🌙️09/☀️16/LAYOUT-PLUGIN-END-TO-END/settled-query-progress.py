"""🧪 Compare the actual settled-work progress arithmetic against SQLite."""
import json
from pathlib import Path
import sqlite3

ticket = Path(__file__).resolve().parent
root = ticket.parents[6]
source = (root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔔️wake/📃️policy/🦀️.rs").read_text()
start = source.index("fn settled_progress_value("); opening = source.index("{", start); end = source.index("}", opening) + 1
rows = json.loads((ticket / "settled-query-progress.json").read_text()); db = sqlite3.connect(":memory:")
tests = []
for row in rows:
    actual = db.execute("select ? + ? + ?", (row["current"], row["work"], row["execution"])).fetchone()[0]
    assert actual == row["expected"]
    tests.append(f'assert_eq!(settled_progress_value({row["current"]},{row["work"]},{row["execution"]}),{row["expected"]});')
tests.append("assert_eq!(settled_progress_value(u64::MAX-1,2,1),u64::MAX);")
generated = ticket / "🗑️generated"; generated.mkdir(exist_ok=True)
(generated / "settled-query-progress.rs").write_text(source[start:end] + '\nfn main(){' + ''.join(tests) + 'println!("six settled progress cases passed");}')
print("SQLite oracle passed; emitted actual settled progress arithmetic")
