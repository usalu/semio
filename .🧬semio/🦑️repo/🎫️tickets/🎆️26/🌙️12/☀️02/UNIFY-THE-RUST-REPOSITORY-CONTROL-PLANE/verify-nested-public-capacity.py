"""🪢 Observe actual public nested capacity runs before and after their ancestor releases its grant."""
import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

here=Path(__file__).resolve()
generated=here.parent/"🗑️generated"
def rows(gate):
    return [json.loads(path.read_bytes()) for path in (gate/"grants").glob("*.json")]
def call(command,**kwargs):
    return subprocess.run(command,capture_output=True,text=True,timeout=90,**kwargs)
mode=sys.argv[1]
if mode=="inner":
    gate=Path(os.environ["SEMIO_HOST_CAPACITY_DIRECTORY"])
    grants=rows(gate)
    assert len(grants)==1
    grant=grants[0]
    assert grant["id"]==os.environ["SEMIO_HOST_CAPACITY_GRANT"] and grant["reservedMegabytes"]==64
    print(grant["id"])
    sys.exit(7)
if mode=="outer":
    cli,root,lang=sys.argv[2:5]
    gate=Path(os.environ["SEMIO_HOST_CAPACITY_DIRECTORY"])
    prefix=[cli,"--repo",root,"--lang="+lang]
    actual=rows(gate)
    assert len(actual)==1
    held=actual[0]["id"]
    tail=[*prefix,"tools","exec","--light","python","--",str(here),"inner"]
    for mb,flags,success in [(32,[],True),(256,[],False),(32,["--operation=interactive-service"],False)]:
        child=call([*prefix,"capacity","run","--memory="+str(mb),"--cpu=1",*flags,"--",*tail])
        if success:
            assert child.returncode==7 and child.stdout.strip()==held,(child.returncode,child.stdout,child.stderr[-3000:])
            assert "capacity.native.borrowed" in child.stderr,child.stderr[-3000:]
            if os.environ.get("SEMIO_TEST_NATIVE_NESTED_CAPACITY")=="1":
                assert "capacity.native.inherited-schedule" in child.stderr,child.stderr[-3000:]
        else:
            assert child.returncode not in (0,7) and not child.stdout,(child.returncode,child.stdout,child.stderr[-3000:])
        assert [row["id"] for row in rows(gate)]==[held]
        assert not list((gate/"queue").glob("*.json"))
    print(held)
    sys.exit(7)
assert mode=="verify"
cli,actor=[str(Path(x).resolve(strict=True)) for x in sys.argv[2:]]
root=str(Path.cwd())
results=[]
with tempfile.TemporaryDirectory(dir=generated,prefix="nest-") as temp:
    for lang in ("en","de"):
        scope=Path(temp)/lang
        scope.mkdir()
        gate=scope/"gate"
        subprocess.run([actor,"--init",str(gate)],check=True)
        env={k:v for k,v in os.environ.items() if not k.startswith("SEMIO_HOST_CAPACITY_") and k not in {"SEMIO_RUN_ID","SEMIO_RUN_DIRECTORY","SEMIO_SCHEDULED_JOB","SEMIO_SCHEDULER_DIRECTORY"}}
        env.update(SEMIO_HOST_CAPACITY_DIRECTORY=str(gate),SEMIO_SCHEDULER_DIRECTORY=str(scope/"sched"),SEMIO_LANGUAGE=lang,SEMIO_REPO_PROFILE="1")
        prefix=[cli,"--repo",root,"--lang="+lang]
        proc=call([*prefix,"capacity","run","--memory=64","--cpu=1","--",*prefix,"tools","exec","--light","python","--",str(here),"outer",cli,root,lang],cwd=scope,env=env)
        assert proc.returncode==7 and proc.stdout.strip(),(proc.returncode,proc.stdout,proc.stderr[-4000:])
        assert "capacity.native.executing" in proc.stderr and not rows(gate) and not list((gate/"queue").glob("*.json")),proc.stderr[-2000:]
        results.append({"lang":lang,"retired":proc.stdout.strip(),"borrowedExit":7,"tooLargeRefused":True,"freshOnlyRefused":True})
print(json.dumps(results))
