"""📊️ How many crates of a component recompile when a set of files changes: reverse dependency closure, inside the component's own
dependency closure, of the crates whose sources hold the changed files. Read-only. `python3 interim-impact.py <capture> <interim dir>`."""
import collections, glob, json, os, re, sys

capture, work = os.path.abspath(sys.argv[1]), sys.argv[2]
here = os.path.dirname(os.path.abspath(__file__))


def helpers(name, start, stop):
    text = open(os.path.join(here, name), encoding="utf-8").read()
    scope = {"re": re, "os": os, "glob": glob}
    exec(text[text.index(start):text.index(stop)], scope)
    return scope


manifest = helpers("manifest-completeness.py", "def sections(", "manifests, texts, keys")
declared = helpers("source-completeness.py", "rust = re.compile", "script = re.compile")["declared"]
sections, dependencies = manifest["sections"], manifest["dependencies"]
texts, packages = {}, {}
for top in ("🧰️framework", "✏️s", "🌎️hub"):
    for directory, names, files in os.walk(os.path.join(capture, top)):
        names[:] = [name for name in names if name not in ("node_modules", ".git", ".cache", "target", "🗑️generated")]
        if "Cargo.toml" in files:
            path = os.path.join(directory, "Cargo.toml")
            texts[path] = open(path, encoding="utf-8").read()
            found = re.search(r'^\[package\]\s*\n(?:(?!\[).*\n)*?name\s*=\s*"([^"]+)"', texts[path], re.M)
            if found:
                packages.setdefault(found[1], path)
texts[os.path.join(capture, "Cargo.toml")] = open(os.path.join(capture, "Cargo.toml"), encoding="utf-8").read()


def workspace_of(path):
    named = re.search(r'^workspace\s*=\s*"([^"]+)"', texts[path], re.M)
    if named:
        return os.path.normpath(os.path.join(os.path.dirname(path), named[1], "Cargo.toml"))
    directory = os.path.dirname(path)
    while directory.startswith(capture):
        candidate = os.path.join(directory, "Cargo.toml")
        if candidate in texts and re.search(r"^\[workspace[\].]", texts[candidate], re.M):
            return candidate
        directory = os.path.dirname(directory)


by_manifest = {path: name for name, path in packages.items()}
keys = {}


def named_by(path):
    if path not in keys:
        keys[path] = dict(dependencies(texts.get(path, ""), r"workspace\.dependencies"))
    return keys[path]


def needs(name):
    path, found = packages[name], set()
    owner = workspace_of(path)
    for key, specification in dependencies(texts[path], r"(?:target\..+\.)?(?:build-)?dependencies"):
        base = os.path.dirname(path)
        if re.search(r"\bworkspace\s*=\s*true", specification):
            extra = specification
            specification, base = named_by(owner).get(key, ""), os.path.dirname(owner or path)
            if re.search(r"\boptional\s*=\s*true", extra):
                specification += " optional"
        where = re.search(r'\bpath\s*=\s*"([^"]+)"', specification)
        if where:
            target = os.path.normpath(os.path.join(base, where[1], "Cargo.toml"))
            if target in by_manifest:
                found.add(by_manifest[target])
    return found


def closure(root):
    seen, queue, edges = {root}, [root], {}
    while queue:
        name = queue.pop()
        edges[name] = needs(name)
        for one in edges[name] - seen:
            seen.add(one)
            queue.append(one)
    return seen, edges


def sources(name):
    path = packages[name]
    base = os.path.dirname(path)
    entries = []
    for header, lines in sections(texts[path]):
        if header == "lib":
            entries += [found[1] for line in lines for found in [re.match(r'path\s*=\s*"([^"]+)"', line)] if found]
    entries = entries or ["🦀️.rs", "src/lib.rs"]
    queue = [os.path.normpath(os.path.join(base, entry)) for entry in entries]
    build = os.path.join(base, "build.rs")
    queue.append(build)
    seen = set()
    while queue:
        file = queue.pop()
        if file in seen or not os.path.isfile(file):
            continue
        seen.add(file)
        text = open(file, encoding="utf-8", errors="replace").read()
        directory = os.path.dirname(file)
        queue += [os.path.normpath(os.path.join(directory, target)) for target in declared(text)]
        for target in re.findall(r'include(?:_str|_bytes)?!\s*\(\s*"([^"]+)"', text):
            queue.append(os.path.normpath(os.path.join(directory, target)))
    return seen


results = {}
observing = set()
for log in glob.glob(os.path.expanduser("~/.l/3f08/x/p-16c1dec9/m/u/x/*.jsonl")):
    for line in open(log, errors="replace"):
        if "observes-compiler-resources" in line:
            found = re.search(r'"crate":"([^"]+)"', line)
            if found:
                observing.add(found[1].replace("_", "-"))
code = json.load(open(os.path.join(work, "diffcode.json"), encoding="utf-8"))
scripts = json.load(open(os.path.join(work, "all.json"), encoding="utf-8"))["scripts"]
graphs = {}
for label, root in (("procedural", "semio-hub-procedural-component"), ("emitter", "semio-plugin-describe"), ("brep", "semio-s-plugin-flow-brep-component"), ("draw", "semio-s-plugin-flow-draw-component"), ("math", "semio-s-plugin-flow-math-component")):
    members, edges = closure(root)
    owners = collections.defaultdict(set)
    for name in members:
        for file in sources(name):
            owners[os.path.relpath(file, capture)].add(name)
    reverse = collections.defaultdict(set)
    for name, targets in edges.items():
        for target in targets:
            reverse[target].add(name)
    graphs[label] = (members, owners, reverse)
    print(f"{label}: {len(members)} workspace crates in the closure")

framework = "🧰️framework/"
host = "🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/"
lane = "🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/"
files = lambda name: {f for f in scripts[name]["files"] if f in set(code)}
three = files("examples-3d-fix.py")
upper = {f for f in three if not f.startswith(framework)}
a = three | files("preview-run-reasons.py")
b = a | files("interim-flow-host-cold.py")
c = b | files("scene-deadline-carriers.py") | files("drawing-export-unevaluated.py") | files("drawing-export-wait.py") | files("drawing-export-progress.py") | files("bilingual-strings.py")
e_only = files("document-archive-copy.py") | files("copy-archive-original-decode.py")
retirement_followups = {host + "⏱️eval-session/🏁️close-and-retirement/🦀️.rs", host + "⏱️eval-session/🪆️cluster-levels/🦀️.rs", host + "🏁️host-close/🦀️.rs"}
scripted = set().union(*[set(v["files"]) for v in scripts.values()])
disable = {f for f in code if f not in scripted and "♻️retirement" not in f and f not in retirement_followups}
d = c | disable
e = d | e_only
for label, changed in (("upper-only", upper), ("a", a), ("b", b), ("c", c), ("d", d), ("e", e)):
    row = {"files": len(changed)}
    for graph, (members, owners, reverse) in graphs.items():
        direct = set()
        unmapped = []
        for file in changed:
            if file in owners:
                direct |= owners[file]
        dirty, queue = set(direct), list(direct)
        while queue:
            for one in reverse[queue.pop()] - dirty:
                dirty.add(one)
                queue.append(one)
        row[graph] = {"changed": len(direct), "recompile": len(dirty), "observing": len(dirty & observing)}
        if graph == "procedural":
            row["roots"] = sorted(direct)
            row["crates"] = sorted(dirty)
    row["unmapped"] = sorted(f for f in changed if f.endswith(".rs") and not any(f in graphs[g][1] for g in graphs))
    results[label] = row
    print(label, len(changed), "files;", "; ".join(f"{g} {row[g]['recompile']} ({row[g]['changed']} changed, {row[g]['observing']} observing)" for g in graphs))
json.dump(results, open(os.path.join(work, "impact.json"), "w", encoding="utf-8"), ensure_ascii=False, indent=1)
