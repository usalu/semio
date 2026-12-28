"""Says which files of stages that are live by now no replica journal names with live's content yet: those have not left this machine, and workers that already have their importers cannot build. Arguments: stage names; `--new` counts only files that did not exist before. Exit 0 when everything has left, else 1."""
import glob,hashlib,json,os,sys,time
S=os.path.expanduser("~/.local/share/semio/");root="/Users/ueli/Documents/semio/";names=[a for a in sys.argv[1:] if a!="--new"];W={}
for s in names: m=json.load(open(S+s+"/stage.json"));W.update({p:b for p,b in m["bases"].items() if p not in m.get("deletes",[])})
if "--new" in sys.argv: W={p:b for p,b in W.items() if b is None}
sent={}
for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    if "/._" in f: continue
    for l in open(f,encoding="utf-8",errors="replace"):
        i=l.find('"path":"')
        if i>=0 and l[i+8:l.find('"',i+8)] in W: r=json.loads(l);sent.setdefault(r["path"],set()).add(r.get("sha256"))
absent=[p for p in W if not os.path.exists(root+p)];waiting=[p for p in W if os.path.exists(root+p) and hashlib.sha256(open(root+p,"rb").read()).hexdigest() not in sent.get(p,())]
print(time.strftime("%T"),len(W),"files, not on live",len(absent),"on live and not sent",len(waiting))
for p in waiting: print("  ",p)
sys.exit(1 if waiting or absent else 0)
