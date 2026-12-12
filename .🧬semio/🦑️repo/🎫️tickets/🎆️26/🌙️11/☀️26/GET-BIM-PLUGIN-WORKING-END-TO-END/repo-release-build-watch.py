import json
import os
from pathlib import Path
import sqlite3
import subprocess
import sys
import time

TICKET = Path(__file__).resolve().parent
MIN_MEMORY_MIB = 2441
GIB = 1024**3
FLAGS = ("diskEligible", "memoryEligible", "normalPressure", "installerIdle")
ENV = {**os.environ, "SEMIO_REPO_SELF_REINSTALL": "off"}
TARGET = "repo-mcp:build:release"

def emit(**event):
    print(json.dumps(event, ensure_ascii=False), flush=True)

def read(path):
    return json.loads(path.read_bytes())

def eligible(facts):
    return all(facts[key] is True for key in FLAGS)

def check_vectors():
    rows = read(TICKET / "repo-release-admission.vectors.json")
    with sqlite3.connect(":memory:") as oracle:
        for row in rows:
            expected, = oracle.execute("SELECT min(?,?,?,?) = 1",tuple(row[key] for key in FLAGS)).fetchone()
            if eligible(row) != row["expected"] or bool(expected) != row["expected"]:
                raise RuntimeError(f"Release guard case disagrees: {row['name']}")
    emit(state="verified-release-admission", count=len(rows))

def available(path):
    value = os.statvfs(path)
    return value.f_frsize * value.f_bavail

def ready_installer_active():
    snapshot = Path(".cache/f/ready/running.json")
    try:
        job = read(snapshot)
        os.kill(job["pid"], 0)
    except (FileNotFoundError, ProcessLookupError):
        return False
    return True

def observe(binary):
    status = json.loads(subprocess.check_output([str(binary),"capacity","status","--json"],env=ENV,timeout=20))
    disk = status["disk"]
    rust, = [image for image in disk["images"] if image["id"]=="rust"]
    host = status["host"]
    evaluation = status["evaluation"]
    floor = disk["thresholds"]["hardBytes"] + disk.get("floor",{}).get("lookaheadBytes",0)
    mount = Path(".cache/b/r/m")
    rust_free = min(available(mount),rust["freeBytes"])
    host_free = min(available(Path(".")),disk["volume"]["freeBytes"])
    labels = [str(row.get("label","")) for key in ("grants","idleGrants","waiters") for row in status.get(key,[])]
    occupied = any(label.startswith(("repo-mcp:install","repo-mcp:build")) for label in labels)
    return dict(
        diskEligible=disk["level"]!="hard" and rust["level"]!="hard" and host_free>=floor and rust_free>=8*GIB,
        memoryEligible=evaluation["headroomMegabytes"]>=MIN_MEMORY_MIB and evaluation["reachableMegabytes"]>=MIN_MEMORY_MIB,
        normalPressure=host["pressure"]=="normal" and host["swapOutMegabytesPerSecond"]==0,
        installerIdle=not occupied and not ready_installer_active(),
        hostFreeBytes=host_free,
        rustFreeBytes=rust_free,
        effectiveHeadroomMiB=evaluation["headroomMegabytes"],
    )

def run_when_ready(binary):
    installation = Path.home()/".local/share/semio/repo"
    generation = read(installation/"current.json")["generation"]
    if binary != installation/"g"/generation/"repo":
        raise RuntimeError("The chosen installed launcher and active generation differ.")
    lock = TICKET/"🗑️generated"/"repo-release-build.owner"
    with lock.open("x") as owner:
        json.dump({"pid":os.getpid(),"generation":generation,"target":TARGET},owner)
    try:
        deadline = time.monotonic()+5400
        previous = None
        stable = 0
        while time.monotonic()<deadline:
            if read(installation/"current.json")["generation"]!=generation:
                raise RuntimeError("Another owner promoted a release before the planned build.")
            try:
                facts = observe(binary)
            except (OSError,ValueError,TypeError,KeyError,subprocess.SubprocessError) as error:
                facts = {}
                blocked = (type(error).__name__,)
            else:
                blocked = tuple(key for key in FLAGS if not facts[key])
            if blocked != previous:
                emit(state="awaiting-repo-release-build",blocked=blocked,**facts)
                previous = blocked
            stable = stable+1 if facts and eligible(facts) else 0
            if stable>=2:
                break
            time.sleep(20)
        else:
            sys.exit(3)
        if read(installation/"current.json")["generation"]!=generation or not eligible(observe(binary)):
            raise RuntimeError("Release admission changed at dispatch.")
        emit(state="starting-repo-release-build",generation=generation,target=TARGET)
        run=subprocess.run([str(binary),"run",TARGET],env=ENV,check=False)
        after=read(installation/"current.json")["generation"]
        emit(state="repo-release-build-exit",status=run.returncode,previousGeneration=generation,observedGeneration=after)
        sys.exit(run.returncode)
    finally:
        lock.unlink()

if __name__=="__main__":
    check_vectors()
    binary=Path(sys.argv[1])
    if sys.argv[2:]==["--observe"]:
        emit(state="repo-release-admission-observation",**observe(binary))
    elif sys.argv[2:]==["--watch"]:
        run_when_ready(binary)
    else:
        sys.exit(2)
