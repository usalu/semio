#!/usr/bin/env python3
"""Publishes a bridge snapshot: delivers the newest replica code snapshot (minus files whose path would exceed the 240 character limit under .cache/f/code/<digest>/files, checked by self-check) as a complete local sealed snapshot below .cache/f/code of every worktree that takes the old filtered upgrade, and pins it. Usage: bs-bridge.py [--dry]"""
import json,os,sys,shutil,hashlib,subprocess,time,tempfile
STORE="/Users/Shared/semio-store/v1"; CODE=STORE+"/bootstrap/code"; ROOT="/Users/ueli/Documents/semio"
SCRIPT="🔁️replica/📜️script.ts"; LIMIT=240
def sha(b): return hashlib.sha256(b).hexdigest()
best=None
for d in os.listdir(CODE):
    try:
        s=json.load(open(f"{CODE}/{d}/sealed.json"))
        if s["digest"]==d and any(f["path"]==s["moduleRoot"]+"/"+SCRIPT for f in s["files"]) and (best is None or s["createdMs"]>best[0]["createdMs"]): best=(s,d)
    except Exception: pass
src,sd=best[0],best[1]
tmp=tempfile.mkdtemp(prefix="bridge-")
prefix=len(".cache/f/code/")+64+len("/files/")
keep=[f for f in src["files"] if len(f["path"])+prefix<=LIMIT]
dropped=[f["path"] for f in src["files"] if len(f["path"])+prefix>LIMIT]
for f in keep:
    dest=f"{tmp}/files/{f['path']}"; os.makedirs(os.path.dirname(dest),exist_ok=True); shutil.copyfile(f"{CODE}/{sd}/files/{f['path']}",dest)
out=subprocess.run(["bun",f"{tmp}/files/{src['moduleRoot']}/{SCRIPT}","self-check","--boot-seconds","60"],cwd=ROOT,capture_output=True,text=True,timeout=300)
report=json.loads(out.stdout.splitlines()[0]); assert report["ok"],out.stdout+out.stderr
inner={**src,"digest":report["digest"],"files":keep}
inner_text=json.dumps(inner)
print("source",sd[:8],"files",len(keep),"dropped",len(dropped),"inner digest",inner["digest"][:8])
if "--dry" in sys.argv: shutil.rmtree(tmp); sys.exit(0)
inner_dir=f".cache/f/code/{inner['digest']}"
bridge_files=[]; stage=tempfile.mkdtemp(prefix=".tmp-bridge-",dir=CODE)
def put(path,data,executable=False):
    dest=f"{stage}/files/{path}"; os.makedirs(os.path.dirname(dest),exist_ok=True); open(dest,"wb").write(data)
    bridge_files.append({"path":path,"bytes":len(data),"sha256":sha(data),"executable":executable})
for f in keep: put(f"{inner_dir}/files/{f['path']}",open(f"{tmp}/files/{f['path']}","rb").read(),f["executable"])
put(f"{inner_dir}/sealed.json",inner_text.encode())
bridge_files.sort(key=lambda f:f["path"].encode("utf-8"))
assert all(len(f["path"])<=LIMIT for f in bridge_files)
digest=sha((inner_text+"bridge").encode())
bridge={"version":1,"digest":digest,"createdMs":int(time.time()*1000),"moduleRoot":src["moduleRoot"],"files":bridge_files}
open(f"{stage}/sealed.json","w").write(json.dumps(bridge))
os.rename(stage,f"{CODE}/{digest}")
pins=json.load(open(STORE+"/bootstrap/event-pins.json")); pins["pins"]["1"]=digest
open(STORE+"/bootstrap/event-pins.json.tmp","w").write(json.dumps(pins)); os.rename(STORE+"/bootstrap/event-pins.json.tmp",STORE+"/bootstrap/event-pins.json")
shutil.rmtree(tmp)
print("bridge",digest[:12],"files",len(bridge_files),"carries inner",inner["digest"][:12],"pinned")
