"""🔗️ Names every TypeScript import by relative path whose file or whose name in that file does not exist: python3 -I imports.py <tree> [<files.tar unpacked from before> <final.json>]
With the second pair only what the change broke is reported."""
import json, os, pathlib, re, sys
SKIP = {"node_modules", "target", ".cache", ".git", ".venv", "🗑️generated", ".🧬semio", "dist"}
FROM = re.compile(r'(?ms)^\s*(import|export)\s+(type\s+)?([^;"\'`]*?)\s*from\s*["\'](\.[^"\']+)["\']')
BARE = re.compile(r'(?:^\s*import\s+|\bimport\()\s*["\'](\.[^"\']+)["\']', re.M)
OWN = re.compile(r"^\s*export\s+(?:declare\s+)?(?:default\s+)?(?:abstract\s+)?(?:async\s+)?(?:const\s+enum|const|let|var|function\s*\*?|class|interface|type|enum|namespace)\s+([\w$]+)", re.M)
LIST = re.compile(r"^\s*export\s+(?:type\s+)?\{([^}]*)\}", re.M)
MANY = re.compile(r"^\s*export\s+(?:const|let|var)\s+[\[{]", re.M)

def names(text):
    return [part.strip().removeprefix("type ").strip() for part in re.sub(r"/\*.*?\*/|//[^\n]*", "", text, flags=re.S).split(",") if part.strip()]

def scan(read, files):
    cache, rows = {}, set()
    def exports(name, seen=()):
        if name in cache: return cache[name]
        text = read(name)
        if text is None: return None
        found = {*OWN.findall(text)}
        for body in LIST.findall(text): found |= {re.split(r"\s+as\s+", part)[-1] for part in names(body)}
        if MANY.search(text): found.add("*")
        for kind, _, what, path in FROM.findall(text):
            if kind == "export" and what.strip().startswith("*"):
                other = re.search(r"\*\s+as\s+([\w$]+)", what)
                if other: found.add(other[1]); continue
                target = join(name, path)
                if target not in seen: found |= exports(target, (*seen, name)) or set()
        if not seen: cache[name] = found
        return found
    join = lambda name, path: os.path.normpath(os.path.join(os.path.dirname(name), path.split("?")[0]))
    for name in files:
        text = read(name)
        if text is None: continue
        for path in BARE.findall(text):
            if path.endswith((".ts", ".tsx", ".json")) and read(join(name, path)) is None: rows.add((name, path, "file"))
        for kind, _, what, path in FROM.findall(text):
            target = join(name, path)
            if not path.endswith((".ts", ".tsx", ".json")): continue
            if read(target) is None: rows.add((name, path, "file")); continue
            body = re.search(r"\{([^}]*)\}", what, re.S)
            if path.endswith(".json") or body is None: continue
            have = exports(target)
            if "*" in have: continue
            rows |= {(name, path, wanted) for wanted in (re.split(r"\s+as\s+", part)[0] for part in names(body[1])) if wanted not in have and wanted != "default"}
    return rows

tree = pathlib.Path(sys.argv[1])
files = []
for folder, folders, own in os.walk(tree):
    folders[:] = [name for name in folders if name not in SKIP]
    files += [os.path.relpath(os.path.join(folder, name), tree) for name in own if name.endswith((".ts", ".tsx"))]
def reader(before=None, changed=()):
    kept = {}
    def read(name):
        if name not in kept:
            path = before / name if name in changed else tree / name
            kept[name] = path.read_text(encoding="utf8", errors="replace") if path.is_file() else None
        return kept[name]
    return read
rows = scan(reader(), files)
if len(sys.argv) == 4:
    before, changed = pathlib.Path(sys.argv[2]), json.load(open(sys.argv[3]))["files"]
    rows -= scan(reader(before, changed), [*{*files, *(name for name in changed if name.endswith((".ts", ".tsx")))}])
for row in sorted(rows): print(" | ".join(row))
print(f"{len(files)} files, broken imports: {len(rows)}")
sys.exit(1 if rows else 0)
