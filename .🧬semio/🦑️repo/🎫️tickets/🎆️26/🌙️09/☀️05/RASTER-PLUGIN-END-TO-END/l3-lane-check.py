#!/usr/bin/env python3
"""🔬️ Checks a tree's component graph against the finished libraries of another tree's compiler lane, after `site/lane-type-check.py` and `site/lane-test-build.py`.

plan   python3 -I l3-lane-check.py plan  [--base <tree>] [--meta <cargo metadata json of the base>] [--list]
check  python3 -I l3-lane-check.py check --lane <lane dir> [--out <dir>]   metadata only: type and borrow errors
build  python3 -I l3-lane-check.py build --lane <lane dir> [--out <dir>]   code generation and link of a test component

`--base` is the tree the lane was built from (default /private/tmp/p6/app). `plan` only reads files. `check` and `build` read the lane
(never write into it), run one rustc at a time and write into <out>-<mode>. Nothing they produce goes into a release.
TERM, INT, HUP, a vanished parent or a signalled rustc end the run at once; the running rustc's process group is killed."""
import argparse, glob, hashlib, json, mmap, os, re, signal, subprocess, sys, time

try:
    import tomllib
except ImportError:
    try:
        import tomli as tomllib
    except ImportError:
        from pip._vendor import tomli as tomllib

TREE = "/private/tmp/l3"
HOMES = ["/private/tmp/p6/app"]
CARGO_HOME = ".cache/b/r/m/cargo/home/registry/src"
ROOT_MANIFEST = "🌎️hub/Cargo.toml"
COMPONENT = "semio-hub-raster-component"
ANCHOR = "semio_hub_raster"
TRIPLES = {"wasm": "wasm32-wasip2", "host": "aarch64-apple-darwin"}
CFG = {
    "wasm": {("target_arch", "wasm32"), ("target_os", "wasi"), ("target_env", "p2"), ("target_family", "wasm"), ("target_pointer_width", "32"), ("target_endian", "little"), ("target_vendor", "unknown"), ("target_has_atomic", "32"), ("target_has_atomic", "64"), ("panic", "abort")},
    "host": {("target_arch", "aarch64"), ("target_os", "macos"), ("target_family", "unix"), ("unix", ""), ("target_pointer_width", "64"), ("target_endian", "little"), ("target_vendor", "apple"), ("target_env", ""), ("target_has_atomic", "32"), ("target_has_atomic", "64"), ("panic", "unwind")},
}
RUSTC = os.environ.get("RUSTC") or os.path.expanduser("~/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc")


def read_toml(path):
    with open(path, encoding="utf-8") as handle:
        return tomllib.loads(handle.read())


def cfg_holds(text, domain):
    tokens = re.findall(r'[A-Za-z_][A-Za-z0-9_-]*|"[^"]*"|[(),=]', text)
    position = 0

    def parse():
        nonlocal position
        word = tokens[position]
        position += 1
        if position < len(tokens) and tokens[position] == "(":
            position += 1
            values = []
            while tokens[position] != ")":
                values.append(parse())
                if tokens[position] == ",":
                    position += 1
            position += 1
            return {"cfg": lambda: values[0], "not": lambda: not values[0], "all": lambda: all(values), "any": lambda: any(values)}[word]()
        if position < len(tokens) and tokens[position] == "=":
            position += 2
            return (word, tokens[position - 1].strip('"')) in CFG[domain]
        return (word, "") in CFG[domain]

    return parse()


def target_applies(selector, domain):
    return cfg_holds(selector, domain) if selector.startswith("cfg(") else selector == TRIPLES[domain]


def version_key(text):
    core = re.split(r"[-+]", text)[0]
    return tuple(int(part) for part in (core.split(".") + ["0", "0"])[:3])


def version_matches(requirement, version):
    actual = version_key(version)
    for clause in (requirement or "*").split(","):
        clause = clause.strip()
        operator = re.match(r"(\^|~|>=|<=|>|<|=)?\s*(.*)", clause)
        sign, bare = operator.group(1) or "^", operator.group(2)
        parts = [p for p in re.split(r"[-+]", bare)[0].split(".") if p not in ("*", "x")]
        if not parts:
            continue
        low = tuple(([int(p) for p in parts] + [0, 0])[:3])
        given = len(parts)
        if sign == "^":
            pivot = next((i for i in range(given) if low[i] != 0), given - 1)
            if actual < low or actual[: pivot + 1] != low[: pivot + 1]:
                return False
        elif sign == "~" or (sign == "=" and given < 3):
            width = 1 if given == 1 else 2
            if actual < low or actual[:width] != low[:width]:
                return False
        elif not {">=": actual >= low, "<=": actual <= low, ">": actual > low, "<": actual < low, "=": actual == low}[sign]:
            return False
    return True


class Tree:
    """🌳️ The lib graph of one tree for `cargo build -p <component> --target wasm32-wasip2` (resolver 2), read from manifests and the lock alone."""

    def __init__(self, root):
        self.root = os.path.realpath(root)
        self.manifests, self.workspaces, self.packages = {}, {}, {}
        lock = read_toml(os.path.join(self.root, os.path.dirname(ROOT_MANIFEST), "Cargo.lock"))
        self.locked = {(p["name"], p["version"]): p for p in lock["package"]}
        self.versions = {}
        for name, version in self.locked:
            self.versions.setdefault(name, []).append(version)
        self.registries = [os.path.join(base, CARGO_HOME) for base in (self.root, TREE, *HOMES)]
        self.registry = {}
        for base in self.registries:
            for folder in glob.glob(glob.escape(base) + "/*/*"):
                self.registry.setdefault(os.path.basename(folder), folder)
        top = read_toml(os.path.join(self.root, ROOT_MANIFEST))
        if top.get("patch") or top.get("replace"):
            sys.exit("the root manifest has [patch]/[replace]: this resolver does not handle them")
        self.nodes, self.features, self.edges = {}, {}, {}
        self.start = (self.find_start(top), "wasm")
        self.resolve()

    def find_start(self, top):
        for member in top["workspace"]["members"]:
            path = os.path.join(self.root, os.path.dirname(ROOT_MANIFEST), member, "Cargo.toml")
            if "🧩️component" in member and "raster" in member and read_toml(path)["package"]["name"] == COMPONENT:
                return os.path.realpath(os.path.dirname(path))
        sys.exit(f"{COMPONENT} is not a member of {ROOT_MANIFEST}")

    def manifest(self, folder):
        if folder not in self.manifests:
            self.manifests[folder] = read_toml(os.path.join(folder, "Cargo.toml"))
        return self.manifests[folder]

    def workspace(self, folder):
        data = self.manifest(folder)
        declared = data["package"].get("workspace")
        current = os.path.normpath(os.path.join(folder, declared)) if declared else folder
        while True:
            if os.path.exists(os.path.join(current, "Cargo.toml")):
                candidate = self.manifest(current)
                if "workspace" in candidate:
                    return current, candidate["workspace"]
            parent = os.path.dirname(current)
            if parent == current:
                return None, {}
            current = parent

    def package(self, folder):
        if folder in self.packages:
            return self.packages[folder]
        data = self.manifest(folder)
        registry = "/registry/src/" in folder
        base, workspace = (None, {}) if registry else self.workspace(folder)
        shared = workspace.get("package", {})

        def field(name, default=""):
            value = data["package"].get(name, default)
            return shared.get(name, default) if isinstance(value, dict) and value.get("workspace") else value

        deps = []
        tables = [(data, None)] + [(table, selector) for selector, table in data.get("target", {}).items()]
        for table, selector in tables:
            for kind in ("dependencies", "build-dependencies"):
                for alias, spec in table.get(kind, {}).items():
                    spec = {"version": spec} if isinstance(spec, str) else dict(spec)
                    origin = folder
                    if spec.get("workspace"):
                        inherited = workspace.get("dependencies", {})[alias]
                        inherited = {"version": inherited} if isinstance(inherited, str) else dict(inherited)
                        inherited["features"] = sorted(set(inherited.get("features", [])) | set(spec.get("features", [])))
                        inherited["optional"] = spec.get("optional", False)
                        spec, origin = inherited, base
                    deps.append({
                        "alias": alias, "name": spec.get("package", alias), "version": spec.get("version"),
                        "path": os.path.realpath(os.path.join(origin, spec["path"])) if "path" in spec else None,
                        "optional": spec.get("optional", False), "features": spec.get("features", []),
                        "default": spec.get("default-features", spec.get("default_features", True)),
                        "build": kind == "build-dependencies", "target": selector, "renamed": "package" in spec,
                    })
        lib = data.get("lib", {})
        source = lib.get("path", "src/lib.rs")
        build = data["package"].get("build", "build.rs" if os.path.exists(os.path.join(folder, "build.rs")) else False)
        proc = bool(lib.get("proc-macro") or lib.get("proc_macro"))
        package = {
            "name": data["package"]["name"], "version": field("version", "0.0.0"), "edition": field("edition", "2015"),
            "description": field("description"), "folder": folder, "deps": deps, "features": data.get("features", {}),
            "lib": lib.get("name", data["package"]["name"]).replace("-", "_"),
            "source": os.path.normpath(os.path.join(folder, source)),
            "kinds": ["proc-macro"] if proc else lib.get("crate-type", lib.get("crate_type", ["lib"])),
            "build": os.path.normpath(os.path.join(folder, build)) if build else None,
            "proc": proc, "registry": registry, "links": data["package"].get("links"),
        }
        self.packages[folder] = package
        return package

    def locate(self, parent, dep):
        if dep["path"]:
            return dep["path"]
        entry = self.locked[(parent["name"], parent["version"])]
        named = [item.split() for item in entry.get("dependencies", []) if item.split()[0] == dep["name"]]
        versions = [item[1] for item in named if len(item) > 1] or (self.versions.get(dep["name"], []) if named else [])
        fitting = [v for v in versions if version_matches(dep["version"], v)]
        if not fitting:
            return None
        key = f'{dep["name"]}-{max(fitting, key=version_key)}'
        if key not in self.registry:
            sys.exit(f"{key} is locked but not in the tree's cargo home")
        return self.registry[key]

    def resolve(self):
        pending = [(self.start, "default")]
        optional = {}
        weak = {}
        while pending:
            node, feature = pending.pop()
            folder, domain = node
            package = self.package(folder)
            fresh = node not in self.features
            enabled = self.features.setdefault(node, set())
            if fresh:
                for index, dep in enumerate(package["deps"]):
                    if not dep["optional"]:
                        self.follow(node, index, pending, optional, weak)
            if feature is None:
                continue
            if feature.startswith("dep:"):
                self.activate(node, feature[4:], pending, optional, weak)
                continue
            if "/" in feature:
                alias, inner = feature.split("/", 1)
                soft = alias.endswith("?")
                alias = alias.rstrip("?")
                if not soft:
                    self.activate(node, alias, pending, optional, weak)
                    if alias in package["features"] or any(d["alias"] == alias and d["optional"] and not self.hidden(package, alias) for d in package["deps"]):
                        pending.append((node, alias))
                weak.setdefault((node, alias), set()).add(inner)
                for child in self.edges.get((node, alias), []):
                    pending.append((child, inner))
                continue
            if feature in enabled:
                continue
            if feature in package["features"]:
                enabled.add(feature)
                for item in package["features"][feature]:
                    pending.append((node, item))
            elif any(d["alias"] == feature and d["optional"] for d in package["deps"]) and not self.hidden(package, feature):
                enabled.add(feature)
                self.activate(node, feature, pending, optional, weak)

    def hidden(self, package, alias):
        return any(f"dep:{alias}" in items for items in package["features"].values())

    def activate(self, node, alias, pending, optional, weak):
        package = self.package(node[0])
        for index, dep in enumerate(package["deps"]):
            if dep["alias"] == alias and dep["optional"] and (node, index) not in optional:
                optional[(node, index)] = True
                self.follow(node, index, pending, optional, weak)

    def follow(self, node, index, pending, optional, weak):
        folder, domain = node
        package = self.package(folder)
        dep = package["deps"][index]
        judged = "host" if dep["build"] else domain
        if dep["target"] and not target_applies(dep["target"], judged):
            return
        target = self.locate(package, dep)
        if target is None:
            return
        child_package = self.package(target)
        child = (target, "host" if dep["build"] or child_package["proc"] or domain == "host" else domain)
        self.edges.setdefault((node, dep["alias"]), [])
        if child not in self.edges[(node, dep["alias"])]:
            self.edges[(node, dep["alias"])].append(child)
        self.nodes.setdefault(node, {})[(child_package["lib"] if not dep["renamed"] else dep["alias"].replace("-", "_"), child, dep["build"])] = True
        pending.append((child, None))
        for feature in dep["features"] + (["default"] if dep["default"] else []) + sorted(weak.get((node, dep["alias"]), ())):
            pending.append((child, feature))

    def deps(self, node):
        return sorted(((alias, child) for alias, child, build in self.nodes.get(node, {}) if not build), key=lambda d: (d[0], d[1]))

    def order(self):
        seen, order = set(), []
        stack = [(self.start, False)]
        while stack:
            node, done = stack.pop()
            if done:
                order.append(node)
            elif node not in seen:
                seen.add(node)
                stack.append((node, True))
                stack.extend((child, False) for _, child in reversed(self.deps(node)))
        return order

    def relative(self, path):
        for folder in self.registry.values():
            if path == folder or path.startswith(folder + "/"):
                return "registry/" + os.path.basename(folder) + path[len(folder):]
        return os.path.relpath(path, self.root)


SOURCE_PATTERN = re.compile(r'(?:include|include_str|include_bytes)!\s*\(\s*(?:concat!\s*\(\s*env!\s*\(\s*"(CARGO_MANIFEST_DIR)"\s*\)\s*,\s*)?"([^"]+)"')
MODULE_PATTERN = re.compile(r'((?:#\[(?:"(?:[^"\\]|\\.)*"|\[[^\]]*\]|[^\[\]"])*\]\s*)*)(?:pub(?:\([^)]*\))?\s+)?\bmod\s+(?:r#)?([A-Za-z0-9_]+)\s*([;{])|([{}])')
PATH_PATTERN = re.compile(r'#\[path\s*=\s*"([^"]+)"\s*\]')
LITERAL_PATTERN = re.compile(r'"([^"\n{}]+\.(?:rs|json|ts|graphql|semio|wit|sql|csv|md|wgsl|txt|bin))"')
SCANNED = {}


def scan(path):
    """📄️ The files one source file names: `mod`, `#[path]` and `include*!`; test-only modules that do not exist are skipped."""
    if path in SCANNED:
        return SCANNED[path]
    with open(path, encoding="utf-8", errors="replace") as handle:
        text = re.sub(r"(?m)^\s*//.*$", "", handle.read())
    folder, name = os.path.split(path)
    stem = os.path.splitext(name)[0]
    found = []
    for match in SOURCE_PATTERN.finditer(text):
        found.append((("MANIFEST", match.group(2).lstrip("/")) if match.group(1) else (folder, match.group(2)), False))
    stack = []
    for match in MODULE_PATTERN.finditer(text):
        attributes, module, opener, brace = match.groups()
        if attributes and re.search(r"#\[cfg\(test\)\]", attributes):
            if opener == "{":
                stack.append(None)
            continue
        named = PATH_PATTERN.search(attributes or "")
        explicit = named.group(1) if named else None
        if brace:
            if brace == "{":
                stack.append(None)
            elif stack:
                stack.pop()
            continue
        inline = [part for part in stack if part]
        bases = [os.path.join(folder, *inline)] + ([os.path.join(folder, stem, *inline)] if stem not in ("lib", "main", "mod") else [])
        if opener == "{":
            stack.append(explicit or module)
            continue
        options = [os.path.join(base, explicit) for base in bases] if explicit else [o for base in bases for o in (os.path.join(base, module) + ".rs", os.path.join(base, module, "mod.rs"))]
        hit = next((o for o in options if os.path.isfile(o)), None)
        if hit:
            found.append(((os.path.dirname(hit), os.path.basename(hit)), False))
    for literal in LITERAL_PATTERN.findall(text):
        if "../" in literal:
            found.append(((folder, literal), False))
    SCANNED[path] = found
    return found


def sources(tree, package):
    seen, pending = {}, [package["source"]] + ([package["build"]] if package["build"] else [])
    while pending:
        path = os.path.normpath(pending.pop())
        if path in seen or not os.path.isfile(path):
            continue
        with open(path, "rb") as handle:
            seen[path] = hashlib.sha256(handle.read()).hexdigest()
        if path.endswith(".rs"):
            for (base, item), by_path in scan(path):
                base = package["folder"] if base == "MANIFEST" else base
                candidate = os.path.join(base, item)
                if by_path and not os.path.isfile(candidate):
                    candidate = os.path.join(os.path.dirname(path), item)
                pending.append(candidate)
    return {tree.relative(path): digest for path, digest in seen.items()}


def facts(tree, node):
    package = tree.package(node[0])
    return {
        "version": package["version"], "edition": package["edition"], "kinds": package["kinds"], "lib": package["lib"], "links": package["links"],
        "source": tree.relative(package["source"]), "registry": package["registry"],
        "features": sorted(tree.features[node]),
        "deps": [(alias, tree.package(child[0])["name"], tree.package(child[0])["version"], child[1]) for alias, child in tree.deps(node)],
        "description": package["description"],
    }


def compare(base, tree):
    by_key = {(base.package(n[0])["name"], base.package(n[0])["version"], n[1]): n for n in base.features}
    verdict = {}
    for node in tree.order():
        package = tree.package(node[0])
        other = by_key.get((package["name"], package["version"], node[1]))
        reasons = []
        if other is None:
            reasons.append("new")
        else:
            here, there = facts(tree, node), facts(base, other)
            reasons += [key for key in here if key != "description" and here[key] != there[key]]
            if not package["registry"] and sources(tree, package) != sources(base, base.package(other[0])):
                reasons.append("sources")
        if any(verdict[child][0] for _, child in tree.deps(node)):
            reasons.append("dependency")
        verdict[node] = (reasons, other)
    return verdict


def validate(tree, meta):
    """⚖️ Cargo's own resolution of the base (`cargo metadata`, the whole workspace with dev edges) must contain everything this resolver found."""
    with open(meta, "rb") as handle:
        view = mmap.mmap(handle.fileno(), 0, access=mmap.ACCESS_READ)
        start = view.find(b'"resolve":{') + len(b'"resolve":')
        end = view.find(b'},"target_directory"', start) + 1
        resolve = json.loads(view[start:end].decode("latin-1"))
    cargo = {}
    for entry in resolve["nodes"]:
        identity = entry["id"]
        tail = identity.rsplit("#", 1)[1]
        name, version = tail.split("@") if "@" in tail else (None, tail)
        if identity.startswith("path+"):
            folder = identity[len("path+file://"):].rsplit("#", 1)[0]
            from urllib.parse import unquote
            name = name or tree_name(unquote(folder.encode("latin-1").decode("utf-8")))
        cargo[(name, version)] = set(entry["features"])
    missing, excess = [], []
    for node in tree.features:
        package = tree.package(node[0])
        key = (package["name"], package["version"])
        if key not in cargo:
            missing.append(key)
        elif not tree.features[node] <= cargo[key]:
            excess.append((key, sorted(tree.features[node] - cargo[key])))
    print(f"oracle cargo metadata: {len(tree.features)} nodes, {len(missing)} unknown to cargo, {len(excess)} with a feature cargo does not enable")
    for item in (missing + excess)[:10]:
        print("  ", item)


def tree_name(folder):
    return read_toml(os.path.join(folder, "Cargo.toml"))["package"]["name"]


CHILD = None


def signal_group(group, number):
    try:
        os.killpg(group, number)
    except (ProcessLookupError, PermissionError):
        pass


MEMORY_LIMIT = 1280 << 20


def watched(child):
    """📏️ Waits for rustc, sampling its resident memory; above the limit its process group is killed."""
    peak = 0
    while child.poll() is None:
        sample = subprocess.run(["ps", "-o", "rss=", "-p", str(child.pid)], capture_output=True, text=True).stdout.strip()
        peak = max(peak, int(sample or 0) * 1024)
        if peak > MEMORY_LIMIT:
            signal_group(child.pid, signal.SIGKILL)
        time.sleep(0.2)
    return child.returncode, peak


def reap(pid):
    try:
        return os.waitpid(pid, os.WNOHANG)[0] != 0
    except ChildProcessError:
        return True


def stop(number, _frame=None):
    for name in (signal.SIGTERM, signal.SIGINT, signal.SIGHUP):
        signal.signal(name, signal.SIG_IGN)
    if CHILD:
        signal_group(CHILD.pid, signal.SIGTERM)
        deadline = time.time() + 10
        while time.time() < deadline and reap(CHILD.pid) is False:
            time.sleep(0.1)
        signal_group(CHILD.pid, signal.SIGKILL)
    print(f"stopped by signal {number}", flush=True)
    os._exit(128 + number)


def lane_units(lane):
    """🧱️ The units the lane's own component was linked from, named by the `.semio-deps` record of its hub library."""
    units = {}
    for root, domain in ((f"{lane}/wasm32-wasip2/release/build", "wasm"), (f"{lane}/release/build", "host")):
        for out in glob.glob(root + "/*/*/out"):
            for path in glob.glob(out + "/lib*"):
                match = re.match(r"lib(.+)-([0-9a-f]{16})\.(rmeta|dylib)$", os.path.basename(path))
                if match:
                    key = (domain, f"{match.group(1)}-{match.group(2)}")
                    if match.group(3) == "rmeta" and key in units:
                        continue
                    units[key] = {"path": path, "out": out, "lib": match.group(1), "package": out.split("/")[-3]}
    anchors = [u for (domain, name), u in units.items() if domain == "wasm" and u["lib"] == ANCHOR and os.path.exists(u["path"] + ".semio-deps")]
    if not anchors:
        sys.exit("the lane has no semio-hub-raster library record: not started")
    anchor = max(anchors, key=lambda u: os.path.getmtime(u["path"]))
    with open(anchor["path"] + ".semio-deps") as handle:
        used = [name for name, _ in json.load(handle)["dependencies"]] + [os.path.basename(anchor["path"])[3:-6]]
    chosen = {}
    for name in used:
        for domain in ("wasm", "host"):
            unit = units.get((domain, name))
            if unit:
                chosen[(domain, unit["package"], unit["lib"])] = unit
    for (domain, name), unit in units.items():
        if domain == "host" and unit["path"].endswith(".dylib"):
            known = chosen.get((domain, unit["package"], unit["lib"]))
            if known is None or os.path.getmtime(unit["path"]) > os.path.getmtime(known["path"]):
                chosen[(domain, unit["package"], unit["lib"])] = unit
    others = {}
    for (domain, name), unit in units.items():
        if not unit["path"].endswith(".dylib"):
            others.setdefault((domain, unit["package"], unit["lib"]), []).append(unit)
    for key, found in others.items():
        if key not in chosen:
            chosen[key] = sorted(found, key=lambda u: os.path.getmtime(u["path"]), reverse=True)
    return chosen


def unit_record(unit):
    """🧾️ The unit's own record: the files rustc read (absolute, or relative to the workspace that built it) and its features."""
    base = os.path.basename(unit["path"])[3:].rsplit(".", 1)[0]
    with open(os.path.join(unit["out"], base + ".d"), encoding="utf-8") as handle:
        lines = handle.read().splitlines()
    inputs = [line[:-1].replace("\\ ", " ") for line in lines if line.endswith(":") and not line.startswith("#") and ": " not in line]
    prints = glob.glob(os.path.dirname(unit["out"]) + "/fingerprint/*lib-*.json")
    features = None
    if prints:
        with open(prints[0]) as handle:
            features = sorted(json.loads(json.load(handle)["features"]))
    return inputs, features


def same_inputs(tree, base, inputs, built):
    for path in inputs:
        if "/registry/src/" in path:
            key, _, rest = path.split("/registry/src/", 1)[1].split("/", 1)[1].partition("/")
            mine = tree.registry.get(key)
            if not mine or not os.path.isfile(os.path.join(mine, rest)):
                return f"registry {key} absent here"
            continue
        if not path.startswith("/"):
            path = next((p for p in (os.path.join(base.root, path), os.path.join(base.root, os.path.dirname(ROOT_MANIFEST), path)) if os.path.isfile(p)), os.path.join(base.root, path))
        path = os.path.normpath(path)
        if "/.cache/" in path or path.startswith("/Users/ueli/.l/"):
            continue
        if not path.startswith(base.root + "/"):
            return f"input outside the base tree: {path}"
        relative = path[len(base.root) + 1:]
        mine = os.path.join(tree.root, relative)
        if not os.path.isfile(path) or os.path.getmtime(path) > built:
            return f"base changed after the build: {relative}"
        if not os.path.isfile(mine) or open(mine, "rb").read() != open(path, "rb").read():
            return f"differs: {relative}"
    return None


def stamp_of(args, below, record, folder):
    """🔖️ The command, the outputs below it and the bytes of every file rustc said it read."""
    digest = hashlib.sha256(json.dumps([args, below]).encode())
    if os.path.isfile(record):
        with open(record, encoding="utf-8") as handle:
            for line in handle.read().splitlines():
                path = os.path.join(folder, line[:-1].replace("\\ ", " "))
                if line.endswith(":") and not line.startswith("#") and ": " not in line and os.path.isfile(path):
                    with open(path, "rb") as source:
                        digest.update(source.read())
    return digest.hexdigest()


def check(tree, base, lane, out, build):
    global CHILD
    units = lane_units(lane)
    verdict = compare(base, tree)
    print(f"lane {lane}\nbase {base.root}", flush=True)
    reused, why = {}, {}
    for node in tree.order():
        package = tree.package(node[0])
        reasons = list(verdict[node][0])
        candidates = units.get((node[1], package["name"], package["lib"]))
        candidates = candidates if isinstance(candidates, list) else [candidates] if candidates else []
        if not package["proc"] and any(child not in reused for _, child in tree.deps(node)):
            reasons.append("dependency")
        if not candidates:
            reasons.append("no library in the lane")
        elif not reasons:
            trouble = None
            for unit in candidates:
                inputs, features = unit_record(unit)
                trouble = same_inputs(tree, base, inputs, os.path.getmtime(unit["path"]))
                if features is not None and features != sorted(tree.features[node]):
                    trouble = f"features differ: lane {features}"
                if not trouble:
                    reused[node] = unit["path"]
                    break
            if trouble:
                reasons.append(trouble)
        why[node] = reasons
    needed, pending = set(), [tree.start]
    while pending:
        node = pending.pop()
        if node in needed:
            continue
        needed.add(node)
        if not (node in reused and tree.package(node[0])["proc"]):
            pending.extend(child for _, child in tree.deps(node))
    todo = [node for node in tree.order() if node in needed and node not in reused]
    print(f"{len(tree.order())} crates: {len(needed & set(reused))} taken from the lane, {len(todo)} to {'build' if build else 'check'}", flush=True)
    os.makedirs(out, exist_ok=True)
    with open(os.path.join(out, "why.json"), "w") as handle:
        json.dump({tree.package(node[0])["name"] + ":" + node[1]: why[node] for node in todo}, handle, indent=0)
    search = {os.path.dirname(path) for path in reused.values()} | {u["out"] for found in units.values() for u in (found if isinstance(found, list) else [found])} | {out}
    with open(os.path.join(out, "search.args"), "w") as handle:
        handle.write("\n".join(f"-Ldependency={folder}" for folder in sorted(search)))
    checked, keys, failed, parent = {}, {}, set(), os.getppid()
    for position, node in enumerate(todo, 1):
        if os.getppid() != parent:
            stop(signal.SIGHUP)
        if os.path.exists(os.path.join(out, "pause")):
            print(f"PAUSED before [{position}/{len(todo)}]: remove {out}/pause and run again", flush=True)
            return 3
        disk = os.statvfs(out)
        if disk.f_bavail * disk.f_frsize < 14 << 30:
            sys.exit("less than 14 GiB free, stopping")
        package = tree.package(node[0])
        label = f'[{position}/{len(todo)}] {package["name"]}'
        blocked = [tree.package(child[0])["name"] for _, child in tree.deps(node) if child in failed]
        if blocked:
            failed.add(node)
            print(f"SKIP  {label}: needs {blocked[0]}", flush=True)
            continue
        if package["build"]:
            failed.add(node)
            print(f"CARGO {label}: has a build script and is not in the lane; check it with cargo ({why[node]})", flush=True)
            continue
        domain = node[1]
        tag = f"-{domain}-check"
        args = [RUSTC, "--crate-name", package["lib"], "--edition", package["edition"], package["source"],
                "--crate-type", "proc-macro" if package["proc"] else "cdylib" if "cdylib" in package["kinds"] else "lib",
                "--emit=dep-info,link" if package["proc"] or (build and "cdylib" in package["kinds"]) else "--emit=dep-info,metadata,link" if build or node[1] == "host" else "--emit=dep-info,metadata", "-C", "opt-level=s", "-C", "debug-assertions=off",
                "-C", "overflow-checks=off", "-Z", "threads=2", "-Z", "share-generics=yes", "-Z", "unstable-options",
                "-C", "extra-filename=" + tag, "-C", "metadata=check" + package["lib"] + domain, "--cap-lints", "allow",
                "--out-dir", out, "@" + os.path.join(out, "search.args")]
        if domain == "wasm":
            args += ["--target", TRIPLES["wasm"]]
        if build:
            args += ["-C", "codegen-units=16"]
            if "cdylib" in package["kinds"]:
                args += ["-C", "strip=symbols", "-C", "link-arg=--max-memory=536870912", "-C", "link-arg=-zstack-size=8388608"]
        if package["proc"]:
            args += ["--extern", "proc_macro", "-C", "prefer-dynamic"]
        for alias, child in tree.deps(node):
            path = checked.get(child) or reused[child]
            for library in (path, path[: -len("rmeta")] + "rlib"):
                if os.path.isfile(library):
                    args += ["--extern", f"{alias}={library}"]
        for feature in sorted(tree.features[node]):
            args += ["--cfg", f'feature="{feature}"']
        numbers = re.split(r"[-+]", package["version"])[0].split(".")
        env = dict(os.environ, CARGO_MANIFEST_DIR=package["folder"], CARGO_PKG_NAME=package["name"], CARGO_PKG_VERSION=package["version"],
                   CARGO_PKG_VERSION_MAJOR=numbers[0], CARGO_PKG_VERSION_MINOR=numbers[1], CARGO_PKG_VERSION_PATCH=numbers[2],
                   CARGO_PKG_DESCRIPTION=package["description"], CARGO_PKG_AUTHORS="", CARGO_CRATE_NAME=package["lib"], SEMIO_BUILD_MODE="release")
        suffix = "dylib" if package["proc"] else "wasm" if build and "cdylib" in package["kinds"] else "rmeta"
        output = os.path.join(out, ("" if suffix == "wasm" else "lib") + f'{package["lib"]}{tag}.{suffix}')
        record, stamp = os.path.join(out, package["lib"] + tag + ".d"), output + ".stamp"
        below = [keys.get(child, reused.get(child, "")) for _, child in tree.deps(node)]
        if os.path.isfile(output) and os.path.isfile(stamp):
            with open(stamp) as handle:
                if handle.read() == stamp_of(args, below, record, package["folder"]):
                    checked[node], keys[node] = output, handle.name + str(os.path.getmtime(output))
                    print(f"KEPT  {label}", flush=True)
                    continue
        began = time.time()
        with open(os.path.join(out, package["lib"] + ".err"), "w") as errors:
            CHILD = subprocess.Popen(args, env=env, cwd=package["folder"], stdout=errors, stderr=errors, start_new_session=True)
            code, peak = watched(CHILD)
        CHILD = None
        if peak > MEMORY_LIMIT:
            failed.add(node)
            print(f"MEMORY {label}: rustc passed {MEMORY_LIMIT >> 20} MiB and was killed", flush=True)
            continue
        if code < 0:
            sys.exit(f"{label}: rustc was signalled ({-code}), stopping")
        if code:
            failed.add(node)
            print(f"FAIL  {label} {time.time() - began:.0f}s {errors.name}", flush=True)
            with open(errors.name) as handle:
                print(handle.read()[:2500], flush=True)
        else:
            os.remove(errors.name)
            checked[node], keys[node] = output, stamp + str(os.path.getmtime(output) if os.path.isfile(output) else 0)
            if os.path.isfile(record):
                with open(stamp, "w") as handle:
                    handle.write(stamp_of(args, below, record, package["folder"]))
            if suffix == "wasm":
                print(f"component {output} {os.path.getsize(output)} bytes", flush=True)
            print(f"CLEAN {label} {time.time() - began:.0f}s {peak >> 20}MiB", flush=True)
    print(f"checked {len(checked)} clean, {len(failed)} failed or skipped")
    return 1 if failed else 0


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("mode", choices=("plan", "check", "build"))
    parser.add_argument("--tree", default=TREE)
    parser.add_argument("--base", default="/private/tmp/p6/app")
    parser.add_argument("--meta")
    parser.add_argument("--list", action="store_true")
    parser.add_argument("--lane")
    parser.add_argument("--out", default=TREE + "/.cache/lane-check")
    options = parser.parse_args()
    for name in (signal.SIGTERM, signal.SIGINT, signal.SIGHUP):
        signal.signal(name, stop)
    tree = Tree(options.tree)
    base = Tree(options.base)
    if options.mode != "plan":
        if not options.lane or not os.path.isdir(options.lane + "/wasm32-wasip2/release/build"):
            sys.exit("--lane <finished release lane, as named by its owner> is required")
        sys.exit(check(tree, base, os.path.realpath(options.lane), options.out + "-" + options.mode, options.mode == "build"))
    if options.meta:
        validate(base, options.meta)
    verdict = compare(base, tree)
    order = tree.order()
    todo = [n for n in order if verdict[n][0]]
    own = [n for n in todo if verdict[n][0] != ["dependency"]]
    registry = sum(tree.package(n[0])["registry"] for n in order)
    print(f"base {len(base.order())} crates, tree {len(order)} crates ({registry} from the registry)")
    print(f"identical including all dependencies: {len(order) - len(todo)} (registry {sum(tree.package(n[0])['registry'] for n in order if not verdict[n][0])})")
    print(f"to check: {len(todo)} ({len(own)} different themselves, {len(todo) - len(own)} only through a dependency)")
    print(f"to check with a build script: {[tree.package(n[0])['name'] for n in todo if tree.package(n[0])['build']]}")
    print(f"to check, host side: {[tree.package(n[0])['name'] for n in todo if n[1] == 'host']}")
    if options.list:
        for position, node in enumerate(todo, 1):
            print(f"{position:4} {tree.package(node[0])['name']}  [{', '.join(verdict[node][0])}]")


if __name__ == "__main__":
    main()
