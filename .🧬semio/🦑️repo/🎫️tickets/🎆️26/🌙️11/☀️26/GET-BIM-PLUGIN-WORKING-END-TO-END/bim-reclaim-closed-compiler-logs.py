from pathlib import Path
import hashlib,shutil,subprocess
root=Path("/Users/ueli/.l/3f08/x/p-16c1dec9/m")
dst=Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/🗑️generated/compiler-older-run-logs-2003")
dst.mkdir(exist_ok=True)
before=shutil.disk_usage(root).free
assert before<4.25*2**30
known={
 "w73eajB": [("cargo-prototype-00-lean.jsonl",2073416),("cargo-prototype-00-lean.log",2073417),("unit-graph-prototype-00-lean.json",2066853)],
 "wTkuBmS": [("cargo-prototype-00-lean.jsonl",1913192),("cargo-prototype-00-lean.log",1913193),("unit-graph-prototype-00-lean.json",1906629)],
 "wtWkWxr": [("cargo-prototype-00-lean.jsonl",1484127),("cargo-prototype-00-lean.log",1484128),("unit-graph-prototype-00-lean.json",1477564)]
}
def digest(p):
 with p.open("rb") as f: return hashlib.file_digest(f,"sha256").hexdigest()
prepared=[]
for run,spec in known.items():
 src=root/"components/runs"/run/"l"
 assert src.resolve()==src
 d=dst/run
 d.mkdir(exist_ok=True)
 for name,inode in spec:
  source=src/name
  facts=source.lstat()
  assert source.is_file() and not source.is_symlink() and facts.st_ino==inode and facts.st_nlink==1
  if (d/name).exists():
   assert digest(d/name)==digest(source) and (d/name).stat().st_dev!=facts.st_dev
  else:
   out=Path(shutil.copy2(source,d/name))
   assert digest(out)==digest(source) and out.stat().st_dev!=facts.st_dev
  prepared.append((source,facts))
parents={source.parent for source,_ in prepared}
for parent in parents:
 status=subprocess.run(["/usr/sbin/lsof","+D",str(parent)],capture_output=True,timeout=10)
 assert status.returncode==1 and not status.stdout and not status.stderr, status.stdout
for source,facts in prepared:
 now=source.lstat()
 assert (now.st_ino,now.st_size,now.st_mtime_ns,now.st_nlink)==(facts.st_ino,facts.st_size,facts.st_mtime_ns,1)
for source,_ in prepared: source.unlink()
after=shutil.disk_usage(root).free
print("Verified and relocated",len(prepared),"closed log or unit-graph files to ticket-generated storage.")
print("image before",before,"after",after,"reclaimed",after-before,"required",4.25*2**30)
