import json,hashlib,os,sys
H=os.path.dirname(os.path.abspath(__file__))
sha=lambda t:hashlib.sha256(t.encode()).hexdigest()
def doc(**ch):
    ls=["line%d"%i for i in range(1,11)]
    for k,v in ch.items():ls[int(k[1:])-1]=v
    return "\n".join(ls)+"\n"
def put(f,t):
    os.makedirs(os.path.dirname(f),exist_ok=True);open(f,"w").write(t)
orig=doc()
cases={"d/area/f.txt":dict(root=doc(l2="ROOT"),live=doc(l2="LIVE"),succ=doc(l2="ROOT",l9="SUCC")),
       "d/clean/f.txt":dict(root=doc(l2="ROOT"),live=doc(l6="LIVE"),succ=doc(l2="ROOT",l9="SUCC"))}
for st,key,pb in (("root","root",orig),("succ","succ",None)):
    bases={};
    for p,c in cases.items():
        b=orig if st=="root" else c["root"]
        bases[p]=sha(b);put("%s/%s/base/%s"%(H,st,sha(b)),b);put("%s/%s/tree/%s"%(H,st,p),c[key])
    put("%s/%s/stage.json"%(H,st),json.dumps({"version":1,"id":st,"bases":bases},indent=1))
for p,c in cases.items():put("%s/live/%s"%(H,p),c["live"])
