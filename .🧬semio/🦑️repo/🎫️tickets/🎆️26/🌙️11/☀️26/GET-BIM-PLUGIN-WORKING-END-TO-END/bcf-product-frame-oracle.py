from pathlib import Path
import json,zipfile,xml.etree.ElementTree as ET
T=Path(__file__).parent
p=Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🚪️bcf/🏢️frame/issues.bcf")
rows=json.loads((T/"bcf-product-frame-vectors.json").read_text())["identities"]
with zipfile.ZipFile(p) as old,zipfile.ZipFile(T/"🗑️generated/frame-product-predicted.bcf") as new:
 assert old.namelist()==new.namelist()
 seen=[]
 for name in old.namelist():
  before=old.read(name);after=new.read(name);expected=before
  if name.endswith(".bcfv"):
   for row in rows:expected=expected.replace(row["old"].encode(),row["expected"].encode())
   seen.extend(n.attrib["IfcGuid"] for n in ET.fromstring(after).iter() if "IfcGuid" in n.attrib)
  assert after==expected
 assert set(seen)=={row["expected"] for row in rows}
print("independent predicted golden XML and unchanged member payloads passed")
