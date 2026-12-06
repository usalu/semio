"""🧪 Exercise policy-sized public capacity through physical native and retained stores."""
import hashlib
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import time

TICKET=Path(__file__).resolve().parent
GENERATED=TICKET/"🗑️generated"
ARGV=["", "space and >", "😀", "--memory=1", "$literal"]


def child():
    gate=Path(os.environ["SEMIO_HOST_CAPACITY_DIRECTORY"])
    grant=os.environ["SEMIO_HOST_CAPACITY_GRANT"]
    record=json.loads((gate/"grants"/(grant+".json")).read_bytes())
    plan=json.loads(os.environ["SEMIO_HOST_CAPACITY_PLAN"])
    output=dict(argv=sys.argv[4:],cwd=os.getcwd(),id=grant,record=record,plan=plan,
                parallel=os.environ.get("SEMIO_BUILD_PARALLEL"))
    print(json.dumps(output,ensure_ascii=False),flush=True)
    print("policy-owned-child",file=sys.stderr,flush=True)
    if sys.argv[2]=="hold":
        Path(sys.argv[3]).write_text(str(os.getpid()))
        time.sleep(30)
    raise SystemExit(7)


def setup(scope,actor,store,language):
    gate=scope/"gate"
    if store=="native":
        subprocess.run([actor,"--init",gate],check=True,capture_output=True,timeout=10)
        assert (gate/"ledger.version").is_file()
    blocked={"SEMIO_RUN_ID","SEMIO_RUN_DIRECTORY","SEMIO_SCHEDULED_JOB","SEMIO_SCHEDULER_DIRECTORY","SEMIO_BUILD_PARALLEL"}
    env={k:v for k,v in os.environ.items() if not k.startswith("SEMIO_HOST_CAPACITY_") and k not in blocked}
    env.update(SEMIO_HOST_CAPACITY_DIRECTORY=str(gate),SEMIO_SCHEDULER_DIRECTORY=str(scope/"sched"),SEMIO_LANGUAGE=language,SEMIO_REPO_PROFILE="1")
    return gate,env


def argv(cli,root,language,scope,mode,operation="tool-query",jobs=5):
    prefix=[str(cli),"--repo",str(root),"--lang="+language]
    return [*prefix,"capacity","run","--operation="+operation,"--jobs="+str(jobs),"--",
        *prefix,"tools","exec","--light","python","--",str(TICKET/"verify-public-native-policy-capacity.py"),"child",mode,str(scope/"ready"),*ARGV]


def parse(stdout,scope,store,operation="tool-query"):
    raw=stdout.decode().splitlines()
    assert len(raw)==1,raw
    value=json.loads(raw[0])
    assert Path(value["cwd"]).resolve()==scope.resolve() and value["argv"]==ARGV,(value,scope)
    grant,plan=value["record"],value["plan"]
    assert grant["operation"]==operation and "retainReservation" not in grant,grant
    assert plan["id"]==grant["id"]==value["id"] and plan["jobs"]==grant["jobs"] and plan["cpu"]==grant["cpu"],(grant,plan)
    if operation=="tool-query":
        assert (grant["reservedMegabytes"],grant["jobs"],grant["cpu"],plan["fixedMegabytes"],plan["memoryMegabytes"])==(512,1,1,512,0),(grant,plan)
        assert value["parallel"] is None,value
    else:
        assert 1<=grant["jobs"]<=2 and grant["cpu"]==grant["jobs"],grant
        assert plan["fixedMegabytes"]==1536 and plan["memoryMegabytes"]==2048*grant["jobs"],plan
        assert grant["reservedMegabytes"]==plan["fixedMegabytes"]+plan["memoryMegabytes"],(grant,plan)
        assert value["parallel"]==str(grant["jobs"]),value
    assert ("revision" in grant)==(store=="native"),grant
    return dict(operation=operation,jobs=grant["jobs"],cpu=grant["cpu"],reservedMegabytes=grant["reservedMegabytes"],fixedMegabytes=plan["fixedMegabytes"],variableMegabytes=plan["memoryMegabytes"],retained=False)


def empty(gate,scope):
    for group in ["grants","queue"]:
        assert not list((gate/group).glob("*.json")),(gate,group)
    scheduler=scope/"sched"
    witness=b"\n".join(path.read_bytes() for path in [scheduler/"state.json",scheduler/"log.ndjson"] if path.is_file())
    assert b"capacity run" in witness,witness[-4000:]


def cancel(cli,root,scope,env,gate):
    with subprocess.Popen(argv(cli,root,"en",scope,"hold"),cwd=scope,env=env,stdout=subprocess.PIPE,stderr=subprocess.PIPE) as run:
        ready=scope/"ready"
        try:
            deadline=time.monotonic()+70
            while not ready.exists() and run.poll() is None and time.monotonic()<deadline:
                time.sleep(.025)
            assert ready.exists(),(run.poll(),"policy child did not reach running state")
            pid=int(ready.read_text())
            assert len(list((gate/"grants").glob("*.json")))==1
            run.send_signal(signal.SIGINT)
            stdout,stderr=run.communicate(timeout=15)
            assert run.returncode==130,(stdout,stderr[-5000:])
            try:
                os.kill(pid,0)
            except ProcessLookupError:
                pass
            else:
                raise AssertionError(f"Child {pid} survived cancellation")
            parse(stdout,scope,"native")
            empty(gate,scope)
            return dict(cancelled=True,exit=130,childReaped=True)
        finally:
            if run.poll() is None:
                run.send_signal(signal.SIGINT)
                run.wait(timeout=15)


def verify():
    cli,actor=[Path(x).resolve(strict=True) for x in sys.argv[2:]]
    root=Path.cwd().resolve()
    digest=lambda file:hashlib.sha256(file.read_bytes()).hexdigest()
    subject=digest(cli)
    initializer=digest(actor)
    rows=[]
    with tempfile.TemporaryDirectory(dir=GENERATED,prefix="cp-") as directory:
        base=Path(directory)
        for store in ["retained","native"]:
            for language in ["en","de"]:
                scope=base/(store[0]+language)
                scope.mkdir()
                gate,env=setup(scope,actor,store,language)
                run=subprocess.run(argv(cli,root,language,scope,"return"),cwd=scope,env=env,capture_output=True,timeout=90)
                assert run.returncode==7,(store,language,run.returncode,run.stdout[-3000:],run.stderr[-5500:])
                outcome=parse(run.stdout,scope,store)
                assert run.stderr.count(b"policy-owned-child")==1
                assert (b"capacity.native.executing" in run.stderr)==(store=="native")
                empty(gate,scope)
                rows.append(dict(store=store,locale=language,exit=run.returncode,**outcome))
        if os.environ.get("SEMIO_POLICY_VERIFY_TASKS")=="1":
            scope=base/"tasks"
            scope.mkdir()
            gate,env=setup(scope,actor,"native","en")
            run=subprocess.run(argv(cli,root,"en",scope,"return","run-many",2),cwd=scope,env=env,capture_output=True,timeout=90)
            assert run.returncode==7 and b"capacity.native.executing" in run.stderr,(run.returncode,run.stdout[-3000:],run.stderr[-5500:])
            rows.append(dict(store="native",locale="en",exit=run.returncode,**parse(run.stdout,scope,"native","run-many")))
            empty(gate,scope)
        if os.name!="nt":
            scope=base/"cancel"
            scope.mkdir()
            gate,env=setup(scope,actor,"native","en")
            rows.append(cancel(cli,root,scope,env,gate))
    assert subject==digest(cli) and initializer==digest(actor)
    print(json.dumps(dict(sha256=subject,initializer=initializer,cases=rows),ensure_ascii=False))


if sys.argv[1]=="child":
    child()
else:
    assert sys.argv[1]=="verify"
    verify()
