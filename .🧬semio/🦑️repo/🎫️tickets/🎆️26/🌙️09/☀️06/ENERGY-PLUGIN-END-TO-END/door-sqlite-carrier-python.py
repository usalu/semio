from pathlib import Path
import json, sqlite3, struct
root=Path("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot")
ticket=Path(__file__).parent
patch=(ticket/"door-sqlite-e4ee.patch").read_text().splitlines()
ddl="\n".join(line[1:] for line in patch if line.startswith("+CREATE TABLE energy_door"))
door=json.loads((ticket/"door-native-carrier.fixture.json").read_text())["door"]
con=sqlite3.connect(":memory:")
con.execute("PRAGMA foreign_keys=ON")
con.executescript("CREATE TABLE energy_document (id INTEGER PRIMARY KEY);"+ddl)
con.execute("INSERT INTO energy_document VALUES (1)")
def cells(value):
 bits=struct.unpack(">q",struct.pack(">d",value))[0]
 return value,bits,"finite"
a,ab,ac=cells(door["area_m2"]);h,hb,hc=cells(door["height_m"]);s,sb,sc=cells(door["sill_height_m"])
con.execute("INSERT INTO energy_door VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)",(1,1,0,door["id"],door["name"],door["surface_id"],door["construction_id"],a,h,s,ab,ac,hb,hc,sb,sc))
for i,(x,y,z) in enumerate(door["vertices_m"]):
 x,xb,xc=cells(x);y,yb,yc=cells(y);z,zb,zc=cells(z)
 con.execute("INSERT INTO energy_door_vertex VALUES (?,?,?,?,?,?,?,?,?,?,?,?)",(i+1,1,i,x,y,z,xb,xc,yb,yc,zb,zc))
r=con.execute("SELECT entity_id,name,surface_id,construction_id,area_m2,height_m,sill_height_m FROM energy_door ORDER BY ordinal").fetchone()
vertices=[list(v) for v in con.execute("SELECT x_m,y_m,z_m FROM energy_door_vertex ORDER BY ordinal")]
assert list(r)==[door[k] for k in ("id","name","surface_id","construction_id","area_m2","height_m","sill_height_m")]
assert vertices==door["vertices_m"]
assert con.execute("PRAGMA foreign_key_check").fetchall()==[]
print("Independent Python SQLite retained canonical door fields, ordered vertices and foreign keys")
