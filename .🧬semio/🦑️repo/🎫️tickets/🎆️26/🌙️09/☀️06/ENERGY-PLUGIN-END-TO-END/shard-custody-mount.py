from pathlib import Path
import hashlib,json,os,re
root=Path.cwd();ticket=Path(__file__).parent;stage=ticket/"🗑️generated/shard-custody-extraction"
manifest=json.loads((stage/"manifest.json").read_text())["files"]
lines=(stage/"changes.patch").read_text().splitlines(keepends=True)
sections=[]
for line in lines:
 if line.startswith("--- a/") or line.startswith("--- /dev/null"):sections.append([])
 if not sections:raise ValueError("patch header absent")
 sections[-1].append(line)
if len(sections)!=len(manifest):raise ValueError("patch file count differs")
def digest(value):return hashlib.sha256(value).hexdigest()
def current(path):return path.read_bytes() if path.exists() else None
changes=[]
for entry,patch in zip(manifest,sections):
 path=root/entry["path"]
 if path.is_absolute() is False or ".." in Path(entry["path"]).parts or path.name=="AGENTS.md":raise ValueError("invalid path")
 if len(str(path).encode("utf-16-le"))//2>256:raise ValueError("path too long: "+str(path))
 if patch[1].rstrip("\n")!="+++ b/"+entry["path"]:raise ValueError("patch path differs")
 before=current(path)
 if (digest(before) if before is not None else None)!=entry["preimage"]:raise ValueError("stale preimage: "+entry["path"])
 source=(before or b"").decode().splitlines(keepends=True);pos=0;i=2;out=[]
 while i<len(patch):
  match=re.match(r"@@ -(\d+)(?:,\d+)? \+(\d+)(?:,\d+)? @@",patch[i]);i+=1
  if match is None:raise ValueError("malformed hunk")
  target=int(match.group(1))-(0 if before is None else 1);out.extend(source[pos:target]);pos=target
  while i<len(patch) and not patch[i].startswith("@@ "):
   row=patch[i];i+=1;kind,value=row[0],row[1:]
   if kind in (" ","-"):
    if pos>=len(source) or source[pos]!=value:raise ValueError("hunk preimage differs")
    pos+=1
    if kind==" ":out.append(value)
   elif kind=="+":out.append(value)
   else:raise ValueError("unsupported patch row")
 out.extend(source[pos:]);after="".join(out).encode()
 if digest(after)!=entry["postimage"]:raise ValueError("postimage differs")
 changes.append((path,before,after,entry))
for path,before,after,entry in changes:
 if current(path)!=before:raise ValueError("preimage changed during admission: "+entry["path"])
 if path.name=="range-source-tests.rs":
  for item in re.findall(r"include_str!\(\"([^\"]+)\"\)",after.decode()):
   if not (path.parent/item).is_file():raise ValueError("fixture absent: "+item)
if os.environ.get("SEMIO_SHARD_MOUNT_CHECK")=="1":
 print("guarded batch preflight passed",len(changes))
 raise SystemExit(0)
def rank(item):
 path,before,after,entry=item
 if before is None:return 0
 if entry["path"]=="Cargo.lock":return 4
 if entry["path"]=="Cargo.toml":return 3
 if path.name=="Cargo.toml":return 2
 return 1
applied=[]
try:
 for path,before,after,entry in sorted(changes,key=rank):
  if current(path)!=before:raise RuntimeError("preimage changed during batch: "+entry["path"])
  path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(after);applied.append((path,before,after))
 for path,before,after,entry in changes:
  if current(path)!=after:raise RuntimeError("postimage changed during batch: "+entry["path"])
except BaseException:
 for path,before,after in reversed(applied):
  if current(path)!=after:continue
  if before is None:path.unlink()
  else:path.write_bytes(before)
 raise
print("guarded batch mounted",len(changes))
