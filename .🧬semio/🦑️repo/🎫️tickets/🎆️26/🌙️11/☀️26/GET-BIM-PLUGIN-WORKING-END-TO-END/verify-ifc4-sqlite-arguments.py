import sqlite3
import ifcopenshell

document = ifcopenshell.file(schema="IFC4")
wall = document.create_entity("IfcWall", GlobalId="0123456789012345678901", Name="Wall")
assert wall[0] == "0123456789012345678901"
database = sqlite3.connect(":memory:")
database.execute("create table ifc_argument(rowid integer primary key, entity integer, complex integer, ordinal integer, value integer)")
database.executemany("insert into ifc_argument values(?,?,?,?,?)", [(22,8,None,1,102),(21,8,None,0,101),(23,9,None,0,103)])
actual = list(database.execute("select rowid, ordinal, value from ifc_argument where entity=? and complex is null order by ordinal", (8,)))
assert actual == [(21,0,101),(22,1,102)]
assert wall.wrapped_data.get_argument(0) == wall[0]
print("IfcOpenShell first IFC argument and SQLite ordinal oracle passed")
