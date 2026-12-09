"""🧹️ Drops single-name import lines whose name another import line of the same module already binds; prints each fixed file. Usage: python3 -I dedupe-single-imports.py <root> [--dry]"""
import os, re, sys

SINGLE = re.compile(r'^import\s*\{\s*([A-Za-z_$][\w$]*)\s*\}\s*from\s*"([^"]+)";?\s*$')
ANY = re.compile(r'^import\s*(?:type\s*)?\{([^}]*)\}\s*from\s*"([^"]+)";?')

def names(group):
    return {part.strip().split(" as ")[-1].strip() for part in group.split(",") if part.strip()}

def dedupe(path, dry):
    with open(path, encoding="utf-8") as handle:
        lines = handle.read().split("\n")
    bound = {}
    for index, line in enumerate(lines):
        match = ANY.match(line)
        if match and not line.lstrip().startswith("import type") and "type " not in match.group(1):
            for name in names(match.group(1)):
                bound.setdefault((name, match.group(2)), []).append(index)
    drop = set()
    for index, line in enumerate(lines):
        match = SINGLE.match(line)
        if match:
            others = [other for other in bound.get(match.groups(), []) if other != index and other not in drop]
            if others:
                drop.add(index)
    if drop and not dry:
        with open(path, "w", encoding="utf-8") as handle:
            handle.write("\n".join(line for index, line in enumerate(lines) if index not in drop))
    return len(drop)

root, dry = sys.argv[1], "--dry" in sys.argv
for base, directories, files in os.walk(root):
    directories[:] = [name for name in directories if name not in ("node_modules", ".cache", ".git", "target")]
    for name in files:
        if name.endswith((".ts", ".mjs", ".tsx")):
            path = os.path.join(base, name)
            count = dedupe(path, dry)
            if count:
                print(count, path)
