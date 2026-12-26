#!/usr/bin/env python3
"""🔗️ Finds named relative imports of the live tree's TypeScript that do not resolve (file missing or name not exported): python3 live-imports.py [hours]
A change published by halves stops the promotion of every worker (24 December 13:43 and 19:17); this names file, line and name. Only files changed in the last hours are read as importers, their targets fully."""
import os, re, sys, time
from pathlib import Path

ROOT = next(p for p in Path(__file__).resolve().parents if (p / ".cache").is_dir())
since = time.time() - float(sys.argv[1] if len(sys.argv) > 1 else 10) * 3600
SKIP = {"node_modules", ".cache", ".git", "target", "dist"}
cache = {}


def exports(path, depth=0):
    if path in cache:
        return cache[path]
    cache[path] = names = set()
    try:
        text = path.read_text(encoding="utf8", errors="replace")
    except OSError:
        return names
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    names |= set(re.findall(r"export\s*(?:declare\s+)?(?:abstract\s+)?(?:async\s+)?(?:function\s*\*?|class|const|let|var|interface|type|enum|namespace)\s*([\w$]+)", text))
    for body in re.findall(r"export\s*(?:const|let|var)\s*([^;]+?)=", text):
        names |= set(re.findall(r"[\w$]+", body)) if body.strip().startswith(("{", "[")) else set()
    for statement in re.findall(r"export\s+(?:const|let|var)\s+([^;]*);", text):
        names |= set(re.findall(r"(?:^|,)\s*([\w$]+)\s*[=:]", statement))
    for body in re.findall(r"export\s*(?:type\s*)?\{([^}]*)\}", text):
        names |= {part.split(" as ")[-1].replace("type ", "").strip() for part in body.split(",") if part.strip()}
    if re.search(r"export\s+default", text):
        names.add("default")
    for target in re.findall(r"export\s*\*\s*from\s*[\"']([^\"']+)[\"']", text):
        if target.startswith("."):
            names |= exports((path.parent / target).resolve(), depth + 1)
        else:
            names.add("*")
    return names


found = 0
for top in ("🧰️framework/🛍️products/🦑️repo", "🧰️framework/🔨️modules"):
    for folder, inner, files in os.walk(ROOT / top):
        inner[:] = [d for d in inner if d not in SKIP]
        for name in files:
            if not name.endswith((".ts", ".mts", ".tsx")):
                continue
            path = Path(folder) / name
            if path.stat().st_mtime < since:
                continue
            text = path.read_text(encoding="utf8", errors="replace")
            for match in re.finditer(r"(?:import|export)\s*(?:type\s*)?(?:[\w$]+\s*,\s*)?\{([^}]*)\}\s*from\s*[\"'](\.[^\"']+)[\"']", text):
                target = (path.parent / match[2]).resolve()
                line = text[: match.start()].count("\n") + 1
                where = f"{path.relative_to(ROOT)}:{line} ({time.strftime('%d.%m %H:%M', time.localtime(path.stat().st_mtime))})"
                if not target.exists():
                    found += 1
                    print("NO FILE", where, "->", match[2][-110:])
                    continue
                if target.suffix not in (".ts", ".mts", ".tsx"):
                    continue
                have = exports(target)
                for part in match[1].split(","):
                    wanted = part.replace("type ", "").split(" as ")[0].strip()
                    if wanted and wanted not in have and "*" not in have:
                        found += 1
                        print("NO NAME", where, wanted, "->", str(target.relative_to(ROOT))[-120:])
print(found, "unresolved")
sys.exit(1 if found else 0)
