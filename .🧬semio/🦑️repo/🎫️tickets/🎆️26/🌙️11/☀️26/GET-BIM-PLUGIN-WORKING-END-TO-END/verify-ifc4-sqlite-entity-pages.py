import sqlite3
import ifcopenshell

document = ifcopenshell.file(schema="IFC4")
first = document.create_entity("IfcPerson", FamilyName="Ada")
second = document.create_entity("IfcOrganization", Name="Example")
db = sqlite3.connect(":memory:")
db.execute("create table entity(rowid integer primary key, ordinal integer, word text)")
db.executemany("insert into entity values(?,?,?)", [(9,1,str(second.id())),(8,0,str(first.id()))])
ordered = db.execute("select word from entity order by ordinal").fetchall()
assert [int(word) for word, in ordered] == [first.id(),second.id()]
assert db.execute("select ordinal from entity where word=?", (str(second.id()),)).fetchone() == (1,)
assert db.execute("select count(*) from entity where word=?", ("999",)).fetchone()[0] == 0
db.execute("insert into entity values(?,?,?)", (10,2,str(first.id())))
assert db.execute("select count(*) from entity where word=?", (str(first.id()),)).fetchone()[0] == 2
print("IfcOpenShell and SQLite ordered entity/duplicate lookup oracle passed")
