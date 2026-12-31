#!/usr/bin/env python3
"""🧷 onto-live.py <stage> <new name> [--write]: brings a finished stage onto live's present text as a new stage; the old one stays. For every file live has changed since, the stage's base text is looked for by its sum in the rollback folders and in other stages, then merged three ways (`git merge-file -p`, touches no repository). Files live has already are left out. A file whose base is not found or whose merge has a conflict is named and nothing is laid (exit 1)."""
import glob,hashlib,json,os,shutil,subprocess,sys,tempfile
S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/")
def rd(p):
    try:return open(p,"rb").read()
    except OSError:return None
sha=lambda b:hashlib.sha256(b).hexdigest() if b is not None else None
if len(sys.argv)<3:sys.exit(__doc__)
s,n=sys.argv[1],sys.argv[2]+"-stage";m=json.load(open(S+s+"/stage.json"));assert not m.get("deletes"),"deletes files";assert not os.path.exists(S+n),"there already: "+n
stores=[d+r for d in glob.glob(S+"*-rollback-2026-12-3*") for r in("/","/tree/","/old/")]+[S+"new-names/"];out={};bases={};bad=0
for p,b in m["bases"].items():
    mine,live=rd(S+s+"/tree/"+p),rd(L+p)
    if mine==live:print("live already     ",p[-75:]);continue
    if sha(live)==b:out[p]=mine;bases[p]=b;print("as it was        ",p[-75:]);continue
    old=next((x for d in stores for x in [rd(d+p)] if sha(x)==b),None)
    if old is None:print("BASE NOT FOUND   ",p);bad=1;continue
    with tempfile.TemporaryDirectory() as d:
        for k,x in(("mine",mine),("old",old),("live",live)):open(d+"/"+k,"wb").write(x)
        r=subprocess.run(["git","merge-file","-p","mine","old","live"],cwd=d,capture_output=True)
    if r.returncode:print("CONFLICT",r.returncode,"      ",p);bad=1;continue
    if r.stdout==live:print("nothing left     ",p[-75:]);continue
    out[p]=r.stdout;bases[p]=sha(live);print("merged           ",p[-75:])
if bad:sys.exit(1)
if "--write" in sys.argv:
    for p,t in out.items():os.makedirs(os.path.dirname(S+n+"/tree/"+p),exist_ok=True);open(S+n+"/tree/"+p,"wb").write(t)
    json.dump({**m,"id":n,"bases":bases},open(S+n+"/stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1);print("laid",n,len(out),"files")
else:print("dry,",len(out),"files would be laid")
