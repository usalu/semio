import sys,json,os,ifcopenshell
t=sys.argv[1];s=json.load(open("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🏡️house/📸️snapshot.json")); a=[]
for c in json.load(open(os.path.join(t,"ground-bay-history.vectors.json")))["captures"]:
 f=ifcopenshell.open(os.path.join(t,c["path"]));v=[]
 for i,k in enumerate(sorted(s["railings"])):
  p,g,r=(f.by_id(5376+3*i+j) for j in range(3));o=r.RelatedObjects[0];assert p.Name=="Railing" and g.Name=="Semio_Authoring" and list(g.HasProperties)==[p] and r.RelatingPropertyDefinition==g and o.Tag==k and o.is_a("IfcRailing") and json.loads(p.NominalValue.wrappedValue)==s["railings"][k];v.append({"ordinal":i,"tag":k,"product":o.id(),"text":p.NominalValue.wrappedValue,"label":p.id(),"property_set":g.id(),"relation":r.id()})
 a.append(v)
assert a[0]==a[1]
with open(os.path.join(t,"railing-authoring-json.vectors.json"),"w") as w:json.dump(a[0],w,ensure_ascii=False,indent=2);w.write("\n")
print([(v["tag"],v["product"]) for v in a[0]])
