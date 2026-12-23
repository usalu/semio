"""📦️ Lists repository crates that a crate's sources name but its manifest does not declare, for the crates a set of manifests reaches: undeclared-crates.py <Cargo.toml>..."""
import os
import re
import subprocess
import sys
import tomllib

SKIP = {"node_modules", "target", ".cache", "🗑️generated"}
found = subprocess.run(["find", "🧰️framework", "✏️s", "🌎️hub", "-name", "node_modules", "-prune", "-o", "-name", "target", "-prune", "-o", "-name", "Cargo.toml", "-print"], capture_output=True, text=True).stdout.splitlines()
crates = {}
for path in found:
    try:
        manifest = tomllib.load(open(path, "rb"))
    except (OSError, tomllib.TOMLDecodeError) as error:
        print("unreadable", path, error)
        continue
    if "package" in manifest:
        crates[manifest["package"]["name"]] = (path, manifest)


def tables(manifest):
    yield from (manifest.get(name, {}) for name in ("dependencies", "dev-dependencies", "build-dependencies"))
    for target in manifest.get("target", {}).values():
        yield from (target.get(name, {}) for name in ("dependencies", "dev-dependencies", "build-dependencies"))


def reached(paths):
    queue = [name for name, (path, _) in crates.items() if path in paths]
    seen = set(queue)
    while queue:
        _, manifest = crates[queue.pop()]
        for table in tables(manifest):
            for key, value in table.items():
                name = value.get("package", key) if isinstance(value, dict) else key
                if name in crates and name not in seen:
                    seen.add(name)
                    queue.append(name)
    return seen


def sources(entry):
    queue, seen = [entry], set()
    while queue:
        path = os.path.normpath(queue.pop())
        if path in seen or not os.path.isfile(path):
            continue
        seen.add(path)
        text = open(path, encoding="utf-8", errors="replace").read()
        yield path, text
        folder = os.path.dirname(path)
        queue += [os.path.join(folder, a or b) for a, b in re.findall(r'#\[path\s*=\s*"([^"]+)"\]|include!\(\s*"([^"]+)"', text)]


known = {name.replace("-", "_"): name for name in crates}
problems = 0
for name in sorted(reached(set(sys.argv[1:]))):
    path, manifest = crates[name]
    folder = os.path.dirname(path)
    declared = {key.replace("-", "_") for table in tables(manifest) for key in table} | {name.replace("-", "_"), manifest.get("lib", {}).get("name", "")}
    entries = [manifest["lib"]["path"]] if "path" in manifest.get("lib", {}) else ["src/lib.rs"]
    entries += [row["path"] for kind in ("bin", "test") for row in manifest.get(kind, []) if "path" in row]
    named = {}
    for entry in entries:
        for source, text in sources(os.path.join(folder, entry)):
            for word in re.findall(r"(?<![\w:])(?:::)?(semio_\w+)::", re.sub(r"//.*", "", text)):
                named.setdefault(word, source)
    for word, source in sorted(named.items()):
        if word in known and word not in declared:
            problems += 1
            print(f"{name}: {known[word]} <- {source}")
print(problems, "undeclared")
