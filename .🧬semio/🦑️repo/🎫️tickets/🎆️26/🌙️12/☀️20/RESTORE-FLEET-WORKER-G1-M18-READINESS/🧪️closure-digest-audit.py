from pathlib import Path
import re
import subprocess

root = Path(__file__).parent
note = (root / "📝️held-back-unlocated.md").read_text()
wanted = sorted(set(re.findall(r"\| `[^`]+` \| `([0-9a-f]{64})`", note)))
files = sorted(Path(".cache/f/closure-content").glob("*.json")) + sorted(Path(".cache/f/closure-graph").glob("*.json"))
found = {}
for start in range(0, len(files), 100):
    batch = files[start:start + 100]
    result = subprocess.run(["rg", "-l", "--fixed-strings", "--file", "-", "--"] + [str(p) for p in batch], input="\n".join(wanted) + "\n", capture_output=True, text=True, timeout=60)
    if result.returncode not in (0, 1):
        raise RuntimeError("search failed: " + result.stderr[:300])
    for name in result.stdout.splitlines():
        data = Path(name).read_bytes()
        for digest in wanted:
            if digest.encode("ascii") in data:
                found.setdefault(digest, []).append(name)
    print("checked", min(start + len(batch), len(files)), "of", len(files), "matches", len(found), flush=True)
for digest, names in sorted(found.items()):
    print("MATCH", digest, len(names), *names[:3], flush=True)
print("complete", len(files), "files", len(found), "matching digests", flush=True)
