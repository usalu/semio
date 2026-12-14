import sys,json,os,ifcopenshell
t=sys.argv[1]; a=[]
for c in json.load(open(os.path.join(t,"ground-bay-history.vectors.json")))["captures"]:
 f=ifcopenshell.open(os.path.join(t,c["path"])); rows=[str(f.by_id(i)) for i in range(5376,5381)];a.append(rows);print(c["path"],*rows,sep="\n")
assert a[0]==a[1]
