import json
import sqlite3
from pathlib import Path

fixture = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/⚙️engine/🧪️tests/🔬️unit/📬️atomic-media-replay/🔣️original-group.json")
cases = json.loads(fixture.read_text())["admissionCases"]
for case in cases:
    rows = [["parent", "actor", f"mutation-{i}"] for i in range(3)]
    change = case["change"]
    if change == "emptyActor":
        for row in rows:
            row[1] = ""
    elif change == "emptyMutation":
        rows[1][2] = ""
    elif change == "duplicateMutation":
        rows[1][2] = rows[0][2]
    elif change == "foreignDocument":
        rows[1][0] = "foreign"
    elif change == "foreignActor":
        rows[1][1] = "foreign"
    connection = sqlite3.connect(":memory:")
    connection.execute("CREATE TABLE rows (document TEXT NOT NULL CHECK(document = 'parent'), actor TEXT NOT NULL CHECK(actor = 'actor'), mutation TEXT NOT NULL UNIQUE CHECK(length(mutation) > 0))")
    try:
        connection.executemany("INSERT INTO rows VALUES (?, ?, ?)", rows)
        accepted = True
    except sqlite3.IntegrityError:
        accepted = False
    finally:
        connection.close()
    assert accepted == case["accepted"], case
print(f"sqlite admission oracle: {len(cases)} cases passed")
