from pathlib import Path
import hashlib
import json
import os
import re
import statistics
import subprocess
import sys

root=next(parent for parent in Path(__file__).resolve().parents if (parent/"Cargo.toml").is_file())
fixture=root/"🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/🧪️tests/🔬️unit/🧫️task-filter.json"
data=json.loads(fixture.read_text())
for case in data["cases"]:
    for query in case["queries"]:
        wanted=query["text"].lower()
        expected=[f"task-{i:05}" for i in range(case["count"]) if wanted in f"ärger-{i:05}"]
        assert expected==query["ids"]
print("independent Python Unicode oracle:",len(data["cases"]),"record sizes, 6 exact ID sets passed")
if len(sys.argv)>1:
    binary=Path(sys.argv[1]).resolve()
    env=dict(os.environ,CARGO_MANIFEST_DIR=str(root/"🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/🧪️tests/🏛️laws/📦️packages/🦀️rust"))
    samples=[]
    for _ in range(7):
        result=subprocess.run([binary,"retained_task_filter_reports_exact_ids_and_key_timings","--nocapture"],cwd="/private/tmp",env=env,capture_output=True,text=True,timeout=60)
        assert result.returncode==0,result.stderr
        rows=re.findall(r"count=(\d+) microseconds=\[([^]]+)\]",result.stderr)
        assert len(rows)==2
        samples.append({n:[int(x) for x in text.split(", ")] for n,text in rows})
    medians={n:[statistics.median(s[n][i] for s in samples) for i in range(3)] for n in ("1000","10000")}
    print(json.dumps({"binarySha256":hashlib.sha256(binary.read_bytes()).hexdigest(),"samples":samples,"medianMicroseconds":medians},indent=2))
