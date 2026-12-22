import hashlib
import json
import re
import subprocess
import sys
from pathlib import Path

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
report = (ticket / "remote-availability-recheck.md").read_text()
wanted = set(re.findall(r"\| ([0-9a-f]{64}) \| none found \|", report))
conflicts = json.loads((generated / "conflicts-0227.json").read_text())
targets = {row["loserSha256"]: row for row in conflicts if row["loserSha256"] in wanted and not row["path"].startswith(".git/")}
sizes = {row["loserBytes"] for row in targets.values()}
command = ["repo", "tools", "exec", "--light", "git", "--", "cat-file", "--batch-all-objects", "--batch-check=%(objectname) %(objecttype) %(objectsize)"]
process = subprocess.Popen(command, stdout=subprocess.PIPE)
candidates = []
seen = 0
try:
    for line in process.stdout:
        parts = line.split()
        if len(parts) != 3 or len(parts[0]) != 40 or parts[1] != b"blob" or not parts[2].isdigit():
            continue
        seen += 1
        if int(parts[2]) in sizes:
            candidates.append(parts[0].decode("ascii"))
        if seen % 250000 == 0:
            print(f"examined {seen} blobs, {len(candidates)} size candidates", flush=True)
    if process.wait() != 0:
        raise RuntimeError("object enumeration failed")
    print(f"examined {seen} blobs, checking {len(candidates)} size candidates", flush=True)
    command = ["repo", "tools", "exec", "--light", "git", "--", "cat-file", "--batch"]
    process = subprocess.Popen(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE)
    results = []
    for index, oid in enumerate(candidates, 1):
        process.stdin.write((oid + "\n").encode())
        process.stdin.flush()
        while True:
            header = process.stdout.readline()
            if not header:
                raise RuntimeError("object batch ended early")
            parts = header.split()
            if len(parts) == 3 and parts[0].decode(errors="replace") == oid and parts[1] == b"blob" and parts[2].isdigit():
                break
        size = int(parts[2])
        data = process.stdout.read(size)
        if len(data) != size or process.stdout.read(1) != b"\n":
            raise RuntimeError("incomplete object")
        digest = hashlib.sha256(data).hexdigest()
        if digest in targets:
            results.append({"sha256": digest, "oid": oid, "bytes": size, "path": targets[digest]["path"]})
        if index % 100 == 0:
            print(f"checked {index}/{len(candidates)} candidates, {len(results)} matches", flush=True)
    process.stdin.close()
    for _ in process.stdout:
        pass
    if process.wait() != 0:
        raise RuntimeError("object reads failed")
    result = {"examinedBlobs": seen, "sizeCandidates": len(candidates), "targets": len(targets), "matches": results}
    with (generated / "unreachable-blob-search.json").open("x") as output:
        json.dump(result, output, ensure_ascii=False)
    print(json.dumps(result, ensure_ascii=False), flush=True)
except BaseException:
    process.terminate()
    process.wait()
    raise
