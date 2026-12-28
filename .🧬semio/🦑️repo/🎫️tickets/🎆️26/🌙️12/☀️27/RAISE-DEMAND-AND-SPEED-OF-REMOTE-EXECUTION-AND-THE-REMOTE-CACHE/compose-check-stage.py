import json,os,hashlib,shutil,sys
L=os.path.expanduser("~/.local/share/semio/");LIVE="/Users/ueli/Documents/semio/";C="rce-check-stage"
h=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.exists(p) else None
fs=lambda s:sorted(os.path.relpath(os.path.join(d,f),L+s+"/tree") for d,_,x in os.walk(L+s+"/tree") for f in x)
order=["unit-timeline-stage","cargo-need-stage","cargo-handover-stage","typecheck-native-stage","gate-submitted-stage","stage-pool-stage","cargo-handover-where-stage"]
own={}
for s in order:
    for p in fs(s): own.setdefault(p,[]).append(s)
cj=json.load(open(L+C+"/stage.json")); do=len(sys.argv)>1
n=0
for p,ss in own.items():
    s=ss[-1]; src=L+s+"/tree/"+p; dst=L+C+"/tree/"+p
    if h(src)==h(dst): continue
    base=json.load(open(L+s+"/stage.json"))["bases"].get(p)
    cur=h(dst) or h(LIVE+p)
    others=[o for o in ("5a8-source-stage","b7-source-stage","cache-auth-stage","land-circuit-stage","miss-class-stage","retry-signed-stage","cas-policy-native-stage","remote-lock-schema-stage","unit-timeline-stage","cargo-need-stage") if o!=s and os.path.exists(L+o+"/tree/"+p)]
    print(p.split("🏗️build/")[-1][:95],"<-",s,"| in check:",bool(h(dst)),"| base==check:",base==cur,"| also:",others)
    n+=1
    if do:
        os.makedirs(os.path.dirname(dst),exist_ok=True); shutil.copyfile(src,dst); os.chmod(dst,os.stat(src).st_mode&0o777)
        if p not in cj["bases"] and os.path.exists(LIVE+p): cj["bases"][p]=h(LIVE+p)
for s in order:
    d=json.load(open(L+s+"/stage.json")).get("deletes") or []
    if d: print("deletes",s,[x if isinstance(x,str) else x for x in d][:5])
if do: json.dump(cj,open(L+C+"/stage.json","w"),ensure_ascii=False,indent=1)
print(n)
