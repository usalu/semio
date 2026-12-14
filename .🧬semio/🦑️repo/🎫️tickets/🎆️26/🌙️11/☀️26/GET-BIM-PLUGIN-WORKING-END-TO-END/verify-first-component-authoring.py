import sys,json,os,ifcopenshell
t=sys.argv[1];s=json.load(open("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🏡️house/📸️snapshot.json"));a=[];items=sorted(s["components"].items())
for c in json.load(open(os.path.join(t,"ground-bay-history.vectors.json")))["captures"]:
 f=ifcopenshell.open(os.path.join(t,c["path"]));p,g,r=(f.by_id(i) for i in [5391,5392,5393]);o=r.RelatedObjects[0];assert p.Name=="Component" and g.Name=="Semio_Authoring" and list(g.HasProperties)==[p] and r.RelatingPropertyDefinition==g and o.id()==2169 and o.Tag==items[0][0] and json.loads(p.NominalValue.wrappedValue)==items[0][1];a.append({"ordinal":0,"tag":o.Tag,"product":o.id(),"text":p.NominalValue.wrappedValue,"label":5391,"property_set":5392,"relation":5393})
assert a[0]==a[1]
with open(os.path.join(t,"first-component-authoring-json.vectors.json"),"w") as w:json.dump(a[0],w,ensure_ascii=False,indent=2);w.write("\n")
print(a[0]["tag"],a[0]["product"])
