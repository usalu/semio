from pathlib import Path
import json,sqlite3,sys,zipfile,xml.etree.ElementTree as ET
sys.path.insert(0,".cache/b/d/m/python/environments/workspace-1f94ceb9b14f4bba/lib/python3.14/site-packages")
import ifcopenshell
T=Path(__file__).parent
v=json.loads((T/"ifc-artifact-registry-vectors.json").read_text())
db=sqlite3.connect(":memory:")
db.execute("create table products(id text primary key, entity text not null)")
for row in v["identityCases"]:
 if row["role"]=="authored": db.execute("insert into products values (?,?)",(row["id"],row["entity"]))
for row in v["identityCases"]:
 assert bool(db.execute("select 1 from products where id=?",(row["id"],)).fetchone()) == row["present"]
try:
 db.execute("insert into products values (?,?)",("sr-main","IFCWALL"))
 raise AssertionError("duplicate accepted")
except sqlite3.IntegrityError:
 pass
model=ifcopenshell.open(str(T/"🗑️generated/acceptance-1796803866284-2d4b3063/Family-House.ifc"))
with zipfile.ZipFile(T/"🗑️generated/acceptance-1796802184244-64b136ad/Family-House.bcfzip") as archive:
 values=[]
 for name in archive.namelist():
  if name.endswith(".bcfv"):
   root=ET.fromstring(archive.read(name))
   values.extend(node.attrib["IfcGuid"] for node in root.iter() if "IfcGuid" in node.attrib)
for row in v["historical"]:
 entity=model.by_guid(row["guid"])
 assert entity and entity.is_a(row["entity"]) and entity.Name==row["name"]
 assert row["oldBcf"] in values
 try: model.by_guid(row["oldBcf"])
 except RuntimeError: pass
 else: raise AssertionError("historical mismatch disappeared")
print("SQLite neutral registry vectors and independent IfcOpenShell historical witness passed")

import ifcopenshell.guid
MASK=(1<<64)-1
def fnv(text, seed):
 for byte in text.encode(): seed=((seed^byte)*0x100000001b3)&MASK
 return seed
def mix(value):
 value^=value>>30; value=value*0xbf58476d1ce4e5b9&MASK
 value^=value>>27; value=value*0x94d049bb133111eb&MASK
 return value^(value>>31)
def independent_guid(key):
 high=mix(fnv(key,0xcbf29ce484222325))
 low=mix(fnv(key,0x84222325cbf29ce4)^(((high<<17)|(high>>47))&MASK))
 return ifcopenshell.guid.compress(f"{high:016x}{low:016x}")
for vector in v["guidInputs"]:
 assert independent_guid(vector["key"]) == vector["guid"]
assert v["guidInputs"][1]["guid"] != v["guidInputs"][2]["guid"]
print("independent namespace GUID vectors passed")
