import json,hashlib,os,sys
sys.path.insert(0,os.path.join(os.path.dirname(os.path.abspath(__file__)),"..","precheck"))
import refined_merge
R="/Users/ueli/Documents/semio/"
sha=lambda b:hashlib.sha256(b).hexdigest()
s=sys.argv[1].rstrip("/")
d=json.load(open(s+"/stage.json"))
print(d["id"],"after",d.get("after"),"title",len(d["title"]))
for p,h in d["bases"].items():
    lp=R+p;tp=s+"/tree/"+p
    lb=open(lp,"rb").read() if os.path.exists(lp) else None
    tb=open(tp,"rb").read() if os.path.exists(tp) else None
    lh=sha(lb) if lb is not None else None
    short="/".join(p.split("/")[-3:])
    if lh==h:st="same"
    elif tb is None:st="deleted-stage"
    elif h is None:st="new-exists" if lb is not None and lb!=tb else "ok-new"
    elif lb is None:st="live-gone"
    else:
        bp=s+"/base/"+h
        if not os.path.exists(bp):st="no-base"
        else:
            o,m,_,_=refined_merge.merge_refined(open(bp,"rb").read(),tb,lb);st="merge-"+o
    if st!="same":print(st,short)
