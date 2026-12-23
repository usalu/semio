"""🔤️ Names a `use` list asks a workspace crate for that the providing module neither defines nor passes on.

usage: python3 -I names.py [--all] [--hours N] [--hot PATH]... [--overlay DIR] [ROOT_MANIFEST]...
Without --all only findings that touch a hot file are printed: changed within N hours (6), given with --hot, or taken from the overlay.
--overlay reads any file that exists under DIR instead of the live one (to replay an older state). Nothing is built or written to the tree."""
import importlib.util, os, pathlib, pickle, re, sys, time

HERE = pathlib.Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("frozen", HERE / "frozen-build.py")
frozen = importlib.util.module_from_spec(spec)
spec.loader.exec_module(frozen)
from pip._vendor import tomli

CACHE_FILE = frozen.CACHE.parent / "names.pickle"
FORMAT = 3
OPEN = {"{": "}", "(": ")", "[": "]"}
QUIET = {"include", "thread_local", "assert", "assert_eq", "compile_error", "const_assert"}
ITEMS = {"struct", "enum", "union", "trait", "type", "fn", "const", "static"}


class Summary:
    """What one scope (a file or an inline module) declares."""

    def __init__(self):
        self.items, self.exported, self.opaque = set(), set(), set()
        self.uses, self.inline, self.files, self.includes = [], [], [], []


def use_tree(tokens, i, prefix, out):
    """Collects (path, alias, line) leaves of the tree starting at tokens[i]; returns the index after it."""
    path = list(prefix)
    while i < len(tokens):
        token = tokens[i][0]
        if token == "{":
            i += 1
            while i < len(tokens) and tokens[i][0] != "}":
                i = use_tree(tokens, i, path, out)
                if i < len(tokens) and tokens[i][0] == ",":
                    i += 1
            return i + 1
        if token == ":":
            if not path:
                path.append("")
            i += 2
            continue
        if token == "*":
            out.append((path, "*", tokens[i][1]))
            return i + 1
        if token == "as":
            out.append((path, tokens[i + 1][0], tokens[i][1]))
            return i + 2
        if token in (",", ";", "}"):
            break
        path.append(token)
        i += 1
    if path:
        name = path[-2] if path[-1] == "self" and len(path) > 1 else path[-1]
        out.append((path, name, tokens[i - 1][1]))
    return i


def scan(tokens, pairs, lo, hi, scope, module_level, nested):
    i, attrs_path, exported = lo, None, False
    public = False
    while i < hi:
        token = tokens[i][0]
        after = tokens[i + 1][0] if i + 1 < hi else ""
        if token == "#" and (after == "[" or after == "!"):
            start = i + (2 if after == "!" else 1)
            end = pairs.get(start, start)
            words = [t[0] for t in tokens[start + 1:end]]
            if words[:2] == ["path", "="]:
                attrs_path = frozen.literal(words[2])
            if "macro_export" in words:
                exported = True
            if "proc_macro_derive" in words:
                at = words.index("proc_macro_derive") + 2
                scope.items.add(words[at])
            i = end + 1
            continue
        if token == "use":
            leaves = []
            i = use_tree(tokens, i + 1, [], leaves)
            for path, alias, line in leaves:
                scope.uses.append((path, alias, line, public, module_level, nested))
            public = False
            continue
        if token == "extern" and after == "crate" and i + 2 < hi:
            name = tokens[i + 2][0]
            renamed = i + 4 < hi and tokens[i + 3][0] == "as"
            scope.uses.append((["", name], tokens[i + 4][0] if renamed else name, tokens[i][1], public, module_level, nested))
            i, public, attrs_path = i + (5 if renamed else 3), False, None
            continue
        if token == "pub":
            public = True
            i += 1
            if after == "(":
                i = pairs.get(i, i) + 1
            continue
        if module_level and token == "mod" and i + 2 < hi and re.fullmatch(r"[A-Za-z_]\w*", after):
            following = tokens[i + 2][0]
            if following == "{":
                child = Summary()
                end = pairs.get(i + 2, hi)
                scan(tokens, pairs, i + 3, end, child, True, nested + [attrs_path or after])
                scope.inline.append((after, child, attrs_path or after))
                i = end + 1
            else:
                scope.files.append((after, attrs_path, list(nested)))
                i += 3
            attrs_path, public = None, False
            continue
        if token == "macro_rules" and after == "!":
            name = tokens[i + 2][0]
            (scope.exported if exported else scope.items).add(name)
            scope.items.add(name)
            i = pairs.get(i + 3, i + 3) + 1
            exported = False
            continue
        if after == "!" and i + 2 < hi and re.fullmatch(r"[A-Za-z_]\w*", token):
            start = i + 2
            if tokens[start][0] in OPEN:
                end = pairs.get(start, start)
                if module_level:
                    named = frozen.literal(tokens[start + 1][0]) if token == "include" else None
                    if named is not None:
                        scope.includes.append(named)
                    else:
                        scope.opaque.update(t[0] for t in tokens[start + 1:end] if re.fullmatch(r"[A-Za-z_]\w*", t[0]))
                        if token not in QUIET:
                            scope.opaque.add("!")
                i = end + 1
                continue
        if token == "impl":
            j = i + 1
            while j < hi and tokens[j][0] not in ("{", ";"):
                j = pairs.get(j, j) + 1
            if j < hi and tokens[j][0] == "{":
                scan(tokens, pairs, j + 1, pairs.get(j, j), scope, False, nested)
                j = pairs.get(j, j)
            i, public, attrs_path = j + 1, False, None
            continue
        if module_level and token in ITEMS:
            if token == "const" and after in ("fn", "unsafe", "extern", "async"):
                i += 1
                continue
            at = i + 2 if after == "mut" else i + 1
            if at < hi and re.fullmatch(r"[A-Za-z_]\w*", tokens[at][0]):
                scope.items.add(tokens[at][0])
                j = at + 1
                while j < hi:
                    word = tokens[j][0]
                    if word == ";":
                        break
                    if word == "{" and token not in ("const", "static", "type"):
                        end = pairs.get(j, j)
                        scan(tokens, pairs, j + 1, end, scope, False, nested)
                        j = end
                        break
                    if word in OPEN:
                        j = pairs.get(j, j)
                    j += 1
                i, public, attrs_path = j + 1, False, None
                continue
        if token == "{":
            end = pairs.get(i, i)
            scan(tokens, pairs, i + 1, end, scope, False, nested)
            i, public = end + 1, False
            continue
        i += 1


def summarise(text):
    tokens, line, last = [], 1, 0
    for match in frozen.TOKEN.finditer(text):
        line += text.count("\n", last, match.start())
        last = match.start()
        if not match.group(0).startswith(("//", "/*")):
            tokens.append((match.group(0), line))
    pairs, stack = {}, []
    for index, (token, _) in enumerate(tokens):
        if token in OPEN:
            stack.append(index)
        elif token in ("}", ")", "]") and stack:
            pairs[stack.pop()] = index
    scope = Summary()
    scan(tokens, pairs, 0, len(tokens), scope, True, [])
    return scope


Summary.__module__ = "names"
sys.modules.setdefault("names", sys.modules[__name__])


class Tree:
    def __init__(self, live, overlay):
        self.live, self.overlay = live, overlay
        try:
            held = pickle.loads(CACHE_FILE.read_bytes())
            self.cache = held[1] if held[0] == FORMAT else {}
        except Exception:
            self.cache = {}
        self.parsed = 0

    def real(self, path):
        if self.overlay:
            other = self.overlay / os.path.relpath(path, self.live)
            if other.is_file():
                return other, True
        return pathlib.Path(path), False

    def summary(self, path):
        file, _ = self.real(path)
        try:
            stat = file.stat()
        except OSError:
            return None
        key, stamp = str(file), (stat.st_mtime_ns, stat.st_size)
        held = self.cache.get(key)
        if held is None or held[0] != stamp:
            held = self.cache[key] = (stamp, summarise(file.read_text(encoding="utf-8", errors="replace")))
            self.parsed += 1
        return held[1]

    def save(self):
        CACHE_FILE.parent.mkdir(parents=True, exist_ok=True)
        fresh = CACHE_FILE.with_suffix(f".{os.getpid()}")
        fresh.write_bytes(pickle.dumps((FORMAT, self.cache)))
        os.replace(fresh, CACHE_FILE)


class Module:
    def __init__(self, crate, parent, name):
        self.crate, self.parent, self.name = crate, parent, name
        self.items, self.opaque, self.files = set(), set(), set()
        self.mods, self.imports, self.globs, self.uses = {}, {}, [], []
        self.broken = False

    def absorb(self, tree, scope, file, own, base):
        self.items |= scope.items
        self.opaque |= scope.opaque
        for name in scope.exported:
            self.crate.root.items.add(name)
        for path, alias, line, public, module_level, nested in scope.uses:
            self.uses.append((path, alias, line, file))
            if module_level:
                if alias == "*":
                    self.globs.append(path)
                elif alias != "_":
                    self.imports.setdefault(alias, []).append(path)
        for name, child, folder in scope.inline:
            module = self.child(name)
            module.files.add(file)
            inner = pathlib.Path(os.path.normpath(own / folder))
            module.absorb(tree, child, file, inner, inner)
        for name, attr, nested in scope.files:
            if attr:
                target = (own if nested else base).joinpath(attr)
                rs = True
            else:
                flat = own / (name + ".rs")
                rs = not tree.real(flat)[0].is_file()
                target = own / name / "mod.rs" if rs else flat
            self.child(name).load(tree, pathlib.Path(os.path.normpath(target)), rs or target.name == "mod.rs")
        for named in scope.includes:
            target = pathlib.Path(os.path.normpath(file.parent / named))
            included = tree.summary(target)
            if included is None:
                self.broken = True
            else:
                self.files.add(target)
                self.absorb(tree, included, target, target.parent, target.parent)

    def child(self, name):
        if name not in self.mods:
            self.mods[name] = Module(self.crate, self, name)
        return self.mods[name]

    def load(self, tree, file, mod_rs):
        above = self.parent
        while above:
            if file in above.files:
                return
            above = above.parent
        self.files.add(file)
        scope = tree.summary(file)
        if scope is None:
            self.broken = True
            return
        own = file.parent if mod_rs else file.parent / file.stem
        self.absorb(tree, scope, file, own, file.parent)

    def walk(self):
        yield self
        for module in self.mods.values():
            yield from module.walk()


class Crate:
    def __init__(self, name, manifest, lib):
        self.name, self.manifest, self.lib, self.externs = name, manifest, lib, {}
        self.root = Module(self, None, name)


def crates(tree, manifests):
    """Every package with a library, its dependency aliases resolved to the crates among them."""
    documents, found = {}, {}

    def read(path):
        if path not in documents:
            documents[path] = tomli.loads(tree.real(path)[0].read_text(encoding="utf-8"))
        return documents[path]

    def workspace(path):
        document = read(path)
        named = document.get("package", {}).get("workspace")
        if named:
            return pathlib.Path(os.path.normpath(path.parent / named / "Cargo.toml"))
        for folder in path.parents:
            held = folder / "Cargo.toml"
            if held.is_file() and "workspace" in read(held):
                return held
        return path

    for manifest in manifests:
        document = read(manifest)
        package = document.get("package")
        if not package:
            continue
        lib = document.get("lib", {})
        source = pathlib.Path(os.path.normpath(manifest.parent / lib.get("path", "src/lib.rs")))
        if tree.real(source)[0].is_file():
            found[manifest] = Crate(lib.get("name", package["name"].replace("-", "_")), manifest, source)
    for manifest, crate in found.items():
        document = read(manifest)
        root = workspace(manifest)
        inherited = read(root).get("workspace", {}).get("dependencies", {}) if root.is_file() else {}
        tables = [document] + list(document.get("target", {}).values())
        for table in tables:
            for kind in ("dependencies", "dev-dependencies", "build-dependencies"):
                for key, value in table.get(kind, {}).items():
                    value, base = {} if isinstance(value, str) else value, manifest.parent
                    if value.get("workspace"):
                        value, base = inherited.get(key, {}), root.parent
                        value = {} if isinstance(value, str) else value
                    if "path" not in value:
                        continue
                    other = found.get(pathlib.Path(os.path.normpath(base / value["path"] / "Cargo.toml")))
                    if other:
                        alias = key.replace("-", "_") if value.get("package") else other.name
                        crate.externs[alias] = other
        crate.externs.setdefault(crate.name, crate)
    return list(found.values())


def lookup(module, name, seen, files):
    """('found', module-or-None), ('missing', module) or ('unknown', None) for `name` inside `module`."""
    files |= module.files
    if name in module.mods:
        return "found", module.mods[name]
    if name in module.items:
        return "found", None
    if (module, name) in seen:
        return "missing", module
    seen = seen | {(module, name)}
    state = "missing"
    for path in module.imports.get(name, []):
        result = resolve(module, path, seen, files)
        if result[0] == "found":
            return result
        state = result[0] if state == "missing" else state
    for path in module.globs:
        target = resolve(module, path, seen, files)
        if target[0] == "found" and target[1] is not None:
            result = lookup(target[1], name, seen, files)
            if result[0] == "found":
                return result
            if result[0] == "unknown":
                state = "unknown"
        else:
            state = "unknown" if target[0] != "missing" else state
    if name in module.opaque or "!" in module.opaque or module.broken:
        state = "unknown"
    return state, module


def resolve(context, path, seen, files):
    head, rest = path[0], path[1:]
    module = None
    if head == "crate" or head == "$crate":
        module = context.crate.root
    elif head == "self":
        module = context
    elif head == "super":
        module = context.parent
    elif head == "" and rest:
        other = context.crate if rest[0] == "self" else context.crate.externs.get(rest[0])
        module, rest = (other.root if other else None), rest[1:]
    elif head in context.mods:
        module = context.mods[head]
    elif head in context.items:
        return "unknown" if rest else "found", None
    elif head in context.imports and [head] not in context.imports[head]:
        state, module = lookup(context, head, seen, files)
        if state != "found":
            return "unknown", None
    elif head in context.crate.externs:
        module = context.crate.externs[head].root
    if module is None:
        return "unknown", None
    files |= module.files
    for index, name in enumerate(rest):
        if name == "self":
            continue
        if name == "super":
            module = module.parent
            if module is None:
                return "unknown", None
            continue
        state, target = lookup(module, name, seen, files)
        if state != "found":
            return state, (target, name) if state == "missing" else None
        if target is None:
            return ("found", None) if index == len(rest) - 1 else ("unknown", None)
        module = target
    return "found", module


def check(live, manifests, hot, overlay=None, everything=False, say=print):
    """Returns the findings as text lines; `hot` is the set of files a finding must touch unless `everything`."""
    started = time.time()
    tree = Tree(live, overlay)
    sys.setrecursionlimit(20000)
    members = crates(tree, manifests)
    for crate in members:
        crate.root.load(tree, crate.lib, True)
    findings, seen_lines, checked = [], set(), 0
    for crate in members:
        for module in crate.root.walk():
            for path, alias, line, file in module.uses:
                names = path[:-1] if path and path[-1] == "self" else path
                if len(names) < 2:
                    continue
                files = {file}
                state, detail = resolve(module, path, frozenset(), files)
                checked += 1
                if state != "missing" or not detail:
                    continue
                where, name = detail
                if not (everything or files & hot or any(tree.real(f)[1] for f in files)):
                    continue
                key = (file, line, name)
                if key in seen_lines:
                    continue
                seen_lines.add(key)
                provider = sorted(str(f) for f in where.files)
                findings.append(f"{os.path.relpath(file, live)}:{line}: `{name}` of `use {'::'.join(path)}` is not in {os.path.relpath(provider[0], live) if provider else where.name}")
    tree.save()
    say(f"names: {checked} imports of {len(members)} crates, {tree.parsed} files parsed, {len(findings)} findings ({time.time() - started:.0f} s)")
    return sorted(findings)


if __name__ == "__main__":
    arguments, hot, hours, overlay, everything, roots = sys.argv[1:], set(), 6.0, None, False, []
    while arguments:
        word = arguments.pop(0)
        if word == "--all":
            everything = True
        elif word == "--hours":
            hours = float(arguments.pop(0))
        elif word == "--hot":
            hot.add(frozen.LIVE / arguments.pop(0))
        elif word == "--overlay":
            overlay = pathlib.Path(arguments.pop(0))
        else:
            roots.append(word)
    if roots:
        os.environ["FROZEN_ROOTS"] = ":".join(roots)
    files, _, _ = frozen.closure(frozen.LIVE)
    since = time.time() - hours * 3600
    hot |= {file for file in files if file.stat().st_mtime > since}
    found = check(frozen.LIVE, sorted(f for f in files if f.name == "Cargo.toml"), hot, overlay, everything)
    print("\n".join(found[:200]))
    sys.exit(1 if found else 0)
