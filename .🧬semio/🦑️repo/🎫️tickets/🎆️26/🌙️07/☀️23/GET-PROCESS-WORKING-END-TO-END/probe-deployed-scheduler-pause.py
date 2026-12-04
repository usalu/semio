#!/usr/bin/env python3
import json
import os
import signal
import subprocess
import sys
import tempfile
import time
from pathlib import Path


def ps(pid, column):
    binary = "/bin/ps" if sys.platform == "darwin" else "/usr/bin/ps"
    locale = "en_US.UTF-8" if sys.platform == "darwin" else "C.UTF-8"
    return subprocess.check_output([binary, "-p", str(pid), "-o", column + "="], env={**os.environ, "LC_ALL": locale}, text=True).strip()


def write(path, value, mode=0o600):
    path.write_text(json.dumps(value) + "\n")
    path.chmod(mode)


def probe(root, subject, authority, mode):
    capacity = root / "capacity"
    scheduler = root / "scheduler"
    pauses = capacity / "warden" / "pauses"
    scheduler.mkdir(parents=True)
    pauses.mkdir(parents=True, mode=0o700)
    at = int(time.time() * 1000)
    seen = at - 120_000
    ticket = "pause-probe"
    workspace = str(root)
    requester = {"id":ticket,"agent":"probe","workspace":workspace,"class":"plan","priority":"agent","depth":0,"key":ticket,"estimate":{"class":"plan","floorMegabytes":1,"limitMegabytes":1},"process":subject}
    event = {"type":"submitted","at":seen,"jobId":ticket,"request":requester}
    write(scheduler / "log.ndjson", {"n":1,"e":event})
    write(capacity / "warden" / "lock.json", authority)
    if mode != "missing":
        receipt = {"version":1,"subject":subject,"warden":authority,"suspendedAtMs":at-80_000}
        if mode == "completed":
            receipt["resumedAtMs"] = at - 10_000
        write(pauses / f"{subject['pid']}.json", receipt)
    env = {**os.environ,"SEMIO_LANGUAGE":"en","SEMIO_HOST_CAPACITY_DIRECTORY":str(capacity),"SEMIO_SCHEDULER_DIRECTORY":str(scheduler)}
    result = subprocess.run(["repo","scheduler","prioritize",ticket,"--priority=top"],env=env,capture_output=True,text=True,timeout=27)
    status = json.loads(subprocess.check_output(["repo","scheduler","status","--json"],env=env,text=True,timeout=27))
    live = [row for key in ("running","queued") for row in status[key] if row["jobId"] == ticket]
    finished = [row for row in status["finished"] if row["jobId"] == ticket]
    journal = [json.loads(line)["e"] for line in (scheduler/"log.ndjson").read_text().splitlines()]
    print(json.dumps({"mode":mode,"priority_exit":result.returncode,"stdout":result.stdout.strip(),"stderr":result.stderr.strip(),"live":live,"finished":finished,"events":[event for event in journal if event["type"] != "submitted"]}),flush=True)
    if mode == "missing":
        evidence = next(event["pauseEvidence"] for event in journal if event["type"] == "lost")
        return not live and len(finished) == 1 and finished[0].get("reason") == f"warden-pause:{evidence}"
    return bool(live) and not finished


def main():
    child = subprocess.Popen([sys.executable,"-c","import time; time.sleep(100)"])
    try:
        subject = {"pid":child.pid,"start":ps(child.pid,"lstart")}
        authority = {"pid":os.getpid(),"start":ps(os.getpid(),"lstart")}
        with tempfile.TemporaryDirectory(prefix="scheduler-pause-",dir=Path(__file__).parent/"🗑️generated") as folder:
            root = Path(folder)
            missing = probe(root/"missing",subject,authority,"missing")
            os.kill(child.pid,signal.SIGSTOP)
            for _ in range(50):
                if ps(child.pid,"state").startswith("T"):
                    break
                time.sleep(0.02)
            else:
                raise RuntimeError("Private probe did not stop")
            opened = probe(root/"open",subject,authority,"open")
            os.kill(child.pid,signal.SIGCONT)
            completed = probe(root/"completed",subject,authority,"completed")
        return 0 if all((missing,opened,completed)) else 1
    finally:
        if child.poll() is None:
            os.kill(child.pid,signal.SIGCONT)
            child.terminate()
            child.wait(timeout=3)


if __name__ == "__main__":
    sys.exit(main())
