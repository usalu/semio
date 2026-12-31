import json
import sqlite3
from pathlib import Path

fixture = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🧪️tests/plugin-command-admission.json")
rows = json.loads(fixture.read_text())["transfers"]
db = sqlite3.connect(":memory:")
db.execute("create table transfer(verb text, method text, source integer, focus integer, focused_app text)")
db.executemany("insert into transfer values (:commandId, :method, :sourceInstance, :focusedInstance, :focusedAppId)", rows)
actual = db.execute("select verb, method, source from transfer where source != focus order by verb").fetchall()
expected = [("exportArtifactDocument", "exportDocumentArchive", 7), ("importArtifactDocument", "importDocumentArchive", 7), ("openArtifactFile", "openNaturalFile", 7), ("saveArtifactFile", "saveNaturalFile", 7)]
assert actual == expected, (actual, expected)
assert db.execute("select count(distinct focused_app) from transfer").fetchone()[0] == 2
print(json.dumps(actual))
