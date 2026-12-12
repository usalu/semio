from pathlib import Path
import hashlib,json,sqlite3,sys
sys.path.insert(0,".cache/b/d/m/python/environments/workspace-1f94ceb9b14f4bba/lib/python3.14/site-packages")
import ifcopenshell
v=json.loads((Path(__file__).parent/"ifc-bcf-identity-sink-vectors.json").read_text())
db=sqlite3.connect(":memory:");db.execute("create table instances(id integer primary key,key text,once_key text unique)");db.execute("create table roots(id text primary key,guid text unique)")
for row in v["operations"]:
 if row["op"]=="omit": continue
 found=db.execute("select id from instances where once_key=?",(row["key"],)).fetchone() if row["op"]=="once" else None
 if found: actual=found[0]
 else:
  actual=db.execute("select coalesce(max(id),0)+1 from instances").fetchone()[0]
  db.execute("insert into instances values(?,?,?)",(actual,row["key"],row["key"] if row["op"]=="once" else None))
 assert actual==row["id"]
 if "authored" in row:db.execute("insert into roots values(?,?)",(row["authored"],row["guid"]))
for key in v["selected"]:assert db.execute("select guid from roots where id=?",(key,)).fetchone()
for key in v["missing"]:assert db.execute("select guid from roots where id=?",(key,)).fetchone() is None
base=Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏢️ifc4/🏠️house/🏠️house.ifc");before=hashlib.sha256(base.read_bytes()).hexdigest();model=ifcopenshell.open(str(base));wall=[x for x in model.by_type("IfcWall") if x.Tag=="w-south"];assert len(wall)==1 and wall[0].GlobalId==db.execute("select guid from roots where id=?",("w-south",)).fetchone()[0];assert before==hashlib.sha256(base.read_bytes()).hexdigest()
print(json.dumps({"steps":len(v["operations"]),"ifcUnchangedSha256":before,"scope":"neutral allocator and existing IFC only"}))
