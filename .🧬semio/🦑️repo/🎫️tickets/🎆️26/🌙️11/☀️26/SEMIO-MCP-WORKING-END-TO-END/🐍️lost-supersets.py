"""🧲️ Lists, for every path with lost copies newer than `sinceHlcMs`, the lost copy that adds the most lines while dropping at most `slack` disk lines: a stale revert hides behind a newer disk mtime, so content and not time decides; prints `diskOnly lostOnly lostDir path` rows."""
import os,sys
ROOT="/Users/ueli/Documents/semio/";LOST=ROOT+".cache/f/lost/";since=int(sys.argv[1]);slack=int(sys.argv[2]) if len(sys.argv)>2 else 2
skip=("🗑️generated","🎫️tickets","Cargo.lock","node_modules",".cache/",".git/")
best={}
for d in os.listdir(LOST):
    head=d.split("-")[0]
    if not head.isdigit() or int(head)<since or not os.path.isdir(LOST+d):continue
    for dp,_,fs in os.walk(LOST+d):
        for f in fs:
            p=os.path.join(dp,f);rel=os.path.relpath(p,LOST+d)
            if any(s in rel for s in skip) or not os.path.isfile(ROOT+rel):continue
            try:dl=open(ROOT+rel,encoding="utf-8").read().splitlines();ll=open(p,encoding="utf-8").read().splitlines()
            except Exception:continue
            sd,sl=set(dl),set(ll);do=len([x for x in dl if x not in sl and x.strip()]);lo=len([x for x in ll if x not in sd and x.strip()])
            if lo>do and do<=slack and lo>0 and (rel not in best or best[rel][1]-best[rel][0]<lo-do):best[rel]=(do,lo,d)
for rel,(do,lo,d) in sorted(best.items(),key=lambda r:-r[1][1]):print(do,lo,d,rel)
