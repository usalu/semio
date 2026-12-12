"""🎟️ Guard one private retained browser launch after normal capacity admission."""
import argparse
import hashlib
import importlib.util
import json
import os
import shutil
import time
from pathlib import Path
import subprocess
import sys

HERE = Path(__file__).parent
SOURCE = "15c6d73be97987384949cc8d0ca72c5292bc9687f31cf95a7b28d15175eee5fd"
FRONTEND_RUN = "20261210T230011433Z-39838-fiwvsb"
CHILD_RUN = "20261210T230210899Z-41547-bv5w7m"
NONCE = "4eb02f131d7cc46760fc01ae27ae5d4e964549cf70874141238c4c724601fb44"
TEST_RUN = "20261210T145542348Z-22538-81ni6c"

def admitted(free, hard, lookahead, grant, alive):
    return free >= hard + lookahead and grant >= 2048 and alive

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--launch", action="store_true")
    args = parser.parse_args()
    if not args.launch:
        print(json.dumps({"state":"not-launched"}))
        return 3
    generated = HERE / "🗑️generated"
    generated.mkdir(exist_ok=True)
    lock = generated / "browser-cold-launch.owner"
    fd = os.open(lock, os.O_CREAT | os.O_EXCL | os.O_WRONLY, 0o600)
    lock_identity = os.fstat(fd)
    try:
        with os.fdopen(fd,"w") as owner:
            json.dump({"pid":os.getpid()}, owner)
        workspace = Path.cwd()
        spec = importlib.util.spec_from_file_location("browser_no_launch", HERE / "browser-no-launch-preflight.py")
        proof = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(proof)
        hold = proof.live_hold(workspace,proof.HOLD,proof.SOURCE,proof.CUT)
        frontend = proof.frontend_proof(workspace,Path.home()/".local/share/semio/repo",FRONTEND_RUN,SOURCE)
        child = proof.workspace_proof(workspace,frontend,CHILD_RUN,NONCE)
        executable = frontend["binary"]
        pin_bytes = (HERE / "browser-cold-launch-pins.json").read_bytes()
        if not TEST_RUN:
            raise ValueError("Reviewed and tested launch recipe required")
        test_dir = workspace / ".cache/f/runs" / TEST_RUN
        test_state = json.loads((test_dir / "run.json").read_text())
        test_output = (test_dir / "output.log").read_text()
        if test_state.get("state") != "finished" or test_state.get("exitCode") != 0 or not test_state.get("command", "").startswith("repo test-file ") or "cold-retained-route.test.ts" not in test_output or "cold-production.test.ts" not in test_output or "cold-receiver.test.ts" not in test_output or "unchanged on the live tree" not in test_output or "0 SKIPPED (not passed)" not in test_output or "native materialization is byte-identical" not in test_output or "host data roster is complete" not in test_output:
            raise ValueError("Focused managed route and cold tests are required")
        diagnostic_dir = workspace / ".cache/f/runs/20261210T162544404Z-94207-mdnbjv"
        diagnostic_state = json.loads((diagnostic_dir / "run.json").read_text())
        diagnostic_output = (diagnostic_dir / "output.log").read_text()
        if diagnostic_state.get("state") != "finished" or diagnostic_state.get("exitCode") != 0 or not diagnostic_state.get("command", "").startswith("repo test-file ") or "early child exit reports its bounded stderr" not in diagnostic_output or "oversized hello is classified" not in diagnostic_output or "0 SKIPPED (not passed)" not in diagnostic_output or "unchanged on the live tree" not in diagnostic_output:
            raise ValueError("Focused managed child diagnostics test required")
        rewrite_dir = workspace / ".cache/f/runs/20261210T162544404Z-94207-mdnbjv"
        rewrite_state = json.loads((rewrite_dir / "run.json").read_text())
        rewrite_output = (rewrite_dir / "output.log").read_text()
        if rewrite_state.get("state") != "finished" or rewrite_state.get("exitCode") != 0 or not rewrite_state.get("command", "").startswith("repo test-file ") or "captured existing materializer loads" not in rewrite_output or "deferred fresh rewriter still produces" not in rewrite_output or "resident success requires acknowledged readiness" not in rewrite_output or "0 SKIPPED (not passed)" not in rewrite_output or "unchanged on the live tree" not in rewrite_output:
            raise ValueError("Focused managed deferred rewriter test required")
        hello_dir = workspace / ".cache/f/runs/20261210T162544404Z-94207-mdnbjv"
        hello_state = json.loads((hello_dir / "run.json").read_text())
        hello_output = (hello_dir / "output.log").read_text()
        if hello_state.get("state") != "finished" or hello_state.get("exitCode") != 0 or not hello_state.get("command", "").startswith("repo test-file ") or "actual captured playground entry reaches its first hello" not in hello_output or "0 SKIPPED (not passed)" not in hello_output or "unchanged on the live tree" not in hello_output:
            raise ValueError("Focused managed captured hello test required")
        current_dir = workspace / ".cache/f/runs/20261210T162544404Z-94207-mdnbjv"
        current_state = json.loads((current_dir / "run.json").read_text())
        current_output = (current_dir / "output.log").read_text()
        if current_state.get("state") != "finished" or current_state.get("exitCode") != 0 or not current_state.get("command", "").startswith("repo test-file ") or "cold-retained-route.test.ts" not in current_output or "actual captured playground entry reaches its first hello" not in current_output or "resident success requires acknowledged readiness" not in current_output or "0 SKIPPED (not passed)" not in current_output or "unchanged on the live tree" not in current_output:
            raise ValueError("Current managed browser route tests required")
        extension_dir = workspace / ".cache/f/runs/20261210T165510024Z-18213-ds8470"
        extension_state = json.loads((extension_dir / "run.json").read_text())
        extension_output = (extension_dir / "output.log").read_text()
        if extension_state.get("state") != "finished" or extension_state.get("exitCode") != 0 or not extension_state.get("command", "").startswith("repo test-file ") or "Retained extensions match the optional seeded source" not in extension_output or "Retained extensions reject nonphysical inputs" not in extension_output or "0 SKIPPED (not passed)" not in extension_output or "unchanged on the live tree" not in extension_output:
            raise ValueError("Focused managed extension verification required")
        pins = json.loads(pin_bytes)
        def check_pins():
            for path, digest in pins.items():
                with (workspace / path).open("rb") as file:
                    if hashlib.file_digest(file,"sha256").hexdigest() != digest:
                        raise ValueError("Pinned cold launch source changed: " + path)
        check_pins()
        modules = workspace / ".cache/b/p/m/c" / proof.CUT / "browser/prototype/modules"
        def check_support():
            for path in ("🏬️bim/🧾️receipt.json", "🧵️shard/🟨️shard-worker.js", "🪞️vendor/🤝️bytecode-alliance/🪟️preview2-shim/.semio-artifact.json"):
                if not (modules / path).is_file():
                    raise ValueError("Required retained browser artifact is absent: " + path)
        check_support()
        status = json.loads(subprocess.check_output([executable,"capacity","status","--json"],timeout=20))
        disk,host = status["disk"],status["host"]
        grant_id = os.environ.get("SEMIO_HOST_CAPACITY_GRANT")
        grants = [grant for grant in status.get("grants",[]) if grant.get("id") == grant_id and grant_id]
        if len(grants) != 1:
            raise ValueError("A single inherited capacity grant is required")
        grant = grants[0]
        proof.require_live_pid(grant["pid"])
        floor = disk.get("floor",{}).get("lookaheadBytes",0)
        observed_at = time.time() * 1000
        fresh = 0 <= observed_at - disk["atMs"] <= 10000 and 0 <= observed_at - host["atMs"] <= 10000
        physical_free = shutil.disk_usage(workspace).free
        checks = {"fresh":fresh,"disk-enabled":bool(disk.get("enabled")),"disk-version":disk.get("version")==1,"disk-level":disk.get("level") in ("ok","soft"),"host-pressure":host["pressure"]=="normal","swap-out":host["swapOutMegabytesPerSecond"]==0,"warden":not status.get("warden",{}).get("hold",False),"effective-floor":min(disk["volume"]["freeBytes"],physical_free)>=disk["thresholds"]["hardBytes"]+floor,"reservation":grant["reservedMegabytes"]>=2048}
        if not all(checks.values()):
            raise ValueError(json.dumps({"reason":"resource-check-refused","failed":[key for key,ok in checks.items() if not ok],"diskLevel":disk.get("level"),"diskAgeMs":round(observed_at-disk["atMs"]),"hostAgeMs":round(observed_at-host["atMs"]),"reportedFreeBytes":disk["volume"]["freeBytes"],"physicalFreeBytes":physical_free,"requiredFloorBytes":disk["thresholds"]["hardBytes"]+floor,"reservedMegabytes":grant["reservedMegabytes"]},separators=(",",":")))
        proof.live_hold(workspace,proof.HOLD,proof.SOURCE,proof.CUT)
        if proof.frontend_proof(workspace,Path.home()/".local/share/semio/repo",FRONTEND_RUN,SOURCE) != frontend:
            raise ValueError("Verified frontend changed immediately before launch")
        check_pins()
        check_support()
        current = lock.stat()
        if (current.st_dev,current.st_ino) != (lock_identity.st_dev,lock_identity.st_ino):
            raise ValueError("Exclusive launch owner changed")
        print(json.dumps({"state":"starting-private-browser", "hold":hold, "frontend":frontend, "childProof":child}),flush=True)
        environment = dict(os.environ)
        for key in ("SEMIO_BROWSER_PROJECTION_CHALLENGE","SEMIO_TOOL_REPO","SEMIO_NATIVE_SOURCE_MATERIALIZER"):
            environment.pop(key,None)
        environment["DEVCONTAINER"] = "false"
        environment["SEMIO_REPO_SELF_REINSTALL"] = "off"
        return subprocess.call([executable,"dev","playground","bim","react","prototype","--serve-existing","--source-cut="+proof.CUT],env=environment)
    finally:
        try:
            current = lock.stat()
            if (current.st_dev,current.st_ino) == (lock_identity.st_dev,lock_identity.st_ino):
                lock.unlink()
        except FileNotFoundError:
            pass

if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (OSError,ValueError,KeyError,TypeError,subprocess.SubprocessError,json.JSONDecodeError) as error:
        print(json.dumps({"state":"refused", "reason":str(error)}),file=sys.stderr)
        raise SystemExit(2)
