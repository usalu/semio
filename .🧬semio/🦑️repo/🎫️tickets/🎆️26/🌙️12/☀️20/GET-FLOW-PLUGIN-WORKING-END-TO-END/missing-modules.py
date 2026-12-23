"""🧩️ Lists Rust modules and included files that a source names but this checkout does not have: missing-modules.py [root ...]"""
import os
import re
import sys

roots = sys.argv[1:] or ["🧰️framework", "✏️s", "🌎️hub"]
skip = {"node_modules", "target", ".cache", "🗑️generated"}
pattern = re.compile(r'(?m)^\s*#\[path\s*=\s*"([^"]+)"\]|\binclude(?:_str|_bytes)?!\(\s*"([^"]+)"\s*\)')
missing = {}
for root in roots:
    for folder, folders, files in os.walk(root):
        folders[:] = [name for name in folders if name not in skip]
        for name in files:
            if not name.endswith(".rs"):
                continue
            source = os.path.join(folder, name)
            try:
                text = open(source, encoding="utf-8", errors="replace").read()
            except OSError:
                continue
            for match in pattern.finditer(text):
                target = match[1] or match[2]
                if "🤖️generated" in target or os.path.exists(os.path.join(folder, target)):
                    continue
                missing.setdefault(os.path.normpath(os.path.join(folder, target)), []).append(source)
for target, sources in sorted(missing.items()):
    print(target, "<-", sources[0], f"(+{len(sources) - 1})" if len(sources) > 1 else "")
print(len(missing), "missing")
