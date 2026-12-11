"""🧪 Compare the original query page-copy quote to SQLite."""
import json
from pathlib import Path
import sqlite3

ticket = Path(__file__).resolve().parent
root = ticket.parents[6]
source = (root / "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🔎️original-body/pair-admission.rs").read_text()
start = source.index("fn query_page_copy("); opening = source.index("{", start); end = opening + 1; depth = 1
while depth:
    depth += (source[end] == "{") - (source[end] == "}"); end += 1
function = source[start:end]
rows = json.loads((ticket / "layout-query-pair-copy.json").read_text()); db = sqlite3.connect(":memory:")
assertions = []
for row in rows:
    assert db.execute("select min(?,4096,?,?,?)", (row["remaining"], row["grantExtra"], row["fuel"], row["work"])).fetchone()[0] == row["expected"]
    assertions.append(f'assert_eq!(query_page_copy({row["remaining"]},size_of::<usize>()+{row["grantExtra"]},{row["fuel"]},{row["work"]}),{row["expected"]});')
generated = ticket / "🗑️generated"; generated.mkdir(exist_ok=True)
(generated / "layout-query-pair-copy.rs").write_text('use std::mem::size_of;\n' + function + '\nfn main(){' + ''.join(assertions) + 'println!("six actual copy quotes passed");}')
print("SQLite oracle passed; emitted actual copy-quote function")
