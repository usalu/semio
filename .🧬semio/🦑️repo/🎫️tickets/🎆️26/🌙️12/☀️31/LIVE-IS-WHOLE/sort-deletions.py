"""🧹️ Gathers, for the files that are gone on live but alive in the journals (change-sets' list; tickets and d/ left out), what is needed to sort them: last text's sum, whether git's main has the path, whether the same text lies elsewhere on live, whether a text on live beside it still names it, journal deletes. Writes 🗑️generated/deletions.json and a table. Reads only. Usage, from the checkout root: python3 -I sort-deletions.py"""
import collections,glob,hashlib,json,os,subprocess
D=os.path.dirname(os.path.abspath(__file__));T=glob.glob(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️*/LOGICAL-CHANGE-SETS-*/gone-on-live-but-alive*.tsv")[0];B="/Users/Shared/semio-store/v1/blobs/"
X=[r[2] for r in (l.rstrip("\n").split("\t") for l in open(T,encoding="utf8") if l.startswith("20")) if not r[2].startswith("d/") and "🎫️tickets" not in r[2]];S=set(X);J=collections.defaultdict(list)
for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    for l in open(f,encoding="utf8",errors="replace"):
        try:r=json.loads(l)
        except ValueError:continue
        if r.get("path") in S:J[r["path"]].append((r["hlc"],f.split("/")[-3],r["operation"],r.get("sha256") or ""))
g=lambda *a:subprocess.run(["git","-c","core.quotepath=off",*a],capture_output=True,text=True).stdout
head=set(g("ls-tree","-r","--name-only","HEAD","--",*X).split("\n"));live=[p for p in g("ls-files","-co","--exclude-standard","--","✏️s/🔌️plugins/📕️norm","✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf","✏️s/🔌️plugins/🧩️puzzle","🌎️hub/🧩️compositions/📕️norm","🧰️framework/🔨️modules","🧰️framework/🛍️products/💻️os/🔨️modules","🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library").split("\n") if p and os.path.isfile(p)]
sizes=collections.defaultdict(list)
for p in live:sizes[os.path.getsize(p)].append(p)
def log(p):
    o=g("log","-1","--diff-filter=D","--format=%h %ad %an","--date=format:%d %b %H:%M","--",p).strip();return o
out={}
for p in X:
    j=sorted(J[p]);h=j[-1][3] if j else "";b=B+h[:2]+"/"+h;same=[]
    if h and os.path.isfile(b):same=[q for q in sizes.get(os.path.getsize(b),[]) if hashlib.sha256(open(q,"rb").read()).hexdigest()==h]
    d=p;names=[]
    for _ in range(3):
        d=os.path.dirname(d);rel=os.path.relpath(p,d)
        for q in (glob.glob(glob.escape(d)+"/*.rs")+glob.glob(glob.escape(d)+"/*.ts")+glob.glob(glob.escape(d)+"/*.json")+glob.glob(glob.escape(d)+"/*.toml")):
            if rel in open(q,encoding="utf8",errors="replace").read():names.append(q)
    out[p]={"sum":h[:8],"text":bool(h and os.path.isfile(b)),"head":p in head,"gone_in_git":log(p),"same":same[:3],"named":names[:3],"folder":os.path.isdir(os.path.dirname(p)),"journal":[(x[0].split("-")[0],x[1],x[2],x[3][:8]) for x in j[-3:]]}
json.dump(out,open(D+"/🗑️generated/deletions.json","w",encoding="utf8"),ensure_ascii=False,indent=0)
print(len(X),"in HEAD",sum(v["head"] for v in out.values()),"| deleted in git",sum(bool(v["gone_in_git"]) for v in out.values()),"| same text elsewhere",sum(bool(v["same"]) for v in out.values()),"| still named",sum(bool(v["named"]) for v in out.values()),"| text in the store",sum(v["text"] for v in out.values()))
