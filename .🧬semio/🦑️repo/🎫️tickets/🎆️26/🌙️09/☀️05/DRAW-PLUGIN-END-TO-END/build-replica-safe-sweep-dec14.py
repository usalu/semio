"""🧹 Guard a private unlink-only displaced-leaf sweep from peer bytes."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile
import difflib,json,sys
T=Path(__file__).resolve().parent
P=T/"🗑️generated/wgpu-typed-download-batch-contract-dec13-runner-dec14-dependencies-peer.zip"
base="9fb639430714ede4a38418e9be64531ff3286f13e401ff3adce5645370b9f4bd"
path="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛬️materialise/🟦️.ts"
with ZipFile(P) as z:
 manifest=json.loads(z.read("manifest.json")); assert manifest["effective"][path]["sha256"]==base
 old=z.read("peer/"+base).decode();assert sha256(old.encode()).hexdigest()==base
 before=''' for(const name of await readdir(directory).catch(()=>[] as string[])){
  if(!name.startsWith(displacedPrefix))continue;
  const file=join(directory,name);
  await chmod(file,0o666).catch(()=>{});
  await rm(file,{force:true}).catch(()=>{});
 }'''
 after=''' for(const name of await readdir(directory).catch(()=>[] as string[])){
  if(!name.startsWith(displacedPrefix))continue;
  await unlink(join(directory,name)).catch(()=>{});
 }'''
 assert old.count(before)==1
 new=old.replace(before,after)
 patch="".join(difflib.unified_diff(old.splitlines(True),new.splitlines(True),fromfile="a/"+path,tofile="b/"+path))
 (T/"replica-safe-sweep-dec14.guarded.patch").write_text(patch)
 (T/"replica-safe-sweep-dec14.guards.json").write_text(json.dumps({path:base},ensure_ascii=False,indent=2)+"\n")
 outsha=sha256(new.encode()).hexdigest()
 print("patch",sha256(patch.encode()).hexdigest(),"output",outsha)
 if "--stage" in sys.argv:
  from zipfile import ZIP_DEFLATED
  stage=T/"🗑️generated/replica-displaced-safe-sweep-dec14.zip"
  with ZipFile(stage,"x",compression=ZIP_DEFLATED) as out:
   out.writestr("stage.json",json.dumps({"bases":{path:base},"outputs":{path:outsha}},ensure_ascii=False,indent=2)+"\n")
   out.writestr("tree/"+path,new)
  print("stage",sha256(stage.read_bytes()).hexdigest())
 if len(sys.argv)>1 and sys.argv[1]!="--stage":Path(sys.argv[1]).write_text(new)
