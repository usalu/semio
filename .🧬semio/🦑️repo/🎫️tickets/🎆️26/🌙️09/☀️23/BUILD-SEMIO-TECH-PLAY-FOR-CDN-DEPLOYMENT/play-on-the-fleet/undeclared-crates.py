"""🔎 Finds crates whose own root file names another crate of ours (`semio_x::…`) that their manifest does not declare. Reads each crate's root file and the modules it mounts with #[path] or `mod x;`, one workspace folder at a time; comments and strings are left out. Usage: python3 -I undeclared-crates.py <laid folder> <folder below it>…"""
import os, re, sys



def read(path):
    """📄 The few things needed of a manifest: string values and the names of the dependencies, by section."""
    found, here = {}, {}
    for line in open(path, encoding="utf8", errors="replace"):
        if section := re.match(r"\s*\[([^\[\]]+)\]", line):
            parts = re.findall(r"'[^']*'|\"[^\"]*\"|[^.]+", section[1].strip())
            here = found
            for part in parts:
                here = here.setdefault(part.strip("'\" "), {})
        elif row := re.match(r"\s*\"?([\w.-]+?)\"?\s*=\s*(.*)", line):
            key, text = row[1].split(".")[0], re.match(r"\"([^\"]*)\"", row[2])
            here[key] = text[1] if text else {}
    return found


root = os.path.abspath(sys.argv[1])
names = set()
manifests = []
for base, folders, files in os.walk(root):
    folders[:] = [name for name in folders if name not in ("target", ".git", "node_modules")]
    if "Cargo.toml" in files:
        path = os.path.join(base, "Cargo.toml")
        manifest = read(path)
        if "name" in manifest.get("package", {}):
            name = manifest["package"]["name"].replace("-", "_")
            names.add((manifest.get("lib") or {}).get("name", name))
            manifests.append((path, manifest, name))
wanted = [os.path.join(root, word) + "/" for word in sys.argv[2:]]


def clean(text):
    return re.sub(r'//[^\n]*|/\*.*?\*/|r(#*)".*?"\1|"(?:\\.|[^"\\])*"', " ", text, flags=re.S)


def sources(start):
    seen, todo = {}, [start]
    while todo:
        path = os.path.normpath(todo.pop())
        if path in seen or not os.path.isfile(path):
            continue
        raw = open(path, encoding="utf8", errors="replace").read()
        seen[path] = clean(raw)
        todo += [os.path.join(os.path.dirname(path), found) for found in re.findall(r'#\[path\s*=\s*"([^"]+)"\]', raw)]
        for module in re.findall(r"^\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;", seen[path], re.M):
            todo += [os.path.join(os.path.dirname(path), module + ".rs"), os.path.join(os.path.dirname(path), module, "mod.rs")]
    return seen


count = 0
for path, manifest, name in sorted(manifests):
    if not any(path.startswith(folder) for folder in wanted):
        continue
    declared = {name, (manifest.get("lib") or {}).get("name", name)}
    for part in [manifest, *manifest.get("target", {}).values()]:
        for kind in ("dependencies", "dev-dependencies", "build-dependencies"):
            declared |= {key.replace("-", "_") for key in part.get(kind, {})}
    count += 1
    used = {}
    for file, text in sources(os.path.join(os.path.dirname(path), (manifest.get("lib") or {}).get("path", "src/lib.rs"))).items():
        aliases = set(re.findall(r"extern\s+crate\s+(?:self|\w+)\s+as\s+(\w+)", text)) | set(re.findall(r"\bas\s+(\w+)", text))
        for found in re.finditer(r"(?<![\w:])(?:::)?(semio_\w+)\s*::", text):
            if found[1] in names and found[1] not in declared and found[1] not in aliases:
                used.setdefault(found[1], f"{os.path.relpath(file, root)}:{text[:found.start()].count(chr(10)) + 1}")
    for crate, place in used.items():
        print(manifest["package"]["name"], "needs", crate, "|", place)
print(count, "crates read")
