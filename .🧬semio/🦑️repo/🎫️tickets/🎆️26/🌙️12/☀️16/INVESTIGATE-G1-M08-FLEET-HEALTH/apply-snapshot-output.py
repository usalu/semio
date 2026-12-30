from pathlib import Path
import hashlib,json,os,re,subprocess,sys,time
root=Path.cwd();ticket=Path(__file__).parent
path=Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🎯️source/🟦️.ts");expected="af33fa71cad0cfe2bc8c03252adc90edfed569069088ef33e1bacfe4b4699cd9";recovery=root/".cache/f/preserved-held"
peer=ticket/"snapshot-planner-server-head.md";assert time.time()-peer.stat().st_mtime<180 and expected in peer.read_text() and "True" in peer.read_text()
health=json.loads((root/".cache/f/health.json").read_text());assert health.get("pid")==9711 and 0<=time.time()-health.get("wallMs",0)/1000<20
machine=json.loads((root/".cache/f/machine.json").read_text());attest=Path(machine["storeRoot"])/"v1/origins"/machine["originId"]/"attest.json";code="import pathlib,sys; print(pathlib.Path(sys.argv[1]).read_text())"
answer=subprocess.run(["repo","tools","exec","--light","python","--","-c",code,str(attest)],capture_output=True,text=True,timeout=12,check=True,env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off"});state=json.loads(answer.stdout);assert state.get("sync") is False and state.get("publishGround")=="unsealed" and 0<=time.time()-state.get("wallMs",0)/1000<120
assert not path.is_symlink() and hashlib.sha256(path.read_bytes()).hexdigest()==expected
old=recovery/expected/"payload";assert old.is_file() and not old.is_symlink() and hashlib.sha256(old.read_bytes()).hexdigest()==expected
rows=(ticket/"🗑️generated/snapshot-output-candidate.patch").read_text().splitlines();header="--- "+str(path);i=rows.index(header)+1;assert rows[i]=="+++ "+str(path);i+=1;hunks=[]
while i<len(rows) and not rows[i].startswith("--- "):
 line=rows[i];i+=1
 if not line.startswith("@@ " ):continue
 match=re.match(r"@@ -(\d+)(?:,\d+)? \+\d+(?:,\d+)? @@",line);assert match
 before=[];after=[]
 while i<len(rows) and not rows[i].startswith(("@@ ","--- ")):
  row=rows[i];i+=1
  if row.startswith(" "):before.append(row[1:]);after.append(row[1:])
  elif row.startswith("-"):before.append(row[1:])
  elif row.startswith("+"):after.append(row[1:])
  else:assert row=="" or row.startswith("\\")
 hunks.append((int(match.group(1))-1,before,after))
lines=path.read_text().split("\n")
for start,before,after in reversed(hunks):
 assert lines[start:start+len(before)]==before
 lines[start:start+len(before)]=after
candidate="\n".join(lines).encode();digest=hashlib.sha256(candidate).hexdigest();folder=recovery/digest;folder.mkdir(parents=True,exist_ok=True);target=folder/"payload"
assert not recovery.is_symlink() and not folder.is_symlink() and not target.is_symlink()
try:fd=os.open(target,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
except FileExistsError:assert hashlib.sha256(target.read_bytes()).hexdigest()==digest
else:
 with os.fdopen(fd,"wb") as stream:stream.write(candidate);stream.flush();os.fsync(stream.fileno())
assert hashlib.sha256(target.read_bytes()).hexdigest()==digest
if "--apply" in sys.argv:
 assert hashlib.sha256(path.read_bytes()).hexdigest()==expected
 with path.open("wb") as stream:stream.write(candidate);stream.flush();os.fsync(stream.fileno())
 assert hashlib.sha256(path.read_bytes()).hexdigest()==digest
print("hunks",len(hunks),"candidate",digest,"applied","--apply" in sys.argv)
