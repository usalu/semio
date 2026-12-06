"""🧭 Drive the real dashboard and Repo through a private pre-admission refusal."""
import fcntl
import json
import os
from pathlib import Path
import pty
import select
import signal
import struct
import subprocess
import sys
import termios
import time

root, dashboard = map(Path, sys.argv[1:])
assert root.is_absolute() and dashboard.is_file()
origin, decoy, file = "g1-m01", "g1-m02", "--on=worker-b"
store = root / ".cache/fleet-fixture"
for name in (origin, decoy):
    folder = store / "v1/origins" / name
    folder.mkdir(parents=True, exist_ok=True)
    (folder / "ready.json").write_text(json.dumps({"state":"ready","ready":True,"updatedMs":int(time.time()*1000),"platform":"linux"}))
(root / file).write_text("")
env = dict(os.environ, SEMIO_FLEET_STORE_ROOT=str(store), SEMIO_DASHBOARD_RUNTIME_DIR=str(root/".cache/dash"),
           SEMIO_DASHBOARD_CONFIG=str(root/".cache/dash-preferences.jsonl"), SEMIO_LANGUAGE="en")

def command(*args):
    result = subprocess.run([dashboard, *args, "--root", root], cwd=root, env=env, capture_output=True, timeout=20)
    if result.returncode: raise RuntimeError(result.stderr.decode(errors="replace"))
    return result.stdout.decode()

def tasks(): return json.loads(command("tasks", "--json"))

try:
    for locale in ("en", "de"):
        prior = {row["session"] for row in tasks()}
        print("journey start",locale,flush=True)
        pid, master = pty.fork()
        if pid == 0:
            fcntl.ioctl(0, termios.TIOCSWINSZ, struct.pack("HHHH", 32, 180, 0, 0))
            os.chdir(root)
            os.execve(dashboard, [str(dashboard), "--language", locale], env)
        transcript = bytearray()
        def wait(text, seconds=30):
            needle = text.encode()
            until = time.monotonic()+seconds
            while time.monotonic()<until:
                if needle in transcript: return
                ready,_,_ = select.select([master],[],[],0.2)
                if ready:
                    try: data=os.read(master,65536)
                    except OSError: break
                    transcript.extend(data)
            raise RuntimeError(f"missing {text!r}: "+transcript[-5000:].decode(errors="replace"))
        def send(data): os.write(master, data)
        def leader(key):
            send(b"\x02");time.sleep(.06);send(key.encode())
        try:
            wait("New task" if locale=="en" else "Neue Aufgabe");print("opened",locale,flush=True)
            leader("W");print("fleet requested",locale,flush=True);wait(origin);print("worker visible",locale,flush=True)
            leader("i");time.sleep(.4);send(origin.encode()+b"\r");time.sleep(.4)
            leader("Y");wait("Fleet worker:" if locale=="en" else "Flotten-Worker:");print("form",locale,flush=True)
            send(b"\x1b[200~"+file.encode()+b"\x1b[201~");time.sleep(.2)
            send(b"\x1b[B\x1b[B\x1b[B\r")
            deadline=time.monotonic()+40
            receipt=None
            while time.monotonic()<deadline:
                matches=[row for row in tasks() if row.get("session") not in prior and row.get("commandId","").endswith("/fleet-test-worker")]
                if len(matches)==1 and matches[0].get("status")=="exited": receipt=matches[0];break
                time.sleep(.3)
            if not receipt or receipt.get("code")!=2: raise RuntimeError("Expected one refused fleet session: "+repr(receipt)+" screen "+transcript[-3000:].decode(errors="replace"))
            logs=command("logs",receipt["session"])
            if "SEMIO_FLEET_NATIVE_SOURCE" not in logs: raise RuntimeError("Expected typed pre-admission refusal: "+logs[-3000:])
            if "accepted" in logs.lower() or "angenommen" in logs.lower(): raise RuntimeError("Unexpected worker acceptance")
            records=[]
            for path in (root/".cache/f/runs").glob("*/run.json"):
                value=json.loads(path.read_text())
                if value.get("pid")==receipt["pid"]: records.append(value)
            expected=f"repo fleet run --on={origin} test-file -- {file}"
            if len(records)!=1 or records[0].get("command")!=expected or records[0].get("exitCode")!=2:
                raise RuntimeError("Actual Repo run record mismatch: "+repr(records))
            print(json.dumps({"language":locale,"session":receipt["session"],"worker":origin,"file":file,"code":receipt["code"],"command":expected,"refusal":"SEMIO_FLEET_NATIVE_SOURCE"}),flush=True)
            leader("h");wait("exited" if locale=="en" else "beendet")
        finally:
            os.kill(pid, signal.SIGKILL)
            until=time.monotonic()+2
            while time.monotonic()<until:
                if os.waitpid(pid,os.WNOHANG)[0]: break
                time.sleep(.05)
            os.close(master)
finally:
    subprocess.run([dashboard,"daemon","stop","--root",root],cwd=root,env=env,capture_output=True,timeout=20)
