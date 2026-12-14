import sys,json,os,ifcopenshell
t=sys.argv[1];s=json.load(open("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🏡️house/📸️snapshot.json"));a=[];items=sorted(s["dimensions"].items());k,d=items[0]
for c in json.load(open(os.path.join(t,"ground-bay-history.vectors.json")))["captures"]:
 f=ifcopenshell.open(os.path.join(t,c["path"]));rows=[f.by_id(i) for i in range(5556,5564)];p,q,style,ang,off,anchors,g,r=rows;o=r.RelatedObjects[0];assert [x.Name for x in rows[:6]]==["Id","Kind","Style","Angle","Offset","Anchors"] and p.NominalValue.wrappedValue==k and q.NominalValue.wrappedValue=="Dimension" and style.NominalValue.wrappedValue==d["style"] and ang.NominalValue.wrappedValue==d["angle"] and off.NominalValue.wrappedValue==d["offset"] and json.loads(anchors.NominalValue.wrappedValue)==d["anchors"] and list(g.HasProperties)==rows[:6] and r.RelatingPropertyDefinition==g and o.id()==3434 and o.is_a("IfcAnnotation");a.append({"ordinal":0,"tag":k,"product":o.id(),"style":d["style"],"angle":d["angle"],"offset":d["offset"],"anchors":anchors.NominalValue.wrappedValue,"first":5556,"last":5563})
assert a[0]==a[1]
with open(os.path.join(t,"first-dimension-authoring.vectors.json"),"w") as w:json.dump(a[0],w,ensure_ascii=False,indent=2);w.write("\n")
print(a[0])
