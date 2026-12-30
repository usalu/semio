from pathlib import Path
import json, sqlite3, struct
root=Path("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot")
ticket=Path(__file__).parent
patch=(ticket/"door-sqlite-e4ee.patch").read_text().splitlines()
ddl="\n".join(line[1:] for line in patch if line.startswith("+CREATE TABLE energy_door"))
fixture=next(line[1:].strip().rstrip(",") for line in patch if line.startswith('+    "doors": [{'))
door=json.loads("{"+fixture+"}")["doors"][0]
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
for table in ("energy_door","energy_door_vertex"):
 cols=[r[1] for r in con.execute("PRAGMA table_info("+table+")")]
 expr="+".join("CASE typeof(\""+c+"\") WHEN 'integer' THEN 8 WHEN 'real' THEN 8 WHEN 'text' THEN length(CAST(\""+c+"\" AS BLOB)) ELSE 0 END" for c in cols)
 actual=con.execute("SELECT COALESCE(SUM("+expr+"),0) FROM "+table).fetchone()[0]
 assert actual==({"energy_door":118,"energy_door_vertex":270}[table]),(table,actual)
print("SQLite: authored door fields, vertices, foreign keys and finite census passed")

import math
for word in ("0000000000000000","8000000000000000","7ff0000000000000","fff0000000000000","7ff8000000000042","7ff0000000000042","0000000000000001","7fefffffffffffff"):
 bits=struct.unpack(">q",bytes.fromhex(word))[0];value=struct.unpack(">d",bytes.fromhex(word))[0]
 kind="nan" if math.isnan(value) else "positiveInfinity" if value==math.inf else "negativeInfinity" if value==-math.inf else "finite"
 for table,names in (("energy_door",("area_m2","height_m","sill_height_m")),("energy_door_vertex",("x_m","y_m","z_m"))):
  for name in names:con.execute("UPDATE "+table+" SET "+name+"=?,"+name+"_ieee754_bits=?,"+name+"_ieee754_class=?",(None if math.isnan(value) else value,bits,kind))
  cols=[r[1] for r in con.execute("PRAGMA table_info("+table+")")]
  expr="+".join("CASE typeof(\""+c+"\") WHEN 'integer' THEN 8 WHEN 'real' THEN 8 WHEN 'text' THEN length(CAST(\""+c+"\" AS BLOB)) ELSE 0 END" for c in cols)
  actual=con.execute("SELECT COALESCE(SUM("+expr+"),0) FROM "+table).fetchone()[0]
  cost=11 if kind=="nan" else 32 if "Infinity" in kind else 22
  expected=52+3*cost if table=="energy_door" else 72+9*cost
  assert actual==expected,(word,table,actual,expected)
print("SQLite: eight raw-word census variants passed")
