"""🔎️ Names that resolve nowhere, per crate that mounts a file; reading only.

`python3 -I rustB-names.py <path-part>...` from the repository root judges every norm crate and prints the hits in files whose path holds one of the parts (all without any).
`--before FILE OLD NEW` judges FILE with OLD replaced by NEW (calibration).
"""
import os, re, sys
ROOT = os.getcwd()
NORM = os.path.join(ROOT, "✏️s/🔌️plugins/📕️norm")
args = sys.argv[1:]
BEFORE = {}
while "--before" in args:
    i = args.index("--before")
    BEFORE.setdefault(os.path.abspath(args[i + 1]), []).append((args[i + 2], args[i + 3]))
    del args[i:i + 4]
TOKEN = re.compile(r'//[^\n]*|/\*.*?\*/|b?r(#*)"(.*?)"\1|b?"((?:\\.|[^"\\])*)"|b?\'(?:\\[^\']+|[^\\\'\n])\'', re.S)
PRELUDE = set("Self Vec String Option Some None Result Ok Err Box Default Clone Copy Send Sync Sized Drop Fn FnMut FnOnce Iterator IntoIterator Extend From Into TryFrom TryInto AsRef AsMut ToString ToOwned PartialEq Eq PartialOrd Ord FromIterator DoubleEndedIterator ExactSizeIterator Unpin Future Debug Hash std core alloc u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize f32 f64 str bool char self super crate Send AsyncFn AsyncFnMut AsyncFnOnce size_of align_of size_of_val drop".split())


def packages():
    found = {}
    skip = {"target", "node_modules", "🗑️generated", "🧫️fixtures"}
    for d, ds, fs in os.walk(ROOT):
        ds[:] = [x for x in ds if x not in skip and not x.startswith(".")]
        if "Cargo.toml" not in fs:
            continue
        text = open(os.path.join(d, "Cargo.toml"), encoding="utf-8").read()
        sections = re.split(r"(?m)^\[", text)
        name = lib = libname = None
        tests, deps = [], {}
        for s in sections:
            head = s.split("]")[0].strip("[")
            if head == "package":
                m = re.search(r'(?m)^name\s*=\s*"([^"]+)"', s)
                name = m and m.group(1)
            path = re.search(r'(?m)^path\s*=\s*"([^"]+)"', s)
            if head == "lib" and re.search(r'(?m)^name\s*=', s):
                libname = re.search(r'(?m)^name\s*=\s*"([^"]+)"', s).group(1)
            if head == "lib" and path:
                lib = path.group(1)
            if head in ("test", "bin", "bench", "example") and path:
                tests.append(path.group(1))
            if "dependencies" in head:
                if head.split(".")[-1] not in ("dependencies", "dev-dependencies", "build-dependencies"):
                    key = head.split(".")[-1]
                    m = re.search(r'package\s*=\s*"([^"]+)"', s)
                    deps[key] = m.group(1) if m else key
                    continue
                for m in re.finditer(r"(?m)^([A-Za-z0-9_-]+)(\.workspace)?\s*=\s*(.*)$", s):
                    p = re.search(r'package\s*=\s*"([^"]+)"', m.group(3))
                    deps[m.group(1)] = p.group(1) if p else m.group(1)
        if not name:
            continue
        if lib is None and os.path.exists(os.path.join(d, "src/lib.rs")):
            lib = "src/lib.rs"
        found[name] = {"lib_name": libname, "name": name, "dir": d, "lib": lib and os.path.normpath(os.path.join(d, lib)), "tests": [os.path.normpath(os.path.join(d, t)) for t in tests], "deps": deps, "proc": bool(re.search(r"(?m)^proc-macro\s*=\s*true", text))}
    workspace = open(os.path.join(ROOT, "Cargo.toml"), encoding="utf-8").read()
    renames = {m.group(1): m.group(2) for m in re.finditer(r'(?m)^([A-Za-z0-9_-]+)\s*=\s*\{[^}\n]*package\s*=\s*"([^"]+)"', workspace)}
    for p in found.values():
        p["deps"] = {k.replace("-", "_"): renames.get(k, v) for k, v in p["deps"].items()}
    return found


PACKAGES = packages()
LIBNAMES = {n.replace("-", "_"): n for n in PACKAGES}
for p in PACKAGES.values():
    p["deps"] = {(PACKAGES[v]["lib_name"] if v in PACKAGES and PACKAGES[v]["lib_name"] and k == v.replace("-", "_") else k): v for k, v in p["deps"].items()}
    if p["lib_name"]:
        LIBNAMES[p["lib_name"]] = p["name"]


CLEANED = {}


def clean(path):
    if path not in CLEANED:
        CLEANED[path] = tokenized(path)
    return CLEANED[path]


def tokenized(path):
    text = open(path, encoding="utf-8").read()
    for old, new in BEFORE.get(path, []):
        assert old in text, (path, old)
        text = text.replace(old, new)
    strings = []

    def sub(m):
        lines = "\n" * m.group(0).count("\n")
        if m.group(2) is not None or m.group(3) is not None:
            strings.append(m.group(2) if m.group(2) is not None else m.group(3))
            return '"%d"' % (len(strings) - 1) + lines
        if m.group(0).startswith("'"):
            return "' '"
        return " " + lines

    return TOKEN.sub(sub, text), strings


def closing(text, at, open_="{", close="}"):
    depth = 0
    for m in re.compile("[%s]" % re.escape(open_ + close)).finditer(text, at):
        depth += 1 if m.group(0) == open_ else -1
        if depth == 0:
            return m.start()
    return len(text) - 1


def blank(text, a, b):
    return text[:a] + re.sub(r"[^\n]", " ", text[a:b]) + text[b:]


class Module:
    def __init__(self, crate, parent, name, file):
        self.crate, self.parent, self.name, self.file = crate, parent, name, file
        self.children, self.items, self.uses, self.globs, self.body, self.open = {}, {}, {}, [], "", False
        self.root = parent.root if parent else self

    def ancestors(self):
        m = self
        while m:
            yield m
            m = m.parent


def use_tree(text, prefix, out):
    text = text.strip()
    if "{" in text:
        at = text.index("{")
        head = [s for s in text[:at].strip().split("::") if s]
        inner, depth, part = text[at + 1:text.rindex("}")], 0, ""
        for c in inner + ",":
            depth += c == "{"
            depth -= c == "}"
            if c == "," and not depth:
                if part.strip():
                    use_tree(part, prefix + head, out)
                part = ""
            else:
                part += c
        return
    m = re.match(r"(.*?)(?:\s+as\s+(\w+))?$", text, re.S)
    path = prefix + [s.strip().removeprefix("r#") if hasattr(str, "removeprefix") else s.strip() for s in m.group(1).split("::") if s.strip()]
    if path and path[-1] == "self":
        path = path[:-1]
    if path:
        out.append((path, "*" if path[-1] == "*" else m.group(2) or path[-1]))


DECLARES = re.compile(r"\b(?:struct|enum|trait|type|fn|mod|const|static)\s+(\$?)([A-Za-z_]\w*)")
MACROS = {}


def macros():
    """🪄️ The names every item-declaring macro of the norm plugin spells."""
    for d, ds, fs in os.walk(NORM):
        for f in fs:
            if f.endswith(".rs"):
                text = open(os.path.join(d, f), encoding="utf-8").read()
                for m in re.finditer(r"\bmacro_rules!\s*(\w+)\s*\{", text):
                    body = re.sub(r"//[^\n]*", "", text[m.end() - 1:closing(text, m.end() - 1)])
                    MACROS.setdefault(m.group(1), set()).update(re.findall(r"(?<![$\w])[A-Z]\w*", body))


STD_MACROS = set("assert assert_eq assert_ne debug_assert debug_assert_eq vec format print println eprintln write writeln matches panic unreachable todo json concat include_str include_bytes env".split())


def generated(module, text):
    """🪄️ Names that the macro invocations at the item level of `text` add to `module`."""
    depth, at = 0, 0
    for m in re.finditer(r"\b(\w+)!\s*([\{\(\[])", text):
        depth += text.count("{", at, m.start()) - text.count("}", at, m.start())
        at = m.start()
        if depth or m.group(1) in STD_MACROS or m.group(1) == "macro_rules":
            continue
        o = m.group(2)
        args = text[m.end() - 1:closing(text, m.end() - 1, o, {"{": "}", "(": ")", "[": "]"}[o])]
        names = set(MACROS.get(m.group(1), ())) | set(re.findall(r"(?<![\w:$])[A-Za-z_]\w*(?![\w]|\s*::)", args))
        for name in names:
            if name[0].isupper() or m.group(1) in MACROS or re.search(r"\bmod\s+%s\b" % name, args):
                module.items.setdefault(name, "macro")
                module.items.setdefault(re.sub(r"(?<!^)(?=[A-Z])", "_", name).lower(), "macro")


BODIES = {}


def load(module, text, strings, directory):
    while True:
        m = re.search(r"\bmacro_rules!\s*(\w+)\s*([\{\(\[])", text)
        if not m:
            break
        BODIES.setdefault(m.group(1), []).append((module, text[m.end():closing(text, m.end() - 1, m.group(2), {"{": "}", "(": ")", "[": "]"}[m.group(2)])], text.count("\n", 0, m.end()), strings))
        module.items[m.group(1)] = "macro"
        module.defined = getattr(module, "defined", set()) | {m.group(1)}
        o = m.group(2)
        end = closing(text, m.end() - 1, o, {"{": "}", "(": ")", "[": "]"}[o])
        text = blank(text, m.start(), end + 1)
    at = 0
    pattern = re.compile(r"((?:#\[[^\]]*\]\s*)*)((?:pub(?:\([^)]*\))?\s*)?)\bmod\s+(\w+)\s*([;{])")
    while True:
        m = pattern.search(text, at)
        if not m:
            break
        attrs, name = m.group(1), m.group(3)
        p = re.search(r'#\[\s*(?:cfg_attr\([^\]]*?)?path\s*=\s*"(\d+)"', attrs)
        custom = strings[int(p.group(1))] if p else None
        child = Module(module.crate, module, name, module.file)
        child.vis = m.group(2).strip()
        child.test = bool(re.search(r"#\[\s*cfg\(\s*(?:all\(\s*)?test\b", attrs))
        module.items[name] = "mod"
        module.children[name] = child
        if m.group(4) == ";":
            if custom:
                file = os.path.normpath(os.path.join(directory, custom))
            else:
                file = os.path.join(directory, name + ".rs")
                if not os.path.exists(file):
                    file = os.path.join(directory, name, "mod.rs")
            if os.path.exists(file):
                child.file = file
                load(child, *clean(file), os.path.dirname(file) if custom or file.endswith(("mod.rs", "🦀️.rs")) else file[:-3])
            else:
                child.open = True
            text = blank(text, m.start(2), m.end())
            at = m.end()
        else:
            end = closing(text, m.end() - 1)
            load(child, blank(text[m.end():end], 0, 0), strings, os.path.normpath(os.path.join(directory, custom or name)))
            child.body = "\n" * text.count("\n", 0, m.end()) + child.body
            text = blank(text, m.start(2), end + 1)
            at = end + 1
    module.source = text
    for m in re.finditer(r"\b(fn|struct|enum|trait|type|const(?!\s+(?:fn|unsafe|async)\b)|static|union)\s+(?:mut\s+)?([A-Za-z_]\w*)", text):
        module.items.setdefault(m.group(2), m.group(1))
    for m in re.finditer(r"\benum\s+(\w+)[^{;]*\{", text):
        end = closing(text, m.end() - 1)
        body = text[m.end():end]
        flat, depth = [], 0
        for c in body:
            depth += c in "{(["
            flat.append(c if depth == 0 else " ")
            depth -= c in "})]"
        flat = re.sub(r"#\[[^\]]*\]", " ", "".join(flat))
        module.items["enum " + m.group(1)] = set(re.findall(r"(?:^|,)\s*([A-Za-z_]\w*)", flat))
        hollow = list(body)
        depth = 0
        for i, c in enumerate(body):
            if depth == 0 and c not in "{(\n":
                hollow[i] = " "
            depth += c in "{(["
            depth -= c in "})]"
        text = text[:m.end()] + "".join(hollow) + text[end:]
    for m in re.finditer(r"(\bpub(?:\([^)]*\))?\s+)?\bextern\s+crate\s+(\w+)(?:\s+as\s+(\w+))?\s*;", text):
        module.uses[m.group(3) or m.group(2)] = (["::" + m.group(2)], bool(m.group(1)))
    for m in re.finditer(r"(\bpub(?:\([^)]*\))?\s+)?\buse\s+([^;]+);", text):
        leaves = []
        use_tree(m.group(2), [], leaves)
        public = bool(m.group(1))
        for path, alias in leaves:
            if m.group(2).strip().startswith("::"):
                path = ["::" + path[0]] + path[1:]
            if alias == "*":
                module.globs.append((path[:-1], public))
            elif alias != "_":
                module.uses[alias] = (path, public)
    text = re.sub(r"(\bpub(?:\([^)]*\))?\s+)?\b(use|extern\s+crate)\s+[^;]+;", lambda m: re.sub(r"[^\n]", " ", m.group(0)), text)
    for m in re.finditer(r"\binclude!\s*\(([^;]*?)\)\s*;", text):
        literal = re.fullmatch(r'\s*"(\d+)"\s*', m.group(1))
        file = literal and os.path.normpath(os.path.join(directory, strings[int(literal.group(1))]))
        if file and os.path.exists(file):
            load(module, *clean(file), os.path.dirname(file))
        else:
            module.open = True
    generated(module, text)
    module.body = text


CRATES = {}


def crate(name, root_file=None):
    key = (name, root_file)
    if key not in CRATES:
        package = PACKAGES[name]
        file = root_file or package["lib"]
        root = Module(package, None, "crate", file)
        CRATES[key] = root
        if file and os.path.exists(file):
            load(root, *clean(file), os.path.dirname(file))
        else:
            root.open = True
    return CRATES[key]


OPEN = ("open",)


def extern(module, name):
    package = module.root.crate
    alias = module.root.uses.get(name)
    if alias and alias[0][0].startswith("::") and alias[0][0][2:] != name:
        return extern(module, alias[0][0][2:]) or OPEN
    if name in package["deps"]:
        dep = package["deps"][name]
        return ("mod", crate(dep)) if dep in PACKAGES and not PACKAGES[dep]["proc"] else OPEN
    if LIBNAMES.get(name) == package["name"]:
        return ("mod", crate(LIBNAMES[name]))
    if name in ("std", "core", "alloc", "proc_macro", "test"):
        return OPEN
    return None


def resolve(module, path, seen):
    head, rest = path[0], path[1:]
    if head.startswith("::"):
        found = extern(module, head[2:]) or OPEN
    elif head == "crate" or head == "$crate":
        found = ("mod", module.root)
    elif head == "self":
        found = ("mod", module)
    elif head == "super":
        found = ("mod", module.parent) if module.parent else None
    else:
        found = lookup(module, head, seen, True)
        if not found or found is OPEN:
            found = extern(module, head) or found
    for segment in rest:
        if not found or found is OPEN:
            return found
        if found[0] == "mod":
            if segment == "super":
                found = ("mod", found[1].parent) if found[1].parent else None
            else:
                found = lookup(found[1], segment, seen, found[1] in set(module.ancestors()))
                if found and found[0] == "mod" and getattr(found[1], "test", False) and found[1].root is not module.root:
                    found = None
        elif found[0] == "enum":
            found = ("item",) if segment in found[1] else OPEN
        else:
            return OPEN
    return found


MEMO, GLOBS, BUSY = {}, {}, set()


def glob_target(module, path):
    """🌐️ The module or enum a glob import names, cached; `False` while it is being resolved."""
    key = (id(module), tuple(path))
    if key in GLOBS:
        return GLOBS[key]
    if key in BUSY:
        return False
    BUSY.add(key)
    target = resolve(module, path, frozenset()) if path else None
    BUSY.discard(key)
    if target or not BUSY:
        GLOBS[key] = target
    return target


def lookup(module, name, seen, private):
    key = (id(module), name, private)
    if key in MEMO:
        return MEMO[key]
    if key in seen:
        return None
    found = scoped(module, name, seen | {key}, private)
    if found or not (seen or BUSY):
        MEMO[key] = found
    return found


def scoped(start, name, seen, private):
    queue, visited, unknown = [(start, private)], set(), None
    while queue:
        module, private = queue.pop(0)
        if (id(module), private) in visited:
            continue
        visited.add((id(module), private))
        if name in module.children:
            return ("mod", module.children[name])
        if "enum " + name in module.items:
            return ("enum", module.items["enum " + name])
        if name in module.items:
            return ("item",)
        if name in module.uses:
            path, public = module.uses[name]
            if public or private:
                if path == [name]:
                    return extern(module, name) or OPEN
                return resolve(module, path, seen) or OPEN
        for path, public in module.globs:
            if not (public or private):
                continue
            target = glob_target(module, path)
            if target is False:
                continue
            if target is None or target is OPEN:
                unknown = OPEN
            elif target[0] == "mod":
                queue.append((target[1], target[1].root is module.root and target[1] in set(module.ancestors())))
            elif target[0] == "enum":
                if name in target[1]:
                    return ("item",)
            else:
                unknown = OPEN
        if module.open:
            unknown = OPEN
    return unknown


GENERIC = re.compile(r"\b(?:fn\s+\w+|impl|struct\s+\w+|enum\s+\w+|trait\s+\w+|type\s+\w+|for)\s*<((?:[^<>]|<(?:[^<>]|<[^<>]*>)*>)*)>")
USED = [re.compile(r"(?<![\w:$.'])(?<!:: )([A-Za-z_]\w*)\s*::(?!\s*\{?\s*\*\s*\}?\s*;)"), re.compile(r"(?<![\w:$.'])([A-Z]\w*)\s*\{"), re.compile(r"(?<!:):\s*(?:&\s*(?:'\w+\s+)?(?:mut\s+)?)?([A-Z]\w*)\b(?!\s*::)")]
QUALIFIED = re.compile(r"(?<![\w:$])((?:super|crate)(?:\s*::\s*[A-Za-z_]\w*)+)")


def check(module, text, local, report):
    text = re.sub(r"#!?\[(?:[^\[\]]|\[[^\]]*\])*\]", lambda m: re.sub(r"[^\n]", " ", m.group(0)), text)
    generics = set()
    for m in GENERIC.finditer(text):
        generics |= set(re.findall(r"(?:^|,)\s*(?:const\s+)?([A-Za-z_]\w*)", m.group(1)))

    for m in QUALIFIED.finditer(text):
        path = [s.strip() for s in m.group(1).split("::")]
        if resolve(module, path, frozenset()) is None:
            report(text.count("\n", 0, m.start()) + 1, "::".join(path))
    for rx in USED:
        for m in rx.finditer(text):
            name = m.group(1)
            if name in PRELUDE or name in local or name in generics or len(name) == 1 and name.isupper():
                continue
            if name in ("pub", "mod", "in", "as", "dyn", "impl", "where", "else", "loop", "unsafe", "async", "move"):
                continue
            if lookup(module, name, frozenset(), True) is None and extern(module, name) is None:
                report(text.count("\n", 0, m.start()) + 1, name)


def judge(module, hits):
    check(module, module.body, set(), lambda line, name: hits.setdefault((module.file, line, name), set()).add(module.root.crate["name"]))


INVOKED = re.compile(r"(?<![\w$])((?:(?:\$crate|[A-Za-z_]\w*)\s*::\s*)*)([A-Za-z_]\w*)!\s*[\(\[\{]")


def definitions(module, prefix, name):
    """🪄️ The macro bodies an invocation of `prefix name!` can mean in `module`."""
    found = [d for d in BODIES.get(name, []) if d[0].file.startswith(NORM)]
    crates = {module.root.crate["name"]}
    head = prefix.split("::")[0].strip()
    if head and head != "$crate":
        target = resolve(module, [head], frozenset())
        crates = {target[1].root.crate["name"]} if target and target[0] == "mod" else set()
    near = [d for d in found if d[0].root.crate["name"] in crates]
    return near or [d for d in found if d[0].root.crate["name"] in module.root.crate["deps"].values()]


def outside_modules(body):
    while True:
        m = re.search(r"\bmod\s+[$\w]+\s*\{", body)
        if not m:
            return body
        body = blank(body, m.start(), closing(body, m.end() - 1) + 1)


def expand(module, body, line, at, seen, hits):
    """🪄️ Judges the paths of a macro body as the module that invokes the macro sees them."""
    body = outside_modules(body)
    local = set(DECLARES.findall(body))
    local = {name for _, name in local}
    for m in re.finditer(r"\buse\s+([^;]+);", body):
        leaves = []
        use_tree(m.group(1).replace("$", ""), [], leaves)
        local |= {alias for _, alias in leaves}
    for m in INVOKED.finditer(body):
        for definer, inner, _, _ in definitions(module, m.group(1), m.group(2)):
            if (m.group(2), id(definer)) not in seen:
                expand(module, inner, line, at, seen | {(m.group(2), id(definer))}, hits)
    text = re.sub(r"\buse\s+[^;]+;", " ", body)
    text = re.sub(r"\$crate(\s*::\s*\w+)+", " ", text)
    text = re.sub(r"\$\w+(\s*:\s*(?:expr|ident|ty|path|tt|literal|item|block|pat|vis|meta|lifetime|stmt)\b)?", " ", text)
    check(module, text, local, lambda _, name: hits.setdefault((at, line, name), set()).add(module.root.crate["name"]))


def judge_macros(module, hits):
    for m in INVOKED.finditer(module.body):
        for definer, body, line, _ in definitions(module, m.group(1), m.group(2)):
            expand(module, body, line + 1, definer.file, {(m.group(2), id(definer))}, hits)


def judge_definitions(hits, wanted):
    """🪄️ `$crate::` paths of every macro body, resolved in the crate that defines it."""
    for defined in list(BODIES.values()):
        for module, body, line, _ in defined:
            if not module.file.startswith(NORM) or wanted and not any(w in module.file for w in wanted):
                continue
            for m in re.finditer(r"\$crate((?:\s*::\s*[A-Za-z_]\w*)+)(\s*!)?", body):
                path = [s.strip() for s in m.group(1).split("::")[1:]]
                if m.group(2):
                    path = path[:-1]
                if path and resolve(module.root, ["crate"] + path, frozenset()) is None:
                    hits.setdefault((module.file, line + 1 + body.count("\n", 0, m.start()), "$crate::" + "::".join(path)), set()).add(module.root.crate["name"])


def walk(module, hits, wanted):
    if not wanted or any(w in module.file for w in wanted):
        judge(module, hits)
        judge_macros(module, hits)
    for child in module.children.values():
        walk(child, hits, wanted)


import time
macros()
hits = {}
started = time.time()
print(f"packages {len(PACKAGES)}", file=sys.stderr, flush=True)
roots = [crate(name, root) for name, package in sorted(PACKAGES.items()) if package["dir"].startswith(NORM) and package["lib"] for root in [None, *package["tests"]]]
print(f"loaded {len(roots)} crates in {time.time() - started:.0f}s", file=sys.stderr, flush=True)
for root in roots:
    walk(root, hits, args)
judge_definitions(hits, args)
for (file, line, name), crates in sorted(hits.items()):
    print(f"{file[len(NORM) + 1:]}:{line} {name} [{', '.join(sorted(c.replace('semio-s-', '') for c in crates))}]")
print("hits", len(hits))
