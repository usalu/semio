"""🧭️ Norm sources nothing mounts: Rust files no crate target reaches, TypeScript and Python files nothing imports or names; reading only.

`python3 -I rustB-unmounted.py` from the repository root.
"""
import os, re

ROOT = os.getcwd()
NORM = os.path.join(ROOT, "✏️s/🔌️plugins/📕️norm")
SKIP = {"target", "node_modules", "🗑️generated", "__pycache__", "dist"}
PIECE = re.compile(r'(?P<raw>b?r(#*)"(?:.*?)"\2)|(?P<str>b?"(?:\\.|[^"\\])*")|(?P<chr>b?\'(?:\\[^\']+|[^\\\'\n])\')|(?P<com>//[^\n]*|/\*.*?\*/)', re.S)
ATTR = r"#!?\[(?:[^\[\]\"]|\"(?:\\.|[^\"\\])*\"|\[(?:[^\[\]\"]|\"(?:\\.|[^\"\\])*\")*\])*\]"
MOD = re.compile(rf"((?:{ATTR}\s*)*)(?:pub(?:\([^)]*\))?\s+)?\bmod\s+(?:r#)?(\$?\w+)\s*([;{{])")
INCLUDE = re.compile(r"\binclude!\s*\(\s*(concat!\s*\(\s*env!\s*\(\s*\"CARGO_MANIFEST_DIR\"\s*\)\s*,\s*)?\"([^\"]+)\"")


def walk(top):
    for d, ds, fs in os.walk(top):
        ds[:] = [x for x in ds if x not in SKIP and not x.startswith(".")]
        for f in fs:
            yield os.path.join(d, f)


def read(path):
    return open(path, encoding="utf-8", errors="replace").read()


def code(path):
    return PIECE.sub(lambda m: " " if m.lastgroup == "com" else "' '" if m.lastgroup == "chr" else m.group(0), read(path))


def block_end(text, at):
    depth = 0
    for m in re.finditer(r'"(?:\\.|[^"\\])*"|[{}]', text[at:]):
        depth += {"{": 1, "}": -1}.get(m.group(0), 0)
        if depth == 0:
            return at + m.start()
    return len(text)


class Crates:
    def __init__(self):
        self.seen, self.mounted, self.missing = set(), {}, []

    def file(self, path, target, crate, owner):
        path = os.path.normpath(path)
        if (path, target) in self.seen:
            return
        self.seen.add((path, target))
        self.mounted.setdefault(path, set()).add(target)
        home = os.path.dirname(path)
        stem = home if owner else os.path.join(home, os.path.splitext(os.path.basename(path))[0])
        self.text(code(path), path, home, stem, target, crate)

    def text(self, text, path, home, stem, target, crate, inline=False):
        at = 0
        while m := MOD.search(text, at):
            attrs, name, end = m.groups()
            self.includes(text[at:m.start()], path, target, crate)
            given = re.findall(r'\bpath\s*=\s*"([^"]+)"', attrs)
            if end == "{":
                close = block_end(text, m.end() - 1)
                inner = os.path.join(stem if inline else home, given[0]) if given else os.path.join(stem, name)
                self.text(text[m.end() : close], path, inner, inner, target, crate, True)
                at = close + 1
                continue
            at = m.end()
            if name.startswith("$"):
                continue
            if given:
                found = [p for g in given for p in [os.path.join(stem if inline else home, g)] if os.path.isfile(p)]
                for p in found:
                    self.file(p, target, crate, True)
            else:
                found = [p for p, owner in ((os.path.join(stem, name + ".rs"), False), (os.path.join(stem, name, "mod.rs"), True)) if os.path.isfile(p)]
                for p in found:
                    self.file(p, target, crate, p.endswith("mod.rs"))
            if not found:
                self.missing.append((path, name, given))
        self.includes(text[at:], path, target, crate)

    def includes(self, text, path, target, crate):
        for manifest, name in INCLUDE.findall(text):
            p = os.path.join(crate, name.lstrip("/")) if manifest else os.path.join(os.path.dirname(path), name)
            if os.path.isfile(p):
                self.file(p, target, crate, True)


def manifests():
    for path in walk(ROOT):
        if os.path.basename(path) == "Cargo.toml" and (path.startswith(NORM) or "📕️norm" in read(path)):
            yield path


def targets(manifest):
    home, text = os.path.dirname(manifest), read(manifest)
    name = re.search(r'(?ms)^\[package\][^\[]*?^name\s*=\s*"([^"]+)"', text)
    if not name:
        return
    declared = {}
    for section in re.split(r"(?m)^(?=\[)", text):
        head = section.split("]")[0].strip("[")
        if head in ("lib", "bin", "test", "bench", "example") and (p := re.search(r'(?m)^path\s*=\s*"([^"]+)"', section)):
            declared.setdefault(head, []).append(p.group(1))
        if head == "package" and (p := re.search(r'(?m)^build\s*=\s*"([^"]+)"', section)):
            declared.setdefault("build", []).append(p.group(1))
    for kind, default in (("lib", "src/lib.rs"), ("bin", "src/main.rs"), ("build", "build.rs")):
        if kind not in declared and os.path.isfile(os.path.join(home, default)):
            declared[kind] = [default]
    for folder in ("tests", "benches", "examples", "src/bin"):
        if os.path.isdir(os.path.join(home, folder)):
            declared.setdefault(folder, []).extend(f"{folder}/{f}" for f in os.listdir(os.path.join(home, folder)) if f.endswith(".rs"))
    for kind, paths in declared.items():
        for p in paths:
            yield name.group(1), kind, os.path.normpath(os.path.join(home, p)), home


def rust():
    crates = Crates()
    for manifest in manifests():
        for name, kind, path, home in targets(manifest):
            if os.path.isfile(path):
                crates.file(path, f"{name}:{kind}", home, True)
            else:
                crates.missing.append((manifest, kind, [path]))
    return crates


def show(path):
    return os.path.relpath(path, NORM).replace("/🏅️standards/🔖️1/🪆️subsets/✳️any", "/…")


def scripts():
    texts = (".ts", ".tsx", ".js", ".mjs", ".py", ".json", ".toml", ".feature", ".rs", ".sh", ".yaml", ".yml", ".html")
    corpus = [p for p in walk(NORM) if p.endswith(texts)]
    outside = [p for p in walk(ROOT) if p.endswith((".ts", ".tsx", ".json", ".py", ".toml")) and not p.startswith(NORM) and os.path.getsize(p) < 2_000_000]
    corpus += [p for p in outside if "📕️norm" in read(p)]
    named = set()
    for source in corpus:
        text, home = read(source), os.path.dirname(source)
        specs = re.findall(r'["\'`]([^"\'`\n]*?(?:\.tsx?|\.py|\.js|\.mjs|/[^"\'`\n./]+))["\'`]', text)
        if source.endswith(".py"):
            specs += [m.replace(".", "/") for m in re.findall(r"(?m)^\s*(?:from|import)\s+([\w.]+)", text)]
        for spec in specs:
            for base in (home, ROOT, NORM, os.path.dirname(home)):
                for p in [os.path.join(base, spec) + e for e in ("", ".ts", ".tsx", ".py", "/index.ts", "/🟦️.ts", "/__init__.py")] + [os.path.join(base, spec[:-3] + ".ts")]:
                    p = os.path.normpath(p)
                    if p != source and os.path.isfile(p):
                        named.add(p)
    entry = lambda p: p.endswith((".test.ts", ".spec.ts", ".d.ts")) or "/🧪️tests/" in p and os.path.basename(p) in ("🐍️.py", "🟦️.ts")
    return [p for p in corpus if p.startswith(NORM) and p.endswith((".ts", ".tsx", ".py")) and p not in named and not entry(p)]


crates = rust()
found = sorted(p for p in walk(NORM) if p.endswith(".rs") and os.path.normpath(p) not in crates.mounted)
print(f"rust files {sum(p.endswith('.rs') for p in walk(NORM))}, unmounted {len(found)}")
for p in found:
    print("RS", show(p), len(read(p).splitlines()))
print(f"declarations naming no file: {len(crates.missing)}")
for path, name, given in crates.missing:
    print("NOFILE", show(path), name, given[:1] and show(given[0]))
loose = sorted(scripts())
print(f"scripts nothing imports or names: {len(loose)}")
for p in loose:
    print("SC", show(p), len(read(p).splitlines()))
