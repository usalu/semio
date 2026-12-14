import sys,json,os,ifcopenshell
t=sys.argv[1]
snapshot=json.load(open(os.path.join(os.getcwd(),"✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🏡️house/📸️snapshot.json")))
ref=None
for c in json.load(open(os.path.join(t,"ground-bay-history.vectors.json")))["captures"]:
 f=ifcopenshell.open(os.path.join(t,c["path"]))
 actual=[]
 for start,end,tag,marked in [(5359,5362,"rf-bay",True),(5363,5365,"rf-main",False)]:
  rel=f.by_id(end); pset=rel.RelatingPropertyDefinition; product=rel.RelatedObjects[0]
  assert product.is_a("IfcRoof") and product.Tag==tag and pset.Name=="Semio_Authoring"
  props=pset.HasProperties
  assert [p.Name for p in props]==(["Roof","DerivedRows"] if marked else ["Roof"])
  assert props[0].id()==start and json.loads(props[0].NominalValue.wrappedValue)==snapshot["roofs"][tag]
  if marked:assert props[1].NominalValue.wrappedValue=="Pset_RoofCommon.ThermalTransmittance"
  actual.append([tag,product.id(),props[0].NominalValue.wrappedValue,marked])
 assert ref is None or actual==ref
 ref=actual
 print(c["path"],"two source-bound roof groups match")
assert "ThermalTransmittance" not in snapshot["properties"].get("rf-bay",{}).get("Pset_RoofCommon",{})
assert "ThermalTransmittance" in snapshot["properties"]["rf-main"]["Pset_RoofCommon"]
