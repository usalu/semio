"""🕳️ Lists source files that the wfc component build reads but that are absent here. Usage: python3 wfc-build-gaps.py <hub metadata.json> [--files=<list to write>]; exit status 1 when a file is absent."""
import json, os, re, sys

data, here = json.load(open(sys.argv[1])), os.getcwd() + "/"
packages, nodes = {p["id"]: p for p in data["packages"]}, {n["id"]: n for n in data["resolve"]["nodes"]}
queue = [i for i, p in packages.items() if p["name"] == "semio-hub-wfc-component"]
used = set(queue)
while queue:
    for dep in nodes[queue.pop()]["deps"]:
        if dep["pkg"] not in used and any(kind.get("kind") != "dev" for kind in dep["dep_kinds"]):
            used.add(dep["pkg"]); queue.append(dep["pkg"])
stack = [(t["src_path"].replace(here, ""), False, "") for i in used if packages[i]["source"] is None for t in packages[i]["targets"] if {"lib", "rlib", "cdylib", "proc-macro", "custom-build"} & set(t["kind"])]
seen, absent = set(), {}
tested = re.compile(r'#\[cfg\((?:all\(\s*)?test\b[^\]]*\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\s+\w+\s*([;{])')
token = re.compile(r'#\[path\s*=\s*"([^"]+)"\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\s+\w+\s*([;{])|include(?:_str|_bytes)?!\(\s*"([^"]+)"|(cfg\((?:all\()?test)|([{}])')
while stack:
    path, in_test, parent = stack.pop()
    if (path, in_test) in seen or (path, False) in seen: continue
    seen.add((path, in_test))
    if not os.path.exists(path):
        absent[path] = (parent, in_test and absent.get(path, ("", True))[1]); continue
    if not path.endswith(".rs"): continue
    text, base, depth, scopes = open(path, encoding="utf-8", errors="replace").read(), os.path.dirname(path), 0, []
    spans = []
    for block in tested.finditer(text):
        close = text.find("\n}", block.end()) if block.group(1) == "{" else block.end()
        spans.append((block.start(), len(text) if close < 0 else close))
    for found in token.finditer(text):
        module, opens, included, _, brace = found.groups()
        only_test = in_test or any(start <= found.start() <= stop for start, stop in spans)
        folder = os.path.join(base, *[name for name, _ in scopes])
        if module and opens == "{": scopes.append((module, depth)); depth += 1
        elif module: stack.append((os.path.normpath(os.path.join(folder, module)), only_test, path))
        elif included: stack.append((os.path.normpath(os.path.join(base, included)), only_test, path))
        elif brace == "{": depth += 1
        elif brace == "}":
            depth -= 1
            if scopes and scopes[-1][1] == depth: scopes.pop()
real = {p: q for p, (q, only_test) in absent.items() if not only_test and "🧪️tests" not in p and "🧪️tests" not in q}
print(f"{len(used)} crates, {len(seen)} files read, {len(real)} absent, {len(absent) - len(real)} absent in tests only")
for path, (parent, _) in sorted(absent.items()):
    if path not in real:
        print("absent in tests", path, "<-", parent)
for path, parent in sorted(real.items()): print("absent", path, "<-", parent)
for option in sys.argv[2:]:
    if option.startswith("--files="): open(option[8:], "w", encoding="utf-8").write("\n".join(sorted({path for path, _ in seen})))
sys.exit(bool(real))
