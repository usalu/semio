import json
import sqlite3
from pathlib import Path
root = Path(__file__).resolve().parents[7]
case = json.loads(Path(__file__).with_name("mounted-generation3d-brep-case.json").read_text())
descriptor = json.loads((root / "🌎️hub/🧩️compositions/🌀️procedural/🧩️component/🔣️.json").read_text())
registry = json.loads((root / "✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🦀️catalog.json").read_text())
db = sqlite3.connect(":memory:")
db.execute("create table apps(id text, body text)")
db.executemany("insert into apps values (?,?)", [(app["id"], json.dumps(app)) for app in descriptor["manifest"]["apps"]])
row = db.execute("select json_extract(action.value,'$.id') from apps,json_each(apps.body,'$.actions') as action where apps.id=? and json_extract(action.value,'$.id')='setActiveExample' and exists(select 1 from json_each(action.value,'$.args[0].schema.options') as option where json_extract(option.value,'$.value')=?)", (case["owner"]["appId"], case["loadExample"]["input"]["exampleId"])).fetchone()
assert row == ("setActiveExample",)
assert case["loadExample"]["capabilityId"] == case["owner"]["pluginId"] + "." + case["owner"]["appId"] + "." + row[0]
db.execute("create table plugins(id text, body text)")
db.executemany("insert into plugins values (?,?)", [(item["pluginId"],json.dumps(item)) for item in registry["plugins"]])
assert db.execute("select json_extract(body,'$.role'),json_extract(body,'$.extends') from plugins where id=?",(case["extensionEvidence"]["pluginId"],)).fetchone() == ("extension","flow")
print("SQLite descriptor and registry case identity verified")
