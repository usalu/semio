import sys,json,os,ifcopenshell
t=sys.argv[1];s=json.load(open("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🏡️house/📸️snapshot.json"));a=[];items=sorted(s["spaces"].items())
for c in json.load(open(os.path.join(t,"ground-bay-history.vectors.json")))["captures"]:
 f=ifcopenshell.open(os.path.join(t,c["path"]));v=[]
 for j,i in enumerate((8,9,10,11)):
  first=5485+j*8; rows=[f.by_id(first+n) for n in range(8)]; b,fl,wa,ce,cond,marker,g,r=rows;o=r.RelatedObjects[0];k,sp=items[i];assert b.Name=="Boundary" and json.loads(b.NominalValue.wrappedValue)==sp["boundary"] and [(x.Name,x.NominalValue.wrappedValue) for x in (fl,wa,ce)]==[("FloorFinish",sp["floor_finish"]),("WallFinish",sp["wall_finish"]),("CeilingFinish",sp["ceiling_finish"])] and cond.Name=="Conditions" and json.loads(cond.NominalValue.wrappedValue)==s["space_conditions"][k] and marker.Name=="DerivedRows" and list(g.HasProperties)==rows[:6] and r.RelatingPropertyDefinition==g and o.ObjectType==k;v.append({"ordinal":i,"tag":k,"product":o.id(),"boundary":b.NominalValue.wrappedValue,"finishes":[fl.NominalValue.wrappedValue,wa.NominalValue.wrappedValue,ce.NominalValue.wrappedValue],"conditions":cond.NominalValue.wrappedValue,"derived":marker.NominalValue.wrappedValue,"cooled":s["space_conditions"][k].get("cooling_setpoint") is not None,"first":first,"last":first+7})
 a.append(v)
assert a[0]==a[1]
with open(os.path.join(t,"upper-spaces-authoring.vectors.json"),"w") as w:json.dump(a[0],w,ensure_ascii=False,indent=2);w.write("\n")
print([(v["tag"],v["product"],v["cooled"]) for v in a[0]])
