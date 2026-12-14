import sqlite3
import ifcopenshell

document = ifcopenshell.file(schema="IFC4")
point = document.create_entity("IfcCartesianPoint", Coordinates=(0.0,0.0,0.0))
placement = document.create_entity("IfcAxis2Placement3D", Location=point)
db = sqlite3.connect(":memory:")
db.execute("create table value(id integer primary key, target integer not null, claimed integer not null)")
db.execute("insert into value values(?,?,0)", (41,placement.Location.id()))
first = db.execute("update value set claimed=1 where id=41 and claimed=0 returning target").fetchone()
second = db.execute("update value set claimed=1 where id=41 and claimed=0 returning target").fetchone()
assert first == (point.id(),)
assert second is None
published = ("reference",first[0])
assert published == ("reference",point.id())
assert published != ("reference",point.id()+1)
print("IfcOpenShell and SQLite single reference claim oracle passed")
