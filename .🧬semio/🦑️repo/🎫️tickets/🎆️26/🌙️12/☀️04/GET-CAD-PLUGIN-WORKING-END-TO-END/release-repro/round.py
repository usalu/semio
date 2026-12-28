import sys,os,json,subprocess
G,R,n=sys.argv[1],sys.argv[2],sys.argv[3]
lines=open(os.path.join(G,"absent-now.txt"),encoding="utf8").read().splitlines()
pairs=[]
for i,l in enumerate(lines):
    if l.startswith("ABSENT "): pairs.append(l[7:])
queried=set(open(os.path.join(G,"queried.txt"),encoding="utf8").read().splitlines())
new=sorted({p for p in pairs if p not in queried})
print("new absent to query:",len(new))
if not new: sys.exit(0)
req=os.path.join(G,f"round{n}-request.json")
json.dump({"paths":new},open(req,"w",encoding="utf8"),ensure_ascii=False)
pd=os.path.join(G,f"round{n}-peers"); os.makedirs(pd,exist_ok=True)
for o in ["g1-m01","g1-m02","g1-m03","g1-m04","g1-m05","g1-m06","g1-m07","g1-m08","g1-m10","g1-m11","g1-m12","g1-m13","g1-m14","g1-m15","g1-m17","g1-m18","g1-m20","g1-m21","g1-m22","g1-server"]:
    out=open(os.path.join(pd,o+".json"),"w",encoding="utf8")
    subprocess.run(["timeout","120","repo","fleet","mesh","call",o,"read","--input="+open(req,encoding="utf8").read(),"--json"],stdout=out,stderr=subprocess.DEVNULL)
    out.close()
open(os.path.join(G,"queried.txt"),"a",encoding="utf8").write("\n".join(new)+"\n")
print("queried peers for round",n)
