"""🔎 Recover only hash-verified missing EN 1993 case arrays."""
import argparse
import hashlib
import json
from pathlib import Path

parser = argparse.ArgumentParser()
parser.add_argument("--apply", action="store_true")
args = parser.parse_args()
root = next(Path(".").glob("*s/*plugins/*norm/*artifacts/*en1993/*standards/*1/*subsets/*any/*tests/*fixtures"))
rows = json.loads(Path(".cache/f/conflicts.json").read_text())["conflicts"]
by_path = {}
for row in rows:
    if row.get("retrievable") and row.get("loserSha256"):
        by_path.setdefault(row["path"], []).append(row)
repaired, blocked = [], []
for path in root.rglob("*.json"):
    if not path.name.endswith((".before.json", ".after.json")):
        continue
    try:
        original = path.read_bytes()
        live = json.loads(original)
    except (OSError, ValueError):
        continue
    if not isinstance(live, dict) or not {"loadCases", "members", "materials"} <= live.keys() or "cases" in live:
        continue
    matched = False
    for row in reversed(by_path.get(str(path), [])):
        sha = row["loserSha256"]
        candidates = [Path("/Volumes/semio-store/v1/blobs") / sha[:2] / sha]
        if row.get("winnerHlc"):
            candidates.insert(0, Path(".cache/f/lost") / row["winnerHlc"] / path)
        for candidate in candidates:
            try:
                content = candidate.read_bytes()
                if hashlib.sha256(content).hexdigest() != sha:
                    continue
                old = json.loads(content)
            except (OSError, ValueError):
                continue
            if not isinstance(old, dict) or old.get("cases") != []:
                continue
            del old["cases"]
            if old != live:
                continue
            if path.read_bytes() != original:
                blocked.append((str(path), "changed during inspection"))
                matched = True
                break
            if args.apply:
                position = original.index(b"{") + 1
                insertion = b'\n  "cases": [],' if b"\n" in original[:10] else b'"cases":[],'
                path.write_bytes(original[:position] + insertion + original[position:])
            repaired.append(str(path))
            matched = True
            break
        if matched:
            break
    if not matched:
        blocked.append((str(path), "no matching hash-verified retained document"))
print("applied" if args.apply else "eligible", len(repaired), "blocked", len(blocked))
for path in repaired:
    print("MATCH", path)
for path, reason in blocked:
    print("BLOCKED", reason, path)
