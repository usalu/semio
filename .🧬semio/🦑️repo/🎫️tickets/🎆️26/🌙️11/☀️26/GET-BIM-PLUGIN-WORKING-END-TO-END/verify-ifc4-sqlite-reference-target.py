import sqlite3
import ifcopenshell

document = ifcopenshell.file(schema="IFC4")
point = document.create_entity("IfcCartesianPoint", Coordinates=(0.0,0.0,0.0))
placement = document.create_entity("IfcAxis2Placement3D", Location=point)
assert placement.Location.id() == point.id()
assert "#" + str(point.id()) in placement.to_string()
db = sqlite3.connect(":memory:")
db.execute("create table entity(rowid integer primary key, word text not null)")
db.executemany("insert into entity values(?,?)", [(8,"100"),(9,"200")])
def resolve(word, related):
    rows = db.execute("select rowid from entity where word=?", (word,)).fetchall()
    return len(rows) == (0 if related is None else 1) and (related is None or rows[0][0] == related)
assert resolve("200",9)
assert resolve("300",None)
assert not resolve("200",None)
assert not resolve("200",8)
db.execute("insert into entity values(?,?)", (10,"200"))
assert not resolve("200",9)
print("IfcOpenShell and SQLite resolved/unresolved reference oracle passed")
