from collections import Counter
import json
import os
from pathlib import Path
import subprocess
import sys

root = Path.home() / ".local/share/semio/replica-recovery"
paths = [
    root / "g1-m12-20261227-git-index-0625/index",
    root / "g1-m12-20261227-index-f283e3ad3fbe16c1",
]
if len(sys.argv) > 1:
    assert len(sys.argv) == 3
    paths = [root / name for name in sys.argv[1:]]
processes = [
    subprocess.Popen(["repo", "tools", "exec", "--light", "git", "--", "ls-files", "--stage", "-v", "-z", "--sparse"], env={**os.environ, "GIT_INDEX_FILE": str(path), "GIT_OPTIONAL_LOCKS": "0"}, stdout=subprocess.PIPE)
    for path in paths
]

def entries(process):
    pending = b""
    while chunk := process.stdout.read(65536):
        values = (pending + chunk).split(b"\0")
        pending = values.pop()
        for row in values:
            meta, name = row.split(b"\t", 1)
            yield (name, meta.rsplit(b" ", 1)[1]), meta
    assert not pending
    assert process.wait() == 0

def compare(left, right):
    a, b = next(left, None), next(right, None)
    stats = Counter()
    samples = []
    while a is not None or b is not None:
        if b is None or (a is not None and a[0] < b[0]):
            kind, key = "removed", a[0]
            a = next(left, None)
        elif a is None or b[0] < a[0]:
            kind, key = "added", b[0]
            b = next(right, None)
        else:
            kind, key = ("equal" if a[1] == b[1] else "changed"), a[0]
            a, b = next(left, None), next(right, None)
        stats[kind] += 1
        if kind != "equal" and len(samples) < 40:
            samples.append([kind, os.fsdecode(key[0]), key[1].decode()])
    return stats, samples

try:
    stats, samples = compare(*(entries(process) for process in processes))
    print(json.dumps({"stagedEntries":stats, "samples":samples}, ensure_ascii=False))
finally:
    for process in processes:
        if process.poll() is None:
            process.terminate()
            process.wait()
