from pathlib import Path
import hashlib,io,json,sys,tempfile,zipfile,xml.etree.ElementTree as ET
sys.path.insert(0,".cache/b/d/m/python/environments/workspace-1f94ceb9b14f4bba/lib/python3.14/site-packages")
import ifcopenshell
T=Path(__file__).parent;g=T/"🗑️generated"
fixture=json.loads((T/"ifc-artifact-registry-vectors.json").read_text())
registry={"sr-main":fixture["guidInputs"][0]["guid"],"w-b-south":fixture["guidInputs"][3]["guid"]}
ifc=(g/"ifc-bcf-synthetic.ifc").read_bytes();bcf=(g/"ifc-bcf-synthetic.bcfzip").read_bytes()
receipt={"version":1,"dialect":"ifc4","sourceRevision":"0"*64,"authored":registry,"topics":{},"comments":{}}
for key,data,name in [("ifc",ifc,"model.ifc"),("bcf",bcf,"issues.bcfzip")]:receipt[key]={"path":name,"sha256":hashlib.sha256(data).hexdigest(),"bytes":len(data)}
def archive(manifest,ifc_data,bcf_data,duplicate=False):
 out=io.BytesIO()
 with zipfile.ZipFile(out,"w") as z:
  z.writestr("model.ifc",ifc_data);z.writestr("issues.bcfzip",bcf_data);z.writestr("receipt.json",json.dumps(manifest))
  if duplicate:z.writestr("model.ifc",ifc_data)
 return out.getvalue()
def verify(blob):
 with zipfile.ZipFile(io.BytesIO(blob)) as z:
  names=z.namelist()
  if len(names)!=3 or set(names)!={"model.ifc","issues.bcfzip","receipt.json"}:raise ValueError("members")
  r=json.loads(z.read("receipt.json")); a=z.read("model.ifc"); b=z.read("issues.bcfzip")
  for key,data in [("ifc",a),("bcf",b)]:
   if len(data)!=r[key]["bytes"] or hashlib.sha256(data).hexdigest()!=r[key]["sha256"]:raise ValueError("digest")
  if len(set(r["authored"].values()))!=len(r["authored"]):raise ValueError("duplicate")
  if r["authored"]!=registry:raise ValueError("identity")
  p=g/"pair-oracle.ifc";p.write_bytes(a);model=ifcopenshell.open(str(p))
  for guid in r["authored"].values():
   if not model.by_guid(guid):raise ValueError("missing IFC root")
  with zipfile.ZipFile(io.BytesIO(b)) as zbcf:
   for name in zbcf.namelist():
    if name.endswith(".bcfv"):
     for node in ET.fromstring(zbcf.read(name)).iter():
      if "IfcGuid" in node.attrib and node.attrib["IfcGuid"] not in r["authored"].values():raise ValueError("missing BCF root")
 return True
assert verify(archive(receipt,ifc,bcf))
for bad in [archive(receipt,ifc+b"X",bcf),archive({**receipt,"authored":{"foreign":registry["sr-main"]}},ifc,bcf),archive(receipt,ifc,bcf,True)]:
 try:verify(bad)
 except ValueError:pass
 else:raise AssertionError("invalid pair accepted")
print("synthetic paired custody valid, tampered, forged and duplicate-member vectors passed")
