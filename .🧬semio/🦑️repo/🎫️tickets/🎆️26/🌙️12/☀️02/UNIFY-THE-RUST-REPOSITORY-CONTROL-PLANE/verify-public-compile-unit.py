"""🏗️ Verify that the physical scheduler and host grant agree on a compile-unit floor."""
from pathlib import Path
import hashlib,json,os,subprocess,sys,tempfile

ticket=Path(__file__).resolve().parent
root=Path.cwd().resolve()
generated=ticket/"🗑️generated"
cli,actor=[Path(value).resolve(strict=True) for value in sys.argv[1:3]]
corpus=next(root.glob("🧰️framework/*/🦑️repo/*/*/🏗️build/🧭️invocation/🗓️schedule/🧪️tests/🎟️explicit-memory/compile-units.json"))
expected=json.loads(corpus.read_bytes())
rows=[]
with tempfile.TemporaryDirectory(dir=generated) as tmp:
 for i,language in enumerate(("en","de")):
    row=expected[i];cwd=Path(tmp)/language;cwd.mkdir()
    gate=cwd/"gate";scheduler=cwd/"scheduler"
    subprocess.run([actor,"--init",gate],check=True)
    env={k:v for k,v in os.environ.items() if not k.startswith("SEMIO_HOST_CAPACITY_") and k not in ("SEMIO_RUN_ID","SEMIO_RUN_DIRECTORY","SEMIO_SCHEDULED_JOB")}
    env.update(SEMIO_HOST_CAPACITY_DIRECTORY=str(gate),SEMIO_SCHEDULER_DIRECTORY=str(scheduler),SEMIO_REPO_PROFILE="1")
    flags=["--unit="+row["unit"]]
    if "requested" in row:flags.append("--memory="+str(row["requested"]))
    run=subprocess.run([cli,"--repo",root,"--lang="+language,"capacity","run",*flags,"--",sys.executable,ticket/"verify-public-native-learned-scheduler.py","child","compile"],cwd=cwd,env=env,capture_output=True,text=True,timeout=60)
    assert run.returncode==7,(run.returncode,run.stderr[-4500:])
    output=json.loads(run.stdout)
    assert output["retained"] and output["booking"]==row["floor"] and output["estimate"]["floorMegabytes"]==row["floor"] and output["estimate"]["limitMegabytes"]==row["limit"],output
    assert "capacity.native.supervisor" in run.stderr and "capacity.native.scheduler" in run.stderr and "door.runtime" not in run.stderr
    assert not list((gate/"grants").iterdir()) and not list((gate/"queue").iterdir())
    rows.append({"language":language,"unit":row["unit"],"estimate":output["estimate"],"booking":output["booking"]})
print(json.dumps({"sha256":hashlib.sha256(cli.read_bytes()).hexdigest(),"results":rows}))
