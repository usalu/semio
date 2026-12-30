"""🎯 Compares the real Rust owner against independent Python framing and SQLite byte lengths."""
import json
import sqlite3
import subprocess
import sys

fixture = json.load(open(sys.argv[1], encoding="utf-8"))
db = sqlite3.connect(":memory:")
wire = []
expected = []
for case in fixture["cases"]:
    window, table, scope = (case[key] for key in ("window", "table", "scope"))
    window_bytes, table_bytes = db.execute("select length(cast(? as blob)), length(cast(? as blob))", (window, table)).fetchone()
    encoded = f"table-cell:{case['row']}:{case['column']}:{window_bytes}:{table_bytes}:{window}{table}{scope}"
    assert encoded == case["id"]
    wire.append("\t".join(map(str, ("v", case["row"], case["column"], window, table, scope))))
    expected.append(encoded)

def parse(value):
    if not value.startswith("table-cell:"):
        return None
    parts = value[len("table-cell:"):].split(":", 4)
    if len(parts) != 5:
        return None
    numbers = parts[:4]
    if any(not x or not x.isascii() or not x.isdigit() or len(x) > 10 or len(x) > 1 and x[0] == "0" or int(x) > 4294967295 for x in numbers):
        return None
    window_length, table_length = map(int, numbers[2:])
    body = parts[4].encode("utf-8")
    try:
        window = body[:window_length].decode("utf-8")
        table = body[window_length:window_length + table_length].decode("utf-8")
        scope = body[window_length + table_length:].decode("utf-8")
    except UnicodeDecodeError:
        return None
    if len(body) < window_length + table_length or not window or not table or not scope:
        return None
    return window, table, scope

for value in fixture["invalid"]:
    assert parse(value) is None, value
    wire.append("i\t" + value)
    expected.append("true")
run = subprocess.run([sys.argv[2]], input="\n".join(wire) + "\n", text=True, capture_output=True, check=True)
assert run.stdout.splitlines() == expected
print(f"{len(fixture['cases'])} valid and {len(fixture['invalid'])} invalid vectors")
