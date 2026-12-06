"""📒 Verify real compiler history sizing through both public capacity owners."""
from pathlib import Path
import hashlib
import json
import os
import signal
import sqlite3
import subprocess
import sys
import tempfile
import time

ticket=Path(__file__).resolve().parent
generated=ticket/"🗑️generated"
root=next(parent for parent in ticket.parents if (parent/"Cargo.toml").is_file())
fixture=Path(__file__).resolve()
admission=root/"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts"
unit="semio_framework_repo_cli|host|library"


def child():
    gate=Path(os.environ["SEMIO_HOST_CAPACITY_DIRECTORY"])
    grant=os.environ["SEMIO_HOST_CAPACITY_GRANT"]
    record=gate/"grants"/(grant+".json")
    if not record.is_file():
        record=gate/(grant+".json")
    print(json.dumps({"grant":json.loads(record.read_bytes()),"plan":json.loads(os.environ["SEMIO_HOST_CAPACITY_PLAN"])}))


if sys.argv[1]=="child":
    child()
    sys.exit(0)

candidate,initializer,bun=(Path(value).resolve(strict=True) for value in sys.argv[1:4])
digest=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
identity=digest(candidate)
state=os.environ.get("SEMIO_PROOF_COMPILER_HISTORY_STATE")
store=Path(state)/"b/r/m" if state else root/".cache/b/r/m"
oracle=[bun,ticket/"probe-native-compiler-capacity-history.ts",admission,store]


def previous():
    payload=subprocess.check_output(oracle,cwd=root,timeout=60)
    return next(row for row in json.loads(payload) if row["unit"]==unit)


row=previous()
assert row["baseline"]<row["grant"],row
db=sqlite3.connect(":memory:")
db.execute("create table budgets(unit text unique,peak integer,baseline integer)")
db.execute("insert into budgets values(?,?,?)",(unit,row["learned"],row["baseline"]))
calculated,=db.execute("select max(baseline, cast(peak * 1.1 + 0.999999 as integer)) from budgets").fetchone()
assert calculated==row["grant"],(calculated,row)


def run(scope,locale,kind,args,expected,learned=True,code=0,outer=None):
    scope.mkdir()
    gate=scope/"gate"
    if kind!="retained":
        subprocess.run([initializer,"--init",gate],check=True,capture_output=True,timeout=15)
    blocked={"SEMIO_RUN_ID","SEMIO_RUN_DIRECTORY","SEMIO_SCHEDULED_JOB","SEMIO_SCHEDULER_DIRECTORY","SEMIO_BUILD_PARALLEL","SEMIO_MACHINE_STATE_DIRECTORY","SEMIO_SCRIPT_PROCESS_INVOCATION"}
    env={key:value for key,value in os.environ.items() if not key.startswith("SEMIO_HOST_CAPACITY_") and key not in blocked}
    env.update(SEMIO_HOST_CAPACITY_DIRECTORY=str(gate),SEMIO_SCHEDULER_DIRECTORY=str(scope/"sched"),
               SEMIO_REPO_PROFILE="1",SEMIO_TOOL_BUN=str(bun))
    if state:
        env["SEMIO_MACHINE_STATE_DIRECTORY"]=state
    cwd=scope/"work"
    cwd.mkdir()
    prefix=[str(candidate),"--repo",str(root),"--lang="+locale]
    tool=[*prefix,"tools","exec","--light","python","--",str(fixture),"child"]
    command=[*prefix,"capacity","run",*args,"--",*tool]
    if outer is not None:
        command=[*prefix,"capacity","run",f"--memory={outer}","--",*command]
    run=subprocess.run(command,cwd=cwd,env=env,capture_output=True,timeout=120)
    assert run.returncode==code,(kind,locale,run.returncode,run.stdout[-2000:],run.stderr[-5500:])
    notice=b"capacity.native.unit-history.learned"
    if kind!="retained":
        assert run.stderr.count(notice)==int(learned),(kind,locale,run.stderr[-5500:])
    if code:
        assert not run.stdout.strip(),(kind,locale,run.stdout)
        assert not list((gate/"grants").glob("*.json")) and not list((gate/"queue").glob("*.json"))
        if outer is not None:
            assert b"capacity.native.inherited-schedule" in run.stderr,run.stderr[-5500:]
        return {"kind":kind,"locale":locale,"code":code,"outer":outer}
    actual=json.loads(run.stdout)
    assert actual["grant"]["reservedMegabytes"]==expected and actual["plan"]["memoryMegabytes"]==expected,(actual,run.stderr[-5500:])
    assert actual["grant"]["retainReservation"] is True,actual
    assert (b"capacity.native.supervisor" in run.stderr)==(kind!="retained"),run.stderr[-5500:]
    journal=scope/"sched"/"log.ndjson"
    assert journal.is_file(),journal
    rows=[json.loads(line)["e"] for line in journal.read_bytes().splitlines()]
    submitted,=[event for event in rows if event["type"]=="submitted"]
    estimate=submitted["request"]["estimate"]
    assert estimate["floorMegabytes"]==expected and estimate["limitMegabytes"]>=expected,estimate
    assert not list((gate/"grants").glob("*.json")) and not list((gate/"queue").glob("*.json"))
    if outer is not None:
        assert b"capacity.native.inherited-schedule" in run.stderr,run.stderr[-5500:]
    return {"kind":kind,"locale":locale,"reserve":expected,"learned":learned,"estimate":estimate,**({"outer":outer} if outer is not None else {})}


if len(sys.argv)>4 and sys.argv[4]=="cancel":
    assert state
    resource="native-storage-mapping:"+hashlib.sha256(str(store).encode()).hexdigest()
    namespace=Path(state)/"b/l/m/data"
    queue=namespace/(hashlib.sha256(resource.encode()).hexdigest()+".queue")
    env={**os.environ,"SEMIO_TOOL_REPO":str(candidate),"SEMIO_WORKSPACE_ROOT":str(root),
         "SEMIO_MACHINE_STATE_DIRECTORY":state,"SEMIO_REPO_PROFILE":"1"}
    with subprocess.Popen([candidate,"--observe-compiler-capacity-history-v1",unit],cwd=root,env=env,
                          stdout=subprocess.PIPE,stderr=subprocess.PIPE) as worker:
        try:
            def waiting():
                for ticket in queue.iterdir():
                    try:
                        if json.loads(ticket.read_bytes()).get("pid")==worker.pid:
                            return True
                    except (FileNotFoundError,json.JSONDecodeError):
                        pass
                return False
            until=time.monotonic()+2
            while worker.poll() is None and not waiting() and time.monotonic()<until:
                time.sleep(0.01)
            assert worker.poll() is None and waiting(), queue
            worker.send_signal(signal.SIGINT)
            stdout,stderr=worker.communicate(timeout=5)
            assert worker.returncode==130 and not stdout and b"compiler-held-mapping" not in stderr,(worker.returncode,stdout,stderr)
            assert not waiting(),queue
            print(json.dumps({"cancelledWhileQueued":True,"code":130,"stdoutBytes":0,"leftoverTickets":0}))
        finally:
            if worker.poll() is None:
                worker.kill()
    sys.exit(0)

if len(sys.argv)>4 and sys.argv[4]=="peek":
    env={**os.environ,"SEMIO_TOOL_REPO":str(candidate),"SEMIO_WORKSPACE_ROOT":str(root),"SEMIO_REPO_PROFILE":"1"}
    if state:
        env["SEMIO_MACHINE_STATE_DIRECTORY"]=state
    raw=subprocess.run([candidate,"--observe-compiler-capacity-history-v1",unit],cwd=root,env=env,capture_output=True,timeout=20)
    print(json.dumps({"code":raw.returncode,"stdout":raw.stdout.decode(),"stderr":raw.stderr.decode(),"oracle":row}))
    assert raw.returncode==0 and json.loads(raw.stdout)["peakMegabytes"]==row["learned"]
    sys.exit(0)

results=[]
with tempfile.TemporaryDirectory(prefix="uh-",dir=generated) as temp:
    base=Path(temp)
    for locale in ("en","de"):
        results.append(run(base/(locale+"-native"),locale,"native",["--unit="+unit],row["grant"]))
        results.append(run(base/(locale+"-retained"),locale,"retained",["--unit="+unit],row["grant"]))
    results.append(run(base/"missing","en","native",["--unit=__compiler_history_fixture_absent__|host|library"],row["baseline"],False))
    results.append(run(base/"no-unit","en","native",["--memory=128"],128,False))
    results.append(run(base/"nested-accept","en","nested",["--unit="+unit],row["grant"],outer=row["grant"]))
    results.append(run(base/"nested-refusal","de","nested",["--unit="+unit],row["grant"],code=2,outer=row["baseline"]))
assert digest(candidate)==identity and previous()==row
print(json.dumps({"sha256":identity,"oracle":row,"cases":results}))
