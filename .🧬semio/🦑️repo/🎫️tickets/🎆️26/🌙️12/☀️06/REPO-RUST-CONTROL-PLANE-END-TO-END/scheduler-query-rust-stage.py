"""🧾 Wait for the selected release's scheduler archive before requesting a component grant."""
import json
from pathlib import Path
import subprocess
import sys
import time

lane=Path(sys.argv[1]).resolve(strict=True)
producer=Path(sys.argv[2]).resolve(strict=True)
compiler,sdk=map(str,sys.argv[3:5])
name="semio_framework_repo_scheduler_command"
def archive_is_here(path,lane,name):
    return path.is_file() and lane in path.resolve().parents and path.name=="lib"+name+"-"+path.parent.parent.name+".rmeta"

with (producer/"output.log").open(encoding="utf-8",errors="replace") as log:
    candidate=None
    while candidate is None:
        line=log.readline()
        if not line:
            state=json.loads((producer/"run.json").read_bytes())["state"]
            if state not in ("running","started"):
                raise RuntimeError("Producer settled before scheduler archive admission")
            time.sleep(2)
            continue
        if not line.startswith('{"reason":"compiler-artifact"') or name not in line:
            continue
        row=json.loads(line)
        if row.get("target",{}).get("name")!=name:
            continue
        for filename in row["filenames"]:
            artifact=Path(filename)
            if artifact.name.endswith(".rmeta") and archive_is_here(artifact,lane,name):
                candidate=artifact
                break
probe=Path(__file__).with_name("scheduler-query-rust-probe.py")
print(json.dumps({"admitted_archive":candidate.name}),flush=True)
subprocess.run(["repo","capacity","run","--memory=768","--jobs=1","--","repo","tools","exec","--light","python","--",str(probe),str(lane),compiler,sdk],check=True)
