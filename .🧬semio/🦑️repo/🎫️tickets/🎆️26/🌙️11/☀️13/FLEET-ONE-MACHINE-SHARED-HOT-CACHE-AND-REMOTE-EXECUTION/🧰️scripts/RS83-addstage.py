import sys,os,json,hashlib,shutil
# usage: RS83-addstage.py <proof dir> <stage dir> : add an unqueued/in-flight stage's tree files to a proof stage when its bases equal live (or file absent in proof tree)
P,S=sys.argv[1:3];R="/Users/ueli/Documents/semio/"
d=json.load(open(P+"/stage.json"));sd=json.load(open(S+"/stage.json"))
for dp,_,fs in os.walk(S+"/tree"):
    for f in fs:
        a=dp+"/"+f;p=os.path.relpath(a,S+"/tree");l=R+p
        if os.path.exists(P+"/tree/"+p):print("skip(present)",p[-60:]);continue
        h=hashlib.sha256(open(l,"rb").read()).hexdigest() if os.path.exists(l) else None
        if p in sd["bases"] and sd["bases"][p]!=h:print("BASE MISMATCH",p[-60:]);continue
        os.makedirs(os.path.dirname(P+"/tree/"+p),exist_ok=True);shutil.copy(a,P+"/tree/"+p)
        if h:os.makedirs(P+"/base",exist_ok=True);shutil.copy(l,P+"/base/"+h)
        d["bases"][p]=h;print("added",p[-60:])
json.dump(d,open(P+"/stage.json","w"),ensure_ascii=False,indent=1)
