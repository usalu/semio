"""🐹️ Exercise the old or current Go plan wire on its exact already-held checkout."""
from hashlib import sha256
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import time

candidate, source, witness, report = map(Path, sys.argv[1:5])
expected=json.loads(witness.read_bytes())
for row in expected:
    assert sha256((source/row["path"]).read_bytes()).hexdigest()==row["sha256"],row
cut=json.loads((source/".snapshot.json").read_bytes())
with candidate.open("rb") as binary:
    subject=sha256()
    for chunk in iter(lambda: binary.read(1 << 20),b""):
        subject.update(chunk)
binary_digest=subject.hexdigest()
relative=json.loads(Path(__file__).with_name("go-test-file-outer-route-inputs.json").read_bytes())["file"]
common={k:v for k,v in os.environ.items() if k not in {"SEMIO_TEST_FILE_GO_EXECUTOR","SEMIO_TEST_FILE_GO_PLANNER","GOWORK","SEMIO_REPO_BINARY"}}
common.update(SEMIO_SOURCE_SNAPSHOT_MODE="off",SEMIO_TEST_FILE_OFFLOAD="never",SEMIO_REPO_PROFILE="1")
report.parent.mkdir(parents=True,exist_ok=True)
records=[]

def call(args,label,environment,timeout=45,input=None):
    out,err=(report.parent/f"{report.stem}-{label}.{suffix}" for suffix in ("out","err"))
    start=time.monotonic()
    with out.open("wb") as stdout,err.open("wb") as stderr:
        child=subprocess.Popen([candidate,*args], cwd=source,env=environment,
                               stdin=subprocess.PIPE if input is not None else subprocess.DEVNULL,
                               stdout=stdout,stderr=stderr)
        try:
            child.communicate(input,timeout=timeout)
            expired=False
        except subprocess.TimeoutExpired:
            expired=True
            if os.name=="posix": child.send_signal(signal.SIGINT)
            else: child.terminate()
            try: child.wait(timeout=15)
            except subprocess.TimeoutExpired:
                child.kill()
                child.wait(timeout=5)
    result={"case":label,"status":child.returncode,"expired":expired,
            "elapsedMs":(time.monotonic()-start)*1000,"output":str(out),"diagnostic":str(err)}
    records.append(result)
    report.write_text(json.dumps({"digest":cut["digest"],"binarySha256":binary_digest,
                                  "materials":len(expected),"results":records},indent=2))
    print(json.dumps(result),flush=True)
    return result,out,err

for language in ("en","de"):
    request=json.dumps({"version":1,"cwd":str(source),"files":[relative],"language":language},ensure_ascii=False).encode()
    result,out,err=call(["--plan-owned-test-file-go-v1",source],f"private-{language}",
                        {**common,"SEMIO_TEST_FILE_GO_PLANNER":str(candidate)},input=request)
    assert result["status"]==0 and not result["expired"],err.read_text()
    document=json.loads(out.read_bytes()); plan=document.get("plan",document)
    assert len(plan["files"])==1 and plan["files"][0]["file"]==relative
    assert plan["files"][0]["selection"]["program"]=="go",plan
    control,out,err=call(["--repo",source,f"--lang={language}","test-file","--dry-run","--json","--",relative],
                         f"dry-run-{language}",common)
    assert control["status"]==0 and json.loads(out.read_bytes())==plan,err.read_text()
    assert "test_file_plan::try_run" in err.read_text() and "cli.native.served" in err.read_text(),err.read_text()
    if os.environ.get("SEMIO_TEST_GO_OUTER_HELD_EXECUTE")=="1":
        executed,out,err=call(["--repo",source,f"--lang={language}","test-file","--json","--",relative],
                               f"run-{language}",common,timeout=120)
        assert executed["status"]==0 and not executed["expired"],err.read_text()
        assert "test-file.native-go.outer-plan.served" in err.read_text()
        assert json.loads(out.read_bytes())["status"]=="passed"
