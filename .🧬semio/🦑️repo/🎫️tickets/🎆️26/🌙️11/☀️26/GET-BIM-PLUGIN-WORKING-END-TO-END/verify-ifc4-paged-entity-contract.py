import sqlite3
import ifcopenshell
doc="ISO-10303-21; HEADER; FILE_DESCRIPTION(('ViewDefinition [ReferenceView]'),'2;1'); FILE_NAME('model.ifc','2026-01-01',(),(),'OpenAI','semio',$); FILE_SCHEMA(('IFC4')); ENDSEC; DATA; #1=IFCPERSON($,$,$,$,$,$,$,$); ENDSEC; END-ISO-10303-21;"
f=ifcopenshell.file.from_string(doc)
assert f.by_id(1).is_a()=='IfcPerson'
assert len(f.by_id(1))==8
db=sqlite3.connect(':memory:')
db.executescript('create table entities(id integer primary key, kind text);create table components(entity integer, position integer, class text);create table arguments(entity integer, component integer, position integer, value integer);')
db.executemany('insert into entities values (?,?)',[(1,'simple'),(2,'complex')])
db.executemany('insert into components values (?,?,?)',[(1,0,'IFCPERSON'),(2,0,'A'),(2,1,'B')])
db.executemany('insert into arguments values (?,?,?,?)',((1,0,i,i) for i in range(908)))
assert db.execute('select count(*),min(position),max(position) from arguments').fetchone()==(908,0,907)
assert db.execute('select class from components where entity=2 order by position').fetchall()==[('A',),('B',)]
print('PASS: IfcOpenShell simple IFC row; SQLite simple/complex discriminator and ordered 908-value fixture')
