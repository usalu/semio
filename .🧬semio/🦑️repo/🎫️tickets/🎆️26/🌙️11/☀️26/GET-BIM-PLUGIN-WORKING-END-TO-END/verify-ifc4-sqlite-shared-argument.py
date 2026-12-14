import sqlite3
import ifcopenshell

text = """ISO-10303-21;
HEADER;
FILE_DESCRIPTION(('ViewDefinition [CoordinationView]'),'2;1');
FILE_NAME($,'',(),(),'','','');
FILE_SCHEMA(('IFC4'));
ENDSEC;
DATA;
ENDSEC;
END-ISO-10303-21;
"""
document = ifcopenshell.file.from_string(text)
assert document is not None
assert document.header.file_name.name is None
db = sqlite3.connect(":memory:")
db.execute("create table header_argument(owner integer, ordinal integer, value integer)")
db.execute("create table entity_argument(owner integer, complex integer, ordinal integer, value integer)")
db.execute("create table value(id integer primary key, kind text, integer_value integer)")
db.execute("insert into header_argument values(2,0,41)")
db.execute("insert into entity_argument values(8,NULL,0,42)")
db.executemany("insert into value values(?,?,?)",[(41,"unset",None),(42,"integer",-7)])
header = db.execute("select v.kind,v.integer_value from header_argument a join value v on v.id=a.value where a.owner=2 and a.ordinal=0").fetchone()
entity = db.execute("select v.kind,v.integer_value from entity_argument a join value v on v.id=a.value where a.owner=8 and a.ordinal=0").fetchone()
assert header == ("unset",None) and entity == ("integer",-7)
assert "$" in text
print("IfcOpenShell and SQLite shared header/entity scalar-source oracle passed")
