import sys,json,os,ifcopenshell
t=sys.argv[1]
s=json.load(open(os.path.join(os.getcwd(),"✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🏡️house/📸️snapshot.json")))
ceilings=sorted(s["ceilings"].items()); assert [k for k,v in ceilings]==["ce-g-kitchen","ce-g-living","ce-u-child","ce-u-master"]
assert all(not v.get("slope") or abs(v["slope"]["angle"])<=1e-12 for k,v in ceilings[:3])
assert abs(ceilings[3][1]["slope"]["angle"])>1e-12
text=None
for c in json.load(open(os.path.join(t,"ground-bay-history.vectors.json")))["captures"]:
 f=ifcopenshell.open(os.path.join(t,c["path"])); p=f.by_id(5366); group=f.by_id(5367); rel=f.by_id(5368)
 assert p.Name=="Ceiling" and group.Name=="Semio_Authoring" and list(group.HasProperties)==[p]
 assert rel.RelatingPropertyDefinition==group and len(rel.RelatedObjects)==1 and rel.RelatedObjects[0].is_a("IfcCovering") and rel.RelatedObjects[0].Tag=="ce-u-master"
 assert json.loads(p.NominalValue.wrappedValue)==ceilings[3][1]
 assert text is None or text==p.NominalValue.wrappedValue
 text=p.NominalValue.wrappedValue
 print(c["path"],"raked ceiling source JSON and prefix match")
with open(os.path.join(t,"ceiling-authoring-json.vectors.json"),"w") as w:json.dump({"ordinal":3,"id":5366,"text":text},w,ensure_ascii=False,indent=2);w.write("\n")
