"""🦀 Verifies settled Cargo history from a real supervised process and an unchanged store after failure."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

ticket=Path(__file__).resolve().parent
generated=ticket/"🗑️generated"
root=next(p for p in ticket.parents if (p/"Cargo.toml").is_file())
cli=Path(sys.argv[1]).resolve()
capture=sys.argv[2:]==["capture"]
sha=hashlib.sha256(cli.read_bytes()).hexdigest()
with tempfile.TemporaryDirectory(dir=generated,prefix="cargo-learn-") as working:
    scope=Path(working)
    gate=scope/"gate"
    subprocess.run([generated/"capacity-lock-actor","--init",gate],check=True,capture_output=True)
    actor=scope/"cargo"
    actor.write_text("#!"+sys.executable+"\n"+"import os,time,sys\nbuf=bytearray(48*1024*1024)\nfor i in range(0,len(buf),4096):buf[i]=1\ntime.sleep(3.4)\nprint('cargo-learning-child')\nsys.exit(int(os.getenv('CARGO_PROOF_EXIT','0')))\n")
    actor.chmod(0o700)
    excluded={"SEMIO_RUN_DIRECTORY","SEMIO_RUN_ID","SEMIO_SCHEDULED_JOB","SEMIO_TOOL_REPO","SEMIO_REPO_BINARY"}
    env={k:v for k,v in os.environ.items() if k not in excluded and not k.startswith("SEMIO_HOST_CAPACITY_")}
    env.update(SEMIO_TOOL_CARGO=str(actor),SEMIO_HOST_CAPACITY_DIRECTORY=str(gate),SEMIO_HOST_CAPACITY_CORES="1",SEMIO_REPO_PROFILE="1")
    command=[cli,"--repo",root,"--lang=en","tools","exec",*(["--capture-tool-v1"] if capture else []),"cargo","--","build","-p","local","-j1"]
    results=[]
    previous=None
    for code in (0,7):
        run=subprocess.run(command,cwd=root,env=dict(env,CARGO_PROOF_EXIT=str(code)),capture_output=True,timeout=90)
        if capture:
            assert run.returncode==0,(run.returncode,run.stderr)
            receipt=json.loads(run.stdout)
            assert receipt["status"]==code and receipt["stdout"].strip()=="cargo-learning-child",receipt
        else:
            assert run.returncode==code and run.stdout.strip()==b"cargo-learning-child",(run.returncode,run.stderr)
        assert b"door.runtime" not in run.stderr and not list((gate/"grants").glob("*.json"))
        history=gate/"estimates.json"
        snapshot=history.read_bytes() if history.exists() else None
        if code==0:
            assert snapshot is not None,run.stderr
            classes=json.loads(snapshot)["classes"]
            assert set(classes)=={"cargo","cargo:build","cargo:build:local"},classes
            assert len(classes["cargo"]["samples"])==1 and all(row==classes["cargo"] for row in classes.values()),classes
            sample=classes["cargo"]["samples"][0]
            assert sample["peakMegabytes"]>0 and sample["activeMilliseconds"]>=3000,sample
            previous=snapshot
        else:
            assert snapshot==previous,"Failed Cargo changed learned classes"
        results.append(dict(code=code,retired=True,historyDigest=hashlib.sha256(snapshot).hexdigest()))
    receipt=dict(binary=sha,capture=capture,sample=sample,cases=results)
    (generated/"routes"/("cargo-learning-"+sha[:12]+("-capture" if capture else "")+".json")).write_text(json.dumps(receipt,indent=2)+"\n")
    print(json.dumps(receipt))
