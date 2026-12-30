#!/usr/bin/python3 -I
"""🔎️ Whether today's tree has the dropped lines and definitions again."""
import collections, json, os, re, subprocess, sys

OUT = sys.argv[1]
suspicious = json.load(open(f"{OUT}/suspicious.json"))
THEIRS = ("🗃️unit-cache/🧵️lane/🏊️pool/", "🏗️native-build/💾️storage/🍎️image/🚰️drain/")
CODE = (".ts", ".tsx", ".mjs", ".js", ".rs", ".go", ".py", ".cs", ".json", ".toml", ".sh", ".ps1", ".nix", ".bzl", ".md", ".yaml", ".yml", ".jsonc")
DEFINITION = re.compile(r"^(?:export\s+)?(?:default\s+)?(?:async\s+)?(?:pub(?:\([a-z]+\))?\s+)?(?:async\s+|unsafe\s+|const\s+(?=fn))?(?:function\*?|fn|const|let|class|interface|type|struct|enum|trait|def|func)\s+([A-Za-z_][A-Za-z0-9_]{5,})")
WORD = re.compile(r"[A-Za-z_][A-Za-z0-9_]{5,}")

def significant(line): return len(line) >= 25 and not line.startswith(("//", "#", "*", "/*", "import ", "use "))

wanted, names = set(), set()
for row in suspicious.values():
    row["definitions"] = sorted({match.group(1) for line in row["dropped"] if (match := DEFINITION.match(line))})
    names.update(row["definitions"])
    wanted.update(line for line in row["dropped"] if significant(line))
listed = subprocess.run(["git", "-c", "core.quotepath=off", "ls-files", "-co", "--exclude-standard", "-z"], stdout=subprocess.PIPE, check=True).stdout.decode().split("\0")
found, defined, used, own = collections.defaultdict(set), collections.defaultdict(set), collections.defaultdict(set), {}
for path in listed:
    if not path.endswith(CODE) or path.startswith((".🧬semio/", "compose/")) or "/node_modules/" in path or "🧫️fixtures" in path: continue
    try:
        if os.path.getsize(path) > 2_000_000: continue
        text = open(path, encoding="utf-8", errors="replace").read()
    except OSError:
        continue
    stripped = [line.strip() for line in text.split("\n")]
    if path in suspicious: own[path] = set(stripped)
    if not path.endswith((".json", ".md", ".toml", ".yaml", ".yml", ".jsonc")):
        for name in names.intersection(WORD.findall(text)): used[name].add(path)
        for line in stripped:
            match = DEFINITION.match(line)
            if match and match.group(1) in names: defined[match.group(1)].add(path)
    for line in wanted.intersection(stripped): found[line].add(path)

def area(path):
    if path.startswith(".🧬semio/"): return "ticket"
    if "🧫️fixtures" in path: return "fixture"
    if "🧪️tests" in path or "🔮️oracle" in path or ".test." in path: return "test"
    if path.endswith(("📋️project.json", "Cargo.toml", "package.json")): return "config"
    if path.endswith((".md", ".lock", ".svg", ".png")): return "other"
    return "production"

rows = []
for path, row in suspicious.items():
    if any(part in path for part in THEIRS): continue
    lines = [line for line in row["dropped"] if significant(line)]
    here = own.get(path)
    back = [line for line in lines if here and line in here]
    moved = [line for line in lines if not (here and line in here) and found.get(line)]
    missing = [line for line in lines if not found.get(line)]
    lost = [name for name in row["definitions"] if not defined.get(name)]
    called = [name for name in lost if used.get(name)]
    rows.append({"path": path, "kind": row["kind"], "area": area(path), "exists": os.path.exists(path), "dropped": len(lines), "back": len(back), "moved": len(moved), "missing": len(missing), "lost": lost, "called": {name: sorted(used[name])[:3] for name in called}, "sample": missing[:12], "good": row["good"], "lossy": row["lossy"], "nearest": row["nearest"]})
rank = {"production": 0, "config": 1, "test": 2, "other": 3, "fixture": 4, "ticket": 5}
rows.sort(key=lambda row: (rank[row["area"]], -len(row["called"]), -len(row["lost"]), -row["missing"]))
json.dump(rows, open(f"{OUT}/today.json", "w"), ensure_ascii=False, indent=1)
open_rows = [row for row in rows if row["missing"] >= 3 or row["lost"]]
print(len(rows), "suspicious;", len(open_rows), "with content still missing;", dict(collections.Counter(row["area"] for row in open_rows)))
for row in open_rows:
    if row["area"] in ("production", "config"):
        print(f"{row['area'][:4]} {row['kind']:7} drop {row['dropped']:4} back {row['back']:4} moved {row['moved']:4} missing {row['missing']:4} exists {int(row['exists'])} lost {len(row['lost'])} called {len(row['called'])}  {row['path'].replace('🧰️framework/🛍️products/🦑️repo/🔨️modules/', 'M/')}  {','.join(list(row['called'])[:4])}")
