"""⌨️ Launch a registered public command against the real checkout from a private terminal catalog."""
from hashlib import sha256
from pathlib import Path
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import time

ticket=Path(__file__).resolve().parent
repo=next(path for path in ticket.parents if (path/"Cargo.toml").is_file())
generated=ticket/"🗑️generated"
routes=generated/"routes"
language=sys.argv[1]
assert language in {"en","de"}
from release_subject import identify
if len(sys.argv)==4:
    binary=Path(sys.argv[2]).resolve(strict=True)
    source=sys.argv[3]
    assert binary.parent.parent==generated/"accepted"
    subject=identify(binary)
    assert subject["sourceDigest"]==source
    routes=routes/("dashboard-tracked-"+source[:12])
    routes.mkdir(exist_ok=True)
else:
    assert len(sys.argv)==2
    binary=generated/"accepted/a9590b4b1f083cef-61ad7258b0a3769a/repo"
    subject=identify(binary)
    assert subject["binaryDigest"]=="a9590b4b1f083cef4a06e17b4dd7a27ecd90121c09d5a67446535d913871fe5a"
dashboard=generated/"entry/debug/semio"
dashboard_digest="c6e696cc84d2b7f57f46ac3ca5d5e9dc97cbd8612f45faa337f36605f6a28ada"
manifest=os.getenv("SEMIO_PROOF_DASHBOARD_SUBJECTS")
if manifest:
    row=json.loads(Path(manifest).read_bytes())["semio"]
    dashboard=Path(row["path"])
    dashboard_digest=row["sha256"]
    assert re.fullmatch(r"[a-f0-9]{64}",dashboard_digest)
    family=Path(manifest).name.removesuffix("-integrated-subjects.json")
    assert family in {"dashboard-elapsed","dashboard-worker-intent"}
    assert dashboard==generated/"cs"/(family+"-"+dashboard_digest[:12])/"semio"

driver=generated/"dashboard-tracked-task-pty"
if len(sys.argv)==4 and (generated/"dashboard-tracked-task-pty-v2").is_file():
    driver=generated/"dashboard-tracked-task-pty-v2"
driver=generated/"dashboard-real-task-qualified-pty"
driver_digest=sha256(driver.read_bytes()).hexdigest()
assert sha256(dashboard.read_bytes()).hexdigest()==dashboard_digest
go="🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🪟️msvc/📦️packages/🐹️go/path_test.go"
assert (repo/go).is_file()
workload=os.getenv("SEMIO_PROOF_DASHBOARD_WORKLOAD","go" if language=="en" else "fleet")
if workload=="go":
    args=["test-file","--json","--",str(repo/go)]
    marker="waitedMs"
elif workload=="capacity":
    args=["capacity","run","--memory=7168","--jobs=1","--","repo","--lang="+language,"--version"]
    marker="[capacity]"
elif workload=="fleet":
    args=["fleet","status","--section=workers","--json"]
    marker="totalMegabytes"
elif workload=="tools":
    args=["tools","list","--json"]
    marker="Pinned Rust coverage driver."
else:
    raise ValueError("Unknown dashboard workload")
routes=Path(tempfile.mkdtemp(prefix=language+"-",dir=routes))
print("keyboard evidence "+str(routes),flush=True)
environment={**os.environ,"SEMIO_PROOF_CANCEL_QUEUED":"1","SEMIO_TEST_ARTIFACT_DIR":str(routes/"terminal"),"SEMIO_PROOF_TASK_OUTPUT":marker,"SEMIO_PROOF_TASK_WAIT_SECONDS":os.getenv("SEMIO_PROOF_TASK_WAIT_SECONDS","3600")}
output=routes/("dashboard-tracked-"+language+"-task.log")
with tempfile.TemporaryDirectory(prefix="sdc-",dir="/tmp" if os.name!="nt" else None) as raw, tempfile.TemporaryDirectory(prefix="dj-",dir=generated) as pins:
    frozen=Path(pins)
    for artifact,expected in [(binary,subject["binaryDigest"]),(binary.with_name("release-source.json"),subject["receiptDigest"]),(dashboard,dashboard_digest),(driver,driver_digest)]:
        assert not artifact.is_symlink()
        target=frozen/artifact.name
        shutil.copy2(artifact,target)
        assert sha256(target.read_bytes()).hexdigest()==expected
    binary,dashboard,driver=(frozen/f.name for f in (binary,dashboard,driver))
    assert identify(binary)==subject
    command=[str(binary),"--repo",str(repo),"--lang="+language,*args]
    root=Path(raw).resolve()
    environment.update(SEMIO_DASHBOARD_RUNTIME_DIR=str(root/".cache/dash"),SEMIO_DASHBOARD_CONFIG=str(root/".cache/dashboard-preferences.jsonl"),SEMIO_TEST_FILE_OFFLOAD="never")
    policy=next(repo.glob("🧰*/🛍*/🦑*/🔨*/📚*library/🏗*build/🔣*policy.json"))
    destination=root/policy.relative_to(repo)
    destination.parent.mkdir(parents=True,exist_ok=True)
    destination.write_bytes(policy.read_bytes())
    for name,value in {
        "package.json":{"name":"watch-fixture","private":True},
        "📋️project.json":{"name":"watch-fixture","root":".","targets":{},"metadata":{"semio":{"dashboard":{"tools":[{"id":"captured-run","verb":"run","command":command}]}}}},
    }.items():
        (root/name).write_text(json.dumps(value,ensure_ascii=False))
    def control(*operation):
        return subprocess.run([str(dashboard),*operation,"--root",str(root)],cwd=root,env=environment,capture_output=True,timeout=15)
    listing=control("commands","captured-run","--json")
    listing.check_returncode()
    assert any(row["id"]=="tool:watch-fixture/captured-run" for row in json.loads(listing.stdout)),listing.stdout
    began=time.monotonic()
    p=subprocess.Popen([str(driver),str(dashboard),str(root),language],cwd=root,env=environment)
    try:
        receipt=None
        while time.monotonic()-began<int(environment["SEMIO_PROOF_TASK_WAIT_SECONDS"])+30:
            try: p.wait(timeout=3)
            except subprocess.TimeoutExpired:pass
            result=control("tasks","--json")
            if result.returncode==0:
                rows=[row for row in json.loads(result.stdout) if row["commandId"]=="tool:watch-fixture/captured-run"]
                assert len(rows)<=1,"A keyboard launch produced multiple sessions"
                if rows and rows[0]["status"] not in {"pending","running","stopping"}:
                    receipt=rows[0]
                    break
            if p.poll() is not None:break
        assert receipt is not None,"No observed terminal task receipt"
        (routes/("dashboard-tracked-"+language+"-receipt.json")).write_text(json.dumps(receipt))
        log=control("logs",receipt["session"],"--raw")
        log.check_returncode()
        output.write_bytes(log.stdout)
        if receipt["status"]=="exited" and receipt["code"]==0:
            raise AssertionError("Task completed before keyboard cancellation; raw terminal receipt and log preserved")
        assert p.wait(timeout=25)==0, "Terminal queue/cancel assertion failed"
        text=log.stdout.decode("utf8", errors="replace")
        assert "[capacity] waiting" in text or "[capacity] warte" in text, "No actual queue marker in the task log"
        assert receipt["status"]=="exited" and receipt["code"]!=0, receipt
        evidence={"locale":language,"workload":workload,"subject":subject,"exit":receipt["code"],"session":receipt["session"],"queueMarker":True,"driver":driver_digest,"dashboard":sha256(dashboard.read_bytes()).hexdigest(),"elapsedSeconds":round(time.monotonic()-began,2)}
        assert identify(binary)==subject and sha256(driver.read_bytes()).hexdigest()==driver_digest
        (routes/"queued-cancellation-result.json").write_text(json.dumps(evidence))
        print(json.dumps(evidence),flush=True)
    finally:
        if p.poll() is None:p.terminate()
        try:p.wait(timeout=5)
        except subprocess.TimeoutExpired:p.kill();p.wait()
        rows=control("tasks","--json")
        if rows.returncode==0:
            (routes/"cleanup-before.json").write_bytes(rows.stdout)
            for task in json.loads(rows.stdout):
                if task["status"] in {"pending","running","stopping"}:
                    observed=control("logs",task["session"],"--raw")
                    if observed.returncode==0:
                        (routes/"unfinished-task.log").write_bytes(observed.stdout)
                    control("stop",task["session"])
            ended=control("tasks","--json")
            if ended.returncode==0:
                (routes/"cleanup-after.json").write_bytes(ended.stdout)
        control("daemon","stop")
