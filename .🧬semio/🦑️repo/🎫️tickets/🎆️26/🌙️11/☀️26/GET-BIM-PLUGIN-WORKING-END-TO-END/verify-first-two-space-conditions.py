import sys,json,os,ifcopenshell
t=sys.argv[1];s=json.load(open("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🏡️house/📸️snapshot.json"));a=[];items=sorted(s["spaces"].items())
for c in json.load(open(os.path.join(t,"ground-bay-history.vectors.json")))["captures"]:
 f=ifcopenshell.open(os.path.join(t,c["path"]));v=[]
 for j,i in enumerate((1,2)):
  first=5433+j*6; rows=[f.by_id(first+n) for n in range(6)];p,b,cond,d,g,r=rows;o=r.RelatedObjects[0];k,sp=items[i];assert p.Name=="Phase" and p.NominalValue.wrappedValue==sp["phase"] and b.Name=="Boundary" and json.loads(b.NominalValue.wrappedValue)==sp["boundary"] and cond.Name=="Conditions" and json.loads(cond.NominalValue.wrappedValue)==s["space_conditions"][k] and d.Name=="DerivedRows" and d.NominalValue.wrappedValue=="Pset_SpaceThermalRequirements.AirConditioning" and list(g.HasProperties)==rows[:4] and r.RelatingPropertyDefinition==g and o.ObjectType==k;v.append({"ordinal":i,"tag":k,"product":o.id(),"boundary":b.NominalValue.wrappedValue,"conditions":cond.NominalValue.wrappedValue,"first":first,"last":first+5})
 a.append(v)
assert a[0]==a[1]
with open(os.path.join(t,"space-conditions-first-two.vectors.json"),"w") as w:json.dump(a[0],w,ensure_ascii=False,indent=2);w.write("\n")
print([(v["tag"],v["product"]) for v in a[0]])
