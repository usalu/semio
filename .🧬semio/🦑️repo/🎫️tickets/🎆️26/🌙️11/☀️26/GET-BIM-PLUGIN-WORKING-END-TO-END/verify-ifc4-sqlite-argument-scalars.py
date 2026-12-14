import sqlite3
import ifcopenshell

document = ifcopenshell.file(schema="IFC4")
person = document.create_entity("IfcPerson")
assert "$" in person.to_string()
integer = document.create_entity("IfcInteger", -7)
assert integer.wrappedValue == -7
db = sqlite3.connect(":memory:")
db.execute("create table value(kind text, integer_value integer)")
db.executemany("insert into value values(?,?)", [("unset",None),("derived",None),("integer",-7)])
assert db.execute("select kind, integer_value from value order by rowid").fetchall() == [("unset",None),("derived",None),("integer",-7)]
print("IfcOpenShell and SQLite unset/integer scalar oracle passed; derived SQL shape checked")
