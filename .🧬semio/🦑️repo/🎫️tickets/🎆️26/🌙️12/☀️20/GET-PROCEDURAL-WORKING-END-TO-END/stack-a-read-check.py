#!/usr/bin/env python3
"""🔎️ Reads chosen crates for names a compiler would refuse: unknown path roots, own-crate imports nothing declares and missing enum variants.

Usage (repository root): python3 -I stack-a-read-check.py LOG
Crates: those named `could not compile` in LOG plus the flow extension crates, brep left out. Heuristic and read-only; every finding needs a reader.
"""
import os, re, sys, time

root = os.getcwd()
manifests = {}
for top in ("✏️s", "🧰️framework", "🌎️hub"):
    for directory, names, files in os.walk(os.path.join(root, top)):
        names[:] = [n for n in names if n not in ("node_modules", "target", "🗑️generated", ".git", ".cache")]
        if "Cargo.toml" in files:
            path = os.path.join(directory, "Cargo.toml")
            text = open(path, encoding="utf-8").read()
            found = re.search(r'^\[package\](?:(?!^\[).)*?^name\s*=\s*"([^"]+)"', text, re.M | re.S)
            if found:
                manifests[found.group(1)] = (path, text)

def dependencies(text):
    out, section = {}, None
    for line in text.split("\n"):
        head = re.match(r"\s*\[(.+?)\]\s*$", line)
        if head:
            section = head.group(1)
            table = re.match(r".*dependencies\.([\w-]+)$", section)
            if table:
                out[table.group(1).replace("-", "_")] = table.group(1)
            continue
        if section and re.search(r"(^|\.)(dev-|build-)?dependencies$", section):
            entry = re.match(r'\s*"?([\w-]+)"?(?:\.\w+)?\s*=\s*(.*)', line)
            if entry:
                package = re.search(r'package\s*=\s*"([^"]+)"', entry.group(2))
                alias = entry.group(1).replace("-", "_")
                out[alias] = package.group(1) if package else shared.get(alias, entry.group(1))
    for alias, package in list(out.items()):
        if package in manifests and alias == package.replace("-", "_"):
            library = re.search(r'^\[lib\](?:(?!^\[).)*?^name\s*=\s*"([^"]+)"', manifests[package][1], re.M | re.S)
            if library:
                out[library.group(1)] = package
    return out

shared = {}
table = re.search(r"^\[workspace\.dependencies\]$(.*?)(?=^\[|\Z)", open(os.path.join(root, "Cargo.toml"), encoding="utf-8").read(), re.M | re.S)
for line in (table.group(1) if table else "").split("\n"):
    renamed = re.match(r'\s*([\w-]+)\s*=.*?package\s*=\s*"([^"]+)"', line)
    if renamed:
        shared[renamed.group(1).replace("-", "_")] = renamed.group(2)

strip = re.compile(r'//[^\n]*|/\*.*?\*/|r(#*)".*?"\1|"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])\'', re.S)
cache = {}

def sources(name):
    """📚️ Non-test source files of a crate as (path, code without comments and literals)."""
    if name in cache:
        return cache[name]
    path, text = manifests[name]
    base = os.path.dirname(path)
    lib = re.search(r'^\[lib\](?:(?!^\[).)*?^path\s*=\s*"([^"]+)"', text, re.M | re.S)
    queue = [(os.path.normpath(os.path.join(base, lib.group(1) if lib else "src/lib.rs")), True)]
    seen, out = set(), []
    while queue:
        file, is_root = queue.pop()
        if file in seen or not os.path.isfile(file):
            continue
        seen.add(file)
        raw = open(file, encoding="utf-8").read()
        here = os.path.dirname(file)
        stem = os.path.basename(file)
        nest = here if is_root or stem in ("mod.rs", "🦀️.rs") else os.path.join(here, stem[:-3])
        pattern = r'((?:#\[[^\n]*\]\s*)*)(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;'
        for match in re.finditer(pattern, raw):
            attributes, module = match.groups()
            if "cfg(test" in attributes or "cfg(all(test" in attributes:
                continue
            given = re.search(r'#\[path\s*=\s*"([^"]+)"\]', attributes)
            options = [os.path.join(here, given.group(1))] if given else [os.path.join(nest, module + ".rs"), os.path.join(nest, module, "mod.rs")]
            queue += [(os.path.normpath(o), bool(given)) for o in options]
        for included in re.findall(r'include!\(\s*"([^"]+\.rs)"\s*\)', raw):
            queue.append((os.path.normpath(os.path.join(here, included)), False))
        code = strip.sub(lambda m: '""' if m.group(0)[:1] in "r\"" else " ", raw)
        code = re.split(r"#\[cfg\(test\)\]\s*(?:#\[[^\n]*\]\s*)*(?:pub\s+)?mod\s+\w+\s*\{", code)[0]
        out.append((file, code))
    cache[name] = out
    return out

declared_cache = {}
def declared(name, depth=0):
    """🏷️ Every name a crate declares or re-exports, following glob re-exports of its dependencies."""
    if name in declared_cache:
        return declared_cache[name]
    declared_cache[name] = names = set()
    deps = dependencies(manifests[name][1])
    for _, code in sources(name):
        names.update(re.findall(r"\b(?:struct|enum|union|fn|trait|type|const|static|mod)\s+(?:r#)?(\w+)", code))
        names.update(re.findall(r"macro_rules!\s*(\w+)", code))
        for statement in re.findall(r"\bpub(?:\([^)]*\))?\s+use\s+([^;]+);", code):
            names.update(re.findall(r"(\w+)\s*(?=[,}]|$)", statement.strip()))
            names.update(re.findall(r"\bas\s+(\w+)", statement))
            modules = re.search(r"\*|(?:::|\{|,)\s*[a-z]\w*\s*(?=[,}]|$)", statement.strip())
            for glob in re.findall(r"^\s*(?:::)?(\w+)", statement) if modules else []:
                if glob in deps and deps[glob] in manifests and depth < 6:
                    names.update(declared(deps[glob], depth + 1))
        for head, body in re.findall(r"\b(?:macro_rules!\s*\w+|\w+!)\s*(\{)((?:[^{}]|\{[^{}]*\})*)\}", code):
            names.update(re.findall(r"\b(?:struct|enum|fn|type|const|mod)\s+(\w+)", body))
    return names

def check(name):
    findings = []
    deps = dependencies(manifests[name][1])
    files = sources(name)
    local = set()
    for _, code in files:
        local.update(re.findall(r"\bmod\s+(\w+)", code))
        local.update(re.findall(r"extern\s+crate\s+\w+\s+as\s+(\w+)", code))
        for statement in re.findall(r"\buse\s+([^;]+);", code):
            local.update(re.findall(r"(\w+)\s*(?=[,}]|$)", statement.strip()))
            local.update(re.findall(r"\bas\s+(\w+)", statement))
    builtin = set("std core alloc crate self super str u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize f32 f64 bool char test proc_macro".split())
    for file, code in files:
        where = os.path.relpath(file, root)
        bare = re.sub(r"\buse\s+[^;]+;|#!?\[[^\]]*\]", lambda m: "\n" * m.group(0).count("\n"), code)
        heads = [(m.group(1), 0) for m in re.finditer(r"\buse\s+(?:::)?([a-z_]\w*)::", code)]
        heads += [(m.group(1), bare.count("\n", 0, m.start()) + 1) for m in re.finditer(r"(?<![\w:$.>])(?:::)?([a-z_]\w*)::(?!<)", bare)]
        for head, line in heads:
            if head not in builtin and head not in deps and head not in local and head not in declared(name):
                findings.append((where, line, "unknown root " + head))
        for statement in re.findall(r"\buse\s+([^;]+);", code):
            flat = re.match(r"\s*(?:::)?(\w+)((?:::\w+)*)::(\{[^{}]*\}|\w+)(?:\s+as\s+\w+)?\s*$", statement)
            if not flat:
                continue
            head, tail = flat.group(1), flat.group(3)
            owner = deps.get(head) if head in deps else name if head == "crate" else None
            if owner not in manifests:
                continue
            for item in re.findall(r"(?:^|[{,])\s*(\w+)", tail):
                if item not in ("self", "_") and item not in declared(owner):
                    findings.append((where, 0, f"use {head}{flat.group(2)}::{item}: {owner} declares no {item}"))
    enums = {}
    for crate in [name] + [d for d in deps.values() if d in manifests]:
        for _, code in sources(crate):
            for found in re.finditer(r"\benum\s+(\w+)[^{;]*\{", code):
                depth, at = 1, found.end()
                while at < len(code) and depth:
                    depth += {"{": 1, "}": -1}.get(code[at], 0); at += 1
                body = re.sub(r"#\[[^\]]*\]", "", code[found.end():at - 1])
                flat, level = [], 0
                for ch in body:
                    if ch in "({<": level += 1
                    elif ch in ")}>": level -= 1
                    elif level == 0: flat.append(ch)
                variants = set(re.findall(r"(?:^|,)\s*(\w+)", "".join(flat)))
                key = found.group(1)
                enums[key] = None if key in enums and enums[key] != variants else variants
    members = set()
    for crate in [name] + [d for d in deps.values() if d in manifests]:
        for _, code in sources(crate):
            members.update(re.findall(r"\b(?:fn|const)\s+(\w+)", code))
    for file, code in files:
        for match in re.finditer(r"(?<![\w:])([A-Z]\w*)::([A-Z][a-z]\w*)\b", code):
            enum, variant = match.groups()
            if enums.get(enum) and variant not in enums[enum] and variant not in members:
                findings.append((os.path.relpath(file, root), code.count("\n", 0, match.start()) + 1, f"{enum}::{variant} is no variant"))
    return findings

log = open(sys.argv[1], encoding="utf-8", errors="replace").read()
wanted = {c for c in re.findall(r"could not compile `([^`]+)`", log)}
wanted |= {n for n, (p, _) in manifests.items() if "🌊️flow/🧩️extensions/" in p and "📐️brep" not in p}
wanted = sorted(n for n in wanted if n in manifests and "brep" not in n)
print("crates", len(wanted), "of", len(manifests), file=sys.stderr)
started, seen = time.time(), set()
for name in wanted:
    for finding in check(name):
        if finding not in seen:
            seen.add(finding)
            print(f"{name}\t{finding[0]}:{finding[1]}\t{finding[2]}", flush=True)
    if time.time() - started > 150:
        print("TIME", name, file=sys.stderr); break
print("files", len({f for v in cache.values() for f, _ in v}), "findings", len(seen), file=sys.stderr)
