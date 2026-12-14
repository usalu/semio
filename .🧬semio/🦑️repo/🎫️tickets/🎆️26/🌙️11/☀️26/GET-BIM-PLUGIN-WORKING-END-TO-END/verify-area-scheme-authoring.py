import sys,json,os,ifcopenshell
t=sys.argv[1];s=json.load(open("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🏡️house/📸️snapshot.json"));a=[];items=sorted(s["area_schemes"].items())
for c in json.load(open(os.path.join(t,"ground-bay-history.vectors.json")))["captures"]:
 f=ifcopenshell.open(os.path.join(t,c["path"]));v=[]
 for i,(k,z) in enumerate(items):
  first=5532+i*6;p,q,r,u,g,rel=(f.by_id(first+n) for n in range(6));o=rel.RelatedObjects[0];assert p.Name=="Id" and p.NominalValue.wrappedValue==k and q.Name=="Measure" and q.NominalValue.wrappedValue==z["measure"] and r.Name=="Usages" and json.loads(r.NominalValue.wrappedValue)==z.get("usages",[]) and u.Name=="Zones" and json.loads(u.NominalValue.wrappedValue)==z.get("zones",[]) and list(g.HasProperties)==[p,q,r,u] and rel.RelatingPropertyDefinition==g and o.is_a("IfcGroup") and o.Name==z["name"];v.append({"ordinal":i,"tag":k,"measure":q.NominalValue.wrappedValue,"usages":r.NominalValue.wrappedValue,"zones":u.NominalValue.wrappedValue,"product":o.id(),"first":first,"last":first+5})
 a.append(v)
assert a[0]==a[1]
with open(os.path.join(t,"area-scheme-authoring.vectors.json"),"w") as w:json.dump(a[0],w,ensure_ascii=False,indent=2);w.write("\n")
print(a[0])
