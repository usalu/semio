from collections import Counter
from hashlib import sha256
from pathlib import Path
import json
import re

root = Path.cwd()
ticket = Path(__file__).parent
store = Path("/Volumes/semio-store/v1/blobs")
lost = (root / ".cache/f/lost").resolve()
rows = json.loads((root / ".cache/f/conflicts.json").read_text())["conflicts"]
counts = Counter()
unverified = []


def matches(path, digest):
    try:
        with path.open("rb") as source:
            hashed = sha256()
            for block in iter(lambda: source.read(1024 * 1024), b""):
                hashed.update(block)
        return hashed.hexdigest() == digest
    except OSError:
        return False


selected = [row for row in rows if row.get("kept")]
for index, row in enumerate(selected, 1):
    digest = row.get("loserSha256", "")
    if not re.fullmatch(r"[0-9a-f]{64}", digest):
        counts["invalid-digest"] += 1
        unverified.append((row.get("path", "?"), digest, "invalid digest"))
        continue
    kept = Path(row["kept"]).resolve()
    if kept.is_relative_to(lost) and matches(kept, digest):
        counts["kept"] += 1
    elif matches(store / digest[:2] / digest, digest):
        counts["store"] += 1
    else:
        counts["unverified"] += 1
        unverified.append((row.get("path", "?"), digest, "neither checked location matched"))
    if index % 25 == 0:
        print(f"Checked {index}/{len(selected)} conflict records", flush=True)

lines = ["# Referenced Conflict Versions", "", "Read-only check of the bounded local conflict ledger. Each kept path was hashed if it remained under the local lost directory; otherwise the matching content-addressed fleet blob was read and hashed. Missing or inaccessible files are unverified, not proof of deletion. The ledger contains at most 1,000 records and is not a complete worktree audit.", "", f"Checked {len(selected)} records: {dict(counts)}.", ""]
if unverified:
    lines.extend(["| Path | SHA-256 | Result |", "| --- | --- | --- |"])
    lines.extend(f"| `{path.replace('|', chr(92) + '|')}` | `{digest}` | {reason} |" for path, digest, reason in unverified)
(ticket / "conflict-audit-1606.md").write_text("\n".join(lines) + "\n", encoding="utf-8")
print(dict(counts), flush=True)
