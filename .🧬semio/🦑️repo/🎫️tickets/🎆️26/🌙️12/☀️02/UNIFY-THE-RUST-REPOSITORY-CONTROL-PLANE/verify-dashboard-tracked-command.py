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
installed_preview=sys.argv[2:]==["--installed-preview"]
if installed_preview:
    binary=Path(shutil.which("repo")).resolve(strict=True)
    subject=identify(binary)
    assert subject["sourceDigest"]
elif len(sys.argv)==4:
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
    assert family in {"dashboard-elapsed","dashboard-worker-intent","dashboard-project-index","dashboard-publication"}
    assert dashboard==generated/"cs"/(family+"-"+dashboard_digest[:12])/"semio"

driver=generated/"dashboard-tracked-task-pty"
if len(sys.argv)==4 and (generated/"dashboard-tracked-task-pty-v2").is_file():
    driver=generated/"dashboard-tracked-task-pty-v2"
if installed_preview:
    held=json.loads((routes/"706d83b4acab-dashboard-local-subject.json").read_bytes())
    keyed=json.loads((routes/"706d-dashboard-relay-driver.json").read_bytes())
    assert held["cut"]==keyed["sourceDigest"]
    dashboard,dashboard_digest=Path(held["binary"]),held["sha256"]
    driver=Path(keyed["keys"]["driver"])
    assert sha256(driver.read_bytes()).hexdigest()==keyed["keys"]["sha256"]
driver_digest=sha256(driver.read_bytes()).hexdigest()
assert sha256(dashboard.read_bytes()).hexdigest()==dashboard_digest
go="🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🪟️msvc/📦️packages/🐹️go/path_test.go"
assert (repo/go).is_file()
workload="preview" if installed_preview else os.getenv("SEMIO_PROOF_DASHBOARD_WORKLOAD","go" if language=="en" else "fleet")
if workload=="preview":
    args=["test-file","--json","--dry-run","--",go]
    marker="go-test"
elif workload=="go":
    args=["test-file","--json","--",str(repo/go)]
    marker="waitedMs"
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
environment={key:value for key,value in os.environ.items() if not installed_preview or not key.startswith("SEMIO_")}
environment.update(SEMIO_TEST_ARTIFACT_DIR=str(routes/"terminal"),SEMIO_PROOF_TASK_OUTPUT=marker,
                   SEMIO_PROOF_TASK_WAIT_SECONDS=os.getenv("SEMIO_PROOF_TASK_WAIT_SECONDS","3600"))
output=routes/("dashboard-tracked-"+language+"-task.log")
workspace_parent=generated if installed_preview else "/tmp" if os.name!="nt" else None
with tempfile.TemporaryDirectory(prefix="sdc-",dir=workspace_parent) as raw, tempfile.TemporaryDirectory(prefix="dj-",dir=generated) as pins:
    frozen=Path(pins)
    for artifact,expected in [(binary,subject["binaryDigest"]),(binary.with_name("release-source.json"),subject["receiptDigest"]),(dashboard,dashboard_digest),(driver,driver_digest)]:
        assert not artifact.is_symlink()
        target=artifact if installed_preview else frozen/artifact.name
        if not installed_preview:shutil.copy2(artifact,target)
        assert sha256(target.read_bytes()).hexdigest()==expected
    if not installed_preview:
        binary,dashboard,driver=(frozen/f.name for f in (binary,dashboard,driver))
    assert identify(binary)==subject
    command=[str(binary),"--repo",str(repo),"--lang="+language,*args]
    root=Path(raw).resolve()
    if installed_preview:(root/".git").mkdir()
    environment.update(SEMIO_DASHBOARD_RUNTIME_DIR=str(root/".cache/dash"),SEMIO_DASHBOARD_CONFIG=str(root/".cache/dashboard-preferences.jsonl"),SEMIO_TEST_FILE_OFFLOAD="never")
    if installed_preview:
        environment.update(SEMIO_LANGUAGE=language,SEMIO_REPO_PROFILE="1",SEMIO_BUILD_TOOL="semio")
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
    if installed_preview:
        ready=control("daemon","start")
        assert ready.returncode==0,ready.stderr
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
                    if receipt["status"]!="exited" or receipt["code"]!=0 or p.poll() is not None:break
            if p.poll() is not None:break
        assert receipt is not None,"No observed terminal task receipt"
        (routes/("dashboard-tracked-"+language+"-receipt.json")).write_text(json.dumps(receipt))
        log=control("logs",receipt["session"],"--raw")
        log.check_returncode()
        output.write_bytes(log.stdout)
        assert receipt["status"]=="exited" and receipt["code"]==0,log.stdout[-1800:]
        assert p.wait(timeout=25)==0,"Terminal output assertion failed"
        text=log.stdout.decode("utf8")
        documents=[]
        decoder=json.JSONDecoder()
        for start,char in enumerate(text):
            if char!="{":continue
            try:doc,_=decoder.raw_decode(text,start)
            except ValueError:continue
            if isinstance(doc,dict):documents.append(doc)
        evidence={"locale":language,"workload":workload,"subject":subject,"exit":receipt["code"],"session":receipt["session"],"elapsedSeconds":round(time.monotonic()-began,2),"marker":marker,"driver":driver_digest,"dashboard":sha256(dashboard.read_bytes()).hexdigest()}
        if workload=="preview":
            report=next(doc for doc in documents if doc.get("version")==1 and doc.get("files"))
            assert len(report["files"])==1
            row,=report["files"]
            assert row["file"]==go and row["runner"]=="go-test" and row["selection"]["arguments"]==["test","."]
            assert "door.runtime" in text
            evidence.update(testFile=go,runner=row["runner"],retainedBuildDoor=True)
        elif workload=="go":
            report=next(doc for doc in documents if doc.get("status")=="passed" and any(row.get("mode")=="go" and row.get("file")==go for row in doc.get("files",[])))
            row=next(row for row in report["files"] if row["file"]==go)
            assert row["status"]=="passed"
            snapshot=re.search(r"Source snapshot sha256:([a-f0-9]+)",text)
            assert snapshot,"Missing test-file source snapshot"
            evidence.update(testFile=go,sourceSnapshot=snapshot[1],runningMs=row["runningMs"],waitedMs=row["waitedMs"],managedVerifyProgress="checking managed tools go" in text)
        elif workload=="tools":
            array=re.search(r"^\s*\[\s*\{",text,re.M)
            assert array is not None,"Missing tool registry array"
            rows=json.loads(text[array.start():])
            assert len({row["id"] for row in rows})==len(rows)
            assert {"go","rustup","repo"}<={row["id"] for row in rows}
            evidence["toolCount"]=len(rows)
        else:
            report=next(doc for doc in documents if doc.get("sections",{}).get("workers",{}).get("rows"))
            evidence["workerCount"]=len(report["sections"]["workers"]["rows"])
        assert identify(binary)==subject and sha256(driver.read_bytes()).hexdigest()==driver_digest
        assert evidence["dashboard"]==dashboard_digest
        (routes/"result.json").write_text(json.dumps(evidence))
        with (routes/"verified-identities.json").open("xb") as proof:
            subprocess.run([sys.executable,ticket/"verify-dashboard-evidence.py",routes/"result.json",routes/("dashboard-tracked-"+language+"-receipt.json"),binary,driver,dashboard],stdout=proof,check=True)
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
