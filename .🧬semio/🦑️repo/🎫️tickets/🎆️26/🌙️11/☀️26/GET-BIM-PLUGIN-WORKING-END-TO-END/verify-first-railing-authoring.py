import sys,json,os,ifcopenshell
t=sys.argv[1]; s=json.load(open("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🏡️house/📸️snapshot.json")); print("sorted",[k for k in sorted(s["railings"])])
for c in json.load(open(os.path.join(t,"ground-bay-history.vectors.json")))["captures"]:
 f=ifcopenshell.open(os.path.join(t,c["path"])); p=f.by_id(5376); g=f.by_id(5377); r=f.by_id(5378); o=r.RelatedObjects[0]; print(c["path"],o.id(),o.Tag);assert o.id()==2094 and o.is_a("IfcRailing") and list(g.HasProperties)==[p] and r.RelatingPropertyDefinition==g and json.loads(p.NominalValue.wrappedValue)==s["railings"][o.Tag]
