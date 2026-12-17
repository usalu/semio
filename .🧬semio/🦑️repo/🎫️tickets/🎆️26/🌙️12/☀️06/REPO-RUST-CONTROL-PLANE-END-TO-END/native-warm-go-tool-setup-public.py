"""🧪 Verify the public Go warm setup route of one retained signed frontend."""
from hashlib import file_digest
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import time

binary=Path(sys.argv[1]).resolve(strict=True)
expected=sys.argv[2]
assert re.fullmatch(r"[a-f0-9]{64}",expected)
def digest():
    with binary.open("rb") as stream:
        return file_digest(stream,"sha256").hexdigest()
assert digest()==expected
env={**os.environ,"CARGO_NET_OFFLINE":"true","SEMIO_FLEET_FETCH":"off","SEMIO_REPO_PROFILE":"json"}
for key in ("SEMIO_RUNTIME","SEMIO_REPO_SEAL","SEMIO_KILL_LEDGER","SEMIO_RUN_ID","SEMIO_RUN_DIRECTORY","SEMIO_TOOL_SETUP_WARM_SCOPE"):
    env.pop(key,None)
for language,heading in (("en","Setting up 1 pinned tool(s)."),("de","Richte 1 gepinnte(s) Werkzeug(e) ein.")):
    settings=env if language=="en" else {**env,"SEMIO_TOOL_SETUP_WARM_SCOPE":"required"}
    started=time.perf_counter_ns()
    run=subprocess.run([binary,"tools","setup","toolchains","go","--tool=semio",f"--language={language}"],
                       env=settings,capture_output=True,encoding="utf-8",timeout=30)
    elapsed=round((time.perf_counter_ns()-started)/1e6,2)
    stdout=run.stdout.splitlines()
    report=[line for line in stdout if line.startswith("go ") and "was verified" in line]
    assert run.returncode==0 and stdout.count(heading)==1 and len(report)==1, (language,run.returncode,heading in stdout)
    current=re.fullmatch(r"go ([0-9.]+) was verified ([0-9]+) min ago and its receipt is current; not verified again\. / go \1 wurde vor \2 min geprüft und sein Beleg ist aktuell; wird nicht erneut geprüft\.",report[0])
    assert current is not None, language
    trace,=[json.loads(line) for line in run.stderr.splitlines() if line.startswith("{") and '"rows"' in line]
    phases={row["phase"]:row.get("detail") for row in trace["rows"]}
    assert phases.get("tools.setup.native-warm.served")=="go", (language,list(phases))
    assert not any(key.startswith(("door.capacity","spawn.","cli.script","implementation.","dependencies.open")) for key in phases), (language,list(phases))
    print(json.dumps({"language":language,"pin":current[1],"elapsed_ms":elapsed,"native":True}),flush=True)
invalid=subprocess.run([binary,"tools","setup","toolchains","go","--tool=semio","--language=en"],
                       env={**env,"SEMIO_TOOL_SETUP_WARM_SCOPE":"all"},capture_output=True,encoding="utf-8",timeout=300)
assert invalid.returncode!=0, invalid.returncode
assert "Closed tool setup warm scope required" in invalid.stdout+invalid.stderr
assert "tools.setup.native-warm.served" not in invalid.stderr
print(json.dumps({"invalid_scope_exit":invalid.returncode,"managed_diagnostic":True}),flush=True)
assert digest()==expected
