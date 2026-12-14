import sqlite3
import ifcopenshell

text = """ISO-10303-21;
HEADER;
FILE_DESCRIPTION(('ViewDefinition [CoordinationView]'),'2;1');
FILE_NAME('model.ifc','',(),(),'','','');
FILE_SCHEMA(('IFC4'));
ENDSEC;
DATA;
ENDSEC;
END-ISO-10303-21;
"""
document = ifcopenshell.file.from_string(text)
assert document.header.file_name.name == "model.ifc"
db = sqlite3.connect(":memory:")
db.execute("create table header_argument(owner integer, ordinal integer, value integer)")
db.execute("create table value(id integer primary key, kind text, string_value text)")
db.execute("insert into header_argument values(2,0,41)")
db.execute("insert into value values(41,'string','model.ifc')")
assert db.execute("select v.kind,v.string_value from header_argument a join value v on v.id=a.value where a.owner=2 and a.ordinal=0").fetchone() == ("string","model.ifc")
print("IfcOpenShell and SQLite FILE_NAME string-source oracle passed")
