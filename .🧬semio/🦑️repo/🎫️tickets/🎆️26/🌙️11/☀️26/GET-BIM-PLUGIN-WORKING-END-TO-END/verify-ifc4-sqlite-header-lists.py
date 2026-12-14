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
description = tuple(document.header.file_description.description)
authors = tuple(document.header.file_name.author)
assert description == ("ViewDefinition [CoordinationView]",)
assert authors == ()
db = sqlite3.connect(":memory:")
db.execute("create table child(owner integer, ordinal integer, text_value text)")
db.executemany("insert into child values(?,?,?)",[(41,i,value) for i,value in enumerate(description)])
assert tuple(value for value, in db.execute("select text_value from child where owner=41 order by ordinal")) == description
assert tuple(db.execute("select text_value from child where owner=42 order by ordinal")) == authors
print("IfcOpenShell and SQLite FILE_DESCRIPTION and empty author list oracle passed")
