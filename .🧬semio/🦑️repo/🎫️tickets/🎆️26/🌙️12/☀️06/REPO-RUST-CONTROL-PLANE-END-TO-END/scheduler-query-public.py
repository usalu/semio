"""🗓️ Exercises a receipt-bound scheduler reader with an isolated checkpoint and journal."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time

root=Path(__file__).parent.resolve()
binary=Path(sys.argv[1]).resolve()
if len(sys.argv)>2:
    with binary.open("rb") as stream:
        assert hashlib.file_digest(stream,"sha256").hexdigest()==sys.argv[2]
fixture_path=Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🧪️tests/📸️native-status/query-lifecycle.json")
fixture=json.loads(fixture_path.read_bytes())
with tempfile.TemporaryDirectory(dir=root/"🗑️generated",prefix="qs-") as directory:
    state=Path(directory)
    events=fixture["events"]
    now=time.time_ns()//1_000_000
    for event in events:
        event["at"]+=now-fixture["now"]
        process=event.get("request",{}).get("process")
        if process:
            process["pid"]=2147483000
    journal=state/"log.ndjson"
    journal.write_text("".join(json.dumps({"n":index,"e":event})+"\n" for index,event in enumerate(events,1)),encoding="utf-8")
    initial=hashlib.sha256(journal.read_bytes()).hexdigest()
    env={**os.environ,"SEMIO_SCHEDULER_DIRECTORY":str(state),"SEMIO_REPO_PROFILE":"json"}
    for k in ("SEMIO_SEALED_PARTITION_PIN","SEMIO_SEALED_PARTITION_ROOT","SEMIO_SEALED_PARTITION_DIGEST","SEMIO_SEALED_DOOR_DIGEST","SEMIO_RUNTIME","SEMIO_REPO_SEAL"):
        env.pop(k,None)
    args=["scheduler","status","--json"] if "--scheduler" in sys.argv[3:] else ["fleet","status","--section=scheduler","--json"]
    result=subprocess.run([binary,*args,"--language=en"],env=env,capture_output=True,timeout=40,check=True)
    data=json.loads(result.stdout)
    for field in ("sections","scheduler","facts","scheduler"):
        if field in data:
            data=data[field]
    if "jobs" in data and isinstance(data["jobs"],list):
        recent=data["jobs"]
        data={"running":[row for row in recent if "position" not in row],"queued":[row for row in recent if "position" in row]}
    assert isinstance(data["running"],list) and isinstance(data["queued"],list)
    projection={field:[row["key"] for row in data[field]] for field in ("running","queued")}
    unchanged=hashlib.sha256(journal.read_bytes()).hexdigest()==initial and [file.name for file in state.iterdir()]==["log.ndjson"]
    print(json.dumps({"projection":projection,"expected":{key:fixture["expected"][key] for key in ("running","queued")},"journalUnchanged":unchanged}),flush=True)
    assert unchanged
    assert projection=={key:fixture["expected"][key] for key in ("running","queued")}
