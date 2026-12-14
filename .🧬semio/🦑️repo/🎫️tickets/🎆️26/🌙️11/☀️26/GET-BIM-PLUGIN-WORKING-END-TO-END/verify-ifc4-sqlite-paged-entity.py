import sqlite3
import ifcopenshell

document = ifcopenshell.file(schema="IFC4")
person = document.create_entity("IfcPerson", FamilyName="Ada")
values = [person[i] for i in range(len(person))]
db = sqlite3.connect(":memory:")
db.execute("create table entity(id integer primary key, class text)")
db.execute("create table argument(owner integer, ordinal integer, value text)")
db.execute("create table complex(owner integer)")
db.execute("insert into entity values(?,?)", (person.id(),person.is_a().upper()))
db.executemany("insert into argument values(?,?,?)", [(person.id(),i,value) for i,value in reversed(list(enumerate(values)))])
assert db.execute("select count(*) from complex where owner=?", (person.id(),)).fetchone()[0] == 0
row = db.execute("select id,class from entity").fetchone()
arguments = [value for value, in db.execute("select value from argument where owner=? order by ordinal", (row[0],))]
assert row == (person.id(),"IFCPERSON")
assert arguments == values
print("IfcOpenShell and SQLite simple entity row oracle passed")
