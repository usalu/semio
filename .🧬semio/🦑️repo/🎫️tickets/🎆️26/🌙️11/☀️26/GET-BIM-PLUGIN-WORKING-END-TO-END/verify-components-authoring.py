import sys,json,os,ifcopenshell
t=sys.argv[1];s=json.load(open("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🏡️house/📸️snapshot.json"));a=[];items=sorted(s["components"].items())
for c in json.load(open(os.path.join(t,"ground-bay-history.vectors.json")))["captures"]:
 f=ifcopenshell.open(os.path.join(t,c["path"]));v=[]
 for i,(k,obj) in enumerate(items):
  p,g,r=(f.by_id(5391+3*i+j) for j in range(3));o=r.RelatedObjects[0];assert p.Name=="Component" and g.Name=="Semio_Authoring" and list(g.HasProperties)==[p] and r.RelatingPropertyDefinition==g and o.Tag==k and json.loads(p.NominalValue.wrappedValue)==obj;v.append({"ordinal":i,"tag":k,"product":o.id(),"type":o.is_a(),"text":p.NominalValue.wrappedValue,"label":p.id(),"property_set":g.id(),"relation":r.id()})
 a.append(v)
assert a[0]==a[1]
with open(os.path.join(t,"components-authoring-json.vectors.json"),"w") as w:json.dump(a[0],w,ensure_ascii=False,indent=2);w.write("\n")
print([(v["ordinal"],v["tag"],v["product"],v["type"]) for v in a[0]])
