"""🧩️ Names every source file that a Rust file names by #[path], include!, include_str! or include_bytes! and that is not there. Either below a source folder for a worker, or on live for every .rs file that arrived in the last hours, with the machine and minute that sent it. Comments and paths put together by concat! are left out; plain `mod x;` lines are not followed. Usage, from the checkout root: python3 -I absent-sources.py --folder=<folder> | --hours=<n>; exit 1 if something is missing"""
import os as _o,sys as _s
_o.path.isdir("🧰️framework") and _o.path.isfile("Cargo.toml") or _s.exit("start this from the checkout root / bitte aus der Wurzel des Checkouts starten")
import glob,json,os,posixpath,re,sys,time
o=dict(a[2:].split("=",1) for a in sys.argv[1:]);root=o.get("folder",".");F={}
if "folder" in o:
    for d,s,f in os.walk(root):
        s[:]=[x for x in s if x not in("target","node_modules",".git")]
        for x in f:x.endswith(".rs") and F.setdefault(posixpath.join(d,x),("",""))
else:
    t0=time.time()-3600*float(o["hours"])
    for j in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
        if os.path.getmtime(j)<t0:continue
        for l in open(j,encoding="utf8",errors="replace"):
            if '.rs"' not in l:continue
            try:q=json.loads(l)
            except ValueError:continue
            t=int(q["hlc"].split("-")[0])/1000
            if t>=t0 and q["path"].endswith(".rs") and not q["path"].startswith(".🧬") and t>=F.get(q["path"],(0,""))[0]:F[q["path"]]=(t,j.split("origins/")[1].split("/")[0])
R=re.compile(r'#\[path *= *"([^"]+)"\]|include(?:_str|_bytes)?!\(\s*"([^"]+)"\s*\)');n=0;seen={}
for p,(t,m) in F.items():
    if not os.path.isfile(p):continue
    s=re.sub(r"(?m)^\s*//.*$","",open(p,encoding="utf8",errors="replace").read())
    for a in R.finditer(s):
        q=a[1] or a[2]
        if q.startswith("/") or "OUT_DIR" in q:continue
        if a[1]:
            b=s[:a.start()];deep=[x for x in re.finditer(r'(?:#\[path *= *"([^"]+)"\]\s*(?:#\[[^\]]*\]\s*)*)?(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*\{',b) if b[x.end()-1:].count("{")>b[x.end()-1:].count("}")]
            if deep:continue
        f=posixpath.normpath(posixpath.join(posixpath.dirname(p),q))
        if not os.path.exists(f):seen.setdefault(f,[]).append((t,m,p))
for f,L in sorted(seen.items()):
    t,m,p=max(L,key=lambda x:x[0] or 0);print("MISSING",f[len(root)+1:] if "folder" in o else f,"\n   named by",p[-110:],time.strftime("%T",time.localtime(t)) if t else "",m)
print(len(F),"files,",len(seen),"missing");sys.exit(1 if seen else 0)
