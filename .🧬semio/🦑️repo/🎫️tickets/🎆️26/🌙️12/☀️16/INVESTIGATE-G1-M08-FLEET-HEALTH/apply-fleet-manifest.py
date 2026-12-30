from pathlib import Path
import hashlib,json,os,subprocess,sys,time

root=Path.cwd();ticket=Path(__file__).parent;info=json.loads((ticket/"🗑️generated/fleet-manifest-candidate.json").read_text());path=Path(info["path"]);sha=lambda b:hashlib.sha256(b).hexdigest();recovery=root/".cache/f/preserved-held"
report=ticket/"fleet-manifest-server-head.md";assert time.time()-report.stat().st_mtime<180 and info["remote"] in report.read_text() and info["local"] in report.read_text()
opened={}
for row in map(json.loads,(root/".cache/f/conflicts/events.jsonl").read_text().splitlines()):
 key=row.get("path")
 if row.get("event")=="conflict-detected":opened[key]=row
 elif row.get("event")=="conflict-resolved" and key in opened and opened[key].get("hlc")==row.get("hlc"):opened.pop(key)
held=opened[str(path)];assert held.get("held") is True and held.get("base")==info["base"] and held.get("local")==info["local"] and held.get("sha256")==info["remote"]
health=json.loads((root/".cache/f/health.json").read_text());assert health.get("pid")==9711 and 0<=time.time()-health.get("wallMs",0)/1000<20
machine=json.loads((root/".cache/f/machine.json").read_text());attest=Path(machine["storeRoot"])/"v1/origins"/machine["originId"]/"attest.json"
answer=subprocess.run(["repo","tools","exec","--light","python","--","-c","import pathlib,sys; print(pathlib.Path(sys.argv[1]).read_text())",str(attest)],capture_output=True,text=True,timeout=12,check=True,env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off"})
state=json.loads(answer.stdout);assert state.get("sync") is False and state.get("publishGround")=="unsealed" and 0<=time.time()-state.get("wallMs",0)/1000<120
source=Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/⌨️command/🦀️.rs");source_hash="f277ef95bc5f0a8ab59c6f73e6b1855f53b716957429e21e91c11de5ed438674";assert not source.is_symlink() and sha(source.read_bytes())==source_hash and report.read_text().count(source_hash)==2
assert not path.is_symlink() and sha(path.read_bytes())==info["local"]
for key in ("base","local","remote","candidate"):
 p=recovery/info[key]/"payload";assert p.is_file() and not p.is_symlink() and sha(p.read_bytes())==info[key]
candidate=(recovery/info["candidate"]/"payload").read_bytes()
if "--apply" in sys.argv:
 assert sha(path.read_bytes())==info["local"]
 with path.open("wb") as stream:stream.write(candidate);stream.flush();os.fsync(stream.fileno())
 assert sha(path.read_bytes())==info["candidate"]
print("candidate",info["candidate"],"applied","--apply" in sys.argv)
