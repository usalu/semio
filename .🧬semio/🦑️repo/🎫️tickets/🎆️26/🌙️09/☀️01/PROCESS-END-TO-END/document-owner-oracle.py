import json
import sqlite3
import sys
from pathlib import Path

fixture = json.loads(Path(sys.argv[1]).read_text())
db = sqlite3.connect(":memory:")
db.execute("create table owners (document, plugin, app, instance)")
query = '''
select min(document) from owners
where plugin = :pluginId and app = :appId and instance = :instanceId
having count(*) = 1
'''
for row in fixture["cases"]:
    db.execute("delete from owners")
    for i in row["indices"]:
        entry = fixture["entries"][i]
        session = entry["session"]
        db.execute("insert into owners values (?,?,?,?)", (entry["id"], session["pluginId"], session["app"]["id"], session["instanceId"]))
    result = db.execute(query, fixture["owner"]).fetchone()
    assert (result[0] if result else None) == row["expected"], row
print("SQLite verified all spawned-program owner cases")
