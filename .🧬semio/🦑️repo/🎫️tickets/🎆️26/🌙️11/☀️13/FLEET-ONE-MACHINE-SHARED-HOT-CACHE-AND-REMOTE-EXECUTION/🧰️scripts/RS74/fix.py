import json,sys,os,subprocess
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
import put
R=put.R
def asnew(stage,*subs):
    sj=stage+"/stage.json";d=json.load(open(sj))
    for p in d["bases"]:
        if any(s in p for s in subs):
            assert not os.path.exists(R+p),p
            d["bases"][p]=None;print("new",p[-70:])
    put.atomic(sj,json.dumps(d,ensure_ascii=False,indent=1).encode())
