"""🔗️ Lists relative imports (also type-only ones, which no run notices) of TypeScript and mjs files changed since `days` that point to no file: unresolved-imports.py [days]."""
import os, re, sys, time

since = time.time() - float(sys.argv[1] if len(sys.argv) > 1 else 3) * 86400
pattern = re.compile(r'''(?:\bfrom\s*|\bimport\s*\(\s*|^\s*import\s*)["'](\.{1,2}/[^"']+)["']''', re.M)
skip = {"node_modules", ".git", ".cache", "🗑️generated", "🧫️fixtures", "target", "dist"}
checked = 0
for top in ("🧰️framework", "✏️s", "🌎️hub", "🎓️teaching"):
    for folder, folders, names in os.walk(top):
        folders[:] = [name for name in folders if name not in skip]
        for name in names:
            path = f"{folder}/{name}"
            if not name.endswith((".ts", ".mjs", ".mts")) or os.lstat(path).st_mtime < since:
                continue
            checked += 1
            text = re.sub(r"/\*.*?\*/", "", open(path, encoding="utf8", errors="replace").read(), flags=re.S)
            for wanted in set(pattern.findall(text)):
                target = os.path.normpath(f"{folder}/{wanted.split('?')[0]}")
                if not any(os.path.exists(target + suffix) for suffix in ("", ".ts", ".mjs", ".tsx", "/index.ts")):
                    print("tests" if "🧪️tests" in path else "PRODUCT", path[-110:], "->", wanted[-70:])
print(checked, "files checked")
