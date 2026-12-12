from pathlib import Path
import json,sys,zipfile,xml.etree.ElementTree as ET
sys.path.insert(0,".cache/b/d/m/python/environments/workspace-1f94ceb9b14f4bba/lib/python3.14/site-packages")
import ifcopenshell.guid
T=Path(__file__).parent
r=Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🚪️bcf/🏢️frame")
v=json.loads((T/"ifc-bcf-frame-vectors.json").read_text())["identities"]
M=(1<<64)-1
def h(s,seed):
 for b in s.encode():seed=((seed^b)*0x100000001b3)&M
 return seed
def mix(v):
 v^=v>>30;v=v*0xbf58476d1ce4e5b9&M;v^=v>>27;v=v*0x94d049bb133111eb&M;return v^(v>>31)
def guid(s):
 a=mix(h(s,0xcbf29ce484222325));b=mix(h(s,0x84222325cbf29ce4)^(((a<<17)|(a>>47))&M));return ifcopenshell.guid.compress(f"{a:016x}{b:016x}")
for row in v:
 assert guid(row["id"])==row["old"]
 assert guid("semantic-product:"+row["id"])==row["expected"]
sub={row["old"]:row["expected"] for row in v}; seen=[]
out=T/"🗑️generated/frame-migrated-synthetic.bcf"
with zipfile.ZipFile(r/"issues.bcf") as src,zipfile.ZipFile(out,"w",compression=zipfile.ZIP_DEFLATED) as dst:
 for name in src.namelist():
  data=src.read(name)
  if name.endswith(".bcfv"):
   root=ET.fromstring(data)
   for node in root.iter():
    old=node.attrib.get("IfcGuid")
    if old is not None:
     assert old in sub
     seen.append(old)
     data=data.replace(old.encode(),sub[old].encode())
  dst.writestr(name,data)
assert set(seen)==set(sub)
with zipfile.ZipFile(out) as z:
 found=[]
 for name in z.namelist():
  if name.endswith(".bcfv"):
   found.extend(node.attrib["IfcGuid"] for node in ET.fromstring(z.read(name)).iter() if "IfcGuid" in node.attrib)
assert set(found)==set(sub.values())
print("independent frame identity migration semantic oracle passed; output is not first-party golden")
