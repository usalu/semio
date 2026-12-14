import ifcopenshell,json,sys,os
t=sys.argv[1]
v=json.load(open(os.path.join(t,"ground-bay-history.vectors.json")))
out=[]
for c in v["captures"]:
 m=ifcopenshell.open(os.path.join(t,c["path"]))
 rows=[]
 for r in m.by_type("IfcRelDefinesByProperties"):
  if r.id()<5229: continue
  p=r.RelatingPropertyDefinition
  if p.Name!="Semio_Authoring": continue
  rows.append((r.id(),[(x.is_a(),getattr(x,"Tag",None) or x.Name) for x in r.RelatedObjects],[(x.Name,str(x.NominalValue.wrappedValue)) for x in p.HasProperties]))
 out.append(rows)
assert out[0]==out[1],"historical authoring differs"
print("captures agree:",len(out[0]),"authoring relationships")
for rid,products,properties in out[0]: print(rid,products,[(k,v if len(v)<120 else "<authored JSON>") for k,v in properties])
