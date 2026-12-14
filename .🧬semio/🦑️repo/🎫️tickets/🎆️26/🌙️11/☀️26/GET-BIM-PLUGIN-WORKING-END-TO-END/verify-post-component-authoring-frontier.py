import sys,json,os,ifcopenshell
t=sys.argv[1];a=[]
for c in json.load(open(os.path.join(t,"ground-bay-history.vectors.json")))["captures"]:
 f=ifcopenshell.open(os.path.join(t,c["path"]));v=[str(f.by_id(i)) for i in range(5427,5437)];a.append(v);print(c["path"],*v,sep="\n")
assert a[0]==a[1]
