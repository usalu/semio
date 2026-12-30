#!/usr/bin/env python3
"""🔬️ Holds a sealed native graph against the project files themselves, without the producer and without a TypeScript graph: python3.11+ -I check-against-sources.py <repository> <sealed generation or .graph> <new result file> [--sample=30] [--compiled=<cargo target folder>]
Over the whole tree it compares project names and roots. For the sample it compares declared targets, commands, outputs, target dependencies, project edges, and whether each cacheable target selects the files that its crate or script reads.
With --compiled the files rustc itself recorded (`.d`) are a second measure, for every crate in that folder. Not checked: whether a target lists more than it needs, macros that name files by computed paths, and targets that are not cacheable."""
import collections, hashlib, importlib.util, json, os, re, sys, tomllib
from functools import lru_cache
from pathlib import Path

spec = importlib.util.spec_from_file_location("graphs", Path(__file__).resolve().parent / "compare-graphs.py")
sys.dont_write_bytecode = True
graphs = importlib.util.module_from_spec(spec)
spec.loader.exec_module(graphs)

SKIPPED = {".git", ".🧬semio", ".nx", ".cache", ".r", "node_modules", "dist", "target", ".venv", "venv", "__pycache__", ".next", ".turbo", "temp", "🗑️generated", "secrets"}
PROJECT, CRATE, PACKAGE, SCRIPT = "📋️project.json", "Cargo.toml", "package.json", "📜️script.ts"
CODE = (".ts", ".tsx", ".mts", ".cts", ".js", ".jsx", ".mjs", ".cjs")
NOISE = re.compile(r'//[^\n]*|/\*.*?\*/|(?P<raw>b?r(?P<h>#*)".*?"(?P=h))|(?P<text>b?"(?:\\.|[^"\\])*")|(?P<letter>\'(?:\\.[^\']*|[^\'\\])\')', re.S)
ITEM = re.compile(r'(?P<marks>(?:#\s*\[[^\n]*?\]\s*)*)(?:pub(?:\([^)]*\))?\s+)?mod\s+(?:r#)?(?P<name>\w+)\s*(?P<end>[;{])|(?P<include>include(?:_str|_bytes)?)!\s*[(\[{]\s*(?P<file>"(?:\\.|[^"\\])*")\s*,?\s*[)\]}]|(?P<brace>[{}])')
PATH = re.compile(r'path\s*=\s*"((?:\\.|[^"\\])*)"')
IMPORT = re.compile(r'''(?:^|[;}\n])\s*(?:import|export)\b(?!\s*type\b)[^;'"`(]*?\bfrom\s*["']([^"'\n]+)["']|(?:^|[;}\n])\s*import\s*["']([^"'\n]+)["']''')


def normal(*parts):
    path = os.path.normpath("/".join(part for part in parts if part))
    return "" if path == "." else path


class Sources:
    """🌳️ The project files of a repository, read here and nowhere else."""

    def __init__(self, root):
        self.root, self.manifests, self.declared, self.packages = root, {}, {}, {}
        for place, folders, files in os.walk(root):
            folders[:] = [name for name in folders if name not in SKIPPED and not name.startswith(".env")]
            at = normal(os.path.relpath(place, root))
            if CRATE in files:
                self.manifests[at] = tomllib.loads(self.text(normal(at, CRATE)))
            if PROJECT in files:
                self.declared[at] = json.loads(self.text(normal(at, PROJECT)))
            if PACKAGE in files:
                try:
                    self.packages[at] = json.loads(self.text(normal(at, PACKAGE)))
                except ValueError:
                    pass
        self.crates = {at: row["package"]["name"] for at, row in self.manifests.items() if "package" in row}
        self.names = {at: self.declared[at].get("name") if at in self.declared else self.crates[at] for at in self.declared.keys() | self.crates.keys()}
        self.by_package = {self.packages[at].get("name"): name for at, name in sorted(self.names.items()) if at in self.packages}

    @lru_cache(64)
    def text(self, path):
        return (self.root / path).read_text("utf-8", "replace")

    @lru_cache(None)
    def is_file(self, path):
        return (self.root / path).is_file()

    def owner(self, path):
        while path and path not in self.names:
            path = path.rpartition("/")[0]
        return self.names.get(path)

    @lru_cache(None)
    def crate_paths(self, at, kinds):
        """🔗️ The folders of the path dependencies of one crate, by the tables named in `kinds`."""
        manifest, found = self.manifests[at], set()
        base = at
        while "workspace" not in self.manifests.get(base, {}):
            if not base:
                break
            base = base.rpartition("/")[0]
        shared = self.manifests.get(base, {}).get("workspace", {}).get("dependencies", {})
        for tables in [manifest, *manifest.get("target", {}).values()]:
            for kind in kinds:
                for alias, row in tables.get(kind, {}).items():
                    row, start = (row, at) if isinstance(row, dict) else ({}, at)
                    if row.get("workspace") is True:
                        row, start = shared.get(alias), base
                    if isinstance(row, dict) and "path" in row:
                        found.add(normal(start, row["path"]))
        return found

    def closure(self, at, tests):
        found, pending = {at}, [(at, ("dependencies", "build-dependencies") + (("dev-dependencies",) if tests else ()))]
        while pending:
            place, kinds = pending.pop()
            for child in self.crate_paths(place, kinds):
                if child in self.crates and child not in found:
                    found.add(child)
                    pending.append((child, ("dependencies", "build-dependencies")))
        return found

    def entries(self, at, tests):
        """🚪️ The files cargo hands to rustc for one crate."""
        manifest, found = self.manifests[at], set()
        rows = [manifest.get("lib", {"path": "src/lib.rs"})] + manifest.get("bin", [])
        rows += [row for kind in ("test", "example", "bench") for row in manifest.get(kind, [])] if tests else []
        build = manifest["package"].get("build", "build.rs")
        for path in [row.get("path") for row in rows] + ["src/main.rs"] + ([build] if isinstance(build, str) else []):
            if path and self.is_file(normal(at, path)):
                found.add(normal(at, path))
        return found

    @lru_cache(None)
    def reads(self, path, folder, tests):
        """🦀️ The files one Rust file names: its modules, each with the folder of its own modules, and its included files."""
        words = []

        def mask(found):
            if found["raw"] or found["text"]:
                words.append(found[0])
                return f'"{len(words) - 1}"'
            return "' '" if found["letter"] else " "
        text = NOISE.sub(mask, self.text(path))
        here, modules, files = path.rpartition("/")[0], set(), set()

        def spelled(number):
            word = words[int(number.strip('"'))]
            word = re.sub(r"\\\n\s*", "", word[word.index('"') + 1:word.rindex('"')])
            return re.sub(r"\\u\{([0-9a-fA-F]+)\}", lambda found: chr(int(found[1], 16)), word)
        inline, depth, dead = [], 0, None
        for found in ITEM.finditer(text):
            if found["brace"]:
                depth += 1 if found["brace"] == "{" else -1
                if found["brace"] == "}":
                    while inline and inline[-1][1] > depth:
                        inline.pop()
                    dead = None if dead is not None and depth < dead else dead
                continue
            skipped = dead is not None
            if found["include"]:
                if not skipped:
                    files.add((normal(here, spelled(found["file"])), found["include"] == "include"))
                continue
            only_tests = re.search(r"cfg\s*\(\s*(?:test|all\s*\(\s*test)\b", found["marks"])
            given = PATH.search(found["marks"])
            given = spelled(given[1]) if given else None
            if found["end"] == "{":
                depth += 1
                inline.append((given or found["name"], depth))
                if only_tests and not tests and dead is None:
                    dead = depth
                continue
            if skipped or only_tests and not tests:
                continue
            inner = [name for name, _ in inline]
            if given:
                child = normal(folder, *inner, given) if inner else normal(here, given)
                modules.add((child, child.rpartition("/")[0]))
                continue
            stem = normal(folder, *inner, found["name"])
            modules.add((stem + ".rs", stem) if self.is_file(stem + ".rs") else (stem + "/mod.rs", stem))
        return modules, files

    @lru_cache(None)
    def crate_files(self, at, tests):
        """📚️ Every file of one crate, and the names that lead nowhere."""
        found, lost, pending = {normal(at, CRATE)}, set(), [(path, path.rpartition("/")[0]) for path in self.entries(at, tests)]
        while pending:
            path, folder = pending.pop()
            if path in found:
                continue
            if not self.is_file(path):
                lost.add(path)
                continue
            found.add(path)
            modules, files = self.reads(path, folder, tests)
            pending += modules
            for file, code in files:
                if code:
                    pending.append((file, file.rpartition("/")[0]))
                elif self.is_file(file):
                    found.add(file)
                else:
                    lost.add(file)
        return found, lost

    def script_files(self, path):
        """📜️ A script and every file it imports by a relative path."""
        found, pending = set(), [path]
        while pending:
            path = pending.pop()
            if path in found or not self.is_file(path):
                continue
            found.add(path)
            if path.endswith(CODE):
                pending += [normal(path.rpartition("/")[0], word) for pair in IMPORT.findall(self.text(path)) for word in pair if word.startswith(".")]
        return found

    def edges(self, at):
        """🔗️ The projects one project names in its own files."""
        found = set()
        if at in self.crates:
            found |= {self.owner(path) for path in self.crate_paths(at, ("dependencies", "build-dependencies", "dev-dependencies"))}
        package = self.packages.get(at) or {}
        for kind in ("dependencies", "devDependencies", "peerDependencies", "optionalDependencies"):
            found |= {self.by_package.get(name) for name in package.get(kind) or {}}
        found |= set((self.declared.get(at) or {}).get("implicitDependencies") or []) & set(self.names.values())
        return found - {None, self.names[at]}


class Check:
    def __init__(self, sources, side):
        self.sources, self.side, self.findings, self.counts = sources, side, [], collections.Counter()
        self.lists, self.globs = {}, {}

    def note(self, kind, task, detail):
        self.findings.append({"kind": kind, "task": task, "detail": detail})

    def list(self, digest):
        if digest not in self.lists:
            place = self.side.lists.get(digest)
            if place is None:
                return None
            with open(place[0], "rb") as rows:
                rows.seek(place[1])
                self.lists[digest] = frozenset(path.removeprefix(graphs.PLACE) for path in json.loads(rows.read(place[2]))["files"])
        return self.lists[digest]

    def selection(self, name, target):
        """🎯️ A question whether a target of the seal selects a file."""
        rows = self.side.expand(name, target.get("inputs") if target.get("inputs") is not None else graphs.DEFAULT)
        lists = [self.list(value) for label, value in rows if label == "closure"]
        files = {value for label, value in rows if label == "file"}
        barred = {value for label, value in rows if label == "exclude"}
        for label, value in rows:
            if label == "unsupported" or label == "closure" and self.list(value) is None:
                self.note("input nobody can read", name, value)
        folders = collections.defaultdict(list)
        for pattern in filter(graphs.WILD.search, files):
            folders[graphs.folder(pattern)[0]].append(pattern)

        def hit(patterns, path):
            return any(pattern == path or path.startswith(graphs.folder(pattern)[0]) and (found := graphs.matcher(pattern)) and found.fullmatch(path) for pattern in patterns)

        def chosen(path):
            if any(path in row for row in lists if row):
                return True
            near = [pattern for at in range(len(path) + 1) if at == 0 or path[at - 1] == "/" for pattern in folders.get(path[:at], ())]
            return (path in files or hit(near, path)) and not hit(barred, path)
        return chosen

    def names(self):
        sealed = {name: row.get("root", "").removeprefix("./") for name, row in self.side.projects.items()}
        sealed = {name: "" if root == "." else root for name, root in sealed.items()}
        self.counts.update({"projects in the files": len(self.sources.names), "projects in the seal": len(sealed)})
        known = {name: at for at, name in self.sources.names.items()}
        for at, name in sorted(self.sources.names.items()):
            if name not in sealed:
                self.note("project missing in the seal", name, at)
            elif sealed[name] != at:
                self.note("project at another place", name, [at, sealed[name]])
        for name in sorted(sealed.keys() - known.keys()):
            self.note("project without a file", name, sealed[name])

    def sample(self, size):
        """🎲️ The same projects for the same tree: spread over the kinds of project, ordered by the digest of their folder."""
        kinds = collections.defaultdict(list)
        for at, name in self.sources.names.items():
            if name in self.side.projects:
                kinds[at in self.sources.crates, at in self.sources.declared, at in self.sources.packages].append(at)
        rows = [sorted(row, key=lambda at: hashlib.sha256(at.encode()).digest()) for _, row in sorted(kinds.items())]
        found = []
        while len(found) < size and any(rows):
            found += [row.pop(0) for row in rows if row]
        return found[:size]

    def project(self, at):
        name, sources = self.sources.names[at], self.sources
        row, declared = self.side.projects[name], (sources.declared.get(at) or {}).get("targets") or {}
        targets = row["targets"]
        wanted = set(declared) | ({"build", "check", "test"} if at in sources.crates else set())
        self.counts.update({"sampled projects": 1, "sampled targets": len(targets), "declared targets": len(wanted)})
        for lost in sorted(wanted - targets.keys()):
            self.note("target missing", f"{name}:{lost}", "")
        if targets.keys() - wanted:
            self.note("target only in the seal (to read)", name, sorted(targets.keys() - wanted))
        for key, target in declared.items():
            if key in targets:
                self.declaration(f"{name}:{key}", target, targets[key], row)
        edges, sealed = sources.edges(at), set(self.side.edges.get(name, ()))
        self.counts["declared edges"] += len(edges)
        if edges - sealed:
            self.note("edge missing", name, sorted(edges - sealed))
        if sealed - edges:
            self.note("edge only in the seal (imports, to read)", name, sorted(sealed - edges))
        for key, target in sorted(targets.items()):
            if graphs.cached(target):
                self.inputs(at, name, key, target, declared.get(key))
            else:
                self.counts["targets that never replay"] += 1

    def declaration(self, task, wanted, target, row):
        options = wanted.get("options") or {}
        command = options.get("command") or wanted.get("command")
        if command and (target.get("execution") or {}).get("command") != command:
            self.note("command", task, [command, (target.get("execution") or {}).get("command")])
        for field in ("outputs", "dependsOn"):
            held = {graphs.canonical(value) for value in target.get(field) or []}
            lost = [value for value in wanted.get(field) or [] if graphs.canonical(value) not in held]
            if lost:
                self.note(f"{field} missing", task, lost)
        if wanted.get("cache") is False and graphs.cached(target):
            self.note("cacheable against the declaration", task, "")

    def inputs(self, at, name, key, target, declared):
        sources, wanted = self.sources, set()
        words = " ".join(map(str, [(target.get("execution") or {}).get("command") or "", *(((target.get("execution") or {}).get("nativeOwnerCommand") or {}).get("arguments") or [])]))
        native = at in sources.crates and key in ("build", "check", "test")
        if native:
            tests = key == "test"
            wanted.add("Cargo.lock")
            for place in sources.closure(at, tests):
                wanted |= sources.crate_files(place, tests and place == at)[0]
        script = normal(at, SCRIPT)
        if SCRIPT in words and sources.is_file(script) and "./" + SCRIPT in words:
            wanted |= sources.script_files(script)
        if not wanted:
            self.counts["cacheable targets without a measure"] += 1
            return
        chosen = self.selection(name, target)
        lost = sorted(path for path in wanted if not chosen(path))
        self.counts.update({"cacheable targets measured": 1, "files asked for": len(wanted), "files not selected": len(lost)})
        if lost:
            self.note("input missing", f"{name}:{key}", {"count": len(lost), "of": len(wanted), "first": lost[:12]})

    def compiled(self, folder):
        """🧾️ The files rustc recorded for each library, against the `check` of its crate and against the reading here."""
        by_crate = {name.replace("-", "_"): at for at, name in self.sources.crates.items()}
        by_crate.update({row["lib"]["name"]: at for at, row in self.sources.manifests.items() if at in self.sources.crates and "name" in row.get("lib", {})})
        prefix = str(self.sources.root) + "/"
        for path in sorted(Path(folder).rglob("*.d")):
            at = by_crate.get(path.name.rpartition("-")[0])
            text = path.read_text("utf-8", "replace")
            line = next((line for line in text.splitlines() if re.match(r".*\.rmeta: ", line)), None)
            if at is None or line is None:
                continue
            files = {normal(word.replace("\\ ", " ")) for word in re.split(r"(?<!\\) ", line.partition(".rmeta: ")[2]) if word}
            files = {word.removeprefix(prefix) for word in files if word.startswith(prefix)}
            files = {word for word in files if not SKIPPED & set(word.split("/"))}
            name = self.sources.names[at]
            target = self.side.target(name, "check")
            if not files or target is None:
                continue
            unread = files - self.sources.crate_files(at, False)[0]
            self.counts.update({"compiled crates": 1, "files rustc read": len(files), "of them not found by the reading here": len(unread)})
            if not graphs.cached(target):
                self.counts["compiled crates whose check never replays"] += 1
                continue
            chosen = self.selection(name, target)
            lost = sorted(word for word in files if not chosen(word))
            self.counts["files rustc read and check does not select"] += len(lost)
            if lost:
                self.note("compiled input missing", f"{name}:check", {"count": len(lost), "of": len(files), "first": lost[:12]})


def main(words):
    flags = dict(word[2:].split("=", 1) for word in words if word.startswith("--"))
    paths = [Path(word).resolve() for word in words if not word.startswith("--")]
    if len(paths) != 3 or set(flags) - {"sample", "compiled"} or paths[2].exists():
        raise SystemExit(__doc__)
    check = Check(Sources(paths[0]), graphs.Side(paths[1]))
    check.names()
    sample = check.sample(int(flags.get("sample", 30)))
    for at in sample:
        check.project(at)
    lost = set().union(*(check.sources.crate_files(at, True)[1] for at in sample if at in check.sources.crates))
    check.counts["names in Rust files that lead nowhere"] = len(lost)
    if "compiled" in flags:
        check.compiled(flags["compiled"])
    kinds = collections.Counter(row["kind"] for row in check.findings)
    document = {"seal": check.side.sha256, "sample": [check.sources.names[at] for at in sample], "counts": check.counts, "kinds": kinds, "findings": check.findings, "nowhere": sorted(lost)}
    paths[2].write_text(json.dumps(document, ensure_ascii=False, indent=1) + "\n", "utf-8")
    print(json.dumps({"counts": check.counts, "kinds": kinds}, ensure_ascii=False, indent=1))
    return int(any(not kind.endswith("to read)") for kind in kinds))


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
