from pathlib import Path
import json,os,shutil
lane=Path(".cache/b/r/m/u/l/pf4b90")
target=Path(__file__).parent/"🗑️generated/pf/a"
index={}
for f in lane.rglob("fingerprint/lib-*"):
 if f.suffix:continue
 try:index[(f.name[4:],int.from_bytes(bytes.fromhex(f.read_text().strip()),"little"))]=f.parent/(f.name+".json")
 except:pass
roots=[]
for pat in ("lib-semio_s_artifact_draw_drawing_model.json","lib-semio_framework_pack_record_retained.json","lib-semio_framework_pack_record.json","lib-semio_framework_value_control_contract.json","lib-serde_json.json"):
 roots+=list(lane.rglob(pat))
seen=set();queue=roots[:]
while queue:
 f=queue.pop()
 if f in seen or not f.exists():continue
 seen.add(f)
 for _,name,_,mark in json.loads(f.read_text()).get("deps",[]):
  q=index.get((name,mark))
  if q:queue.append(q)
count=0
for meta in seen:
 src=meta.parent.parent
 for folder in ("fingerprint","out"):
  parent=src/folder
  if not parent.exists():continue
  dest=target/src.name/folder
  for f in parent.iterdir():
   if not f.is_file() or folder=="out" and f.suffix not in (".rlib",".rmeta",".dylib",".so",".dll"):continue
   dest.mkdir(parents=True,exist_ok=True);to=dest/f.name
   if not to.exists():os.link(f,to);count+=1
print("retained",len(seen),"crates",count,"hard-linked artifacts/fingerprints")
