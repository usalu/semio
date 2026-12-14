import sys,json,os,ifcopenshell
t=sys.argv[1];s=json.load(open("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🏡️house/📸️snapshot.json"));a=[];items=sorted(s["zones"].items())
for c in json.load(open(os.path.join(t,"ground-bay-history.vectors.json")))["captures"]:
 f=ifcopenshell.open(os.path.join(t,c["path"]));v=[]
 for i,(k,z) in enumerate(items):
  first=5517+i*5;p,q,r,g,rel=(f.by_id(first+n) for n in range(5));o=rel.RelatedObjects[0];assert p.Name=="Id" and p.NominalValue.wrappedValue==k and q.Name=="Category" and q.NominalValue.wrappedValue==z["category"] and r.Name=="OccupancyDensity" and r.NominalValue.wrappedValue==z["occupancy_density"] and list(g.HasProperties)==[p,q,r] and rel.RelatingPropertyDefinition==g and o.is_a("IfcZone") and o.Name==z["name"];v.append({"ordinal":i,"tag":k,"category":z["category"],"density":z["occupancy_density"],"product":o.id(),"first":first,"last":first+4})
 a.append(v)
assert a[0]==a[1]
with open(os.path.join(t,"zone-authoring.vectors.json"),"w") as w:json.dump(a[0],w,ensure_ascii=False,indent=2);w.write("\n")
print(a[0])
