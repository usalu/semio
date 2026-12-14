import sys,json,os,ifcopenshell
t=sys.argv[1]
s=json.load(open(os.path.join(os.getcwd(),"✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🏡️house/📸️snapshot.json")))
expected=sorted(s["stairs"].items())
a=[]
for c in json.load(open(os.path.join(t,"ground-bay-history.vectors.json")))["captures"]:
 f=ifcopenshell.open(os.path.join(t,c["path"]))
 rows=[str(f.by_id(i)) for i in range(5369,5376)]
 result=[]
 for i,(label,setid,relid) in enumerate([(5370,5371,5372),(5373,5374,5375)]):
  p,ps,rel=(f.by_id(k) for k in (label,setid,relid)); obj=rel.RelatedObjects[0]
  assert p.Name=="Stair" and ps.Name=="Semio_Authoring" and rel.RelatingPropertyDefinition==ps and p in ps.HasProperties
  assert obj.is_a("IfcStair") and json.loads(p.NominalValue.wrappedValue)==expected[i][1] and obj.Tag==expected[i][0]
  result.append({"ordinal":i,"tag":obj.Tag,"product":obj.id(),"text":p.NominalValue.wrappedValue,"label":label,"property_set":setid,"relation":relid})
 assert f.by_id(5369).Name=="Phase" and f.by_id(5369).NominalValue.wrappedValue=="Existing"
 a.append((rows,result))
assert a[0]==a[1]
with open(os.path.join(t,"stair-authoring-json.vectors.json"),"w") as w:json.dump(a[0][1],w,ensure_ascii=False,indent=2);w.write("\n")
print("Both historical IFC captures and authored stairs agree",[(r["tag"],r["product"]) for r in a[0][1]])
