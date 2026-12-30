from pathlib import Path
import hashlib,json,os,re,subprocess,sys,time

root=Path.cwd();ticket=Path(__file__).parent
info=json.loads((ticket/"🗑️generated/build-mode-extraction.json").read_text())
new=Path(info["new"]);base=new.parents[2];inv=base/"🧭️invocation/🟦️.ts";snap=base/"📸️snapshot/🎯️source/🟦️.ts"
sha=lambda b:hashlib.sha256(b).hexdigest()
for report,marker in (("extraction-server-head.md",info["invocation"]),("extraction-new-server-head.md",": missing")):
 p=ticket/report;assert time.time()-p.stat().st_mtime<180 and marker in p.read_text()
health=json.loads((root/".cache/f/health.json").read_text());assert health.get("pid")==9711 and 0<=time.time()-health.get("wallMs",0)/1000<20
machine=json.loads((root/".cache/f/machine.json").read_text());attest=Path(machine["storeRoot"])/"v1/origins"/machine["originId"]/"attest.json"
answer=subprocess.run(["repo","tools","exec","--light","python","--","-c","import pathlib,sys; print(pathlib.Path(sys.argv[1]).read_text())",str(attest)],capture_output=True,text=True,timeout=12,check=True,env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off"})
state=json.loads(answer.stdout);assert state.get("sync") is False and state.get("publishGround")=="unsealed" and 0<=time.time()-state.get("wallMs",0)/1000<120
assert not new.exists() and not new.is_symlink()
expected={str(inv):info["invocation"],str(snap):info["snapshot"]};old={str(p):p.read_bytes() for p in (inv,snap)}
assert all(not Path(p).is_symlink() and sha(data)==expected[p] for p,data in old.items())
rows=(ticket/"🗑️generated/build-mode-extraction.patch").read_text().splitlines();i=0;changes={}
while i<len(rows):
 if not rows[i].startswith("--- "):i+=1;continue
 path=rows[i][4:];i+=1;assert rows[i]=="+++ "+path;i+=1;hunks=[]
 while i<len(rows) and not rows[i].startswith("--- "):
  line=rows[i];i+=1
  if not line.startswith("@@ "):continue
  match=re.match(r"@@ -(\d+)(?:,\d+)? \+\d+(?:,\d+)? @@",line);assert match
  before=[];after=[]
  while i<len(rows) and not rows[i].startswith(("@@ ","--- ")):
   row=rows[i];i+=1
   if row.startswith(" "):before.append(row[1:]);after.append(row[1:])
   elif row.startswith("-"):before.append(row[1:])
   elif row.startswith("+"):after.append(row[1:])
   else:assert row=="" or row.startswith("\\")
  hunks.append((int(match.group(1))-1,before,after))
 lines=old[path].decode().split("\n")
 for start,before,after in reversed(hunks):
  assert lines[start:start+len(before)]==before
  lines[start:start+len(before)]=after
 changes[path]="\n".join(lines).encode()
assert set(changes)==set(old)
recovery=root/".cache/f/preserved-held";assert not recovery.is_symlink()
def save(data):
 digest=sha(data);folder=recovery/digest;folder.mkdir(parents=True,exist_ok=True);target=folder/"payload";assert not folder.is_symlink() and not target.is_symlink()
 try:fd=os.open(target,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
 except FileExistsError:assert sha(target.read_bytes())==digest
 else:
  with os.fdopen(fd,"wb") as stream:stream.write(data);stream.flush();os.fsync(stream.fileno())
 return digest
newdata=(recovery/info["payload"]/"payload").read_bytes();assert sha(newdata)==info["payload"]
saved={p:save(data) for p,data in {**old,**{p+" candidate":v for p,v in changes.items()}}.items()}
if "--apply" in sys.argv:
 assert all(sha(Path(p).read_bytes())==expected[p] for p in old) and not new.exists()
 new.parent.mkdir(parents=True,exist_ok=True);fd=os.open(new,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o644)
 with os.fdopen(fd,"wb") as stream:stream.write(newdata);stream.flush();os.fsync(stream.fileno())
 for path in (str(snap),str(inv)):
  assert sha(Path(path).read_bytes())==expected[path]
  with Path(path).open("wb") as stream:stream.write(changes[path]);stream.flush();os.fsync(stream.fileno())
  assert sha(Path(path).read_bytes())==sha(changes[path])
print(json.dumps({"saved":saved,"new":info["payload"],"applied":"--apply" in sys.argv},ensure_ascii=False))
