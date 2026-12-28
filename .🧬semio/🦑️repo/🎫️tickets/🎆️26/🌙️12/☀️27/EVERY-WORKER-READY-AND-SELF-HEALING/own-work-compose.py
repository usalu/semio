"""Builds `<machine>-own-work-stage` from the saved never-published files of one machine (`tree` and `tree-store-only`); writes only into that one stage folder. Arguments: machine (m22), list of tool files, optional JSON of `stage-rivals.py`. Left out: paths another compared machine holds with another content, files of the tool closure, paths that exist on live by now."""
import hashlib,json,os,shutil,sys
root="/Users/ueli/Documents/semio/";S=os.path.expanduser("~/.local/share/semio/");who=sys.argv[1];base=S+who+"-unpublished-rest-2026-12-27/";stage=S+who+"-own-work-stage/";find=lambda p:next(q for q in(base+"tree/"+p,base+"tree-store-only/"+p) if os.path.exists(q))
read=lambda name:[l.split("\t") for l in open(S+name+"-unpublished-rest-2026-12-27/manifest.tsv",encoding="utf-8",errors="replace").read().split("\n")[1:] if l]
rows={r[0]:r for r in read(who) if r[5]=="only-there" and r[6].startswith("saved")};closure=set(open(sys.argv[2],encoding="utf-8").read().split("\n"))
others=[m for m in("m01","m02","m06","m08","m11","m18","m22") if m!=who and os.path.exists(S+m+"-unpublished-rest-2026-12-27/manifest.tsv")]
rival={r[0] for m in others for r in read(m) if r[0] in rows and r[1]!=rows[r[0]][1]}
out={"rival":sorted(rival),"tools":sorted(p for p in rows if p in closure),"live":sorted(p for p in rows if os.path.lexists(root+p))}
take=[p for p in sorted(rows) if not any(p in v for v in out.values())]
if os.path.exists(stage): raise SystemExit("the stage exists already")
for p in take:
    data=open(find(p),"rb").read()
    if hashlib.sha256(data).hexdigest()!=rows[p][1]: raise SystemExit("copy differs: "+p)
    os.makedirs(os.path.dirname(stage+"tree/"+p),exist_ok=True);open(stage+"tree/"+p,"wb").write(data)
json.dump({"version":1,"id":who+"-own-work-stage","lane":"agent","title":"Files written on a worker that its replica could not publish","bases":{p:None for p in take},"deletes":[]},open(stage+"stage.json","w",encoding="utf-8"),ensure_ascii=False,indent=1)
print(len(rows),"found,",len(take),"in the stage,",sum(os.path.getsize(stage+"tree/"+p) for p in take),"bytes");print({k:v for k,v in out.items()})
