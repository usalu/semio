"""🧾 Compare every available held-store receipt with its pinned batch."""
from collections import Counter
import json
from pathlib import Path
import runpy
import sys

reader = runpy.run_path(str(Path(__file__).with_name("held-blob-presence.py")))
mode=sys.argv[1:]
if mode not in ([],["--sha256"]):
    raise ValueError("invalid digest summary mode")
verify=bool(mode)
expected=reader["requirements"]()
if not verify:
    expected.sort()
batch = reader["BATCH"]
output=reader["OBSERVATION"]/("blob-sha256" if verify else "blob-presence-digest")
allowed=reader["STATUSES"]-{"present"}|{"verified","digest-mismatch"} if verify else reader["STATUSES"]
observed = Counter()
byte_counts = Counter()
completed=[]
partial={}
for number in range((len(expected)+batch-1)//batch):
    file=output/f"{number:03d}.json"
    wanted=expected[number*batch:(number+1)*batch]
    try:
        rows=json.loads(file.read_bytes())
    except FileNotFoundError:
        if not verify:
            continue
        rows=[]
        for start,scope in reader["content_groups"](wanted):
            part=output/"parts"/f"{number:03d}-{start:03d}.json"
            try:
                checked=json.loads(part.read_bytes())
            except FileNotFoundError:
                continue
            reader["checked_rows"](checked,scope,allowed)
            rows.extend(checked)
        if rows:
            partial[number]=len(rows)
    else:
        reader["checked_rows"](rows,wanted,allowed)
        completed.append(number)
    for row in rows:
        observed[row["status"]]+=1
        byte_counts[row["status"]]+=row["bytes"]
print(json.dumps({"completedBatches":len(completed),"missingBatches":sorted(set(range((len(expected)+batch-1)//batch))-set(completed)),
                  "partial":partial,"expectedFiles":len(expected),"status":observed,"bytes":byte_counts}))
