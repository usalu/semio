from pathlib import Path
from hashlib import sha256
import json, re
root = Path.cwd()
ticket = Path(__file__).parent
report = ticket / "conflict-audit-1606.md"
targets = set(re.findall(r"\| `[^`]+` \| `([0-9a-f]{64})` \|", report.read_text()))
rows = json.loads((root / ".cache/f/conflicts.json").read_text())["conflicts"]
sizes = {r.get("loserBytes") for r in rows if r.get("loserSha256") in targets}
found = {}
count = 0
for path in (root / ".cache/f/lost").rglob("*"):
    try:
        if not path.is_file() or path.stat().st_size not in sizes:
            continue
        h = sha256()
        with path.open("rb") as f:
            for block in iter(lambda: f.read(1024 * 1024), b""):
                h.update(block)
        count += 1
        if h.hexdigest() in targets:
            found.setdefault(h.hexdigest(), []).append(str(path))
    except OSError:
        pass
lines = ["# Additional Lost-Directory Search", "", f"Hashed {count} files of matching sizes under the local lost directory.", ""]
for digest in sorted(targets):
    lines.append(f"- `{digest}`: {found.get(digest, [])}")
(ticket / "conflict-search.md").write_text("\n".join(lines) + "\n")
print(f"Checked {count} candidates; matched {len(found)} of {len(targets)} digests.", flush=True)
