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
description = document.header.file_description
assert tuple(description.description) == ("ViewDefinition [CoordinationView]",)
assert description.implementation_level == "2;1"
db = sqlite3.connect(":memory:")
db.execute("create table description_argument(ordinal integer primary key, kind text, value text)")
db.executemany("insert into description_argument values(?,?,?)",[(1,"string","2;1"),(0,"aggregate",None)])
db.execute("create table list_child(owner integer, ordinal integer, value text)")
db.execute("insert into list_child values(0,0,'ViewDefinition [CoordinationView]')")
rows = db.execute("select ordinal,kind,value from description_argument order by ordinal").fetchall()
assert rows == [(0,"aggregate",None),(1,"string","2;1")]
assert db.execute("select value from list_child where owner=0 order by ordinal").fetchone()[0] == description.description[0]
print("IfcOpenShell and SQLite exact FILE_DESCRIPTION ordering oracle passed")
