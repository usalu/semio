"""🪢 Compare policy-sized borrowing in real retained and native public process trees."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

TICKET=Path(__file__).resolve().parent
G=TICKET/"🗑️generated"
SELF=Path(__file__).resolve()


def rows():
    gate=Path(os.environ["SEMIO_HOST_CAPACITY_DIRECTORY"])
    return [json.loads(path.read_bytes()) for path in (gate/"grants").glob("*.json")]


def command(argv,env=None,cwd=None):
    return subprocess.run(argv,capture_output=True,timeout=90,env=env,cwd=cwd)


def inner():
    id=os.environ["SEMIO_HOST_CAPACITY_GRANT"]
    grant,=rows()
    assert grant["id"]==id
    assert len(sys.argv)==4 and sys.argv[2:]==["", "☃"]
    print(json.dumps(dict(id=id,plan=json.loads(os.environ["SEMIO_HOST_CAPACITY_PLAN"]),
                          parallel=os.environ.get("SEMIO_BUILD_PARALLEL",""))))
    raise SystemExit(7)


def outer():
    cli,root,lang,store,booking=sys.argv[2:]
    prefix=[cli,"--repo",root,"--lang="+lang]
    tail=[*prefix,"tools","exec","--light","python","--",str(SELF),"inner","","☃"]
    row,=rows()
    id=row["id"]
    plan=json.loads(os.environ["SEMIO_HOST_CAPACITY_PLAN"])
    assert (row.get("retainReservation")==True)==(booking=="exact"),row
    env={**os.environ,"SEMIO_BUILD_PARALLEL":"keep"}
    output=[]
    for operation in ["tool-query","run-many"]:
        outcome=command([*prefix,"capacity","run","--operation="+operation,"--jobs=5","--",*tail],env=env)
        assert outcome.returncode==7,(operation,store,booking,outcome.returncode,outcome.stdout[-3000:],outcome.stderr[-5000:])
        result=json.loads(outcome.stdout)
        assert result==dict(id=id,plan=plan,parallel="keep" if operation=="tool-query" else str(row["jobs"])),result
        assert [grant["id"] for grant in rows()]==[id]
        assert (b"capacity.native.borrowed" in outcome.stderr)==(store=="native")
        output.append(dict(operation=operation,parallel=result["parallel"]))
    if store=="native":
        assert row["plan"]==plan
        changed={**plan,"floorMegabytes":plan["floorMegabytes"]+1}
        bad=command([*prefix,"capacity","run","--operation=tool-query","--",*tail],env={**env,"SEMIO_HOST_CAPACITY_PLAN":json.dumps(changed)})
        assert bad.returncode not in (0,7) and not bad.stdout and b"capacity.native.borrowed" not in bad.stderr,(bad.returncode,bad.stdout,bad.stderr[-4000:])
        assert [grant["id"] for grant in rows()]==[id]
    assert not list((Path(os.environ["SEMIO_HOST_CAPACITY_DIRECTORY"])/"queue").glob("*.json"))
    print(json.dumps(dict(store=store,lang=lang,booking=booking,booked=row["reservedMegabytes"],nested=output,rejectedMismatchedPlan=store=="native")))
    raise SystemExit(7)


def verify():
    cli,initializer=[str(Path(path).resolve(strict=True)) for path in sys.argv[2:]]
    digest=lambda file:hashlib.sha256(Path(file).read_bytes()).hexdigest()
    witnesses={path:digest(path) for path in [cli,initializer]}
    root=str(Path.cwd().resolve())
    results=[]
    with tempfile.TemporaryDirectory(dir=G,prefix="ci-") as directory:
        base=Path(directory)
        cases=[(store,lang,booking) for store in ["retained","native"] for lang in ["en","de"] for booking in ["exact","policy"]]
        for index,(store,lang,booking) in enumerate(cases):
            scope=base/str(index)
            scope.mkdir()
            gate=scope/"gate"
            if store!="retained":
                subprocess.run([initializer,"--init",gate],check=True,capture_output=True,timeout=15)
            remove={"SEMIO_RUN_ID","SEMIO_RUN_DIRECTORY","SEMIO_SCHEDULED_JOB","SEMIO_SCHEDULER_DIRECTORY","SEMIO_BUILD_PARALLEL"}
            env={k:v for k,v in os.environ.items() if not k.startswith("SEMIO_HOST_CAPACITY_") and k not in remove}
            env.update(SEMIO_HOST_CAPACITY_DIRECTORY=str(gate),SEMIO_SCHEDULER_DIRECTORY=str(scope/"sched"),SEMIO_LANGUAGE=lang,SEMIO_REPO_PROFILE="1")
            prefix=[cli,"--repo",root,"--lang="+lang]
            flags=["--memory=64"] if booking=="exact" else ["--operation=tool-query","--jobs=5"]
            run=command([*prefix,"capacity","run",*flags,"--",*prefix,"tools","exec","--light","python","--",
                         str(SELF),"outer",cli,root,lang,store,booking],env=env,cwd=scope)
            assert run.returncode==7,(store,lang,booking,run.returncode,run.stdout[-4500:],run.stderr[-5500:])
            result=json.loads(run.stdout)
            assert not list((gate/"queue").glob("*.json")) and not list((gate/"grants").glob("*.json"))
            results.append(result)
    assert all(witnesses[path]==digest(path) for path in witnesses)
    print(json.dumps(dict(sha256=witnesses[cli],initializer=witnesses[initializer],cases=results)))


{"verify":verify,"outer":outer,"inner":inner}[sys.argv[1]]()
