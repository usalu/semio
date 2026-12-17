#!/usr/bin/env python3
"""🔍️ Compare local files changed since the outage with the remote state of the store (newest snapshot + later journal events). Read-only. Usage: afr14-compare.py OUTDIR"""
import json,sys,os,glob,hashlib,subprocess,urllib.parse
STORE="/mnt/semio-store/v1";WT="/home/deck/semio";OUT=sys.argv[1];SINCE=1796680800000
snap=sorted(glob.glob(STORE+"/snapshots/*/*.json"),key=lambda p:os.path.basename(p))[-1]
d=json.load(open(snap));hlc0=d["hlc"];R={urllib.parse.unquote(k):v for k,v in d["manifest"].items()};del d
def w(h):return int(h.split("-")[0])
n=0
ev=[]
for seg in glob.glob(STORE+"/origins/*/segments/*.jsonl"):
    if os.path.getmtime(seg)*1000<w(hlc0)-60000:continue
    for line in open(seg,encoding="utf-8",errors="replace"):
        try:e=json.loads(line)
        except Exception:continue
        if "hlc" in e and "path" in e and e["hlc"]>hlc0 and e.get("operation") in("put","delete"):ev.append(e)
ev.sort(key=lambda e:(w(e["hlc"]),e["hlc"]))
for e in ev:
    c=R.get(e["path"])
    if c is None or e["hlc"]>c["hlc"]:R[e["path"]]=e;n+=1
json.dump({"snapshot":os.path.basename(snap),"snapshotHlc":hlc0,"events":n,"entries":len(R)},open(OUT+"/afr14-remote-meta.json","w"))
raw=[l.rstrip("\n").split("\t") for l in open(OUT+"/afl14-local-changes-raw.tsv")]
paths=set(r[-1] for r in raw)
for p in subprocess.run(["git","-C",WT,"ls-files","-m","-o","--exclude-standard","-z"],capture_output=True).stdout.decode().split("\0"):
    if p:paths.add(p)
def sha(p):
    h=hashlib.sha256()
    with open(p,"rb") as f:
        for b in iter(lambda:f.read(1<<20),b""):h.update(b)
    return h.hexdigest()
cat={"same":[],"local-only-new":[],"local-only-remote-old":[],"both-changed":[],"remote-deleted-local-edit":[],"local-deleted":[],"not-shared":[]}
for p in sorted(paths):
    fp=os.path.join(WT,p);r=R.get(p)
    if not os.path.isfile(fp) or os.path.islink(fp):
        if r and r["operation"]=="put" and os.path.islink(fp) is False and not os.path.exists(fp):cat["local-deleted"].append(p)
        continue
    if p.startswith(".git/") or "/.cache/" in p or p.startswith(".cache/"):continue
    s=sha(fp)
    if r is None:cat["local-only-new"].append((p,s));continue
    if r["operation"]=="delete":cat["remote-deleted-local-edit"].append((p,s,r["hlc"]));continue
    if r["sha256"]==s:cat["same"].append(p);continue
    (cat["local-only-remote-old"] if w(r["hlc"])<SINCE else cat["both-changed"]).append((p,s,r["sha256"],r["hlc"]))
json.dump(cat,open(OUT+"/afr14-compare.json","w"),ensure_ascii=False,indent=0)
print({k:len(v) for k,v in cat.items()},n)
