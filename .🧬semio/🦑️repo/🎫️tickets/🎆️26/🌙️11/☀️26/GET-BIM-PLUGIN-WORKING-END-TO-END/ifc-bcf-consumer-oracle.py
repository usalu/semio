from pathlib import Path
import json,sqlite3,sys,zipfile,xml.etree.ElementTree as ET
sys.path.insert(0,".cache/b/d/m/python/environments/workspace-1f94ceb9b14f4bba/lib/python3.14/site-packages")
import ifcopenshell
T=Path(__file__).parent
v=json.loads((T/"ifc-artifact-registry-vectors.json").read_text())
g=T/"🗑️generated"; model=ifcopenshell.open(str(g/"acceptance-1796803866284-2d4b3063/Family-House.ifc"))
new_by_id={"sr-main":v["guidInputs"][0]["guid"],"w-b-south":v["guidInputs"][3]["guid"]}
replacements={}
for row in v["historical"]:
 model.by_guid(row["guid"]).GlobalId=new_by_id[row["id"]]
 replacements[row["oldBcf"]]=new_by_id[row["id"]]
ifc=g/"ifc-bcf-synthetic.ifc"; model.write(str(ifc))
with zipfile.ZipFile(g/"acceptance-1796802184244-64b136ad/Family-House.bcfzip") as src,zipfile.ZipFile(g/"ifc-bcf-synthetic.bcfzip","w") as dst:
 for name in src.namelist():
  data=src.read(name)
  if name.endswith(".bcfv"):
   root=ET.fromstring(data)
   for node in root.iter():
    value=node.attrib.get("IfcGuid")
    if value in replacements: node.attrib["IfcGuid"]=replacements[value]
   data=ET.tostring(root,encoding="utf-8",xml_declaration=True)
  dst.writestr(name,data)
read=ifcopenshell.open(str(ifc));db=sqlite3.connect(":memory:")
db.execute("create table identities(id text primary key, guid text unique not null)")
db.executemany("insert into identities values (?,?)",new_by_id.items())
with zipfile.ZipFile(g/"ifc-bcf-synthetic.bcfzip") as archive:
 guids=[]
 for name in archive.namelist():
  if name.endswith(".bcfv"):
   root=ET.fromstring(archive.read(name));guids.extend(n.attrib["IfcGuid"] for n in root.iter() if "IfcGuid" in n.attrib)
 assert len(guids)>=2
 for guid in guids:
  assert read.by_guid(guid)
  assert db.execute("select id from identities where guid=?",(guid,)).fetchone()
 assert db.execute("select id from identities where guid=?",("missing",)).fetchone() is None
print("synthetic IFC/BCF linkage and SQL reverse/absence oracle passed")
