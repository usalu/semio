"""🧮️ Counts the local compilation units of the BIM component that a set of changed files makes Cargo compile anew: the normal and build dependency graph from the manifests (features resolved, targets for wasm32-wasip2), each package's files from its `#[path]` mounts, then reverse dependencies. No cargo.
usage: python3.12 -I hotfix-1223f-units.py <snapshot-root>"""
import os, re, sys, tomllib

root = os.path.abspath(sys.argv[1])
model = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/"
entry = root + "/🌎️hub/🧩️compositions/🏙️bim/🧩️component/📦️packages/🦀️rust"
manifests = {}

def manifest(folder):
    if folder not in manifests:
        with open(folder + "/Cargo.toml", "rb") as handle:
            manifests[folder] = tomllib.load(handle)
    return manifests[folder]

def applies(text):
    if not text.startswith("cfg("):
        return text.startswith("wasm32")
    tokens = re.findall(r'[A-Za-z_0-9]+|"[^"]*"|[(),=]', text[4:-1])
    facts = {"target_arch": "wasm32", "target_os": "wasi", "target_family": "wasm", "target_env": "p2", "target_pointer_width": "32"}
    def parse():
        word = tokens.pop(0)
        if word in ("all", "any", "not"):
            tokens.pop(0)
            values = []
            while tokens[0] != ")":
                values.append(parse())
                if tokens[0] == ",":
                    tokens.pop(0)
            tokens.pop(0)
            return all(values) if word == "all" else any(values) if word == "any" else not values[0]
        if tokens and tokens[0] == "=":
            tokens.pop(0)
            return facts.get(word) == tokens.pop(0).strip('"')
        return word == "wasm"
    return parse()

def declared(folder):
    data = manifest(folder)
    home = os.path.normpath(folder + "/" + data["package"].get("workspace", "."))
    shared = manifest(home).get("workspace", {}).get("dependencies", {})
    tables = [data.get("dependencies", {}), data.get("build-dependencies", {})]
    for target, value in data.get("target", {}).items():
        if applies(target):
            tables += [value.get("dependencies", {}), value.get("build-dependencies", {})]
    for table in tables:
        for name, spec in table.items():
            spec = {"version": spec} if isinstance(spec, str) else dict(spec)
            base = folder
            if spec.get("workspace"):
                common = shared.get(name, {})
                common = {"version": common} if isinstance(common, str) else dict(common)
                spec = {**common, **spec, "features": common.get("features", []) + spec.get("features", [])}
                base = home
            yield name, spec, os.path.normpath(base + "/" + spec["path"]) if "path" in spec else None

wanted, edges, queue = {entry: {"default"}}, {entry: set()}, [entry]
while queue:
    folder = queue.pop()
    features = manifest(folder).get("features", {})
    on, enabled, asked, todo = set(), set(), {}, list(wanted[folder])
    while todo:
        feature = todo.pop()
        if feature in on:
            continue
        on.add(feature)
        for item in features.get(feature, [] if feature not in features else None) or []:
            if item.startswith("dep:"):
                enabled.add(item[4:])
            elif "/" in item:
                name, sub = item.split("/", 1)
                if not name.endswith("?"):
                    enabled.add(name)
                asked.setdefault(name.rstrip("?"), set()).add(sub)
            else:
                todo.append(item)
        if feature not in features and feature != "default":
            enabled.add(feature)
    for name, spec, path in declared(folder):
        if path is None or (spec.get("optional") and name not in enabled):
            continue
        need = set(spec.get("features", [])) | asked.get(name, set())
        if spec.get("default-features", spec.get("default_features", True)):
            need.add("default")
        edges[folder].add(path)
        if path not in wanted or not need <= wanted[path]:
            wanted[path] = wanted.get(path, set()) | need
            edges.setdefault(path, set())
            queue.append(path)

token = re.compile(r'//[^\n]*|/\*.*?\*/|#!?\[(?:[^\[\]"]|"[^"]*"|\[[^\]]*\])*\]|r#*"(?:.|\n)*?"#*|"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])\'|\bmod\s+\w+\s*[{;]|\binclude(?:_str|_bytes)?!\s*\(\s*"[^"]*"|[{}]', re.S)

def mounted(file, owns, seen):
    if file in seen or not os.path.isfile(file):
        return
    seen.add(file)
    if not file.endswith(".rs"):
        return
    here = os.path.dirname(file)
    inner = here if owns else os.path.splitext(file)[0]
    stack, attributes, skipped = [], [], 0
    for found in token.finditer(open(file, encoding="utf-8").read()):
        text = found[0]
        if text.startswith("#"):
            attributes.append(text)
        elif text.startswith("mod"):
            name, end = text.split()[1].rstrip("{;"), text[-1]
            path = next((match[1] for match in (re.search(r'path\s*=\s*"([^"]*)"', item) for item in attributes) if match), None)
            test = any(re.search(r"cfg\((?:test|any\(test)", item) for item in attributes)
            names = [part for part, _ in stack if part]
            if end == "{":
                stack.append((path or name, test))
                skipped += test
            elif not test and not skipped:
                base = os.path.join(inner if names else here, *names)
                if path:
                    mounted(os.path.normpath(os.path.join(base, path)), True, seen)
                else:
                    base = os.path.join(inner, *names)
                    mounted(os.path.join(base, name + ".rs"), False, seen)
                    mounted(os.path.join(base, name, "mod.rs"), True, seen)
            attributes = []
        elif text == "{":
            stack.append((None, False))
            attributes = []
        elif text == "}":
            if stack:
                skipped -= stack.pop()[1]
            attributes = []
        elif text.startswith("include") and not skipped:
            mounted(os.path.normpath(os.path.join(here, text.split('"')[1])), True, seen)

owned = {}
for folder in edges:
    data, seen = manifest(folder), set()
    mounted(os.path.normpath(folder + "/" + data.get("lib", {}).get("path", "src/lib.rs")), True, seen)
    mounted(folder + "/build.rs", True, seen)
    for file in seen:
        owned.setdefault(os.path.relpath(file, root), set()).add(folder)

users = {}
for folder, needs in edges.items():
    for need in needs:
        users.setdefault(need, set()).add(folder)

def anew(files):
    start = set()
    for file in files:
        if file not in owned:
            sys.exit("no unit mounts " + file)
        start |= owned[file]
    done, todo = set(), list(start)
    while todo:
        folder = todo.pop()
        if folder not in done:
            done.add(folder)
            todo += users.get(folder, ())
    return start, done

name = lambda folder: manifest(folder)["package"]["name"]
inference = model + "🧬️schema/💡️inferences/"
placement = [model + "✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️world/🦀️.rs", model + "✏️editor/🧵️gestures/🦀️.rs"]
stale = [inference + part + "/🦀️.rs" for part in ("🧮️quantities", "🪧️annotation-layout", "🏷️effective-properties", "⚠️diagnostics", "🕸️model-graph/🧮️compute")]
finding = ["🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔄️full-operation/🦀️.rs"]
print("local packages in the component:", len(edges), "of them BIM:", sum("🏙️bim" in folder for folder in edges))
for label, files in (("a", placement), ("b", placement + stale), ("c", placement + stale + finding)):
    start, done = anew(files)
    print(label, "units:", len(done), "owners:", sorted(name(folder) for folder in start))
