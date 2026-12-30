import sqlite3
from pathlib import Path
path = Path("🧰️framework/🔨️modules/🧵️job/♻️retirement/🎟️context/receipts.txt")
db = sqlite3.connect(":memory:")
for line in path.read_text().splitlines():
    poll, effect, expected = map(int, line.split(","))
    assert db.execute("select max(?, ?)", (poll, effect)).fetchone()[0] == expected
print("retirement work vectors match SQLite")
