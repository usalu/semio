from pathlib import Path
import datetime, difflib, hashlib, json
root = Path.cwd()
ticket = Path(__file__).resolve().parent
listing = json.loads((ticket / "🗑️generated/conflicts.json").read_text())
since = int(datetime.datetime(2026, 12, 20, 3, 25, 33, tzinfo=datetime.timezone.utc).timestamp() * 1000)
rows = [x for x in listing if x.get("winnerOrigin") in ("g1-m12", "m12") and x.get("loserOrigin") not in ("g1-m12", "m12") and not x.get("retrievable") and x.get("atMs", 0) >= since]
needed = {x["loserSha256"] for x in rows}
retained = {}
for path in (root / ".cache/f/lost").rglob("*"):
    if not path.is_file():
        continue
    try:
        data = path.read_bytes()
    except OSError:
        continue
    digest = hashlib.sha256(data).hexdigest()
    if digest in needed:
        retained.setdefault(digest, []).append(path)
lines = ["# Retained Remote Versions: Comparison", "", "Read-only point-in-time comparison. Different bytes do not prove which version should win or whether its intent is implemented elsewhere.", "", "| Remote origin | Path | Retained | Current relation | Line changes |", "| --- | --- | --- | --- | --- |"]
for row in sorted(rows, key=lambda x: x["atMs"], reverse=True):
    paths = retained.get(row["loserSha256"], [])
    current = root / row["path"]
    relation, changes = "missing", "—"
    if paths and current.is_file():
        try:
            old, new = paths[0].read_bytes(), current.read_bytes()
            digest = hashlib.sha256(new).hexdigest()
            relation = "same as retained" if digest == row["loserSha256"] else ("recorded winner" if digest == row.get("winnerSha256") else "later or different")
            if len(old) + len(new) < 1000000:
                a, b = old.decode("utf8").splitlines(), new.decode("utf8").splitlines()
                ops = difflib.SequenceMatcher(None, a, b).get_opcodes()
                removed = sum(j-i for op,i,j,k,l in ops if op in ("replace", "delete"))
                added = sum(l-k for op,i,j,k,l in ops if op in ("replace", "insert"))
                changes = f"-{removed} +{added}"
        except (OSError, UnicodeError):
            relation = "unreadable"
    kept = str(paths[0].relative_to(root)) if paths else "not found"
    lines.append(f"| {row['loserOrigin']} | `{row['path']}` | `{kept}` | {relation} | {changes} |")
lines.extend(["", f"Rows: {len(rows)}; retained hashes found: {len(needed.intersection(retained))} of {len(needed)}.", "This does not acknowledge, restore, or resolve any conflict.", ""])
report = ticket / "remote-retained-comparison.md"
with report.open("x") as out:
    out.write("\n".join(lines))
print(f"wrote {report}; {len(rows)} rows; {len(needed.intersection(retained))}/{len(needed)} retained hashes")
