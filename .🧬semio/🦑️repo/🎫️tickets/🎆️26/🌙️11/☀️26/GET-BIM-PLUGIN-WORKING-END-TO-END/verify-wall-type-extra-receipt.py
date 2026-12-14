import ifcopenshell, json, pathlib, hashlib
root=pathlib.Path(__file__).parent
vectors=json.loads((root/"ground-bay-history.vectors.json").read_text())
for capture in vectors["captures"]:
 p=root/capture["path"]
 assert hashlib.sha256(p.read_bytes()).hexdigest()==capture["sha256"]
 model=ifcopenshell.open(str(p))
 types=[x for x in model.by_type("IfcWallType") if x.Name=="Exterior Wall 37"]
 assert len(types)==1
 wall=types[0]
 sets=[x for x in wall.HasPropertySets or () if x.Name=="Pset_WallCommon"]
 assert len(sets)==1
 pset=sets[0]
 props={x.Name:x.NominalValue.wrappedValue for x in pset.HasProperties}
 assert props=={"FireRating":"REI 60","IsExternal":True,"ThermalTransmittance":0.24}
 print(json.dumps({"capture":capture["path"],"type":wall.id(),"set":pset.id(),"properties":props},sort_keys=True))
