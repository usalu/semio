"""📣 Verify a physical grant declaration through the normal repository command."""
import hashlib,json,os,subprocess,sys,tempfile,time
from pathlib import Path
ticket=Path(__file__).resolve().parent
generated=ticket/"🗑️generated"
root=next(x for x in ticket.parents if (x/"Cargo.toml").exists())
gate_source=root/"🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate"
suffix=json.loads((gate_source.parent/"🧬️schema/🔣️.json").read_bytes())["definitions"]["Protocol"]["const"]["needSuffix"]
repo,actor,bun=[Path(value).resolve(strict=True) for value in sys.argv[1:]]
observed=[]
with tempfile.TemporaryDirectory(dir=generated) as temp:
 for language in ("en","de"):
    scope=Path(temp)/language
    scope.mkdir()
    gate=scope/"gate"
    subprocess.run([actor,"--init",gate],check=True)
    env={k:v for k,v in os.environ.items() if not k.startswith("SEMIO_HOST_CAPACITY_") and k not in ("SEMIO_RUN_ID","SEMIO_RUN_DIRECTORY","SEMIO_SCHEDULED_JOB")}
    env.update(SEMIO_HOST_CAPACITY_DIRECTORY=str(gate),SEMIO_SCHEDULER_DIRECTORY=str(scope/"scheduler"),SEMIO_REPO_PROFILE="1")
    command=[repo,"--repo",root,"--lang="+language,"capacity","run","--memory=128","--",bun,ticket/"verify-physical-grant-need.ts",gate_source/"🟦️.ts",gate_source/"🧪️tests/need.json",suffix]
    env["SEMIO_GRANT_REPORT_PROBE"]=str(scope)
    protocol=json.loads((gate_source/"🧬️schema/ledger.json").read_bytes())["const"]
    process=subprocess.Popen(command,cwd=scope,env=env,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
    try:
        deadline=time.monotonic()+25
        while not (scope/"grant").exists() and time.monotonic()<deadline and process.poll() is None: time.sleep(.01)
        if not (scope/"grant").exists():
            stdout,stderr=process.communicate(timeout=5)
            raise AssertionError(("grant did not start",stdout,stderr[-3000:]))
        grant=(scope/"grant").read_text()
        foreign=dict(env,SEMIO_HOST_CAPACITY_GRANT=grant)
        for args in ([protocol["declareNeedWorker"],"12345"],[protocol["markPhaseWorker"],"execution","99999"]):
            result=subprocess.run([repo,*args],env=foreign,cwd=scope,timeout=5,capture_output=True)
            assert result.returncode!=0,(args,"unrelated grant reporter accepted")
        assert not (gate/"grants"/(grant+suffix)).exists() and not (gate/"grants"/(grant+".phases")).exists()
    finally:
        (scope/"checked").touch()
        stdout,stderr=process.communicate(timeout=90)
    assert process.returncode==0 and "capacity.native.supervisor" in stderr,(process.returncode,stdout,stderr[-4500:])
    row=json.loads(stdout)
    assert row["scheduled"] and row["maximum"]==8192 and not list((gate/"grants").iterdir()) and not list((gate/"queue").iterdir()),row
    observed.append({"language":language,**row})
print(json.dumps({"sha256":hashlib.sha256(repo.read_bytes()).hexdigest(),"observed":observed}))
