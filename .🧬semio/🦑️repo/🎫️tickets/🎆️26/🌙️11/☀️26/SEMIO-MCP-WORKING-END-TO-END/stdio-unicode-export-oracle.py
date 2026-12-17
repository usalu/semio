import json
import sqlite3
from pathlib import Path
here = Path(__file__).resolve().parent
root = here.parents[6]
rows = [json.loads(line) for line in (here / "stdio-unicode-export.jsonl").read_text().splitlines() if line.strip()]
prepare = next(row for row in rows if row["name"] == "action_prepare")["arguments"]
descriptor = json.loads((root / "🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🔤️text/🧩️component/🔣️.json").read_text())
db = sqlite3.connect(":memory:")
db.execute("create table apps(id text, body text)")
db.executemany("insert into apps values (?,?)", [(app["id"], json.dumps(app)) for app in descriptor["manifest"]["apps"]])
command = db.execute("select json_extract(command.value,'$.id'), json_extract(command.value,'$.args[2].id'), json_extract(command.value,'$.args[2].required') from apps,json_each(apps.body,'$.commands') command where apps.id=? and json_extract(command.value,'$.id')=?", (prepare["target"]["appId"], "insertSnapshotValue")).fetchone()
assert command == ("insertSnapshotValue", "value", 1)
assert prepare["capabilityId"] == descriptor["manifest"]["pluginId"] + "." + prepare["target"]["appId"] + ".cmd." + command[0]
assert prepare["input"]["path"] == "/lines/-"
assert db.execute("select hex(cast(? as blob))", (prepare["input"]["value"],)).fetchone()[0] == "4772C3BCC39F6520E4B896E7958C20F09F8C8D"
print("SQLite descriptor and UTF-8 bytes verified")
