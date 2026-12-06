import json,hashlib,os,sys
sys.path.insert(0,os.path.join(os.path.dirname(os.path.abspath(__file__)),"..","precheck"))
import refined_merge,put
R=put.R
s=sys.argv[1].rstrip("/");only=sys.argv[2:]
d=json.load(open(s+"/stage.json"))
for p,h in list(d["bases"].items()):
    if only and not any(o in p for o in only):continue
    lp=R+p;tp=s+"/tree/"+p;bp=s+"/base/"+str(h)
    if h is None or not os.path.exists(lp) or not os.path.exists(tp) or not os.path.exists(bp):continue
    lb=open(lp,"rb").read()
    if hashlib.sha256(lb).hexdigest()==h:continue
    o,m,_,_=refined_merge.merge_refined(open(bp,"rb").read(),open(tp,"rb").read(),lb)
    print(o,p.split("/")[-1] if "/" not in p[1:] else "/".join(p.split("/")[-2:]))
    if o=="refined":
        put.put(s,p,m if isinstance(m,bytes) else m.encode())
