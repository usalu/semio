#!/usr/bin/env python3
"""🧾️ Checks every waiting row of batch-3.json before it is sent: the package is a member of the workspace its --manifest-path names, and it has one name filter without --nocapture. With --fix it sets the manifest that holds the package."""
import json, os, re, sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = next(p for p in HERE.parents if (p / ".cache").is_dir())
LIST = HERE / "🗑️generated/editors/batch-3.json"
SPACES = ("Cargo.toml", "🧰️framework/Cargo.toml", "🌎️hub/Cargo.toml")


def members(clone, manifest, seen={}):
    key = (clone, manifest)
    if key not in seen:
        base = ROOT / ".cache/native-mcp" / clone / manifest
        text = base.read_text(encoding="utf8") if base.exists() else ""
        found = re.search(r"^members\s*=\s*\[(.*?)^\]|^members\s*=\s*\[(.*?)\]", text, re.S | re.M)
        names = set()
        for pattern in re.findall(r'"([^"]+)"', (found[1] or found[2]) if found else ""):
            for folder in (base.parent.glob(pattern) if "*" in pattern else [base.parent / pattern]):
                crate = folder / "Cargo.toml"
                if crate.exists():
                    name = re.search(r'^name\s*=\s*"([^"]+)"', crate.read_text(encoding="utf8"), re.M)
                    names.add(name[1] if name else "")
        seen[key] = names
    return seen[key]


rows, changed = json.loads(LIST.read_text(encoding="utf8")), 0
for row in rows:
    name, clone, args = row[0], row[2], row[4]
    package = args[args.index("-p") + 1] if "-p" in args else None
    manifest = args[args.index("--manifest-path") + 1] if "--manifest-path" in args else "Cargo.toml"
    tail = args[args.index("--") + 1:] if "--" in args else []
    notes = []
    if len([x for x in tail if not x.startswith("--")]) > 1 or "--nocapture" in tail:
        notes.append(f"filters {tail}")
    if package and package not in members(clone, manifest):
        right = [space for space in SPACES if package in members(clone, space)]
        notes.append(f"{package} is no member of {manifest}, but of {right or 'none of the three'}")
        if right and "--fix" in sys.argv:
            if "--manifest-path" in args:
                args[args.index("--manifest-path") + 1] = right[0]
            else:
                args[args.index("-p"):args.index("-p")] = ["--manifest-path", right[0]]
            changed += 1
    print(("!! " if notes else "ok ") + name, clone, "; ".join(notes))
if changed:
    fresh = LIST.with_suffix(".new")
    fresh.write_text(json.dumps(rows, ensure_ascii=False, indent=1), encoding="utf8")
    os.replace(fresh, LIST)
print(f"{changed} corrected")
