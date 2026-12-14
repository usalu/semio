import sys,json,os,ifcopenshell
t=sys.argv[1];f=ifcopenshell.open(os.path.join(t,json.load(open(os.path.join(t,"ground-bay-history.vectors.json")))["captures"][0]["path"]));
for i in range(5469,5506):
 e=f.by_id(i);print(i,e.is_a(),getattr(e,"Name",None),str(getattr(e,"NominalValue",None))[:260])
