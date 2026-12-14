import sqlite3
import ifcopenshell

document = ifcopenshell.file(schema="IFC4")
person = document.create_entity("IfcPerson")
assert person[0] is None
db = sqlite3.connect(":memory:")
db.execute("create table argument(ordinal integer primary key, kind text, acknowledged integer)")
db.execute("insert into argument values(0,'unset',0)")
pending = db.execute("select kind from argument where ordinal=0 and acknowledged=0").fetchone()
assert pending == ("unset",)
assert db.execute("select acknowledged from argument").fetchone()[0] == 0
consumed = pending
assert consumed == ("unset",)
assert db.execute("update argument set acknowledged=1 where ordinal=0 and acknowledged=0").rowcount == 1
assert db.execute("update argument set acknowledged=1 where ordinal=0 and acknowledged=0").rowcount == 0
print("IfcOpenShell and SQLite argument handoff oracle passed")
