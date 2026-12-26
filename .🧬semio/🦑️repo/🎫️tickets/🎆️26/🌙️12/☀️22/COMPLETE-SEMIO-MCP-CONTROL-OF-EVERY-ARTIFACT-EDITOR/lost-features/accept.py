#!/usr/bin/env python3
"""⚖️ Records findings of the last scan as judged, always with the reason: python3 accept.py <scope label: framework|s|hub>
"<reason>" (--name <name>... | --file <part of a path>... | --all). Written to accepted.json, which freeze-check.py reads."""
import json, pathlib, sys

here = pathlib.Path(__file__).resolve().parent
arguments = sys.argv[1:]
if len(arguments) < 3 or not arguments[1].strip() or arguments[2] not in ("--name", "--file", "--all"):
    sys.exit(__doc__)
label, reason, how, wanted = arguments[0], arguments[1], arguments[2], arguments[3:]
report = json.loads((here.parent / f"🗑️generated/lost-features/{label}.json").read_text())
path = here / "accepted.json"
accepted = json.loads(path.read_text()) if path.exists() else {}
entry = accepted.setdefault(label, {"names": {}, "lines": {}, "why": {}})
names = [name for name in report["names"] if how == "--all" or how == "--name" and name.lstrip('"') in wanted or how == "--file" and any(part in file for part in wanted for file in report["names"][name]["files"])]
for name in names:
    entry["names"][name] = reason
files = [file for file in report["lines"] if how == "--all" or how == "--file" and any(part in file for part in wanted)]
for file in files:
    entry["lines"][file] = sorted(set(entry["lines"].get(file, [])) | set(report["lines"][file]))
    entry["why"][file] = reason
path.write_text(json.dumps(accepted, ensure_ascii=False, indent=1) + "\n")
print(f"{label}: {len(names)} names, {len(files)} files with lines recorded")
