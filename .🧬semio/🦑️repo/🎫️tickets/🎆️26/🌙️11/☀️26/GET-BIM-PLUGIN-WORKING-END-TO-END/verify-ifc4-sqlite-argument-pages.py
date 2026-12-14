import sqlite3
import ifcopenshell

document = ifcopenshell.file(schema="IFC4")
person = document.create_entity("IfcPerson", FamilyName="Ada")
values = [person[i] for i in range(len(person))]
db = sqlite3.connect(":memory:")
db.execute("create table argument(ordinal integer primary key, value text)")
db.executemany("insert into argument values(?,?)", reversed(list(enumerate(values))))
pages = []
for start in range(0,len(values),2):
    rows = db.execute("select ordinal,value from argument order by ordinal limit 2 offset ?", (start,)).fetchall()
    pages.append(rows)
assert [value for page in pages for _,value in page] == values
assert [ordinal for page in pages for ordinal,_ in page] == list(range(len(values)))
assert "'Ada'" in person.to_string()
print("IfcOpenShell and SQLite ordered paged argument oracle passed")
