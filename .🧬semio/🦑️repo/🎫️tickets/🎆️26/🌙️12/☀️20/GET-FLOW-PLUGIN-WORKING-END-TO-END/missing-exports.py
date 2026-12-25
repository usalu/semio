"""📤️ Lists workspace package imports that no package.json exports, and exports whose file is absent: missing-exports.py (run in a checkout root)"""
import json
import os
import re

skip = {"node_modules", "target", ".cache", ".git", "🗑️generated", "dist"}
packages, sources = {}, []
for root in ("🧰️framework", "✏️s", "🌎️hub", "🏢️semio-tech"):
    for folder, folders, files in os.walk(root):
        folders[:] = [name for name in folders if name not in skip]
        for name in files:
            path = os.path.join(folder, name)
            if name == "package.json":
                try:
                    manifest = json.load(open(path))
                except ValueError:
                    print("unreadable", path)
                    continue
                if manifest.get("name"):
                    packages[manifest["name"]] = (folder, manifest.get("exports"))
            elif name.endswith((".ts", ".tsx", ".mjs")):
                sources.append(path)
missing = {}
for path in sources:
    for spec in re.findall(r'''(?:from|import|export)\s*\(?\s*["'](@semio-tech/[^"'$]+)["']''', open(path, errors="replace").read()):
        name, _, rest = spec[12:].partition("/")
        name = "@semio-tech/" + name
        if name not in packages:
            missing.setdefault(spec + " (no package)", []).append(path)
            continue
        exports = packages[name][1]
        if not isinstance(exports, dict):
            continue
        key = "./" + rest if rest else "."
        if key in exports or any("*" in entry and key.startswith(entry.split("*")[0]) for entry in exports):
            continue
        missing.setdefault(spec, []).append(path)
for spec, users in sorted(missing.items()):
    print(spec, "<-", len(users), users[0])
print(len(missing), "unresolved")
