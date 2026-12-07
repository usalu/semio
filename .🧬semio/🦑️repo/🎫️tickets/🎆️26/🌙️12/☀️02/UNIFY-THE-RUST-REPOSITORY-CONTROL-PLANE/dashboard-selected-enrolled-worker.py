"""⌨️ Exercise the selected-worker keyboard form against the configured live fleet."""
import hashlib
import json
import os
from pathlib import Path
import pty
import re
import select
import signal
import struct
import subprocess
import sys
import tempfile
import termios
import fcntl
import time

ticket=Path(__file__).resolve().parent
workspace=next(p for p in ticket.parents if (p/"Cargo.toml").is_file())
generated=ticket/"🗑️generated"
source,digest,locale,worker=sys.argv[1:]
from release_subject import identify
candidate=next((generated/"accepted").glob(digest[:16]+"-*/repo"))
subject=identify(candidate)
assert subject["sourceDigest"]==source and subject["binaryDigest"]==digest
assert locale in {"en","de"} and re.fullmatch(r"[a-zA-Z0-9._-]{1,64}",worker)
early=os.getenv("SEMIO_PROOF_EARLY_WORKER")=="1"
family="dashboard-worker-intent" if early else "dashboard-elapsed"
linked=os.getenv("SEMIO_QUALIFICATION_DASHBOARD_RECEIPT")
if linked:
    standalone=json.loads(Path(linked).read_bytes())
    assert standalone["sourceDigest"]==source
    dashboard=Path(standalone["binary"])
else:
    standalone=json.loads((generated/"routes"/(family+"-integrated-subjects.json")).read_bytes())["semio"]
    dashboard=Path(standalone["path"])
    assert dashboard==generated/"cs"/(family+"-"+standalone["sha256"][:12])/"semio"
dash_digest=standalone["sha256"]
assert hashlib.sha256(dashboard.read_bytes()).hexdigest()==dash_digest
fixture=next(workspace.glob("🧰*/🛍*/🦑*/🔨*/📚*library/🏗*build/⏱*profile/🧪*tests/🟦*.ts")).relative_to(workspace).as_posix()
fixture_digest=hashlib.sha256((workspace/fixture).read_bytes()).hexdigest()
evidence=Path(tempfile.mkdtemp(prefix="enrolled-keyboard-",dir=generated/"routes"))
print(evidence,flush=True)
with tempfile.TemporaryDirectory(prefix="fkb-",dir=generated) as private:
    isolated=Path(private).resolve()
    env=dict(os.environ,PATH=str(candidate.parent)+os.pathsep+os.environ["PATH"],SEMIO_DASHBOARD_INSTANCE=isolated.name,SEMIO_DASHBOARD_RUNTIME_DIR=str(isolated/"d"),SEMIO_DASHBOARD_CONFIG=str(isolated/"preferences.jsonl"),SEMIO_LANGUAGE=locale)
    def control(*args):
        return subprocess.check_output([dashboard,*args,"--root",workspace],cwd=workspace,env=env,timeout=20)
    attached_at=time.monotonic()
    pid,fd=pty.fork()
    if pid==0:
        fcntl.ioctl(0,termios.TIOCSWINSZ,struct.pack("HHHH",32,190,0,0))
        os.chdir(workspace)
        os.execve(dashboard,[str(dashboard),"--language",locale],env)
    transcript=bytearray()
    def read(timeout):
        if select.select([fd],[],[],timeout)[0]:
            data=os.read(fd,65536)
            if not data:raise EOFError("dashboard exited")
            transcript.extend(data)
    def wait(marker,seconds=75):
        end=time.monotonic()+seconds
        while marker.encode() not in transcript:
            if time.monotonic()>end:raise TimeoutError(marker)
            read(.2)
    def leader(ch):
        os.write(fd,b"\x02");time.sleep(.07);os.write(fd,ch)
    task=None
    try:
        wait("Neue Aufgabe" if locale=="de" else "New task")
        first_useful_ms=round((time.monotonic()-attached_at)*1000)
        assert json.loads(control("tasks","--json"))==[]
        fleet_requested_at=time.monotonic()
        leader(b"W");wait("Flotte · Zeitraum" if locale=="de" else "Fleet · range");leader(b"i");time.sleep(.4);os.write(fd,worker.encode()+b"\r");wait(worker);time.sleep(.4)
        wait("Auf Worker testen" if locale=="de" else "Test on worker")
        fleet_detail_ms=round((time.monotonic()-fleet_requested_at)*1000)
        catalog=re.compile(rb"[0-9]{2,} (?:Befehle|commands)")
        catalog_before=bool(catalog.search(transcript))
        if early:
            assert not catalog_before,"inventory already published"
            leader(b"Y")
            pending=("Warte auf die Befehlssuche" if locale=="de" else "Waiting for command discovery").encode()
            wait("Flotten-Worker:" if locale=="de" else "Fleet worker:",120)
            assert worker.encode() in transcript[transcript.index(("Flotten-Worker:" if locale=="de" else "Fleet worker:").encode()):]
            assert json.loads(control("tasks","--json"))==[]
            (evidence/"early-form.json").write_text(json.dumps({"worker":worker,"dashboard":dash_digest,"catalogPublishedBeforePress":catalog_before,"shortcutPresses":1,"pendingObserved":pending in transcript,"tasksBeforeSubmit":0}))
        else:
            marker=("Flotten-Worker:" if locale=="de" else "Fleet worker:").encode()
            unavailable=("kein Worker-Testbefehl" if locale=="de" else "worker test command").encode()
            pending=("Warte auf die Befehlssuche" if locale=="de" else "Waiting for command discovery").encode()
            deadline=time.monotonic()+120
            while marker not in transcript:
                offset=len(transcript)
                leader(b"Y")
                until=min(time.monotonic()+12,deadline)
                while time.monotonic()<until and marker not in transcript and unavailable not in transcript[offset:] and pending not in transcript[offset:]:
                    read(.25)
                if marker in transcript:break
                if pending in transcript[offset:]:
                    wait(marker.decode(),max(1,deadline-time.monotonic()))
                    break
                if time.monotonic()>=deadline:raise TimeoutError("real registered fleet command never offered")
                if unavailable not in transcript[offset:]:raise RuntimeError("no named-worker action acknowledged")
                time.sleep(2)
        os.write(fd,b"\x1b[200~"+fixture.encode()+b"\x1b[201~");time.sleep(.25)
        submitted_at=time.monotonic()
        os.write(fd,b"\x1b[B\x1b[B\x1b[B\r")
        end=time.monotonic()+600
        while time.monotonic()<end:
            read(.4)
            rows=[r for r in json.loads(control("tasks","--json")) if r["commandId"].endswith("/fleet-test-worker")]
            assert len(rows)<=1
            if rows:
                task=rows[0]
                if task["status"] not in {"pending","running","stopping"}:break
            time.sleep(.5)
        assert task and task["status"]=="exited",task
        out=control("logs",task["session"],"--raw")
        (evidence/"task.log").write_bytes(out)
        command="repo fleet run --on="+worker+" test-file -- "+fixture
        receipt={"worker":worker,"file":fixture,"fileSha256":fixture_digest,"locale":locale,"task":task,"configuredFrontend":subject,"dashboard":dash_digest}
        runs=workspace/".cache/f/runs"
        found=[]
        for path in runs.glob("*-"+str(task["pid"])+"-*/run.json"):
            row=json.loads(path.read_bytes())
            if (row["pid"]==task["pid"] and row["command"]==command
                and task["startedMs"]-1000<=row["startedAtMs"]<=task["endedMs"]):
                found.append(row)
        messages=json.loads(next(workspace.glob("🧰*/🛍*/🦑*/🔨*/📚*library/🏗*build/🌐*remote-execution/🚀*offload/🛰*remote-operation/🧬*schema/🔣*.json")).read_bytes())["messages"][locale]
        def message(key):
            return messages[key].replace("{operation}","test-file").replace("{worker}",worker)
        accepted=message("line.accepted").encode() in out
        completed=message("line.done").split("{seconds}")[0].encode() in out
        receipt.update({"matchingRuns":found,"workerAccepted":accepted,"verifiedCompletion":completed,
                        "firstUsefulMs":first_useful_ms,"fleetDetailMs":fleet_detail_ms,
                        "submitToTerminalObservedMs":round((time.monotonic()-submitted_at)*1000)})
        (evidence/"result.json").write_text(json.dumps(receipt,ensure_ascii=False,indent=2))
        assert len(found)==1 and found[0]["exitCode"]==task["code"],receipt
        assert hashlib.sha256((workspace/fixture).read_bytes()).hexdigest()==fixture_digest
        assert task["code"]==0 and accepted and completed,receipt
        print(json.dumps(receipt,ensure_ascii=False),flush=True)
    finally:
        (evidence/"screen.bin").write_bytes(transcript)
        if task and task["status"] in {"pending","running","stopping"}:
            control("stop",task["session"])
        os.kill(pid,signal.SIGTERM)
        os.close(fd)
        os.waitpid(pid,0)
        if (isolated/"d").exists():
            control("daemon","stop")
