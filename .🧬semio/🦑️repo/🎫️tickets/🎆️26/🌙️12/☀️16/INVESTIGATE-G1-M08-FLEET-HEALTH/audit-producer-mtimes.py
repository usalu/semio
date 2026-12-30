from datetime import datetime, timezone
from pathlib import Path
import json
import os

ticket = Path(__file__).parent
data = json.loads(Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️taxonomy.json").read_text())
start = datetime(2026, 12, 20, 19, 7, 8, tzinfo=timezone.utc).timestamp()
end = datetime(2026, 12, 20, 19, 9, 14, tzinfo=timezone.utc).timestamp()
found = {}
missing = []
for name, producer in data["generatorContracts"].items():
    for root in producer.get("outputRoots", []):
        path = Path(root.get("path", ""))
        if any(c in str(path) for c in "*?["):
            missing.append((name, str(path), "pattern"))
            continue
        if not path.exists():
            missing.append((name, str(path), "missing"))
            continue
        candidates = [path] if path.is_file() else (Path(directory) / file for directory, _, files in os.walk(path, followlinks=False) for file in files)
        for file in candidates:
            try:
                if file.is_symlink() or not file.is_file():
                    continue
                stamp = file.stat().st_mtime
                if start <= stamp <= end:
                    found.setdefault(str(file), []).append(name)
            except OSError:
                missing.append((name, str(file), "unreadable"))
lines = ["# Producer Output Mtime Audit", "", "Read-only scan of the current taxonomy producer output roots for file modification times during the cancelled Cargo probe (19:07:08–19:09:14 UTC, 20 December). Modification time is not provenance: another actor may write the same file, a writer may preserve timestamps, and files deleted or moved during the interval are not found. Missing, patterned or unreadable roots are listed; this scan cannot prove no shared work was affected.", "", f"Candidate files: {len(found)}; roots or entries not checked: {len(missing)}.", "", "| Candidate | Producers |", "| --- | --- |"]
for name, owners in sorted(found.items()):
    lines.append(f"| `{name.replace('|', '&#124;')}` | {', '.join(owners)} |")
lines.extend(["", "| Unchecked path | Producer | Reason |", "| --- | --- | --- |"])
for owner, path, reason in missing:
    lines.append(f"| `{path.replace('|', '&#124;')}` | {owner} | {reason} |")
(ticket / "producer-output-mtime-audit.md").write_text("\n".join(lines)+"\n")
print(f"Candidate files {len(found)}; unchecked {len(missing)}.", flush=True)
