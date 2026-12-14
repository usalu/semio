import sqlite3
import ifcopenshell
doc = "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('ViewDefinition [ReferenceView]'),'2;1');\nFILE_NAME('model.ifc','2026-01-01',(),(),'OpenAI','semio',$);\nFILE_SCHEMA(('IFC4'));\nENDSEC;\nDATA;\n#1=IFCPERSON($,$,$,$,$,$,$,$);\nENDSEC;\nEND-ISO-10303-21;"
f = ifcopenshell.file.from_string(doc)
n = f.header.file_name
actual = (n.name,n.time_stamp,tuple(n.author),tuple(n.organization),n.preprocessor_version,n.originating_system,n.authorization)
expected = ('model.ifc','2026-01-01',(),(),'OpenAI','semio',None)
assert actual == expected, (actual, expected)
db = sqlite3.connect(':memory:')
db.execute('create table args (ordinal integer primary key, kind text, value text)')
rows = [(0,'string','model.ifc'),(1,'string','2026-01-01'),(2,'list',None),(3,'list',None),(4,'string','OpenAI'),(5,'string','semio'),(6,'unset',None)]
db.executemany('insert into args values (?,?,?)', reversed(rows))
assert list(db.execute('select * from args order by ordinal')) == rows
print('PASS: IfcOpenShell seven FILE_NAME fields and ordered SQLite source; empty lists and unset preserved')

assert tuple(f.header.file_schema.schema_identifiers) == ('IFC4',)
assert tuple(f.header.file_description.description) == ('ViewDefinition [ReferenceView]',)
print('PASS: all three IFC4 header sections, including FILE_SCHEMA nesting')
