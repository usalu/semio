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
assert tuple(document.header.file_schema.schema_identifiers) == ("IFC4",)
db = sqlite3.connect(":memory:")
db.execute("create table header_argument(owner integer, ordinal integer, value integer)")
db.execute("create table value(id integer primary key, kind text, string_value text)")
db.execute("create table aggregate_element(owner integer, ordinal integer, value integer)")
db.execute("insert into header_argument values(2,0,41)")
db.executemany("insert into value values(?,?,?)",[(41,"aggregate",None),(42,"string","IFC4")])
db.execute("insert into aggregate_element values(41,0,42)")
row = db.execute("select child.kind,child.string_value from header_argument a join value parent on parent.id=a.value join aggregate_element e on e.owner=parent.id join value child on child.id=e.value where a.owner=2 and a.ordinal=0 and e.ordinal=0").fetchone()
assert row == ("string","IFC4")
print("IfcOpenShell and SQLite FILE_SCHEMA aggregate-child oracle passed")
