import json,hashlib,sys,os
st=sys.argv[1]
j=json.load(open(st+"/stage.json"))
stale=[];ok=0
for p,h in j["bases"].items():
    f=p
    cur=hashlib.sha256(open(f,"rb").read()).hexdigest() if os.path.exists(f) else None
    if cur!=h: stale.append((p,h and h[:8],cur and cur[:8], os.path.exists(st+"/tree/"+p)))
    else: ok+=1
print(st.split("/")[-1],"ok",ok,"stale",len(stale))
for s in stale[:80]: print(s)
