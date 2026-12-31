#!/usr/bin/env python3
"""📋️ stages-against-live.py [--days N] [--json <file>] [<stage name>...]: every stage below ~/.local/share/semio with its state against live, file by file, read only. FITS: every base is live's text. LIVE: live has the stage's text everywhere. PART: some files are live already, the rest fits. MOVED: a file on live is neither base nor stage. Without names: the stages of the last day (--days) with at most 60 files and those of the order file; left out are CHECK-ONLY, rollback, red and live sides, copies kept before a change."""
import hashlib,json,os,re,sys,time
from concurrent.futures import ThreadPoolExecutor
from functools import lru_cache
S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/");a=sys.argv[1:];days=1.0;most=60;out=None
if "--days" in a:i=a.index("--days");days=float(a[i+1]);del a[i:i+2]
if "--json" in a:i=a.index("--json");out=a[i+1];del a[i:i+2]
@lru_cache(None)
def h(p):
    try:return hashlib.sha256(open(p,"rb").read()).hexdigest()
    except (FileNotFoundError,NotADirectoryError,IsADirectoryError):return None
names=a or [n for n in sorted(os.listdir(S)) if n.endswith("-stage") and not re.search(r"CHECK-ONLY|CHECK-stage|rollback|before|-live-|-red-|-RED-",n) and os.path.isfile(S+n+"/stage.json") and time.time()-os.path.getmtime(S+n+"/stage.json")<days*86400];rows=[]
if not a:names=sorted(set(names)|{n for l in open(S+"light-turns/order") for w in [l.split("#")[0].strip()] if w and "CHECK" not in w for n in [w+"-stage"] if os.path.isfile(S+n+"/stage.json")})
plans={}
def load(n):
    try:d=json.load(open(S+n+"/stage.json"));b=d["bases"];return n,d,b if isinstance(b,dict) else {x["path"]:x.get("sha256") for x in b}
    except (OSError,ValueError,KeyError,TypeError) as e:return n,None,type(e).__name__
with ThreadPoolExecutor(8) as pool:
    for n,d,b in pool.map(load,names):
        if d is None:print("UNREADABLE",n,b,sep=" | ")
        elif not a and len(b)>most:print("LARGE, not compared",n,len(b),sep=" | ")
        else:plans[n]=(d,b)
    list(pool.map(h,{x for n,(d,b) in plans.items() for p in b for x in (L+p,S+n+"/tree/"+p)}))
for n,(d,b) in plans.items():
    gone=set(d.get("deletes") or []);fits=live=0;moved=[]
    for p in sorted(set(b)|gone):
        now=h(L+p);new=None if p in gone else h(S+n+"/tree/"+p)
        if now==new:live+=1
        elif now==b.get(p):fits+=1
        else:moved.append(p)
    k=len(set(b)|gone);state="MOVED" if moved else "LIVE" if live==k else "PART" if live else "FITS"
    rows.append(dict(stage=n,state=state,files=k,fits=fits,live=live,moved=moved,at=time.strftime("%d %H:%M",time.localtime(os.path.getmtime(S+n+"/stage.json"))),title=d.get("title") or d.get("id")))
for r in sorted(rows,key=lambda r:("FITS","PART","MOVED","LIVE").index(r["state"])):print(r["state"],r["stage"][:-6],f"{r['files']} files, {r['fits']} fit, {r['live']} live, {len(r['moved'])} moved",r["at"],*(x[-60:] for x in r["moved"][:2]),sep=" | ")
if out:json.dump(rows,open(out,"w"),ensure_ascii=False,indent=1)
