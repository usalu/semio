from collections import defaultdict
from pathlib import Path
import hashlib
import os
os.environ.update({"GIT_OPTIONAL_LOCKS": "0", "GIT_NO_LAZY_FETCH": "1", "GIT_TERMINAL_PROMPT": "0"})
import re
import subprocess

ticket = Path(__file__).parent
pairs = re.findall(r"\| `([^`]+)` \| `([0-9a-f]{64})`", (ticket / "📝️held-back-unlocated.md").read_text())
targets = defaultdict(set)
for path, digest in pairs:
    targets[path].add(digest)
matches = []
incomplete = []
for index, (path, digests) in enumerate(targets.items(), 1):
    print(f"Checking history {index}/{len(targets)}: {path}", flush=True)
    try:
        log = subprocess.run(["git", "--no-optional-locks", "log", "--all", "--format=%H", "--", path], capture_output=True, timeout=180)
        if log.returncode:
            incomplete.append((path, "history unavailable"))
            continue
        commits = log.stdout.decode("ascii").splitlines()
        for commit in commits:
            blob = subprocess.run(["git", "--no-optional-locks", "cat-file", "blob", f"{commit}:{path}"], capture_output=True, timeout=15)
            if blob.returncode:
                continue
            digest = hashlib.sha256(blob.stdout).hexdigest()
            if digest in digests:
                matches.append((path, digest, commit))
                digests.remove(digest)
                if not digests:
                    break
    except (OSError, subprocess.TimeoutExpired) as error:
        incomplete.append((path, type(error).__name__))
print("matches", matches, flush=True)
print("incomplete", incomplete, flush=True)
print("remaining", sum(map(len, targets.values())), flush=True)
