"""⏱️ Benchmark equivalent ticket and interaction listings from two verified releases."""
from contextlib import ExitStack, nullcontext
from hashlib import file_digest,sha256
from importlib.util import module_from_spec, spec_from_file_location
import json
import os
from pathlib import Path
from statistics import median
import shutil
import subprocess
import sys
import time
from tempfile import TemporaryDirectory

sys.dont_write_bytecode=True
loader=spec_from_file_location("public_qualification",Path(__file__).with_name("held-public-qualification.py"))
contract=module_from_spec(loader)
loader.loader.exec_module(contract)
producer_logs = [Path(log) for log in sys.argv[1:3]]
if "--wait" in sys.argv[3:]:
    for log in producer_logs:
        contract.wait_for_run(log)
releases=[contract.qualification(log,frozen=True) for log in producer_logs]
env={**os.environ,"SEMIO_LANGUAGE":"en"}
for variable in ("SEMIO_REPO_PROFILE","SEMIO_RUNTIME","SEMIO_REPO_SEAL","SEMIO_RUN_ID","SEMIO_RUN_DIRECTORY"):
    env.pop(variable,None)
def identity(path):
    if not path.is_file():
        return None
    with path.open("rb") as stream:
        return file_digest(stream,"sha256").hexdigest()

def ticket_index(root):
    identifier=0xcbf29ce484222325
    for byte in os.fsencode(root):
        identifier=((identifier^byte)*0x100000001b3)&((1<<64)-1)
    return Path("t")/f"tickets-{identifier:016x}.json"

version_arg=next((arg.split("=",1)[1] for arg in sys.argv[3:] if arg.startswith("--index-versions=")),None)
expected_versions=list(map(int,version_arg.split(","))) if version_arg else None
state=Path(__file__).parent.resolve()/"🗑️generated"
data=TemporaryDirectory(dir=state,prefix="paired-index-") if expected_versions else nullcontext(None)
with data as directory, ExitStack() as cleanup:
    if expected_versions:
        assert len(expected_versions)==len(releases)
        assert len(str(state).encode("utf-16-le"))//2<=120, state
        relative=ticket_index(Path.cwd())
        live=Path(".cache")/relative
        observation=identity(live)
        output=state/relative
        output.parent.mkdir()
        cleanup.callback(shutil.rmtree,output.parent)
        env["SEMIO_MACHINE_STATE_DIRECTORY"]=str(state)
        private=[Path(directory)/str(slot) for slot in range(len(releases))]
        for path in private:
            path.write_text('{"version":0,"days":[]}',encoding="utf-8")

    def invoke(slot,verb):
        if expected_versions:
            private[slot].rename(output)
        try:
            began=time.perf_counter_ns()
            reply=subprocess.run([releases[slot][0],verb,"list","--language=en"],env=env,
                                 capture_output=True,timeout=30,check=True)
            return reply,(time.perf_counter_ns()-began)/1e6
        finally:
            if expected_versions:
                output.rename(private[slot])

    if expected_versions:
        for slot in range(len(releases)):
            invoke(slot,"ticket")
        assert [json.loads(path.read_bytes())["version"] for path in private]==expected_versions
    for verb in ("ticket","interaction"):
        duration=[[],[]]
        content=[[],[]]
        for iteration in range(20):
            for slot in ((0,1) if iteration%2==0 else (1,0)):
                reply,elapsed=invoke(slot,verb)
                duration[slot].append(elapsed)
                assert reply.stdout
                content[slot].append(sha256(reply.stdout).hexdigest())
        print(json.dumps({"command":verb+" list","p50ms":[round(median(track),2) for track in duration],
                          "matchingPairs":sum(a==b for a,b in zip(*content,strict=True)),
                          "stableIdentities":[len(set(track)) for track in content]}),flush=True)
    if expected_versions:
        assert [json.loads(path.read_bytes())["version"] for path in private]==expected_versions
        print(json.dumps({"isolatedIndexVersions":expected_versions,"liveIndexUnchanged":identity(live)==observation}))
for command,(binary,digest) in zip(sys.argv[1:3],releases,strict=True):
    assert contract.qualification(Path(command),frozen=True)==(binary,digest)
