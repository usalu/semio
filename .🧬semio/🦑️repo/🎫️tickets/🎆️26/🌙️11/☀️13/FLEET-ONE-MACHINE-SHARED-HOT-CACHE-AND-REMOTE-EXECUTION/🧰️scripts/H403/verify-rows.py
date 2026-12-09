import json,sys,hashlib,os
os.chdir("/Users/ueli/Documents/semio")
d=json.load(open(sys.argv[1]))
print(sys.argv[1].split("/")[-1],d.get("status"))
for r in d.get("results",[]):
    m=b=o=0
    for e in r.get("entries",[]):
        p=e["path"]; h=hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else None
        if h==e["after"]: m+=1
        elif h==e["base"]: b+=1
        else: o+=1
    print(" ",r["id"],"reported",r["status"],"| live=after",m,"live=base",b,"other",o,"| TRUE:","LANDED" if m and not b and not o else "NOT LANDED" if b and not m else "MIXED/EDITED")
