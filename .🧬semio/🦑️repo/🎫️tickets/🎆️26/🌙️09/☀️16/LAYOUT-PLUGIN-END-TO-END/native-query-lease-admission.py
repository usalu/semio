"""🧪 Compare the actual native Home phase fence to neutral cases and SQLite."""
import json
from pathlib import Path
import sqlite3

ticket = Path(__file__).resolve().parent
root = ticket.parents[6]
base = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔀️post-turn-relay/🏠️native"
source = (base / "🦀️.rs").read_text(); start = source.index("fn native_query_lease_admission_open("); opening = source.index("{", start); end = source.index("}", opening) + 1
rows = json.loads((base / "query-lease-cases.json").read_text()); db = sqlite3.connect(":memory:")
tests = []
for row in rows:
    actual = db.execute("select not ? and not ? and not ?", (row["opening"], row["instance"], row["occupied"])).fetchone()[0]
    assert bool(actual) == row["allowed"]
    fields = [str(row[name]).lower() for name in ("opening", "instance", "occupied", "allowed")]
    tests.append(f"assert_eq!(native_query_lease_admission_open({','.join(fields[:3])}),{fields[3]});")
generated = ticket / "🗑️generated"; generated.mkdir(exist_ok=True)
(generated / "native-query-lease-admission.rs").write_text(source[start:end] + '\nfn main(){' + ''.join(tests) + 'println!("four actual native Home fence cases passed");}')
print("SQLite oracle passed; emitted actual Home phase fence")
