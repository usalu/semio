from hashlib import sha256
from pathlib import Path
import json
import time

origin = Path("/Volumes/semio-store/v1/origins/g1-server")
head_file = origin / "head.json"
captured = head_file.read_bytes()
head = json.loads(captured)
latest = {}
cutoff = int((time.time() - 3 * 3600) * 1000)
for i in range(head["segment"] - 19, head["segment"] + 1):
    segment = origin / "segments" / f"{i:012d}.jsonl"
    if not segment.exists() and i < head["segment"]:
        continue
    with segment.open("rb") as stream:
        raw = stream.read(head["bytes"]) if i == head["segment"] else stream.read()
    assert not raw or raw.endswith(b"\n")
    for line in raw.splitlines():
        obj = json.loads(line)
        path = obj.get("path", "")
        hlc = obj.get("hlc", "")
        if not path.startswith("✏️s/🔌️plugins/📕️norm/") or not hlc or int(hlc.split("-")[0]) < cutoff:
            continue
        if path not in latest or latest[path]["hlc"] < hlc:
            latest[path] = obj
print("Sampled coordinator head", head["segment"], head["bytes"], "Norm paths within 3h", len(latest))
matches = 0
for name, row in sorted(latest.items()):
    path = Path(name)
    if row["operation"] == "put" and path.is_file() and sha256(path.read_bytes()).hexdigest() == row["sha256"]:
        matches += 1
        continue
    if row["operation"] in ("remove", "delete") and not path.exists():
        matches += 1
        continue
    print("Differs", row["hlc"], row["operation"], name, row.get("sha256"))
print("Matches", matches, "differences", len(latest)-matches, "head stable", head_file.read_bytes()==captured)
