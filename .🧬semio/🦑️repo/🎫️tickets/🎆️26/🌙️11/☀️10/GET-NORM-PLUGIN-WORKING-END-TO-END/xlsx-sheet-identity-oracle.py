import json
import re
import sqlite3
import subprocess
from pathlib import Path

fixture = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🗣️vocabulary/sheet-id-cases.json")
cases = json.loads(fixture.read_text())
db = sqlite3.connect(":memory:")
actual = []
for case in cases:
    text = case["lexeme"]
    number = int(text) if re.fullmatch(r"\+?[0-9]+", text) else None
    result = str(number) if number is not None and number <= 2**64 - 1 else None
    assert result == case["id"], case
    actual.append(result or "invalid")
db.execute("create table ids(id integer)")
db.executemany("insert into ids values (?)", [(1,), (3,)])
assert db.execute("select n from (select 1 n union all select 2 union all select 3) where n not in (select id from ids) order by n limit 1").fetchone()[0] == 2
binary = ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/🗑️generated/xlsx-sheet-identity-harness"
output = subprocess.check_output([binary], input="\n".join(c["lexeme"] for c in cases) + "\n", text=True).splitlines()
assert output == actual
print("sheet identity direct Rust and Python/SQLite oracle passed")
