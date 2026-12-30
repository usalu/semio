import json
import sqlite3
import subprocess
from pathlib import Path

fixture = Path("🧰️framework/🔨️modules/📡️replication/📡️wire/🎮️command/📥️ingress/🧪️tests/🧫️fixtures/📄️pages/🔣️.json")
data = json.loads(fixture.read_text())
db = sqlite3.connect(":memory:")
binary = ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/🗑️generated/page-set-harness"
observed = [tuple(map(int, line.split())) for line in subprocess.check_output([binary], text=True).splitlines()]
expected = []
for row in data["rows"]:
    pages = db.execute("select (? + ? - 1) / ?", (row["bytes"], data["pageBytes"], data["pageBytes"])).fetchone()[0]
    assert pages == row["pages"]
    expected.append((row["bytes"], pages))
assert observed == expected
print("page set fixture SQLite and exact-source harness passed")
