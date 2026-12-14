import sqlite3
import ifcopenshell

document = ifcopenshell.file(schema="IFC4")
wall = document.create_entity("IfcWall")
expected = wall.is_a().upper()
database = sqlite3.connect(":memory:")
database.execute("create table entity(class text)")
database.execute("insert into entity values(?)", (expected,))
actual = database.execute("select class from entity").fetchone()[0]
assert actual == "IFCWALL"
assert actual[0].isupper() and all(ch.isupper() or ch.isdigit() or ch == "_" for ch in actual)
assert not all(ch.isupper() or ch.isdigit() or ch == "_" for ch in "IfcWall")
print("IfcOpenShell and SQLite IFC4 class oracle passed")
