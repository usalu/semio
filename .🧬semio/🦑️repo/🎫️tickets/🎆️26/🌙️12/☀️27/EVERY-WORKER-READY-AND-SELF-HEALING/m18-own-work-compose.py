"""Builds `m18-own-work-stage` from the saved never-published files of g1-m18 (`tree-store-only`); writes only into that one stage folder. Left out: paths another compared machine holds with another content, files of the tool closure, paths that exist on live by now."""
import hashlib,json,os,shutil,sys
root="/Users/ueli/Documents/semio/";S=os.path.expanduser("~/.local/share/semio/");source=S+"m18-unpublished-rest-2026-12-27/tree-store-only/";stage=S+"m18-own-work-stage/"
read=lambda name:[l.split("\t") for l in open(S+name+"-unpublished-rest-2026-12-27/manifest.tsv",encoding="utf-8",errors="replace").read().split("\n")[1:] if l]
rows={r[0]:r for r in read("m18") if r[5]=="only-there" and r[6]=="known:store"};closure=set(open(sys.argv[1],encoding="utf-8").read().split("\n"))
rival={r[0] for m in("m01","m02","m06","m08") for r in read(m) if r[0] in rows and r[1]!=rows[r[0]][1]}
out={"rival":sorted(rival),"tools":sorted(p for p in rows if p in closure),"live":sorted(p for p in rows if os.path.lexists(root+p))}
take=[p for p in sorted(rows) if not any(p in v for v in out.values())]
if os.path.exists(stage): raise SystemExit("the stage exists already")
for p in take:
    data=open(source+p,"rb").read()
    if hashlib.sha256(data).hexdigest()!=rows[p][1]: raise SystemExit("copy differs: "+p)
    os.makedirs(os.path.dirname(stage+"tree/"+p),exist_ok=True);open(stage+"tree/"+p,"wb").write(data)
json.dump({"version":1,"id":"m18-own-work-stage","lane":"agent","title":"Files written on g1-m18 today that its replica could not publish","bases":{p:None for p in take},"deletes":[]},open(stage+"stage.json","w",encoding="utf-8"),ensure_ascii=False,indent=1)
print(len(rows),"found,",len(take),"in the stage,",sum(os.path.getsize(stage+"tree/"+p) for p in take),"bytes");print({k:v for k,v in out.items()})
