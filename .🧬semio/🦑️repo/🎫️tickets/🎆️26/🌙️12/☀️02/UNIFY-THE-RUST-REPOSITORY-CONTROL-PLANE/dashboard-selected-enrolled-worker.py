"""⌨️ Exercise the selected-worker keyboard form against the configured live fleet."""
import hashlib
import json
import os
from pathlib import Path
import pty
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
assert locale in {"en","de"} and worker=="g1-m02"
early=os.getenv("SEMIO_PROOF_EARLY_WORKER")=="1"
family="dashboard-worker-intent" if early else "dashboard-elapsed"
standalone=json.loads((generated/"routes"/(family+"-integrated-subjects.json")).read_bytes())["semio"]
dashboard=Path(standalone["path"])
dash_digest=standalone["sha256"]
assert dashboard==generated/"cs"/(family+"-"+dash_digest[:12])/"semio"
assert hashlib.sha256(dashboard.read_bytes()).hexdigest()==dash_digest
fixture=next(workspace.glob("🧰*/🛍*/🦑*/🔨*/📚*library/🏗*build/⏱*profile/🧪*tests/🟦*.ts")).relative_to(workspace).as_posix()
evidence=Path(tempfile.mkdtemp(prefix="enrolled-keyboard-",dir=generated/"routes"))
print(evidence,flush=True)
with tempfile.TemporaryDirectory(prefix="fkb-") as private:
    isolated=Path(private).resolve()
    env=dict(os.environ,PATH=str(candidate.parent)+os.pathsep+os.environ["PATH"],SEMIO_DASHBOARD_INSTANCE=isolated.name,SEMIO_DASHBOARD_RUNTIME_DIR=str(isolated/"d"),SEMIO_DASHBOARD_CONFIG=str(isolated/"preferences.jsonl"),SEMIO_LANGUAGE=locale)
    def control(*args):
        return subprocess.check_output([dashboard,*args,"--root",workspace],cwd=workspace,env=env,timeout=20)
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
        assert json.loads(control("tasks","--json"))==[]
        leader(b"W");wait("Flotte · Zeitraum" if locale=="de" else "Fleet · range");leader(b"i");time.sleep(.4);os.write(fd,worker.encode()+b"\r");wait(worker);time.sleep(.4)
        wait("Auf Worker testen" if locale=="de" else "Test on worker")
        import re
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
            deadline=time.monotonic()+120
            while not catalog.search(re.sub(rb"\x1b\[[0-?]*[ -/]*[@-~]",b"",transcript)):
                if time.monotonic()>deadline:raise TimeoutError("published command inventory")
                read(.25)
            marker=("Flotten-Worker:" if locale=="de" else "Fleet worker:").encode()
            unavailable=("kein Worker-Testbefehl" if locale=="de" else "worker test command").encode()
            deadline=time.monotonic()+120
            while marker not in transcript:
                offset=len(transcript)
                leader(b"Y")
                until=min(time.monotonic()+12,deadline)
                while time.monotonic()<until and marker not in transcript and unavailable not in transcript[offset:]:
                    read(.25)
                if marker in transcript:break
                if time.monotonic()>=deadline:raise TimeoutError("real registered fleet command never offered")
                if unavailable not in transcript[offset:]:raise RuntimeError("no named-worker action acknowledged")
                time.sleep(2)
        os.write(fd,b"\x1b[200~"+fixture.encode()+b"\x1b[201~");time.sleep(.25);os.write(fd,b"\x1b[B\x1b[B\x1b[B\r")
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
        runs=workspace/".cache/f/runs"
        found=[]
        for path in runs.glob("*-"+str(task["pid"])+"-*/run.json"):
            row=json.loads(path.read_bytes())
            if row["pid"]==task["pid"]:found.append(row)
        assert len(found)==1 and found[0]["exitCode"]==task["code"],found
        assert found[0]["command"]=="repo fleet run --on="+worker+" test-file -- "+fixture,found
        receipt={"worker":worker,"file":fixture,"locale":locale,"task":task,"run":found[0],"configuredFrontend":subject,"dashboard":dash_digest}
        (evidence/"result.json").write_text(json.dumps(receipt,ensure_ascii=False,indent=2))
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
