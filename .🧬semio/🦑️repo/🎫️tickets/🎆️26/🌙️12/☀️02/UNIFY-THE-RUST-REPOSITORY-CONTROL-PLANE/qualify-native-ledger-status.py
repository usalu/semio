"""🎫 Exercise native queue and grant transitions against the public status command."""
import ctypes
import datetime
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
deps = generated / "entry/debug/deps"
actor = generated / "ledger-status-probe"
cli = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(json.loads((generated / "routes/grant-revision-actor.json").read_bytes())["binary"])
rlib = generated / "entry/debug/libsemio_framework_capacity_ledger.rlib"
rustc = subprocess.check_output(["rustup", "which", "rustc"], text=True).strip()
subprocess.run([rustc, "--edition=2021", "--extern", "semio_framework_capacity_ledger=" + str(rlib),
                "-L", "dependency=" + str(deps), ticket / "exercise-capacity-ledger.rs", "-o", actor], check=True)
class Timebase(ctypes.Structure):
    _fields_ = [("numer",ctypes.c_uint32),("denom",ctypes.c_uint32)]
lib = ctypes.CDLL(None)
lib.mach_continuous_time.restype = ctypes.c_uint64
clock = Timebase()
assert lib.mach_timebase_info(ctypes.byref(clock)) == 0
now = time.time_ns() // 1000000
boot = now - lib.mach_continuous_time() * clock.numer // clock.denom // 1000000
started = subprocess.check_output(["ps", "-p", str(os.getpid()), "-o", "lstart="], env=dict(os.environ, LC_ALL="C"), text=True).strip()
start_ms = int(datetime.datetime.strptime(started,"%a %b %d %H:%M:%S %Y").timestamp()*1000)
fixture = next(Path("🧰️framework/🔨️modules/🏃️process").rglob("🎫️gate/🧪️tests/transitions.json"))
case = json.loads(fixture.read_bytes())
receipts = []
with tempfile.TemporaryDirectory(dir=generated,prefix="qtxn-") as temporary:
    scratch = Path(temporary).resolve()
    root = scratch / "ledger"
    args = []
    for key in ("waiter", "grant"):
        row = case[key]
        row.update(pid=os.getpid(), startMs=start_ms)
        if key == "waiter":
            row["arrivedAtMs"] = now
        else:
            row.update(bootAtMs=boot, admittedAtMs=now)
        path = scratch / (key + ".json")
        path.write_text(json.dumps(row, separators=(",", ":"))); args.append(path)
    env = dict(os.environ, SEMIO_HOST_CAPACITY_DIRECTORY=str(root), SEMIO_REPO_PROFILE="1")
    wanted = 64
    revision = 1
    for phase, counts in [("queue",(1,0)),("admit",(0,1)),("race",(0,1)),("return",(0,1)),("retire",(0,0))]:
        if phase == "race":
            proposals = []
            jobs = []
            for mb in (96,128):
                path = scratch / f"want-{mb}.json"
                path.write_text(json.dumps(case["grant"] | {"reservedMegabytes":mb,"revision":2})); proposals.append(path)
                jobs.append(subprocess.Popen([actor,root,"revise",args[1],path],stdin=subprocess.PIPE))
            for job in jobs:
                job.stdin.write(b"go\n"); job.stdin.close()
            outcomes = [job.wait(timeout=10) for job in jobs]
            assert sorted(outcomes) == [0,3], outcomes
            winner = proposals[outcomes.index(0)]
            wanted = json.loads(winner.read_bytes())["reservedMegabytes"]
            revision = 2
        elif phase == "return":
            back = scratch / "restore.json"
            back.write_text(json.dumps(case["grant"] | {"revision":3}))
            subprocess.run([actor,root,"revise",winner,back],input=b"go\n",check=True,timeout=10)
            stale = subprocess.run([actor,root,"revise",args[1],winner],input=b"go\n",timeout=10)
            assert stale.returncode == 3
            wanted, revision = 64, 3
        else:
            subprocess.run([actor, root, phase, *args], check=True, timeout=10)
        for lang in ("en","de"):
            run = subprocess.run([cli,"--lang="+lang,"capacity","status","--json"],env=env,capture_output=True,timeout=30,check=True)
            status = json.loads(run.stdout)
            profile = run.stderr.decode()
            assert "capacity_observation::try_run" in profile and "cli.native.served" in profile
            actual = len(status["waiters"]), len(status["grants"])
            assert actual == counts,(phase,actual,status)
            if phase in ("admit","race","return"):
                grant = status["grants"][0]
                assert grant["id"] == case["grant"]["id"] and grant["pid"] == os.getpid() and grant["reservedMegabytes"] == wanted and grant["revision"] == revision and "foreign" not in grant
            if phase == "queue":
                assert status["waiters"][0]["request"]["id"] == case["waiter"]["request"]["id"]
            receipts.append(dict(phase=phase,language=lang,counts=counts,reserved=wanted if counts[1] else None,revision=revision if counts[1] else None,profile=profile))
report=dict(ledgerSha=hashlib.sha256(rlib.read_bytes()).hexdigest(),cliSha=hashlib.sha256(cli.read_bytes()).hexdigest(),receipts=receipts)
(generated/"routes/native-ledger-public-status.json").write_text(json.dumps(report,indent=2))
print([(row["phase"],row["language"],row["counts"]) for row in receipts])
