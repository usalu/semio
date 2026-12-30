"""🧾️ Compares the crate names in the sources of every crate of one norm with the crate's own manifest, follows `#[path]` and plain `mod`, and looks for dependency cycles.
usage: en1994-manifest-uses.py <norm folder>
exit code: 0 nothing missing and no cycle, 1 otherwise."""
import os, re, sys, tomllib

BASE = os.path.realpath(sys.argv[1])
NAME = re.compile(r"(?<![\w:$])(?:::)?(semio_\w+|serde_json|serde|pack)\s*(?:::|as\b|;)")


def sources(root, test):
    """🌳️ Every file of a crate with the flag whether it is compiled for tests only."""
    seen, waiting = {}, [(root, test, True)]
    while waiting:
        path, test, top = waiting.pop()
        path = os.path.normpath(path)
        if seen.get(path, True) <= test and path in seen: continue
        if not os.path.isfile(path): print("NOT FOUND", path); continue
        seen[path] = test
        text = re.sub(r"^\s*//[^\n]*\n", "", open(path, encoding="utf-8").read(), flags=re.M)
        test = seen[path] = test or bool(re.search(r"^#!\[cfg\(test\)\]", text, re.M))
        folder = os.path.dirname(path)
        for attributes, name in re.findall(r"((?:#\[[^\n]*\]\s*)*)(?:pub(?:\([^)]*\))?[ \t]+)?\bmod[ \t]+(\w+)[ \t]*;", text, re.M):
            only = test or bool(re.search(r"cfg\(test\)|cfg\(all\(test", attributes))
            given = re.search(r'#\[path\s*=\s*"([^"]+)"', attributes)
            if given:
                places = [os.path.join(folder, given[1]), os.path.join(folder, "..", given[1])]
                waiting.append((next((p for p in places if os.path.isfile(p)), places[0]), only, False)); continue
            places = [os.path.join(folder, name + ".rs"), os.path.join(folder, name, "mod.rs")]
            waiting += [(p, only, False) for p in places if os.path.isfile(p)]
    return seen


crates, missing = {}, 0
for folder, folders, files in os.walk(BASE):
    folders[:] = [f for f in folders if f not in ("node_modules", "target")]
    if "Cargo.toml" not in files: continue
    manifest = tomllib.load(open(folder + "/Cargo.toml", "rb"))
    if "package" in manifest: crates[manifest["package"]["name"]] = (folder, manifest)
count = 0
for name, (folder, manifest) in sorted(crates.items()):
    normal, dev = ({key.replace("-", "_") for key in manifest.get(table, {})} for table in ("dependencies", "dev-dependencies"))
    roots = [(os.path.join(folder, manifest.get("lib", {}).get("path", "src/lib.rs")), False)] + [(os.path.join(folder, t["path"]), True) for t in manifest.get("test", [])]
    own = name.replace("-", "_")
    for root, test in roots:
        for path, only in sources(root, test).items():
            count += 1
            text = re.sub(r"//[^\n]*", "", open(path, encoding="utf-8").read())
            text = re.sub(r'"(?:[^"\\]|\\.)*"', '""', text)
            local = set(re.findall(r"(?:mod|as)\s+(\w+)", text))
            for used in sorted(set(NAME.findall(text)) - local - normal - {own} - (dev if only or "cfg(test)" in text else set())):
                missing += 1
                print("MISSING", name, used, "test" if only else "lib", os.path.relpath(path, BASE)[-110:])
edges = {name: {d for d in manifest.get("dependencies", {}) if d in crates} for name, (_, manifest) in crates.items()}


def reaches(start, goal, seen):
    return start == goal or any(reaches(n, goal, seen) for n in edges[start] if n not in seen and not seen.add(n))


for name in crates:
    if any(reaches(n, name, set()) for n in edges[name]): missing += 1; print("CYCLE", name)
    for d in crates[name][1].get("dev-dependencies", {}):
        if d in crates and reaches(d, name, set()): print("note: dev-dependency back to itself", name, "->", d)
print(f"{len(crates)} crates, {count} compiled files, {missing} findings")
sys.exit(bool(missing))
