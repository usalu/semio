"""🔎 Lists crates that a norm package uses in its Rust sources but does not declare in its Cargo.toml (no compiling)."""
import os, re, sys, tomllib
from collections import defaultdict
ROOT = os.path.abspath(sys.argv[1])
NORM = os.path.join(ROOT, "✏️s/🔌️plugins/📕️norm")
SKIP = {".git", ".cache", "node_modules", "target", "🗑️generated"}
TEXT = re.compile(r'//[^\n]*|/\*.*?\*/|b?r(#*)".*?"\1|b?"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])\'', re.S)
STD = {"std", "core", "alloc", "crate", "self", "super", "Self", "proc_macro", "test"}

def manifests(base):
    for folder, dirs, files in os.walk(base):
        dirs[:] = [d for d in dirs if d not in SKIP]
        if "Cargo.toml" in files:
            path = os.path.join(folder, "Cargo.toml")
            try: yield path, tomllib.load(open(path, "rb"))
            except (tomllib.TOMLDecodeError, OSError) as error: print("UNREADABLE", path, error)

def ident(name): return name.replace("-", "_")

def strip(text, keep_paths):
    return TEXT.sub(lambda m: m.group(0) if keep_paths and m.group(0).startswith('"') else " ", text)

def test_blocks(text):
    spans = []
    for m in re.finditer(r'#\[cfg\((?:test|all\(test[^\]]*)\)\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\s+\w+\s*\{', text):
        depth, i = 1, m.end()
        while i < len(text) and depth:
            depth += (text[i] == "{") - (text[i] == "}"); i += 1
        spans.append((m.start(), i))
    return spans

def sources(entry, test):
    stack, seen = [(entry, test, True)], set()
    while stack:
        path, in_test, is_root = stack.pop()
        path = os.path.normpath(path)
        if path in seen or not os.path.isfile(path): continue
        seen.add(path)
        text = open(path, encoding="utf-8", errors="replace").read()
        coded = strip(text, True)
        yield path, text, in_test
        base = os.path.dirname(path)
        for m in re.finditer(r'((?:#\[[^\]]*\]\s*)*)(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;', coded):
            attrs, name = m.groups()
            child_test = in_test or bool(re.search(r'cfg\(\s*(?:all\()?\s*test', attrs))
            given = re.search(r'path\s*=\s*"([^"]+)"', attrs)
            stem = os.path.splitext(os.path.basename(path))[0]
            options = [os.path.join(base, given.group(1))] if given else [os.path.join(b, name + s) for b in {base, os.path.join(base, stem)} for s in (".rs", "/mod.rs")]
            stack += [(o, child_test, False) for o in options]
        for m in re.finditer(r'include!\s*\(\s*"([^"]+)"', coded): stack.append((os.path.join(base, m.group(1)), in_test, False))

everything = list(manifests(ROOT))
known = {}
for path, data in everything:
    if "package" in data: known[ident(data.get("lib", {}).get("name", data["package"]["name"]))] = data["package"]["name"]
    tables = [data.get(k, {}) for k in ("dependencies", "dev-dependencies", "build-dependencies")] + [data.get("workspace", {}).get("dependencies", {})]
    for table in tables:
        for name in table: known.setdefault(ident(name), name)
total = 0
for path, data in everything:
    if not path.startswith(NORM + os.sep) or "package" not in data: continue
    folder, package = os.path.dirname(path), data["package"]["name"]
    own = ident(data.get("lib", {}).get("name", package))
    normal, dev = {ident(n) for n in data.get("dependencies", {})}, {ident(n) for n in data.get("dev-dependencies", {})}
    for target in data.get("target", {}).values():
        normal |= {ident(n) for n in target.get("dependencies", {})}; dev |= {ident(n) for n in target.get("dev-dependencies", {})}
    entries = [(data.get("lib", {}).get("path", "src/lib.rs"), False)]
    entries += [(b["path"], False) for b in data.get("bin", []) if "path" in b]
    entries += [(t["path"], True) for k in ("test", "example", "bench") for t in data.get(k, []) if "path" in t]
    found, missing_entries = defaultdict(lambda: [False, ""]), []
    for entry, test in entries:
        full = os.path.join(folder, entry)
        if not os.path.isfile(full):
            if data.get("lib", {}).get("path") or entry != "src/lib.rs": missing_entries.append(entry)
            continue
        for source, text, in_test in sources(full, test):
            code = strip(text, False)
            local = set(re.findall(r'\bmod\s+(\w+)', code)) | set(re.findall(r'\bas\s+(\w+)', code)) | set(re.findall(r'::(\w+)\s*;', code)) | set(re.findall(r'[{,]\s*(\w+)\s*(?=[,}])', " ".join(re.findall(r'\buse\b[^;]*;', code))))
            spans = test_blocks(code)
            for m in re.finditer(r'(?<![\w:$.])(?:::)?([a-z_][a-z0-9_]*)\s*::(?!\s*<)|\buse\s+(?:::)?([a-z_][a-z0-9_]*)\s*(?:;|as\b)|\bextern\s+crate\s+(\w+)', code):
                name = m.group(1) or m.group(2) or m.group(3)
                if name in STD or name == own or name not in known or name in local: continue
                production = not (in_test or any(a <= m.start() < b for a, b in spans))
                item = found[name]
                if not item[1] or production and not item[0]: item[1] = f"{os.path.relpath(source, NORM)}:{code.count(chr(10), 0, m.start()) + 1}"
                item[0] |= production
    for entry in missing_entries: total += 1; print(f"{package}\tMISSING TARGET FILE\t{entry}")
    for name, (production, where) in sorted(found.items()):
        if name in normal: continue
        if name in dev and not production: continue
        total += 1
        print(f"{package}\t{'dev-only but used in production' if name in dev else 'missing' if production else 'missing (tests)'}\t{known[name]}\t{where}")
print("findings", total)
