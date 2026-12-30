from pathlib import Path
import hashlib,json,os,subprocess,time

root=Path.cwd();ticket=Path(__file__).parent
path=Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/📤️promotion/🧪️tests/due.test.ts")
old="54cf5f808a0a3f2886a50219254818b03e892da05890da30fb63526070c2d190";sha=lambda b:hashlib.sha256(b).hexdigest()
report=ticket/"promotion-due-server-head.md";assert time.time()-report.stat().st_mtime<180 and report.read_text().count(old)==2
health=json.loads((root/".cache/f/health.json").read_text());assert health.get("pid")==9711 and 0<=time.time()-health.get("wallMs",0)/1000<20
machine=json.loads((root/".cache/f/machine.json").read_text());attest=Path(machine["storeRoot"])/"v1/origins"/machine["originId"]/"attest.json"
answer=subprocess.run(["repo","tools","exec","--light","python","--","-c","import pathlib,sys; print(pathlib.Path(sys.argv[1]).read_text())",str(attest)],capture_output=True,text=True,timeout=12,check=True,env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off"})
state=json.loads(answer.stdout);assert state.get("sync") is False and state.get("publishGround")=="unsealed" and 0<=time.time()-state.get("wallMs",0)/1000<120
assert not path.is_symlink();data=path.read_bytes();assert sha(data)==old
before=b"the due hook runs under the lock before the first capture of a promotion and never for a fresh tree";after=b"the due hook runs before the first capture of a promotion and never for a fresh tree";assert data.count(before)==1
candidate=data.replace(before,after,1);recovery=root/".cache/f/preserved-held";assert not recovery.is_symlink()
for value in (data,candidate):
 digest=sha(value);folder=recovery/digest;folder.mkdir(parents=True,exist_ok=True);target=folder/"payload";assert not folder.is_symlink() and not target.is_symlink()
 try:fd=os.open(target,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
 except FileExistsError:assert sha(target.read_bytes())==digest
 else:
  with os.fdopen(fd,"wb") as stream:stream.write(value);stream.flush();os.fsync(stream.fileno())
assert sha(path.read_bytes())==old
with path.open("wb") as stream:stream.write(candidate);stream.flush();os.fsync(stream.fileno())
assert sha(path.read_bytes())==sha(candidate)
print("saved",old,"updated",sha(candidate))
