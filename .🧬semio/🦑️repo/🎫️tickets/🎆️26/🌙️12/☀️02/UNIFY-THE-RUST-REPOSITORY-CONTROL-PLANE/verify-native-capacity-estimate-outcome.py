"""📈 Verify one learned observation per actual owned public capacity run."""
import hashlib
import json
import os
from pathlib import Path
import signal
import sqlite3
import subprocess
import sys
import tempfile
import time

ticket=Path(__file__).resolve().parent
root=next(parent for parent in ticket.parents if (parent/"Cargo.toml").is_file())
generated=ticket/"🗑️generated"
source=root/"🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity"
host=json.loads((source/"🧬️schema/🔣️.json").read_bytes())["definitions"]
actors=json.loads((source/"🎫️gate/🧬️schema/ledger.json").read_bytes())["const"]
operation="tool-query"
capacity=512
locales=("en","de")


def child(cli,mode,release):
    memory=bytearray(48*1024*1024)
    for index in range(0,len(memory),4096):
        memory[index]=1
    gate=Path(os.environ["SEMIO_HOST_CAPACITY_DIRECTORY"])
    grant=os.environ["SEMIO_HOST_CAPACITY_GRANT"]
    record=json.loads((gate/"grants"/(grant+".json")).read_bytes())
    subprocess.run([cli,actors["markPhaseWorker"],"execution",str(time.time_ns()//1_000_000)],check=True)
    if mode in {"need","exact"}:
        for megabytes in (450,320):
            subprocess.run([cli,actors["declareNeedWorker"],str(megabytes)],check=True)
    scope=Path(os.environ["SEMIO_ESTIMATE_OUTCOME_SCOPE"])
    (scope/"started").write_text(json.dumps({"grant":record,"pid":os.getpid()}),encoding="utf-8")
    print("actual-child-ready",flush=True)
    began=time.monotonic()
    if release:
        give_up=began+12
        while not (scope/"release").is_file() and time.monotonic()<give_up:
            time.sleep(.025)
        assert (scope/"release").is_file()
    time.sleep(max(0,began+2.4-time.monotonic()))
    assert memory[0]==1
    return 7 if mode in {"failure","need"} else 0


def command(cli,language,mode,release=False):
    base=[str(cli),"--repo",str(root),"--lang="+language]
    request=["--memory=128"] if mode=="exact" else ["--operation="+operation,"--jobs=1"]
    return [*base,"capacity","run",*request,"--",*base,"tools","exec","--light","python","--",str(Path(__file__)),
            "child",str(cli),mode,"yes" if release else "no"]


def owner(scope,actor,locale):
    gate=scope/"gate"
    subprocess.run([actor,"--init",gate],check=True,capture_output=True,timeout=10)
    excluded={"SEMIO_RUN_ID","SEMIO_RUN_DIRECTORY","SEMIO_SCHEDULED_JOB","SEMIO_SCHEDULER_DIRECTORY","SEMIO_BUILD_PARALLEL"}
    env={key:value for key,value in os.environ.items() if not key.startswith("SEMIO_HOST_CAPACITY_") and key not in excluded}
    return gate,dict(env,SEMIO_HOST_CAPACITY_DIRECTORY=str(gate),SEMIO_SCHEDULER_DIRECTORY=str(scope/"sched"),
                     SEMIO_LANGUAGE=locale,SEMIO_REPO_PROFILE="1",SEMIO_ESTIMATE_OUTCOME_SCOPE=str(scope))


def observation(gate):
    history=gate/host["Protocol"]["const"]["estimatesFile"]
    if not history.is_file():
        return []
    document=json.loads(history.read_bytes())
    assert document["version"]==1 and document["measure"]==host["Observers"]["const"]["measure"],document
    assert set(document["classes"])=={operation},document
    return document["classes"][operation]["samples"]


def isolated(cli,actor,scope,locale,mode):
    scope.mkdir()
    gate,env=owner(scope,actor,locale)
    run=subprocess.run(command(cli,locale,mode),cwd=scope,env=env,capture_output=True,timeout=120)
    assert run.returncode==(7 if mode in {"failure","need"} else 0),(mode,run.returncode,run.stdout[-2000:],run.stderr[-5500:])
    assert run.stdout.count(b"actual-child-ready")==1 and b"capacity.native.executing" in run.stderr,run.stderr[-5500:]
    learned=observation(gate)
    assert len(learned)==int(mode in {"success","need"}),(mode,learned,run.stderr[-5500:])
    assert not list((gate/"grants").iterdir()) and not list((gate/"queue").iterdir()),mode
    assert run.stderr.count(b"capacity.native.estimate-recorded")==len(learned)
    grant=json.loads((scope/"started").read_bytes())["grant"]
    assert ("retainReservation" in grant)==(mode=="exact"),grant
    if learned:
        sample,=learned
        minimum,maximum=(450,450) if mode=="need" else (48,449)
        assert minimum<=sample["peakMegabytes"]<=maximum,sample
        db=sqlite3.connect(":memory:")
        ratio,=db.execute("SELECT round(10000.0 * ? / ?)",(sample["peakMegabytes"],capacity)).fetchone()
        assert sample["ratioBasisPoints"]==ratio and 0<=sample["peakAtMilliseconds"]<=sample["activeMilliseconds"],sample
    return {"locale":locale,"mode":mode,"samples":learned,"code":run.returncode}


def attachment(cli,actor,scope):
    scope.mkdir()
    gate,env=owner(scope,actor,"en")
    args=command(cli,"en","success",True)
    stable=scope/"work"
    stable.mkdir()
    with subprocess.Popen(args,cwd=stable,env=env,stdout=subprocess.PIPE,stderr=subprocess.PIPE) as runner:
        watcher=None
        try:
            until=time.monotonic()+45
            while not (scope/"started").is_file() and runner.poll() is None and time.monotonic()<until:
                time.sleep(.025)
            assert (scope/"started").is_file(),runner.poll()
            watcher=subprocess.Popen(args,cwd=stable,env=env,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
            journal=scope/"sched"/"log.ndjson"
            until=time.monotonic()+7
            attached=False
            while time.monotonic()<until and watcher.poll() is None:
                if journal.is_file() and b'"type":"attached"' in journal.read_bytes():
                    attached=True
                    break
                time.sleep(.025)
            assert attached,"No scheduler attachment recorded"
            (scope/"release").touch()
            outputs=[process.communicate(timeout=20) for process in (runner,watcher)]
            assert runner.returncode==watcher.returncode==0,outputs
            assert sum(stderr.count(b"capacity.native.estimate-recorded") for _,stderr in outputs)==1,outputs
            samples=observation(gate)
            assert len(samples)==1 and not list((gate/"grants").iterdir()),samples
            return {"mode":"owner-watcher","samples":samples}
        finally:
            (scope/"release").touch()
            for process in (watcher,runner):
                if process is not None and process.poll() is None:
                    process.send_signal(signal.SIGTERM)
                    process.wait(timeout=15)


if sys.argv[1]=="child":
    sys.exit(child(Path(sys.argv[2]),sys.argv[3],sys.argv[4]=="yes"))
cli,actor=(Path(value).resolve(strict=True) for value in sys.argv[1:])
digest=lambda path:hashlib.sha256(path.read_bytes()).hexdigest()
identity=digest(cli)
with tempfile.TemporaryDirectory(prefix="co-",dir=generated) as temp:
    records=[]
    for locale in locales:
        for mode in ("success","failure","need","exact"):
            records.append(isolated(cli,actor,Path(temp)/(locale+"-"+mode),locale,mode))
    records.append(attachment(cli,actor,Path(temp)/"attach"))
assert digest(cli)==identity
print(json.dumps({"actorSha256":identity,"estimateCases":records},ensure_ascii=False))
