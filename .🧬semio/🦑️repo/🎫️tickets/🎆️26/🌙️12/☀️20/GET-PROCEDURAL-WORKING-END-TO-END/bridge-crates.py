"""🌉️ Gives every referenced crate whose Cargo.toml has not arrived a manifest without dependencies, so that Cargo can resolve workspaces that never compile it. Crates our components compile are refused. Every bridge is recorded; `remove` deletes those whose author's version has not arrived, which must happen before publication.

`inherit` reads the output of a failed Cargo run and declares the workspace dependency it misses, with an empty bridge crate behind it.

Usage: python3 bridge-crates.py <repository root> [remove | inherit <cargo output>]
"""
import hashlib, json, os, re, sys

root = os.path.abspath(sys.argv[1])
record_path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "bridged-crates.json")
record = json.load(open(record_path, encoding="utf8")) if os.path.exists(record_path) else {}
skip = {"node_modules", "target", ".git", ".cache", "🗑️generated"}
components = ("semio-hub-procedural-component", "semio-hub-flow-component", "semio-hub-playbook-component")


def digest(path):
    return hashlib.sha256(open(path, "rb").read()).hexdigest()


def compiled():
    graph = {}
    for block in open(os.path.join(root, "🌎️hub", "Cargo.lock"), encoding="utf8").read().split("[[package]]")[1:]:
        rows = re.search(r"dependencies = \[(.*?)\]", block, re.S)
        graph[re.search(r'name = "([^"]+)"', block)[1]] = re.findall(r'"([^" ]+)', rows[1]) if rows else []
    reached, open_names = set(), list(components)
    while open_names:
        name = open_names.pop()
        if name not in reached:
            reached.add(name)
            open_names += graph.get(name, [])
    return reached


if sys.argv[2:3] == ["inherit"]:
    text = open(sys.argv[3], encoding="utf8", errors="replace").read()
    name = re.search(r"error inheriting `([^`]+)` from workspace root manifest", text)
    manifest = re.search(r"failed to parse manifest at `([^`]+)`", text)
    if not name or not manifest:
        sys.exit("no undeclared inherited dependency in " + sys.argv[3])
    if name[1] in compiled():
        print(f"BLOCKED: {os.path.relpath(manifest[1], root)} inherits the dependency `{name[1]}` which its workspace does not declare, and our components compile it: declare it in [workspace.dependencies], name its version in that manifest, or wait for the author's workspace manifest")
        sys.exit(3)
    folder = os.path.dirname(manifest[1])
    workspace = os.path.normpath(os.path.join(folder, re.search(r'^workspace\s*=\s*"([^"]+)"', open(manifest[1], encoding="utf8").read(), re.M)[1]))
    path = os.path.join(workspace, "Cargo.toml")
    block = f'\n[workspace.dependencies.{name[1]}]\npath = "🌉️bridge/{name[1]}"\n'
    with open(path, "a", encoding="utf8") as output:
        output.write(block)
    record.setdefault("inherited", []).append([os.path.relpath(path, root), block])
    print("declared", name[1])
elif sys.argv[2:] == ["remove"]:
    for path, block in record.pop("inherited", []):
        full = os.path.join(root, path)
        text = open(full, encoding="utf8").read()
        if block in text:
            open(full, "w", encoding="utf8").write(text.replace(block, "", 1))
            print("undeclared in", path)
    for path, sha in list(record.items()):
        full = os.path.join(root, path)
        if os.path.exists(full) and digest(full) == sha:
            os.unlink(full)
            folder = os.path.dirname(full)
            while folder != root and not os.listdir(folder):
                os.rmdir(folder)
                folder = os.path.dirname(folder)
            print("removed", path)
        del record[path]
else:
    missing = {}
    for top in ("🧰️framework", "✏️s", "🌎️hub"):
        for directory, names, files in os.walk(os.path.join(root, top)):
            names[:] = [name for name in names if name not in skip]
            if "Cargo.toml" not in files:
                continue
            text = open(os.path.join(directory, "Cargo.toml"), encoding="utf8").read()
            for key, row in re.findall(r"^([\w-]+)\s*=\s*\{([^\n]*)\}", text, re.M) + re.findall(r"^\[(?:workspace\.)?dependencies\.([\w-]+)\]\n((?:[^\[\n][^\n]*\n)*)", text, re.M):
                path = re.search(r'\bpath\s*=\s*"([^"]+)"', row)
                if path and not path[1].endswith(".rs"):
                    target = os.path.normpath(os.path.join(directory, path[1]))
                    if not os.path.exists(os.path.join(target, "Cargo.toml")):
                        package = re.search(r'\bpackage\s*=\s*"([^"]+)"', row)
                        missing[target] = package[1] if package else key
    needed = compiled()
    for target, name in sorted(missing.items()):
        if name in needed:
            print("NOT bridged, our components compile it:", name)
            continue
        folder = target
        while folder != root and "[workspace]" not in (open(os.path.join(folder, "Cargo.toml"), encoding="utf8").read() if os.path.exists(os.path.join(folder, "Cargo.toml")) else ""):
            folder = os.path.dirname(folder)
        os.makedirs(target, exist_ok=True)
        full = os.path.join(target, "Cargo.toml")
        with open(full, "w", encoding="utf8") as output:
            output.write(f'[package]\nworkspace = "{os.path.relpath(folder, target)}"\nname = "{name}"\nversion.workspace = true\nedition.workspace = true\n\n[lib]\npath = "🦀️.rs"\n')
        record[os.path.relpath(full, root)] = digest(full)
        print("bridged", name)
with open(record_path, "w", encoding="utf8") as output:
    json.dump(record, output, ensure_ascii=False, indent=1)
