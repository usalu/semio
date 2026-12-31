"""🪢️ For files where m22 holds a newer text than the stage: that text is stageable ((b), joined by m22's own receiver) when its time is that of an arriving publication, no publication has these bytes, and it keeps every line live gained and drops none that m22's base never had. Builds m22-now-merged-stage from those that pass the name check. Lands nothing.
Usage: python3 -I m22-now-merged.py <work folder>"""
import os,sys,re
HERE=os.path.dirname(os.path.abspath(__file__))+"/";W_=sys.argv[1];sys.argv=["m22-now.py",W_,"none"]
exec(compile(open(HERE+"m22-now.py",encoding="utf8").read().rsplit("\nclassify() if",1)[0],"m22-now.py","exec"))
rows=json.load(open(W+"classes.json"));saved=json.load(open(W+"saved.json"));srt={r["path"]:r for r in json.load(open(L+"m22-sorted.json"))}
newer={p for p,r in rows.items() if r.get("m22-newer")};H=journals(newer);d=sqlite3.connect("file:"+L+"m22-unsent.sqlite?mode=ro",uri=True,timeout=60)
def text(s,p):
    row=d.execute("select z from texts where sha256=?",(s,)).fetchone()
    if row:return zlib.decompress(row[0])
    if blob(s):return blob(s)
    o=subprocess.run(["git","cat-file","blob",f"HEAD:{p}"],cwd=R,capture_output=True,env=env).stdout
    if (sha(o) or "").startswith(s):return o
    for h in H.get(p,[]):
        if h[3].startswith(s):return blob(h[3])
out={}
for p in sorted(newer):
    r=rows[p];n=saved[p];mine=text(n["now"],p) if n["now"] else None;live=read(R+p);anc=text(r["base"],p) if r["base"] else None
    base=srt[p].get("base");base=None if not base else text(base,p) if base!="head" else subprocess.run(["git","cat-file","blob",f"HEAD:{p}"],cwd=R,capture_output=True,env=env).stdout
    if mine is None or live is None or anc is None or base is None:out[p]="a text is not to be had";continue
    if not any(abs(int(h[0][:13])-n["mtime"])<120000 for h in H.get(p,[])):out[p]="its time is not that of an arrival: maybe edited on m22";continue
    if any(h[3]==n["now"] for h in H.get(p,[])):out[p]="a publication has these bytes";continue
    gone=lines(live)-lines(mine);lost=sum((gone&(lines(live)-lines(anc))).values());never=sum((gone-lines(base)).values())
    if lost or never:out[p]=f"drops {lost} lines live gained, {never} m22's base never had";continue
    try:
        if p.endswith(".json"):json.loads(mine)
    except ValueError:out[p]="not valid JSON";continue
    out[p]="ok";put(W+"merged/"+p,mine)
ok={p for p,v in out.items() if v=="ok"};imp=importers(ok)
o=check({"merged":{"tree":W+"merged","paths":sorted(ok)}},imp,"plan-merged.json")["merged"]
for p,w in o["dropped"].items():out[p]="name check: "+w
P=sorted(o["stay"]);D=L+"m22-now-merged-stage/";assert not os.path.exists(D)
if P:
    for p in P:put(D+"tree/"+p,read(W+"merged/"+p))
    json.dump({"version":1,"id":"m22-now-merged","lane":"agent","title":"Unsent work of g1-m22 as its receiver joined it with live","after":[],"bases":{p:sha(read(R+p)) for p in P},"deletes":[]},open(D+"stage.json","w"),ensure_ascii=False,indent=1)
    json.dump(imp,open(W+"importers-merged.json","w"),ensure_ascii=False)
json.dump(out,open(W+"merged.json","w"),ensure_ascii=False,indent=1)
for p,v in out.items():print(v[:150],"|",p[-80:])
