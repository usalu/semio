import json
from pathlib import Path
import sqlite3

root = Path(__file__).resolve().parents[7]
fixture, = root.glob("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/**/captured-tool-program.json")
data = json.loads(fixture.read_text())
db = sqlite3.connect(":memory:")
for case in data["cases"]:
    window, accepted = db.execute(
        """WITH scoped(pane, owner, shortcut, mounted) AS (
               SELECT ?, ?, ?, EXISTS(SELECT 1 FROM json_each(?) WHERE value = ?)
           )
           SELECT CASE WHEN shortcut OR substr(pane, 1, instr(pane, '::') - 1) = owner THEN pane END,
                  mounted AND (pane IS NULL OR NOT shortcut OR substr(pane, 1, instr(pane, '::') - 1) = owner)
           FROM scoped""",
        (
            case.get("shortcut", case["focus"]), data["owner"]["spawnedId"], "shortcut" in case,
            json.dumps(case["live"]), data["owner"]["spawnedId"],
        ),
    ).fetchone()
    assert (window, bool(accepted)) == (case["hostWindowId"], case["accepted"]), case
print(f"{len(data['cases'])} captured app and guest pane decisions agree with SQLite.")
