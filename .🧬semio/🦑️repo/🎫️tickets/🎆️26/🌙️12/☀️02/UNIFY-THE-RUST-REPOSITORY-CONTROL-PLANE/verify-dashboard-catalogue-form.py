"""⌨️ Exercise typed form retention during warm discovery on a private PTY."""
import hashlib,json,os,subprocess,tempfile,time
from pathlib import Path
ticket=Path(__file__).resolve().parent
repo=next(p for p in ticket.parents if (p/"Cargo.toml").is_file())
generated=ticket/"🗑️generated"
binary=generated/"cs/dashboard-publication-032efd905cb3/semio"
driver=generated/"dashboard-catalogue-form-pty"
fixture=repo/"🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧪️tests/🧫️fixtures/🧭️journeys/🔣️.json"
tool=json.loads(fixture.read_text())["localizedForm"]["tool"]
tool["command"]=["/usr/bin/true"]
art=generated/"routes/catalogue-form-live-v2";art.mkdir(parents=True,exist_ok=True)
with tempfile.TemporaryDirectory(prefix="cat-form-",dir=generated) as raw:
 root=Path(raw).resolve();(root/".git").mkdir();(root/"r").mkdir()
 (root/"📋️project.json").write_text(json.dumps({"name":"journey-fixture","root":".","targets":{},"metadata":{"semio":{"dashboard":{"tools":[tool]}}}},ensure_ascii=False))
 (root/"package.json").write_text("{\"name\":\"journey-fixture\",\"private\":true}")
 env={**os.environ,"SEMIO_DASHBOARD_RUNTIME_DIR":"r","SEMIO_DASHBOARD_INSTANCE":"","SEMIO_DASHBOARD_CONFIG":str(root/"prefs.jsonl"),"SEMIO_TEST_ARTIFACT_DIR":str(art),"SEMIO_LANGUAGE":"en"}
 seed=subprocess.run([str(binary),"commands","configured","--root",str(root),"--json"],cwd=root,env=env,capture_output=True,timeout=30,check=True)
 assert any(row["id"]=="tool:journey-fixture/configured" for row in json.loads(seed.stdout))
 for i in range(120):
  branch=root/f"bulk{i:03}";branch.mkdir()
  for j in range(500): (branch/f"d{j:03}").mkdir()
 started=time.monotonic()
 try:
  result=subprocess.run([str(driver),str(binary),str(root)],cwd=root,env=env,capture_output=True,text=True,timeout=80)
  report={"binarySha256":hashlib.sha256(binary.read_bytes()).hexdigest(),"driverSha256":hashlib.sha256(driver.read_bytes()).hexdigest(),"elapsedSeconds":round(time.monotonic()-started,3),"status":result.returncode,"stdout":result.stdout,"stderr":result.stderr}
  (art/"result.json").write_text(json.dumps(report,indent=2)+"\n")
  print(json.dumps(report),flush=True)
  assert result.returncode==0
 finally:
  subprocess.run([str(binary),"daemon","stop","--root",str(root)],cwd=root,env=env,capture_output=True,timeout=15)
