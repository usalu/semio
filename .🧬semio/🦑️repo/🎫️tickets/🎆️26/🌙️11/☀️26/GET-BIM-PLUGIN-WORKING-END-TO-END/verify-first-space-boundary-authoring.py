import sys,json,os,ifcopenshell
t=sys.argv[1];s=json.load(open("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🏡️house/📸️snapshot.json"));a=[];items=sorted(s["spaces"].items())
for c in json.load(open(os.path.join(t,"ground-bay-history.vectors.json")))["captures"]:
 f=ifcopenshell.open(os.path.join(t,c["path"]));p,g,r=(f.by_id(i) for i in [5430,5431,5432]);o=r.RelatedObjects[0];print("spaces",[k for k,v in items],"object",o.id(),o.Name,o.LongName,"attr",str(o));print("boundary",p.NominalValue.wrappedValue);assert p.Name=="Boundary" and g.Name=="Semio_Authoring" and list(g.HasProperties)==[p] and r.RelatingPropertyDefinition==g and o.id()==2328 and json.loads(p.NominalValue.wrappedValue)==items[0][1]["boundary"];a.append({"ordinal":0,"tag":items[0][0],"product":o.id(),"text":p.NominalValue.wrappedValue,"label":5430,"property_set":5431,"relation":5432})
assert a[0]==a[1]
with open(os.path.join(t,"first-space-boundary-json.vectors.json"),"w") as w:json.dump(a[0],w,ensure_ascii=False,indent=2);w.write("\n")
