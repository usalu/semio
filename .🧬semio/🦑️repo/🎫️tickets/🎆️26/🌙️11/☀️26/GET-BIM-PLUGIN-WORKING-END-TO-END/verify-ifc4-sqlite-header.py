import sqlite3
import ifcopenshell

document = ifcopenshell.file(schema="IFC4")
description = tuple(document.header.file_description.description)
filename = document.header.file_name.name
schema = tuple(document.header.file_schema.schema_identifiers)
assert schema == ("IFC4",)
db = sqlite3.connect(":memory:")
db.execute("create table description(owner integer, ordinal integer, value text)")
db.execute("create table name(owner integer, ordinal integer, value text)")
db.execute("create table schema(owner integer, ordinal integer, value text)")
for table, values in [("description", description),("name",(filename,)),("schema",schema)]:
    db.executemany("insert into " + table + " values(?,?,?)", [(2,i,v) for i,v in reversed(list(enumerate(values)))])
    actual = tuple(value for value, in db.execute("select value from " + table + " where owner=2 order by ordinal"))
    assert actual == values
print("IfcOpenShell and SQLite three-section header ordering oracle passed")
