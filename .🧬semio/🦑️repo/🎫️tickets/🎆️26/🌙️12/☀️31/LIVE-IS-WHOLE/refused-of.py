"""⚖️ Lists the edits of a machine that were refused because another machine had changed the same file, with everything a merge needs: the refused text, live's text and the last common one (base, from this hub's journal of refusals or the machine's own journal). Leaves out what live already has and what the machine itself replaced later. With --merge=<folder> it writes the three-way merge of each file there (git merge-file, never into the checkout) and says clean or the number of conflicts. Reads only otherwise. Usage, from the checkout root: python3 -I refused-of.py <machine> <hours back> [--merge=<folder>] [--only=<word>]"""
import glob,hashlib,json,os,subprocess,sys,time
O,H=sys.argv[1],float(sys.argv[2]);M=next((a[8:] for a in sys.argv if a.startswith("--merge=")),None);W=next((a[7:] for a in sys.argv if a.startswith("--only=")),"")
S="/Users/Shared/semio-store/v1";blob=lambda s:f"{S}/blobs/{s[:2]}/{s}" if s else "";has=lambda s:bool(s) and os.path.isfile(blob(s));sha=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else None
D=json.load(open(f"{S}/origins/{O}/conflicts.json"));R=D if isinstance(D,list) else next(v for v in D.values() if isinstance(v,list));cut=(time.time()-H*3600)*1000
R=[r for r in R if r["atMs"]>cut and W in r["path"] and r["loserSha256"]];last={r["path"]:r for r in sorted(R,key=lambda r:r["atMs"])};base={}
if os.path.isfile(".cache/f/held-stale.jsonl"):
    for l in open(".cache/f/held-stale.jsonl",encoding="utf8",errors="replace"):
        if O in l:
            try:j=json.loads(l)
            except ValueError:continue
            if j.get("base"):base[j["path"],j.get("sha256")]=j["base"]
need={(r["path"],r["loserSha256"]) for r in last.values()};versions={}
for f in glob.glob(f"{S}/origins/*/segments/*.jsonl"):
    for l in open(f,encoding="utf8",errors="replace"):
        if '"path":"' not in l:continue
        p=l.split('"path":"',1)[1].split('"',1)[0]
        if p in last:
            try:j=json.loads(l)
            except ValueError:continue
            versions.setdefault(p,[]).append((j["hlc"],f.split("/")[-3],j.get("sha256"),j.get("base")))
            if (p,j.get("sha256")) in need and j.get("base"):base.setdefault((p,j["sha256"]),j["base"])
for p,r in last.items():
    l,s=sha(p),r["loserSha256"]
    if l==s:continue
    v=sorted(versions.get(p,[]))
    if r["winnerOrigin"]==O:continue
    b=base.get((p,s));how="known"
    if not has(b):
        w=next((x for x in v if x[2]==r["winnerSha256"]),None);b=w and w[3];how="winner's own base"
    out="no base"
    if M and has(s) and l:
        n=hashlib.sha256(p.encode()).hexdigest()[:6];d=f"{M}/{n}";os.makedirs(d,exist_ok=True)
        for k,x in(("theirs",blob(s)),("base",blob(b) if has(b) else None),("live",p)):
            if x:open(f"{d}/{k}","wb").write(open(x,"rb").read())
        open(f"{d}/path","w").write(p)
        if has(b):
            g=subprocess.run(["git","merge-file","-p","--diff3","-L","live","-L","base","-L",O,f"{d}/live",f"{d}/base",f"{d}/theirs"],capture_output=True);open(f"{d}/merged","wb").write(g.stdout);out=f"{n} "+("clean" if g.returncode==0 else f"{g.returncode} conflicts")+("; equals live, nothing to do" if g.stdout==open(p,"rb").read() else "")
        else:out=f"{n} no base stored"
    print(out,"|",time.strftime("%d %H:%M",time.localtime(r["atMs"]/1000)),"winner",r["winnerOrigin"],"| base",(b or "none")[:8],how,"| live","=winner" if l==r["winnerSha256"] else "newer","|",p[-105:])
