"""🔗️ Which unsent files of a Mac live already names: looks in live's own files near each of them (same subtree, three folders up; `.toml`, `.rs`, `.ts`, `.tsx`, `.mjs`, `.json`) for a quoted relative path that leads exactly to the unsent file, which live does not have. Such a file is missing on live; without it something there may not load. Reads the hub's tree only there, no Mac is asked. Usage: named-by-live.py <Mac record .tsv> [<out .tsv>]"""
import collections,os,re,subprocess,sys
L="/Users/ueli/Documents/semio/";rows=[l.rstrip("\n").split("\t") for l in open(sys.argv[1],encoding="utf8")];N={r[0]:r for r in rows if len(r)>=4 and (len(r)==4 or r[4].startswith("secured")) and "/🎫️tickets/" not in r[0] and not os.path.exists(L+r[0])}
top=lambda p:"/".join(p.split("/")[:-1][:max(3,len(p.split("/"))-4)]);T=sorted({top(p) for p in N}-{""});T=[t for i,t in enumerate(T) if not any(t.startswith(u+"/") for u in T[:i])];hit=collections.defaultdict(list);seen=0
g=subprocess.run(["git","--no-optional-locks","--literal-pathspecs","-c","core.quotepath=off","-C",L,"ls-files","-z","--",*T],capture_output=True) if T else None
if g is not None and (g.returncode or not g.stdout):sys.exit("git did not list the files: "+g.stderr.decode(errors="replace")[:300])
I=g.stdout.decode(errors="surrogateescape").split("\0") if g else []
for f in I:
    if not f.endswith((".toml",".rs",".ts",".tsx",".mjs",".json")) or f.endswith(("package-lock.json",)):continue
    try:
        if os.path.getsize(L+f)>2<<20:continue
        t=open(L+f,encoding="utf8",errors="replace").read()
    except OSError:continue
    seen+=1;d=os.path.dirname(f)
    for m in re.finditer(r"""["'`]([^"'`\n]{1,300})["'`]""",t):
        q=m.group(1)
        if "/" not in q and "." not in q:continue
        for b in(d,os.path.dirname(d)) if f.endswith(".rs") else (d,):
            p=os.path.normpath(os.path.join(b,q))
            if p in N and f not in hit[p]:hit[p].append(f)
print(len(N),"unsent files that live does not have;",seen,"files of live looked through;",len(hit),"are named by live")
out=open(sys.argv[2],"w",encoding="utf8") if len(sys.argv)>2 else None
for p in sorted(hit):
    print("  ",p[-100:],"<-",len(hit[p]),"x, by",hit[p][0][-70:])
    if out:out.write("\t".join([*N[p][:4],hit[p][0]])+"\n")
