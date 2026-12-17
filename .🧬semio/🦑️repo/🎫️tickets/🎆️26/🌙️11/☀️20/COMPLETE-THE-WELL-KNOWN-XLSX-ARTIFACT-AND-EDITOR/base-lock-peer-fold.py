from pathlib import Path
import os,json,urllib.parse,hashlib,tarfile,io
b=Path("/Volumes/semio-store/v1"); ticket=Path(__file__).parent
facade="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/📦️packages/🦀️rust/🦀️.rs"
needle=b"name = \"semio-s-artifact-stdio-xlsx-base\""
snap=json.loads((b/"snapshots/g1-m06/1797046781608-000000-g1-server.json").read_bytes()); cut=snap["hlc"]
def relevant(k): return k==facade or k=="Cargo.lock" or k.endswith("/Cargo.lock")
fold={urllib.parse.unquote(k):v for k,v in snap["manifest"].items() if relevant(urllib.parse.unquote(k))}; heads={}; errors=[]; orig=b/"origins"; segments=0
for origin in orig.iterdir():
 h=origin/"head.json"; seg=origin/"segments"
 if not h.is_file() or not seg.is_dir(): continue
 try: heads[origin.name]=json.loads(h.read_bytes())
 except (OSError,ValueError) as e: errors.append(str(e)); continue
 head=heads[origin.name]
 for f in sorted(seg.glob("*.jsonl")):
  try:
   index=int(f.stem)
   if index>head["segment"]: continue
   size=head["bytes"] if index==head["segment"] else f.stat().st_size
   with f.open("rb") as q:
    q.seek(max(0,size-8192)); tail=q.read(size-max(0,size-8192)).splitlines(); last=next((json.loads(x) for x in reversed(tail) if x.startswith(b"{")),None)
    if last and last.get("hlc","")<cut: continue
    q.seek(0); data=q.read(size)
   segments+=1
   for line in data.splitlines():
    if b"Cargo.lock" not in line and b"packages" not in line: continue
    event=json.loads(line); key=urllib.parse.unquote(event.get("path",""))
    if relevant(key) and event.get("hlc","")>cut and event.get("hlc","")>fold.get(key,{}).get("hlc",""): fold[key]=event
  except (OSError,ValueError,KeyError) as e: errors.append(str(f)+": "+str(e))
local={}
for root,dirs,files in os.walk("."):
 dirs[:]=[d for d in dirs if d not in (".git",".cache","node_modules","target","🗑️generated",".venv",".turbo","dist") and not (d=="🎫️tickets")]
 if "Cargo.lock" in files:
  p=Path(root)/"Cargo.lock"
  try:
   raw=p.read_bytes()
   if needle in raw: local[str(p)]=hashlib.sha256(raw).hexdigest()
  except OSError as e: errors.append(str(e))
peer={}; contents={}
for p,e in fold.items():
 if e.get("operation")!="put": continue
 digest=e["sha256"]
 try:
  raw=(b/"blobs"/digest[:2]/digest).read_bytes()
  if len(raw)!=e["bytes"] or hashlib.sha256(raw).hexdigest()!=digest: raise ValueError("invalid blob "+digest)
  if p==facade or needle in raw: peer[p]=dict(sha256=digest,bytes=len(raw),hlc=e["hlc"]); contents[digest]=raw
 except (OSError,ValueError) as ex: errors.append(str(ex))
for name,head in heads.items():
 try:
  if json.loads((orig/name/"head.json").read_bytes())!=head: errors.append("moved head "+name)
 except (OSError,ValueError) as ex: errors.append(str(ex))
local[facade]=hashlib.sha256(Path(facade).read_bytes()).hexdigest()
rows=[dict(path=p,local=local.get(p),peer=peer.get(p)) for p in sorted(set(local)|set(peer))]
out=ticket/"🗑️generated"; tarpath=out/"base-lock-peer.tar.gz"
needed={r["peer"]["sha256"] for r in rows if r["peer"] and r["local"]!=r["peer"]["sha256"]}
with tarfile.open(tarpath,"w:gz") as tf:
 for digest in sorted(needed):
  raw=contents[digest]; info=tarfile.TarInfo(digest); info.size=len(raw); tf.addfile(info,io.BytesIO(raw))
with tarfile.open(tarpath,"r:gz") as tf:
 for digest in needed:
  if hashlib.sha256(tf.extractfile(digest).read()).hexdigest()!=digest: errors.append("archive verification "+digest)
result=dict(heads=heads,segments=segments,rows=rows,archive=str(tarpath),archive_sha256=hashlib.sha256(tarpath.read_bytes()).hexdigest(),archive_bytes=tarpath.stat().st_size,unique_blobs=len(needed),errors=errors)
(out/"base-lock-peer.json").write_text(json.dumps(result,ensure_ascii=False,indent=2)); print(json.dumps(result,ensure_ascii=False))
