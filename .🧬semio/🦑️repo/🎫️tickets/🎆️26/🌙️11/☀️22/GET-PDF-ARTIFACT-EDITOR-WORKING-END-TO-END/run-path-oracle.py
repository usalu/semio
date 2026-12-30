import json,os
from pathlib import Path
f=json.loads(Path(__file__).with_name("run-path-cases.json").read_text())
for c in f["cases"]:
    expected=os.path.join("workspace",".cache","f","runs") if c["placement"]!="explicit" else os.path.join("state","f","runs")
    assert expected==c["expected"].replace("/",os.sep),c["id"]
print(f"filesystem path oracle: {len(f['cases'])} cases passed")
