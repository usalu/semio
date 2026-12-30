"""📦️ Lists path dependencies and workspace members whose Cargo.toml has not arrived, with the time their first reference was written.

Usage: python3 missing-crates.py <repository root>
"""
import os, re, sys, time

root = os.path.abspath(sys.argv[1])
skip = {"node_modules", "target", ".git", ".cache", "🗑️generated"}
missing = {}
for top in ("🧰️framework", "✏️s", "🌎️hub"):
    for directory, names, files in os.walk(os.path.join(root, top)):
        names[:] = [name for name in names if name not in skip]
        if "Cargo.toml" not in files:
            continue
        manifest = os.path.join(directory, "Cargo.toml")
        text = open(manifest, encoding="utf8").read()
        paths = re.findall(r'^[^#\n]*\bpath\s*=\s*"([^"]+)"', text, re.M)
        members = re.search(r"^members\s*=\s*\[(.*?)^\]", text, re.M | re.S)
        paths += [row for row in re.findall(r'^\s*"([^"]+)"', members[1], re.M) if "*" not in row] if members else []
        for path in paths:
            target = os.path.normpath(os.path.join(directory, path))
            if not path.endswith(".rs") and not os.path.exists(os.path.join(target, "Cargo.toml")):
                missing.setdefault(target, []).append(manifest)
print(f"crates missing {len(missing)}")
for target, manifests in sorted(missing.items()):
    first = min(manifests, key=os.path.getmtime)
    print(" ", os.path.relpath(target, root)[-110:], "| referenced", len(manifests), "times, first", time.strftime("%H:%M", time.localtime(os.path.getmtime(first))))
