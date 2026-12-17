from pathlib import Path
import json,urllib.parse,hashlib,tarfile
base=Path("/Volumes/semio-store/v1")
ticket=Path(__file__).parent
paths=json.loads((ticket/"🗑️generated/xlsx-base-owners/viewer-owner-array-work-cut/paths.json").read_bytes())
snap=json.loads((base/"snapshots/g1-m06/1797046781608-000000-g1-server.json").read_bytes())
cut=snap["hlc"]
fold={urllib.parse.unquote(k):v for k,v in snap["manifest"].items() if urllib.parse.unquote(k) in paths}
origins=base/"origins"; heads={}; errors=[]; count=0
for origin in origins.iterdir():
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
    q.seek(max(0,size-8192)); tail=q.read(size-max(0,size-8192)).splitlines()
    last=next((json.loads(x) for x in reversed(tail) if x.startswith(b"{")),None)
    if last and last.get("hlc","")<cut: continue
    q.seek(0); data=q.read(size)
   count+=1
   for line in data.splitlines():
    if b"xlsx" not in line: continue
    event=json.loads(line); key=urllib.parse.unquote(event.get("path",""))
    if key in paths and event.get("hlc","")>cut and event.get("hlc","")>fold.get(key,{}).get("hlc",""): fold[key]=event
  except (OSError,ValueError,KeyError) as e: errors.append(str(f)+": "+str(e))
for name,head in heads.items():
 try:
  if json.loads((origins/name/"head.json").read_bytes())!=head: errors.append("moved head "+name)
 except (OSError,ValueError) as e: errors.append(str(e))
out=ticket/"🗑️generated/xlsx-base-owners/closure-peer"; out.mkdir(exist_ok=True)
previous={p.name for p in (ticket/"🗑️generated/workbook-edit-owner/peer").iterdir()}
with tarfile.open(ticket/"🗑️generated/base-lock-peer.tar.gz") as tf: previous.update(tf.getnames())
rows=[]
for path,entry in paths.items():
 event=fold.get(path); digest=event.get("sha256") if event and event.get("operation")=="put" else None
 local=Path(path); current=hashlib.sha256(local.read_bytes()).hexdigest() if local.is_file() else None
 rows.append({"path":path,"base":entry["base"],"local":current,"peer":event})
 if digest and digest!=entry["base"] and digest not in previous:
  try:
   raw=(base/"blobs"/digest[:2]/digest).read_bytes()
   if hashlib.sha256(raw).hexdigest()!=digest or len(raw)!=event["bytes"]: raise ValueError("blob mismatch")
   (out/digest).write_bytes(raw)
  except (OSError,ValueError) as e: errors.append(str(e))
(ticket/"🗑️generated/xlsx-base-owners/closure-peer.json").write_text(json.dumps({"heads":heads,"segments":count,"errors":errors,"rows":rows},ensure_ascii=False,indent=2)); print(json.dumps({"heads":len(heads),"segments":count,"errors":errors,"rows":rows},ensure_ascii=False))
