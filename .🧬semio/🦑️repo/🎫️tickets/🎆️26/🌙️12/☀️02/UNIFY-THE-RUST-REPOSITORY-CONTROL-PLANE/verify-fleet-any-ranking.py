"""🎯 Compare the launcher-bound fleet placement worker with a UTF-16 Python oracle."""
from pathlib import Path
import json
import subprocess
import sys

binary,fixture,checkout_schema=map(Path,sys.argv[1:4])
schema=json.loads(checkout_schema.read_bytes())
limit=schema["policy"]["limits"]["maximumCandidates"]
cases=json.loads(fixture.read_bytes())
for case in cases:
    ready=case["ready"]
    capability,minimum=case["capability"],case["headroomMegabytes"]
    expected=[row["origin"] for row in sorted(
        (row for row in ready if not row.get("claimed",False)
         and ("capabilities" not in row or capability in row["capabilities"])
         and ("headroomMegabytes" not in row or row["headroomMegabytes"]>=minimum)),
        key=lambda row:(-int(row.get("loadPreferred",False)),-row.get("headroomMegabytes",0),
                        row["origin"].encode("utf-16-be")),
    )[:limit]]
    assert expected==case["expected"],case
    request={"version":1,"capability":capability,"headroomMegabytes":minimum,"ready":ready}
    result=subprocess.run([binary,"--rank-fleet-workers-v1"],input=json.dumps(request).encode(),capture_output=True,timeout=8)
    assert result.returncode==0,(case["id"],result.returncode,result.stderr.decode(errors="replace")[-2000:])
    assert json.loads(result.stdout)=={"version":1,"workers":expected},case
print(json.dumps({"independentRankings":len(cases)}))
