"""🎟️ Compare real public capacity owners in isolated stores."""
import hashlib
import json
import os
import signal
import time
from pathlib import Path
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
workspace = Path.cwd().resolve()
tests = workspace / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧪️tests"
fixture = json.loads((tests / "public-run-vectors.json").read_text(encoding="utf-8"))
oracle = tests / "public-run-oracle.py"
binaries = [Path(arg).resolve(strict=True) for arg in sys.argv[1:]]
if not binaries:
    raise SystemExit("usage: verify-capacity-run-public.py BASELINE [CANDIDATE]")

def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()

results=[]
with tempfile.TemporaryDirectory(prefix="cap-run-",dir=ticket / "🗑️generated") as temporary:
    base=Path(temporary)
    for binary in binaries:
        before=digest(binary)
        for language in ("en","de"):
            scope=base / (str(len(results)))
            scope.mkdir()
            gate=scope / "gate"
            scheduler=scope / "scheduler"
            env={key:value for key,value in os.environ.items() if not key.startswith("SEMIO_HOST_CAPACITY_") and key not in ("SEMIO_RUN_ID","SEMIO_RUN_DIRECTORY","SEMIO_SCHEDULED_JOB","SEMIO_SCHEDULER_DIRECTORY")}
            env.update({"SEMIO_HOST_CAPACITY_DIRECTORY":str(gate),"SEMIO_SCHEDULER_DIRECTORY":str(scheduler),"SEMIO_LANGUAGE":language})
            command=[str(binary),"--repo",str(workspace),"--lang="+language,"capacity","run","--memory="+str(fixture["memory"]),"--cpu="+str(fixture["cpu"]),"--",str(binary),"--repo",str(workspace),"--lang="+language,"tools","exec","--light","python","--",str(oracle),*fixture["argv"]]
            run=subprocess.run(command,cwd=scope,env=env,capture_output=True,timeout=90)
            assert run.returncode==fixture["exit"], (language,run.returncode,run.stdout,run.stderr)
            rows=[json.loads(line) for line in run.stdout.decode().splitlines() if line.startswith("{")]
            assert len(rows)==1,(run.stdout,run.stderr)
            row=rows[0]; record=row["record"]
            assert run.stdout==(json.dumps(row,ensure_ascii=False)+"\n").encode("utf-8"),run.stdout
            assert row["argv"]==fixture["argv"] and Path(row["cwd"]).resolve()==scope.resolve(),(row,scope)
            assert row["grant"] and record and record["id"]==row["grant"],row
            assert record["reservedMegabytes"]>=fixture["memory"] and record["cpu"]>=fixture["cpu"] and record["retainReservation"] is True,record
            assert row["plan"]["memoryMegabytes"]>=fixture["memory"],row
            assert run.stderr.splitlines().count(fixture["stderr"].encode())==1,run.stderr
            grants=gate / "grants"
            assert not grants.exists() or not list(grants.iterdir()),list(grants.iterdir())
            results.append({"binary":str(binary),"sha256":before,"language":language,"exit":run.returncode,"grant":row["grant"],"recordedMemory":record["reservedMegabytes"],"recordedCpu":record["cpu"],"argv":row["argv"],"grantRetired":True})
        if os.name != "nt":
            scope=base / ("cancel-"+str(len(results)))
            scope.mkdir()
            gate=scope / "gate"
            scheduler=scope / "scheduler"
            ready=scope / "ready.json"
            env={key:value for key,value in os.environ.items() if not key.startswith("SEMIO_HOST_CAPACITY_") and key not in ("SEMIO_RUN_ID","SEMIO_RUN_DIRECTORY","SEMIO_SCHEDULED_JOB","SEMIO_SCHEDULER_DIRECTORY")}
            env.update({"SEMIO_HOST_CAPACITY_DIRECTORY":str(gate),"SEMIO_SCHEDULER_DIRECTORY":str(scheduler),"SEMIO_LANGUAGE":"en","SEMIO_CAPACITY_PROOF_READY":str(ready)})
            command=[str(binary),"--repo",str(workspace),"--lang=en","capacity","run","--memory="+str(fixture["memory"]),"--cpu="+str(fixture["cpu"]),"--",str(binary),"--repo",str(workspace),"--lang=en","tools","exec","--light","python","--",str(oracle)]
            child=subprocess.Popen(command,cwd=scope,env=env,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
            observed=None
            try:
                deadline=time.monotonic()+60
                while not ready.exists() and child.poll() is None and time.monotonic()<deadline: time.sleep(.05)
                assert ready.exists(),("active child not ready",child.poll())
                observed=json.loads(ready.read_text())
                grant=gate / "grants" / (observed["grant"]+".json")
                assert grant.is_file(),observed
                child.send_signal(signal.SIGINT)
                code=child.wait(timeout=20)
                assert code==130,code
                deadline=time.monotonic()+10
                for pid in (observed["pid"],observed["descendant"]):
                    while time.monotonic()<deadline:
                        try: os.kill(pid,0)
                        except ProcessLookupError: break
                        time.sleep(.05)
                    else: raise AssertionError(("process still present",pid))
                assert not list((gate / "grants").glob("*.json")),"grant remains"
                results.append({"binary":str(binary),"sha256":before,"case":"active-cancel","exit":code,"descendantReaped":True,"grantRetired":True})
                observed=None
            finally:
                if child.poll() is None:
                    child.terminate()
                    try: child.wait(timeout=5)
                    except subprocess.TimeoutExpired: child.kill();child.wait()
                if observed:
                    for pid in (observed["pid"],observed["descendant"]):
                        try: os.kill(pid,signal.SIGKILL)
                        except ProcessLookupError: pass
        if os.name != "nt":
            scope=base / ("queue-"+str(len(results)))
            scope.mkdir()
            gate=scope / "gate"
            scheduler=scope / "scheduler"
            ready=scope / "holder.json"
            env={key:value for key,value in os.environ.items() if not key.startswith("SEMIO_HOST_CAPACITY_") and key not in ("SEMIO_RUN_ID","SEMIO_RUN_DIRECTORY","SEMIO_SCHEDULED_JOB","SEMIO_SCHEDULER_DIRECTORY")}
            env.update({"SEMIO_HOST_CAPACITY_DIRECTORY":str(gate),"SEMIO_SCHEDULER_DIRECTORY":str(scheduler),"SEMIO_LANGUAGE":"en"})
            inner=[str(binary),"--repo",str(workspace),"--lang=en","tools","exec","--light","python","--",str(oracle)]
            holder_env={**env,"SEMIO_CAPACITY_PROOF_READY":str(ready)}
            holder_command=[str(binary),"--repo",str(workspace),"--lang=en","capacity","run","--memory=64","--cpu="+str(os.cpu_count()),"--",*inner]
            waiter_command=[str(binary),"--repo",str(workspace),"--lang=en","capacity","run","--memory=64","--cpu=1","--",*inner,*fixture["argv"]]
            holder=subprocess.Popen(holder_command,cwd=scope,env=holder_env,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
            waiter=None
            observed=None
            try:
                deadline=time.monotonic()+60
                while not ready.exists() and holder.poll() is None and time.monotonic()<deadline: time.sleep(.05)
                assert ready.exists(),("holder not admitted",holder.poll())
                observed=json.loads(ready.read_text())
                holder_grant=gate / "grants" / (observed["grant"]+".json")
                assert holder_grant.is_file(),observed
                holder_record=json.loads(holder_grant.read_text())
                assert holder_record["cpu"]==os.cpu_count() and holder_record["retainReservation"] is True,holder_record
                waiter_ready=scope / "waiter.json"
                waiter_env={**env,"SEMIO_CAPACITY_PROOF_READY":str(waiter_ready)}
                log=(scope / "waiter.log").open("wb")
                try:
                    waiter=subprocess.Popen(waiter_command,cwd=scope,env=waiter_env,stdout=subprocess.DEVNULL,stderr=log)
                    queue=gate / "queue"
                    deadline=time.monotonic()+30
                    while time.monotonic()<deadline and waiter.poll() is None and not list(queue.glob("*.json")): time.sleep(.05)
                    rows=list(queue.glob("*.json"))
                    assert len(rows)==1 and waiter.poll() is None,("no live waiter",waiter.poll(),rows)
                    row=json.loads(rows[0].read_text())
                    assert row["request"]["minimumMegabytes"]==64,row
                    waiter.send_signal(signal.SIGINT)
                    code=waiter.wait(timeout=20)
                    log.flush()
                    diagnostic=(scope / "waiter.log").read_text(errors="replace")
                    assert not waiter_ready.exists() and not list(queue.glob("*.json")) and holder_grant.is_file(),"waiter started, did not settle or holder lost"
                    assert code in (1,130),(code,diagnostic)
                    if binary != binaries[0]: assert code==130,(code,diagnostic)
                finally:
                    log.close()
                    if waiter is not None and waiter.poll() is None:
                        waiter.terminate()
                        try: waiter.wait(timeout=5)
                        except subprocess.TimeoutExpired: waiter.kill();waiter.wait()
                holder.send_signal(signal.SIGINT)
                assert holder.wait(timeout=20)==130
                for pid in (observed["pid"],observed["descendant"]):
                    try: os.kill(pid,0)
                    except ProcessLookupError: continue
                    raise AssertionError(("holder process still present",pid))
                observed=None
                assert not list((gate / "grants").glob("*.json")),"holder grant remains"
                positive=subprocess.run(waiter_command,cwd=scope,env=env,capture_output=True,timeout=60)
                assert positive.returncode==fixture["exit"],(positive.returncode,positive.stderr)
                assert not list((gate / "grants").glob("*.json")),"positive grant remains"
                results.append({"binary":str(binary),"sha256":before,"case":"queued-cancel","exit":code,"waiterObserved":True,"holderGrantObserved":True,"afterReleaseExit":positive.returncode,"grantRetired":True,"diagnostic":diagnostic[-1500:] if code!=130 else ""})
            finally:
                if holder.poll() is None:
                    holder.terminate()
                    try: holder.wait(timeout=5)
                    except subprocess.TimeoutExpired: holder.kill();holder.wait()
                if observed:
                    for pid in (observed["pid"],observed["descendant"]):
                        try: os.kill(pid,signal.SIGKILL)
                        except ProcessLookupError: pass
        assert digest(binary)==before,"subject changed"
print(json.dumps({"version":1,"results":results},ensure_ascii=False))
