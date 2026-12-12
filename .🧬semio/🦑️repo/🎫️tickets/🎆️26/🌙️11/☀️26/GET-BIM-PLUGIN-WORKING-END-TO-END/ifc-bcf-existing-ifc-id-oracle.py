from pathlib import Path
import hashlib,io,json,sqlite3,sys,zipfile,xml.etree.ElementTree as ET
sys.path.insert(0,".cache/b/d/m/python/environments/workspace-1f94ceb9b14f4bba/lib/python3.14/site-packages")
import ifcopenshell
T=Path(__file__).parent
v=json.loads((T/"ifc-bcf-existing-ifc-id-vectors.json").read_text())
base=Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures")
p=base/"🏢️ifc4/🏠️house/🏠️house.ifc"
assert hashlib.sha256(p.read_bytes()).hexdigest()==v["ifcSha256"]
model=ifcopenshell.open(str(p));objects=[x for x in model.by_type("IfcWall") if x.Tag==v["tag"]];assert len(objects)==1 and objects[0].GlobalId==v["ifcGuid"]
db=sqlite3.connect(":memory:");db.execute("create table emitted(id text primary key,guid text unique)");db.execute("insert into emitted values(?,?)",(v["tag"],objects[0].GlobalId))
for case in v["cases"]:
 results={kind:[db.execute("select guid from emitted where id=?",(item,)).fetchone() for item in case[kind]] for kind in ("selection","isolate")}
 accepted=all(row is not None for rows in results.values() for row in rows);assert accepted==case["accept"]
 if accepted:
  xml=ET.Element("Viewpoint")
  for kind,rows in results.items():
   for row in rows:ET.SubElement(xml,kind,{"IfcGuid":row[0]})
  stream=io.BytesIO()
  with zipfile.ZipFile(stream,"w",compression=zipfile.ZIP_DEFLATED) as z:z.writestr("view.bcfv",ET.tostring(xml))
  with zipfile.ZipFile(io.BytesIO(stream.getvalue())) as z:found=[node.attrib["IfcGuid"] for node in ET.fromstring(z.read("view.bcfv"))]
  assert found==[v["ifcGuid"]]
print(json.dumps({"cases":len(v["cases"]),"ifcGuid":objects[0].GlobalId,"evidence":"synthetic mapping using existing IFC; not Rust output"}))
