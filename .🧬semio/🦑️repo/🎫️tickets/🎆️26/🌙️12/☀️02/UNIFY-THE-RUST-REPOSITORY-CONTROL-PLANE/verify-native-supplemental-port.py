"""🌱️ Run the retained TypeScript growth port against a frozen physical ledger worker."""
from pathlib import Path
import hashlib,json,os,subprocess,tempfile

ticket=Path(__file__).resolve().parent
generated=ticket/"🗑️generated"
workspace=Path.cwd()
actor=generated/"capacity-lock-actor"
physical=json.loads((generated/"routes/growth-session-actor.json").read_bytes())
repo=Path(physical["binary"])
expected_actor_hash="4b16b88508e3d4bbed9461ea767915b9b6c2b8d0fb6b7480fd2d104798d7ccb9"
assert hashlib.sha256(actor.read_bytes()).hexdigest()==expected_actor_hash
assert hashlib.sha256(repo.read_bytes()).hexdigest()==physical["sha256"]
bun=Path(os.environ["SEMIO_SUPPLEMENTAL_PORT_BUN"])
base={key:value for key,value in os.environ.items()
      if not key.startswith(("SEMIO_HOST_CAPACITY_", "SEMIO_AGENT_SESSION")) and
      key not in {"SEMIO_RUN_DIRECTORY","SEMIO_RUN_ID","SEMIO_SCHEDULED_JOB","SEMIO_TOOL_REPO","SEMIO_REPO_BINARY"}}
outs=[]
with tempfile.TemporaryDirectory(prefix="grow-ts-",dir=generated) as scratch:
    for mode in ("parentless","nested","queued","forged"):
        store=Path(scratch)/mode
        subprocess.run([actor,"--init",store],capture_output=True,check=True)
        env=dict(base,SEMIO_HOST_CAPACITY_DIRECTORY=str(store),SEMIO_TOOL_REPO=str(repo),
                 SEMIO_SCHEDULER_DIRECTORY=str(store/"scheduler"),SEMIO_AGENT_SESSION_DIRECTORY=str(store/"sessions"),
                 SEMIO_WORKSPACE_ROOT=str(workspace))
        if mode=="queued":
            env.update(SEMIO_HOST_CAPACITY_TOTAL_MEGABYTES="2048",SEMIO_HOST_CAPACITY_CORES="2")
        if mode=="forged":
            env["SEMIO_HOST_CAPACITY_GRANT"]="missing-parent"
        langs=["--repo",str(workspace),"--lang=en"]
        child=[str(bun),str(ticket/"verify-native-supplemental-port.ts"),mode]
        command=[str(repo),*langs,"capacity","run","--memory=768","--cpu=1","--",*child] if mode=="nested" else child
        actual=subprocess.run(command,cwd=workspace,env=env,capture_output=True,timeout=60)
        assert not actual.returncode,(mode,actual.returncode,actual.stdout,actual.stderr[-4500:])
        assert not list((store/"grants").glob("*.json")), list((store/"grants").iterdir())
        assert not list((store/"queue").glob("*.json")), list((store/"queue").iterdir())
        log=store/"scheduler/log.ndjson"
        submitted=[row for row in map(json.loads,log.read_text().splitlines()) if row["e"]["type"]=="submitted"] if log.exists() else []
        assert len(submitted)==(1 if mode=="nested" else 0),submitted
        outs.append({**json.loads(actual.stdout),"submissions":len(submitted)})
assert hashlib.sha256(repo.read_bytes()).hexdigest()==physical["sha256"]
receipt={"actorSha256":physical["sha256"],"cases":outs}
(generated/"routes/native-supplemental-typescript-physical.json").write_text(json.dumps(receipt,indent=2,ensure_ascii=False)+"\n")
print(json.dumps(receipt,ensure_ascii=False))
