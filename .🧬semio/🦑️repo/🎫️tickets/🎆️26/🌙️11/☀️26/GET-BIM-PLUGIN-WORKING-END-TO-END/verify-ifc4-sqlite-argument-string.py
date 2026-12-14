import sqlite3
import ifcopenshell

document = ifcopenshell.file(schema="IFC4")
wall = document.create_entity("IfcWall", GlobalId="0123456789012345678901")
encoded = wall.to_string()
assert "'0123456789012345678901'" in encoded
db = sqlite3.connect(":memory:")
db.execute("create table ifc_argument(entity integer, complex integer, ordinal integer, value integer)")
db.execute("create table ifc_value(id integer, kind text, integer_value integer, real_value real, text_value text, enum_value text, reference_word text, reference_entity integer, type_name text, real_kind integer, real_bits blob)")
db.execute("insert into ifc_argument values(?,?,?,?)", (8,None,0,41))
db.execute("insert into ifc_value values(?,?,?,?,?,?,?,?,?,?,?)", (41,"string",None,None,wall[0],None,None,None,None,None,None))
row = db.execute("select v.kind, v.text_value from ifc_argument a join ifc_value v on v.id=a.value where a.entity=? and a.complex is null and a.ordinal=0", (8,)).fetchone()
assert row == ("string","0123456789012345678901")
print("IfcOpenShell and SQLite GlobalId string ownership oracle passed")
