"""Independent reading of the Cargo workspace roots of a staged snapshot copy, written from the documented rule (a folder that holds a lockfile and a manifest and lies in no excluded folder) with posixpath and sets, not from the TypeScript."""
import json, posixpath, sys

EXCLUDED = {"target", "node_modules", ".git", ".cache"}
cases = json.load(open(sys.argv[1], encoding="utf8"))["cases"]
out = []
for case in cases:
    names = set(case["files"])
    roots = set()
    for path in names:
        folder, name = posixpath.split(path)
        if name != "Cargo.lock" or EXCLUDED & set(folder.split("/")):
            continue
        if posixpath.join(folder, "Cargo.toml") in names:
            roots.add(folder)
    out.append(sorted(roots))
print(json.dumps(out, ensure_ascii=False))
