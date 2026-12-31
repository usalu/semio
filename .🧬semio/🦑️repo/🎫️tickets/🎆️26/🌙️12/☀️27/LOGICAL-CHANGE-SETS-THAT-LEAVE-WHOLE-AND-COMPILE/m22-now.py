"""🧭️ Sorts the files of the old m22-work-<area>-stage folders against live as it is now ((a) base unchanged, (b) clean join that keeps live's new lines, (c) conflict or older, (d) on live), then builds whole m22-now-<area>-stage folders from (a) and (b). Lands nothing, reads m22's saved texts only; writes below ~/.local/share/semio and <work>.
Usage: python3 -I m22-now.py <work folder> classify|build"""
import collections,glob,hashlib,json,os,re,sqlite3,subprocess,sys,time,zlib
env={**os.environ,"GIT_OPTIONAL_LOCKS":"0","GIT_CONFIG_COUNT":"1","GIT_CONFIG_KEY_0":"core.fsmonitor","GIT_CONFIG_VALUE_0":"false"}
W,step=sys.argv[1].rstrip("/")+"/",sys.argv[2];L=os.path.expanduser("~/.local/share/semio/");R="/Users/ueli/Documents/semio/";S="/Users/Shared/semio-store/v1/";HERE=os.path.dirname(os.path.abspath(__file__))+"/"
sha=lambda b:None if b is None else hashlib.sha256(b).hexdigest();read=lambda f:open(f,"rb").read() if os.path.isfile(f) else None;blob=lambda s:read(f"{S}blobs/{s[:2]}/{s}")
when=lambda ms:time.strftime("%d %b %H:%M",time.localtime(ms/1000))
def lines(b):return collections.Counter(x for x in b.decode("utf8","replace").split("\n") if x.strip())
def put(f,b):os.makedirs(os.path.dirname(f),exist_ok=True);open(f,"wb").write(b)
areas={os.path.basename(d)[9:-6]:d for d in sorted(glob.glob(L+"m22-work-*-stage")) if not d.endswith("CHECK-stage")}
def journals(wanted):
    H=collections.defaultdict(list)
    for f in glob.glob(S+"origins/*/segments/*.jsonl"):
        if "/._" in f:continue
        o=f.split("/")[-3]
        for l in open(f,encoding="utf8",errors="replace"):
            i=l.find('"path":"')
            if i>=0 and l[i+8:l.find('"',i+8)] in wanted:
                e=json.loads(l);H[e["path"]].append((e["hlc"],o,e["operation"],e.get("sha256") or ""))
    for h in H.values():h.sort()
    return H
def classify():
    files={}
    for a,D in areas.items():
        for p,b in json.load(open(D+"/stage.json"))["bases"].items():files[p]={"area":a,"base":b,"text":D+"/tree/"+p}
    d=sqlite3.connect("file:"+L+"m22-unsent.sqlite?mode=ro",uri=True,timeout=60);old=sqlite3.connect("file:"+W+"m22-before.sqlite?mode=ro",uri=True)
    sorted_rows={r["path"]:r for r in json.load(open(L+"m22-sorted.json"))};H=journals(set(files))
    head={};names=sorted(files);out=subprocess.run(["git","-c","core.fsmonitor=false","cat-file","--batch"],cwd=R,input="".join(f"HEAD:{p}\n" for p in names).encode(),capture_output=True,env=env).stdout;at=0
    for p in names:
        e=out.index(b"\n",at);line=out[at:e];at=e+1
        if line.endswith(b" missing"):continue
        n=int(line.split(b" ")[-1]);head[p]=out[at:at+n];at+=n+1
    def text(s,p):
        for db in(d,old):
            row=db.execute("select z from texts where sha256=?",(s,)).fetchone()
            if row:return zlib.decompress(row[0])
        for c in(read(L+"unsealed-2026-12-29/texts/"+s),blob(s),head.get(p)):
            if c is not None and sha(c).startswith(s):return c
        for h in H.get(p,[]):
            if h[3].startswith(s):return blob(h[3])
    new=[p for p in names if files[p]["base"] is None]
    git_deleted=set()
    for i in range(0,len(new),100):
        o=subprocess.run(["git","--literal-pathspecs","-c","core.quotepath=off","log","--no-renames","--diff-filter=D","--name-only","-z","--format=","--",*new[i:i+100]],cwd=R,capture_output=True,env=env,check=True).stdout.decode()
        git_deleted|={x.strip("\n") for x in o.split("\0") if x.strip("\n")}
    T=W+"merge-";rows={};asked=json.load(open(W+"saved.json"))
    for p in names:
        f=files[p];mine=read(f["text"]);live=read(R+p);B=f["base"];s=sorted_rows.get(p,{});h=H.get(p,[])
        r=rows[p]={"area":f["area"],"stage":sha(mine),"base":B,"live":sha(live),"m22-saved":s.get("sha256"),"m22-time":s.get("time"),"new":B is None,"last":(int(h[-1][0][:13]),h[-1][1],h[-1][2]) if h else None}
        m22base=None
        if s.get("base"):m22base=head.get(p) if s["base"]=="head" else text(s["base"],p)
        result=mine
        def stake(joined):
            r["m22-lines-not-on-live"]=sum((lines(mine)-lines(live or b"")).values());r["live-lines-dropped"]=sum((lines(live or b"")-lines(joined)).values())
        if live==mine:r["class"]="d"
        elif B is None:
            if live is not None:r.update({"class":"c","why":"live got another file at this new path"});stake(mine)
            elif any(x[2]=="delete" for x in h) or p in git_deleted:r.update({"class":"deleted","why":("journal delete "+", ".join(f"{x[1]} {when(int(x[0][:13]))}" for x in h if x[2]=="delete")[-60:]) if any(x[2]=="delete" for x in h) else "deleted in git history"})
            else:r["class"]="a"
        elif live is None:r.update({"class":"c","why":"live removed the file"});stake(mine)
        else:
            if sha(live)!=B:
                anc=text(B,p)
                if anc is None:r.update({"class":"c","why":"text of the old base not found"});stake(mine)
                elif b"\0" in live[:8000]+mine[:8000]:r.update({"class":"c","why":"binary, both changed"});stake(mine)
                else:
                    for n,b in(("l",live),("o",anc),("t",mine)):open(T+n,"wb").write(b)
                    q=subprocess.run(["git","merge-file","-p",T+"l",T+"o",T+"t"],capture_output=True,env=env)
                    if q.returncode:r.update({"class":"c","why":f"{q.returncode} conflicts with what live gained"});stake(mine)
                    elif q.stdout==live:r.update({"class":"d","why":"live holds all of it"})
                    else:
                        result=q.stdout;gone=lines(live)-lines(result);gained=lines(live)-lines(anc)
                        lost=sum((gone&gained).values());other=sum((gone-(lines(anc)-lines(mine))).values())
                        if lost or other:r.update({"class":"c","why":f"join drops {lost} lines live gained, {other} others"});stake(result)
                        else:r["class"]="b"
            else:r["class"]="a"
            if r["class"] in"ab":
                gone=lines(live)-lines(result)
                if gone:
                    if m22base is None:r.update({"class":"c","why":"m22 base text not found, lines would go"});stake(result)
                    elif gone-lines(m22base):r.update({"class":"c","why":f"drops {sum((gone-lines(m22base)).values())} lines of live that m22's base never had"});stake(result)
        if r["class"] in"ab":
            if p.endswith(".json") and not re.search("[tj]sconfig",p):
                try:json.loads(result)
                except ValueError:r.update({"class":"c","why":"result is not valid JSON"});stake(result)
        if r["class"] in"ab":r["result"]=sha(result);put(W+"candidates/"+p,result)
        if h:r["live-time"]=int(h[-1][0][:13])
        elif live is not None:r["live-time"]=int(os.path.getmtime(R+p)*1000)
        n=asked.get(p) or {}
        if n.get("now")!=s.get("sha256") and n.get("state")!="took-live":
            stake(result);r["m22-newer"]=True;r.update({"class":"c","why":"m22 has a newer text than the stage was made of"+("" if n.get("now") else " (not answered)")});r["m22-now"]=n.get("now");r["m22-now-time"]=n.get("mtime")
            if os.path.isfile(W+"candidates/"+p):os.remove(W+"candidates/"+p)
        r["m22-took-live"]=n.get("state")=="took-live"
    now={p:(s,t) for p,s,t in d.execute("select path,sha256,mtime_ms from files")};before={p:(s,t) for p,s,t in old.execute("select path,sha256,mtime_ms from files")}
    for p,r in rows.items():
        if p in now:r["m22-now-saved"]=now[p][0]
    json.dump(rows,open(W+"classes.json","w"),ensure_ascii=False,indent=0)
    print(collections.Counter(r["class"] for r in rows.values()))
    print(collections.Counter((r["class"],r.get("why","")[:30]) for r in rows.values() if r["class"] not in"ab"))
def importers(targets):
    listed=subprocess.run(["git","-c","core.fsmonitor=false","-c","core.quotepath=off","ls-files","-z"],cwd=R,capture_output=True,env=env).stdout.decode().split("\0")
    paths=set(filter(None,listed))
    for f in glob.glob(S+"origins/*/segments/*.jsonl"):
        if "/._" in f:continue
        for l in open(f,encoding="utf8",errors="replace"):
            i=l.find('"path":"')
            if i>=0:paths.add(l[i+8:l.find('"',i+8)])
    paths=[p for p in paths if re.search(r"\.(ts|tsx|mts|mjs|js|rs)$|(^|/)Cargo\.toml$",p) and not re.search(r"(^|/)(node_modules|🗑️generated|dist|target)/|🎫️tickets/|⚡️cache",p)]
    forms=("",".ts",".tsx",".js","/index.ts","/🟦️.ts");found=collections.defaultdict(set);stars=collections.defaultdict(set);n=0
    for p in paths:
        try:t=open(R+p,encoding="utf8").read()
        except(OSError,UnicodeDecodeError):continue
        n+=1;base=os.path.dirname(p)
        for m in re.finditer(r"""(\*\s*(?:as\s+\w+\s+)?from\s*)?["']((?:\.{1,2}/)[^"'\n]+)["']""",t):
            q=os.path.normpath(os.path.join(base,m[2].split("?")[0]))
            c=[q+x for x in forms]+([q[:-3]+".ts"] if q.endswith(".js") else [])
            for x in c:
                if x in targets:found[p].add(x)
            if m[1]:
                for x in c:stars[x].add(p)
    barrels={b:x for x in targets for b in stars.get(x,())}
    for _ in range(3):
        for b,x in list(barrels.items()):
            for bb in stars.get(b,()):barrels.setdefault(bb,x)
    if barrels:
        for p in paths:
            try:t=open(R+p,encoding="utf8").read()
            except(OSError,UnicodeDecodeError):continue
            for m in re.finditer(r"""["']((?:\.{1,2}/)[^"'\n]+)["']""",t):
                q=os.path.normpath(os.path.join(os.path.dirname(p),m[1]))
                for x in [q+f for f in forms]:
                    if x in barrels:found[p].add(barrels[x])
    print(n,"live sources read;",len(found),"import a candidate")
    return {k:sorted(v) for k,v in found.items()}
def check(sets,imp,name):
    json.dump({"sets":sets,"importers":imp},open(W+name,"w"),ensure_ascii=False)
    subprocess.run(["bun",HERE+"m22-now-check.ts",W+name],cwd=R,check=True)
    return json.load(open(W+name+".out.json"))
def build():
    rows=json.load(open(W+"classes.json"));cand={p for p,r in rows.items() if r["class"] in"ab"}
    imp=importers(cand);json.dump(imp,open(W+"importers.json","w"),ensure_ascii=False)
    first=check({"all":{"tree":W+"candidates","paths":sorted(cand)}},imp,"plan-all.json")["all"]
    held=dict(first["dropped"]);S_=collections.defaultdict(list)
    for g in first["groups"]:S_[collections.Counter(rows[p]["area"] for p in g).most_common(1)[0][0]]+=g
    final=check({a:{"tree":W+"candidates","paths":sorted(P)} for a,P in S_.items()},imp,"plan-stages.json")
    for a,o in final.items():
        held.update(o["dropped"]);P=sorted(o["stay"])
        if not P:continue
        D=L+f"m22-now-{a}-stage/";assert not os.path.exists(D),D
        moved=[p for p in P if sha(read(R+p))!=rows[p]["live"]]
        for p in moved:held[p]="live moved while building"
        if moved:print(a,"LIVE MOVED",moved)
        P=[p for p in P if p not in moved]
        for p in P:put(D+"tree/"+p,read(W+"candidates/"+p))
        json.dump({"version":1,"id":f"m22-now-{a}","lane":"agent","title":f"Unsent work of g1-m22 over live of {time.strftime('%d %b %H:%M')}: {a}","after":[],"bases":{p:rows[p]["live"] for p in P},"deletes":[]},open(D+"stage.json","w"),ensure_ascii=False,indent=1)
        print(f"m22-now-{a}-stage",len(P))
    json.dump(held,open(W+"held.json","w"),ensure_ascii=False,indent=1)
    verify=check({a:{"tree":L+f"m22-now-{a}-stage/tree","paths":sorted(json.load(open(L+f"m22-now-{a}-stage/stage.json"))["bases"])} for a in final if os.path.isdir(L+f"m22-now-{a}-stage")},imp,"plan-verify.json")
    print("verify: dropped",sum(len(o["dropped"]) for o in verify.values()))
classify() if step=="classify" else build()
