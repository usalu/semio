#!/usr/bin/env python3
"""🧵️ Finds, without compiling, the seams parallel edits break in the CAD Rust crates. Usage: python3 -I check-seams.py [check…].

Checks (default all): `fields` struct literals and patterns that miss or invent a field of a CAD struct or struct variant; `matches`
matches over a CAD enum without a catch-all that miss a variant; `uses` `use` paths into a CAD crate (or `crate`/`super`/`self`) that
name no item; `arity` calls of a CAD function with an argument count no definition of that name takes; `deps` crates a source
names without a Cargo dependency, and lock entries that differ from the manifest; `rosters` command and
mutation lists (manifest jobs, retained lists, publication contracts, parser, route fixture, per-variant test tables) that disagree. It reads source, so a finding is a place to read."""
import json, os, re, sys
from pathlib import Path

ROOT = next(parent for parent in Path(__file__).resolve().parents if (parent / "AGENTS.md").is_file())
CAD = ROOT / "✏️s/🔌️plugins/📐️cad"
SKIP = {"node_modules", "target", "🗑️generated", ".git", ".🧬semio"}
TOKEN = re.compile(r'''(?P<ws>\s+)|(?P<line>//[^\n]*)|(?P<block>/\*)|(?P<raw>b?r(?P<h>\#*)"(?:.|\n)*?"(?P=h))|(?P<str>b?"(?:\\(?:.|\n)|[^"\\])*")|(?P<char>b?'(?:\\[^']+|[^'\\\n])')|(?P<life>'\w+)|(?P<id>(?:r\#)?[^\W\d]\w*)|(?P<num>\d[\w]*(?:\.\d\w*)?)|(?P<punct>::|=>|->|\.\.=|\.\.|&&|\|\||==|!=|<=|>=|\+=|-=|\*=|/=|.)''')


def lex(text):
    out, at, line = [], 0, 1
    while at < len(text):
        found = TOKEN.match(text, at)
        kind, value = found.lastgroup, found[0]
        if kind == "h":
            kind = "raw"
        if kind == "block":
            depth, end = 1, found.end()
            while depth and end < len(text):
                step = re.compile(r"/\*|\*/").search(text, end)
                if not step:
                    end = len(text)
                    break
                depth += 1 if step[0] == "/*" else -1
                end = step.end()
            value = text[at:end]
        elif kind not in ("ws", "line"):
            out.append(("lit" if kind in ("raw", "str", "char", "num") else kind, value, line))
        line += value.count("\n")
        at += len(value)
    return out


OPEN, CLOSE = {"(": ")", "[": "]", "{": "}"}, {")", "]", "}"}


def pair(tokens):
    partner, stack = {}, []
    for index, (_, value, _) in enumerate(tokens):
        if value in OPEN:
            stack.append(index)
        elif value in CLOSE and stack:
            start = stack.pop()
            partner[start], partner[index] = index, start
    return partner


def split(tokens, partner, start, end, separator=",", angles=True):
    parts, at, begin, angle = [], start, start, 0
    while at < end:
        value = tokens[at][1]
        if value in OPEN and at in partner:
            at = partner[at] + 1
            continue
        if angles and value == "<" and (at == begin or tokens[at - 1][1] == "::" or tokens[at - 1][1][:1].isupper() or tokens[at - 1][1] in ("impl", "dyn", "as")):
            angle += 1
        elif angles and value == ">" and angle:
            angle -= 1
        elif value == "|" and at == begin + (1 if tokens[begin][1] == "move" else 0):
            close = at + 1
            while close < end and tokens[close][1] != "|":
                close = partner[close] + 1 if tokens[close][1] in OPEN and close in partner else close + 1
            at = close + 1
            continue
        elif value == separator and not angle:
            parts.append((begin, at))
            begin = at + 1
        at += 1
    if begin < end:
        parts.append((begin, end))
    return parts


def skip_attributes(tokens, partner, at, end):
    while at < end and tokens[at][1] == "#" and at + 1 < end and tokens[at + 1][1] == "[":
        at = partner[at + 1] + 1
    return at


def toml(text):
    """📄️ The subset of TOML that Cargo manifests and lock files use (this Python has no `tomllib`)."""
    token = re.compile(r'''\s+|#[^\n]*|"(?:\\.|[^"\\])*"|'[^']*'|[\[\]{}=,]|[^\s\[\]{}=,#"']+''')
    lines, data = text, {}
    tokens = [(found[0], "\n" in found[0]) for found in token.finditer(lines)]
    items, newline = [], True
    for value, breaks in tokens:
        if value.isspace() or value.startswith("#"):
            newline = newline or breaks
            continue
        items.append((value, newline))
        newline = False
    at, table = 0, data

    def name(value):
        return value[1:-1] if value[:1] in "\"'" else value

    def value_at():
        nonlocal at
        head = items[at][0]
        at += 1
        if head == "[":
            out = []
            while items[at][0] != "]":
                out.append(value_at())
                at += items[at][0] == ","
            at += 1
            return out
        if head == "{":
            out = {}
            while items[at][0] != "}":
                key = name(items[at][0])
                at += 2
                out[key] = value_at()
                at += items[at][0] == ","
            at += 1
            return out
        return name(head) if head[:1] in "\"'" else head

    def dotted(root, header):
        parts = [name(part) for part in re.findall(r'''"[^"]*"|'[^']*'|[^.]+''', header)]
        for part in parts[:-1]:
            root = root.setdefault(part, {})
            if isinstance(root, list):
                root = root[-1]
        return root, parts[-1]

    while at < len(items):
        head = items[at][0]
        if head == "[" and items[at][1]:
            array = items[at + 1][0] == "["
            at += 2 if array else 1
            header = ""
            while items[at][0] != "]":
                header += items[at][0]
                at += 1
            at += 2 if array else 1
            root, last = dotted(data, header)
            if array:
                root.setdefault(last, []).append({})
                table = root[last][-1]
            else:
                table = root.setdefault(last, {})
        else:
            root, last = dotted(table, head)
            at += 2
            root[last] = value_at()
    return data


class Module:
    def __init__(self, crate, parent, name):
        self.crate, self.parent, self.name = crate, parent, name
        self.items, self.modules, self.uses, self.globs = {}, {}, [], []


class Source:
    def __init__(self, path):
        self.path = path
        self.tokens = lex(path.read_text(encoding="utf-8"))
        self.partner = pair(self.tokens)


class Crate:
    def __init__(self, manifest):
        self.manifest = manifest
        data = toml(manifest.read_text(encoding="utf-8"))
        self.data = data
        self.name = data["package"]["name"]
        lib = data.get("lib", {})
        self.ident = lib.get("name", self.name.replace("-", "_"))
        self.path = (manifest.parent / lib.get("path", "src/lib.rs")).resolve()
        self.files = []
        self.uses = []


def walk(crate, module, source, start, end, folder, testing):
    tokens, partner, at = source.tokens, source.partner, start
    public = False
    attributes = []
    while at < end:
        _, value, line = tokens[at]
        if value == "#" and at + 1 < end and tokens[at + 1][1] in ("[", "!"):
            open_at = at + 1 if tokens[at + 1][1] == "[" else at + 2
            attributes.append("".join(token[1] for token in tokens[open_at + 1:partner[open_at]]))
            at = partner[open_at] + 1
            continue
        if value == "pub":
            public = True
            at += 1
            if tokens[at][1] == "(":
                at = partner[at] + 1
            continue
        test = testing or any(attribute.startswith("cfg(") and re.search(r"\btest\b", attribute) for attribute in attributes)
        if value == "mod" and tokens[at + 1][0] == "id":
            name = tokens[at + 1][1]
            child = module.modules.get(name) or Module(crate, module, name)
            module.modules[name] = child
            module.items.setdefault(name, "mod")
            declared = next((found[1] for attribute in attributes if (found := re.fullmatch(r'path="(.*)"', attribute))), None)
            if tokens[at + 2][1] == "{":
                walk(crate, child, source, at + 3, partner[at + 2], folder / (declared or name), test)
                at = partner[at + 2] + 1
            else:
                target = folder / declared if declared else (folder / f"{name}.rs" if (folder / f"{name}.rs").is_file() else folder / name / "mod.rs")
                if declared and source.path.name not in ("lib.rs", "mod.rs", "🦀️.rs"):
                    target = source.path.parent / declared
                if target.is_file():
                    load(crate, child, target.resolve(), test)
                at += 3
        elif value == "use":
            stop = at + 1
            while tokens[stop][1] != ";":
                stop = partner[stop] + 1 if tokens[stop][1] in OPEN else stop + 1
            for path, alias in flatten(tokens, partner, at + 1, stop, []):
                entry = (module, path, alias, public, source.path, line, test)
                crate.uses.append(entry)
                (module.globs if alias == "*" else module.uses).append(entry)
            at = stop + 1
        elif value in ("struct", "enum", "trait", "type", "union", "fn", "const", "static") and tokens[at + 1][0] == "id" and tokens[at + 1][1] != "fn":
            name = tokens[at + 1][1]
            module.items.setdefault(name, value)
            at += 2
            while at < end and tokens[at][1] not in (";", "{"):
                at = partner[at] + 1 if tokens[at][1] in OPEN else at + 1
            if at < end and tokens[at][1] == "{":
                at = partner[at] + 1
                if value in ("const", "static", "type"):
                    continue
            else:
                at += 1
        elif value == "macro_rules":
            module.items.setdefault(tokens[at + 2][1], "macro")
            at = partner[at + 3] + 1
        elif value in OPEN:
            at = partner[at] + 1
        else:
            if tokens[at][0] == "id" and at + 1 < end and tokens[at + 1][1] == "!" and at + 2 < end and tokens[at + 2][1] in OPEN:
                for index in range(at + 3, partner[at + 2]):
                    if tokens[index][1] in ("struct", "enum", "type", "fn", "static", "const", "trait") and tokens[index + 1][0] == "id":
                        module.items.setdefault(tokens[index + 1][1], "macro-item")
                module.items.setdefault("*macro*", tokens[at][1])
                at = partner[at + 2] + 1
                continue
            at += 1
        public = False
        attributes = []


def flatten(tokens, partner, start, end, prefix):
    path, at = list(prefix), start
    while at < end:
        value = tokens[at][1]
        if value == "{":
            for begin, stop in split(tokens, partner, at + 1, partner[at], angles=False):
                yield from flatten(tokens, partner, begin, stop, path)
            return
        if value == "*":
            yield path, "*"
            return
        if value == "as":
            yield path, tokens[at + 1][1]
            return
        if value != "::":
            path.append(value)
        at += 1
    if path:
        if path[-1] == "self" and len(path) > 1:
            path = path[:-1]
        yield path, path[-1]


def load(crate, module, path, testing):
    source = Source(path)
    crate.files.append((source, module, testing))
    folder = path.parent if path.name in ("lib.rs", "mod.rs", "main.rs", "🦀️.rs") else path.parent / path.stem
    walk(crate, module, source, 0, len(source.tokens), folder, testing)


def manifests(base):
    for folder, folders, files in os.walk(base):
        folders[:] = [name for name in folders if name not in SKIP]
        if "Cargo.toml" in files:
            yield Path(folder) / "Cargo.toml"


def crates():
    found = []
    for manifest in manifests(CAD):
        if "package" not in toml(manifest.read_text(encoding="utf-8")):
            continue
        crate = Crate(manifest)
        if crate.path.is_file():
            crate.root = Module(crate, None, crate.ident)
            load(crate, crate.root, crate.path, False)
            found.append(crate)
    return found


def where(source, line):
    return f"{os.path.relpath(source.path, CAD)}:{line}"


def definitions(all_crates):
    structs, enums, functions = {}, {}, {}
    for crate in all_crates:
        for source, _, _ in crate.files:
            tokens, partner = source.tokens, source.partner
            impls = []
            for at, (_, value, line) in enumerate(tokens):
                if value == "impl":
                    stop = at
                    while stop < len(tokens) and tokens[stop][1] not in ("{", ";"):
                        stop = partner[stop] + 1 if tokens[stop][1] in OPEN else stop + 1
                    if stop in partner:
                        impls.append((stop, partner[stop]))
                if value in ("struct", "enum") and at + 1 < len(tokens) and tokens[at + 1][0] == "id":
                    name, body = tokens[at + 1][1], at + 2
                    while body < len(tokens) and tokens[body][1] not in ("{", "(", ";"):
                        body += 1
                    if body >= len(tokens) or tokens[body][1] != "{":
                        continue
                    if value == "struct":
                        structs.setdefault(name, []).append((fields(tokens, partner, body), where(source, line)))
                    else:
                        variants = {}
                        for begin, stop in split(tokens, partner, body + 1, partner[body]):
                            begin = skip_attributes(tokens, partner, begin, stop)
                            if begin >= stop:
                                continue
                            variant = tokens[begin][1]
                            variants[variant] = fields(tokens, partner, begin + 1) if begin + 1 < stop and tokens[begin + 1][1] == "{" else None
                        enums.setdefault(name, []).append((variants, where(source, line)))
                if value == "fn" and tokens[at + 1][0] == "id":
                    open_at = at + 2
                    angle = 0
                    while open_at < len(tokens) and (angle or tokens[open_at][1] != "("):
                        angle += {"<": 1, ">": -1}.get(tokens[open_at][1], 0)
                        open_at += 1
                    if open_at >= len(tokens) or open_at not in partner:
                        continue
                    parameters = split(tokens, partner, open_at + 1, partner[open_at])
                    method = any(tokens[index][1] == "self" for index in range(*parameters[0])) if parameters else False
                    functions.setdefault(tokens[at + 1][1], set()).add((len(parameters) - method, method))
    return structs, enums, functions


def fields(tokens, partner, brace):
    names = []
    for begin, stop in split(tokens, partner, brace + 1, partner[brace]):
        begin = skip_attributes(tokens, partner, begin, stop)
        if begin < stop and tokens[begin][1] == "pub":
            begin += 1
            if tokens[begin][1] == "(":
                begin = partner[begin] + 1
        if begin + 1 < stop and tokens[begin + 1][1] == ":":
            names.append(tokens[begin][1])
    return names


def check_fields(all_crates, structs, enums):
    seen = set()
    for crate in all_crates:
        for source, _, _ in crate.files:
            if source.path in seen:
                continue
            seen.add(source.path)
            tokens, partner = source.tokens, source.partner
            for at, (kind, value, line) in enumerate(tokens):
                if kind != "id" or at + 1 >= len(tokens) or tokens[at + 1][1] != "{" or not value[:1].isupper():
                    continue
                begin = at
                while begin >= 2 and tokens[begin - 1][1] == "::" and tokens[begin - 2][0] == "id":
                    begin -= 2
                before = tokens[begin - 1][1] if begin else ""
                if before in ("struct", "enum", "union", "trait", "impl", "for", "->", "dyn", "mod", ":", "+", ">", "where"):
                    continue
                path = [tokens[index][1] for index in range(begin, at + 1, 2)]
                candidates = []
                if len(path) > 1 and path[-2] in enums:
                    candidates = [(variants[value], at_) for variants, at_ in enums[path[-2]] if variants.get(value) is not None]
                elif len(path) > 1 and path[-2] == "Self":
                    continue
                elif value in structs:
                    candidates = structs[value]
                if not candidates:
                    continue
                given, rest = [], False
                for start, stop in split(tokens, partner, at + 2, partner[at + 1], angles=False):
                    start = skip_attributes(tokens, partner, start, stop)
                    if tokens[start][1] == "..":
                        rest = True
                        continue
                    while tokens[start][1] in ("ref", "mut"):
                        start += 1
                    if tokens[start][0] in ("id", "lit") and (start + 1 == stop or tokens[start + 1][1] in (":", "@")):
                        given.append(tokens[start][1])
                    else:
                        given = None
                        break
                if given is None:
                    continue
                if any(set(given) <= set(names) and (rest or set(names) <= set(given)) for names, _ in candidates):
                    continue
                names, defined = max(candidates, key=lambda candidate: len(set(candidate[0]) & set(given)))
                if not set(given) & set(names) and names:
                    continue
                missing = [] if rest else [name for name in names if name not in given]
                unknown = [name for name in given if name not in names]
                if missing or unknown:
                    print(f"fields {where(source, line)} {'::'.join(path)}: missing {missing} unknown {unknown}  (defined {defined})")


def check_matches(all_crates, enums):
    seen = set()
    for crate in all_crates:
        for source, _, _ in crate.files:
            if source.path in seen:
                continue
            seen.add(source.path)
            tokens, partner = source.tokens, source.partner
            for at, (_, value, line) in enumerate(tokens):
                if value != "match":
                    continue
                body = at + 1
                while body < len(tokens) and tokens[body][1] != "{":
                    body = partner[body] + 1 if tokens[body][1] in OPEN else body + 1
                if body not in partner:
                    continue
                arms, cursor, end = [], body + 1, partner[body]
                while cursor < end:
                    cursor = skip_attributes(tokens, partner, cursor, end)
                    arrow = cursor
                    while arrow < end and tokens[arrow][1] != "=>":
                        arrow = partner[arrow] + 1 if tokens[arrow][1] in OPEN else arrow + 1
                    if arrow >= end:
                        break
                    arms.append((cursor, arrow))
                    cursor = arrow + 1
                    if tokens[cursor][1] == "{":
                        cursor = partner[cursor] + 1
                        if cursor < end and tokens[cursor][1] not in (",",) and tokens[cursor][1] in (".", "?"):
                            while cursor < end and tokens[cursor][1] != ",":
                                cursor = partner[cursor] + 1 if tokens[cursor][1] in OPEN else cursor + 1
                    else:
                        while cursor < end and tokens[cursor][1] != ",":
                            cursor = partner[cursor] + 1 if tokens[cursor][1] in OPEN else cursor + 1
                    if cursor < end and tokens[cursor][1] == ",":
                        cursor += 1
                named, catch_all, name = set(), False, None
                for start, arrow in arms:
                    for begin, stop in split(tokens, partner, start, arrow, separator="|", angles=False) if tokens[start][1] != "|" else split(tokens, partner, start + 1, arrow, separator="|", angles=False):
                        guard = any(tokens[index][1] == "if" for index in range(begin, stop))
                        words = [tokens[index][1] for index in range(begin, stop)]
                        if not guard and len(words) == 1 and (words[0] == "_" or (tokens[begin][0] == "id" and words[0][:1].islower())):
                            catch_all = True
                        head = begin
                        while head < stop and tokens[head][1] in ("&", "ref", "mut"):
                            head += 1
                        if head + 2 < stop + 0 and tokens[head + 1][1] == "::":
                            last = head
                            while last + 2 < stop and tokens[last + 1][1] == "::":
                                last += 2
                            owner, variant = tokens[last - 2][1], tokens[last][1]
                            if owner in enums or owner == "Self":
                                name = owner if owner != "Self" else name
                                if not guard:
                                    named.add(variant)
                if catch_all or not name or name not in enums:
                    continue
                if not any(set(variants) <= named for variants, _ in enums[name]) and all(named <= set(variants) for variants, _ in enums[name][:1]):
                    missing = sorted(set(enums[name][0][0]) - named)
                    print(f"matches {where(source, line)} {name}: missing {missing}")


def lookup(module, name, crates_by_ident, visited):
    key = (id(module), name)
    if key in visited:
        return None
    visited.add(key)
    if name in module.modules:
        return module.modules[name]
    if name in module.items:
        return "item"
    for user, path, alias, public, *_ in module.uses:
        if alias == name:
            return resolve(user, path, crates_by_ident, visited) or "item"
    for user, path, *_ in module.globs:
        target = resolve(user, path, crates_by_ident, visited)
        if target == "external":
            return "external"
        if isinstance(target, Module):
            found = lookup(target, name, crates_by_ident, visited)
            if found:
                return found
    if "*macro*" in module.items:
        return "external"
    return None


def resolve(module, path, crates_by_ident, visited):
    head, at = path[0], 1
    if head == "crate":
        current = module.crate.root
    elif head == "self":
        current = module
    elif head == "super":
        current = module.parent
    elif head == "":
        return "external"
    elif head in module.modules:
        current = module.modules[head]
    elif head in crates_by_ident:
        current = crates_by_ident[head].root
    elif head in module.items or any(alias == head for _, _, alias, *_ in module.uses):
        current = lookup(module, head, crates_by_ident, set(visited))
    else:
        return "external"
    for name in path[at:]:
        if current == "item" or current == "external":
            return current
        if current is None:
            return None
        if name == "super":
            current = current.parent
            continue
        current = lookup(current, name, crates_by_ident, set(visited))
    return current


def check_uses(all_crates):
    by_ident = {crate.ident: crate for crate in all_crates}
    for crate in all_crates:
        for module, path, alias, public, file, line, test in crate.uses:
            aliases = {name: (user, target) for user, target, name, *_ in module.uses}
            if resolve(module, path + ([] if alias != "*" else []), by_ident, set()) is None:
                print(f"uses {os.path.relpath(file, CAD)}:{line} {'::'.join(path)}{'::*' if alias == '*' else ''} ({crate.name})")


STANDARD = set("all any chain chunks collect contains count chunks_exact entry extend filter find flat_map fold get insert iter len map max min new next position push remove reverse rev skip sort split take zip join clone eq ne cmp write read lock drop default from into as_ref last first windows sum product replace set cell wrapping_mul unwrap_or".split())


def foreign_functions():
    """🌍️ Every function name defined outside the CAD plugin, whose calls this check cannot judge."""
    names = set(STANDARD)
    for base in (ROOT / "🧰️framework", ROOT / "✏️s/🔌️plugins/🗄️stdio"):
        for folder, folders, files in os.walk(base):
            folders[:] = [name for name in folders if name not in SKIP]
            for name in files:
                if name.endswith(".rs"):
                    names.update(re.findall(r"\bfn\s+(\w+)", (Path(folder) / name).read_text(encoding="utf-8")))
    return names


def check_arity(all_crates, functions):
    seen = set()
    foreign = foreign_functions()
    for crate in all_crates:
        for source, _, _ in crate.files:
            if source.path in seen:
                continue
            seen.add(source.path)
            tokens, partner = source.tokens, source.partner
            local = {tokens[at - 1][1] for at, token in enumerate(tokens) if token[1] in ("=",) and at and tokens[at + 1][1] in ("|", "move")}
            for at, (kind, value, line) in enumerate(tokens):
                if kind != "id" or value not in functions or at + 1 >= len(tokens) or tokens[at + 1][1] != "(" or at and tokens[at - 1][1] == "fn" or value in local or value in foreign or value[:1].isupper():
                    continue
                dotted = at and tokens[at - 1][1] == "."
                count = len(split(tokens, partner, at + 2, partner[at + 1], angles=False))
                accepted = {arguments for arguments, method in functions[value] if method == bool(dotted)}
                if not dotted:
                    accepted |= {arguments + 1 for arguments, method in functions[value] if method}
                if accepted and count not in accepted:
                    print(f"arity {where(source, line)} {'.' if dotted else ''}{value}: {count} argument(s), defined with {sorted(accepted)}")


def workspace_of(crate):
    declared = crate.data.get("package", {}).get("workspace")
    if declared:
        return (crate.manifest.parent / declared).resolve()
    return next((parent for parent in crate.manifest.parents if (parent / "Cargo.toml").is_file() and "workspace" in toml((parent / "Cargo.toml").read_text(encoding="utf-8"))), None)


def test_ranges(source):
    tokens, partner, ranges = source.tokens, source.partner, []
    for at, (_, value, _) in enumerate(tokens):
        if value == "#" and at + 1 < len(tokens) and tokens[at + 1][1] == "[":
            text = "".join(token[1] for token in tokens[at + 2:partner[at + 1]])
            if text.startswith("cfg(") and re.search(r"\btest\b", text) and not text.startswith("cfg(not") or text in ("test",) or text.endswith("async_test"):
                stop = partner[at + 1] + 1
                while stop < len(tokens) and tokens[stop][1] not in ("{", ";"):
                    stop = partner[stop] + 1 if tokens[stop][1] in OPEN else stop + 1
                ranges.append((at, partner.get(stop, stop)))
    return ranges


def check_deps(all_crates):
    known = {crate.ident: crate for crate in all_crates}
    for crate in all_crates:
        sections = lambda *names: {key.replace("-", "_") for name in names for key in crate.data.get(name, {})}
        normal, development = sections("dependencies", "build-dependencies"), sections("dependencies", "dev-dependencies", "build-dependencies")
        workspace_table = toml((workspace_of(crate) / "Cargo.toml").read_text(encoding="utf-8")).get("workspace", {}).get("dependencies", {}) if workspace_of(crate) else {}
        normal |= {entry["package"].replace("-", "_") for key, entry in workspace_table.items() if key.replace("-", "_") in normal and isinstance(entry, dict) and "package" in entry}
        development |= normal
        for source, _, testing in crate.files:
            tokens = source.tokens
            tested = test_ranges(source)
            for at, (kind, value, line) in enumerate(tokens):
                if kind == "id" and value.startswith("semio_") and at + 1 < len(tokens) and tokens[at + 1][1] == "::" and (at == 0 or tokens[at - 1][1] not in ("::", ".") or tokens[at - 2][0] != "id"):
                    allowed = development if testing or any(start <= at <= end for start, end in tested) else normal
                    if value != crate.ident and value not in allowed and not any(entry.get("package", "").replace("-", "_") == value for entry in crate.data.get("dependencies", {}).values() if isinstance(entry, dict)):
                        aliases = {alias for _, _, alias, *_ in crate.uses}
                        externs = {tokens[i + 2][1] for i in range(len(tokens) - 2) if tokens[i][1] == "extern" and tokens[i + 1][1] == "crate"}
                        if value not in aliases and value not in externs:
                            print(f"deps {where(source, line)} {crate.name} names {value} without a {'dev-' if testing else ''}dependency")
    locks = [Path(folder) / "Cargo.lock" for folder, folders, files in os.walk(ROOT) if not folders.__setitem__(slice(None), [name for name in folders if name not in SKIP and not name.startswith(".")]) and "Cargo.lock" in files]
    for lock in locks:
        packages = toml(lock.read_text(encoding="utf-8")).get("package", [])
        present = {package["name"] for package in packages}
        for package in packages:
            crate = next((crate for crate in all_crates if crate.name == package["name"]), None)
            if not crate:
                continue
            home = workspace_of(crate)
            member = home == lock.parent
            table_of = toml((home / "Cargo.toml").read_text(encoding="utf-8")).get("workspace", {}).get("dependencies", {}) if home else {}

            def named(table):
                for key, entry in table.items():
                    entry = entry if isinstance(entry, dict) else {}
                    shared = table_of.get(key, {}) if entry.get("workspace") else {}
                    yield entry.get("package") or (shared.get("package") if isinstance(shared, dict) else None) or key

            scopes = ("dependencies", "dev-dependencies", "build-dependencies")
            targets = [crate.data, *crate.data.get("target", {}).values()]
            wanted = {name for target in targets for scope in scopes if member or scope != "dev-dependencies" for name in named(target.get(scope, {}))}
            allowed = wanted | {name for target in targets for name in named(target.get("dev-dependencies", {}))}
            have = {dependency.split(" ")[0] for dependency in package.get("dependencies", [])}
            missing, extra = sorted(wanted - have), sorted(have - allowed)
            if missing or extra:
                print(f"deps {os.path.relpath(lock, ROOT)} [{crate.name}]: lock misses {missing}, has extra {extra}")
            for name in sorted(wanted - present):
                print(f"deps {os.path.relpath(lock, ROOT)}: no package entry for {name} (needed by {crate.name})")


def check_rosters():
    """📇️ Every command of the editor table and every document mutation appears in each list that names them all."""
    subset = CAD / "🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any"
    text = lambda path: (subset / path).read_text(encoding="utf-8")
    commands = re.findall(r'^\s*"(\w+)" as "[\w-]+" =>', text("✏️editor/🦀️.rs"), re.M)
    retained = text("✏️editor/🧵️retained-command-tools/🦀️.rs")
    listed = lambda name: re.findall(r'"(\w+)"', re.search(r"const " + name + r": &\[&str\] = &\[(.*?)\];", retained, re.S)[1])
    made = {name[0].lower() + name[1:] for name in re.findall(r"CadCommand::(\w+)\(", text("✏️editor/🧪️tests/🧰️fixture/🎮️dispatch/🦀️.rs"))}
    routes = json.loads(text("🧪️tests/🧫️fixtures/🗄️retained-jobs/🔣️.json"))
    proofs = text("✏️editor/🪟️editor-and-interaction-scope/🦀️.rs")
    proofs = proofs[proofs.index("tools: [", proofs.index("bounded_first_step_tool_proofs! {")):]
    rosters = {
        "retained tool ids": listed("CAD_RETAINED_TOOL_IDS"),
        "publication contracts": re.findall(r'PublicationContract \{ tool_id: "(\w+)"', retained),
        "factory proofs": re.findall(r'"(\w+)"', proofs[: proofs.index("]")]),
        "manifest jobs": re.findall(r'action_interactive_job\("(\w+)"', text("✏️editor/🧭️app-manifest/🦀️.rs")) + ["setContributions"],
        "action parser": re.findall(r'^\s*"(\w+)"(?: \| "\w+")* =>', text("✏️editor/⌨️command-from-action/🦀️.rs"), re.M),
        "every_command": made,
        "route fixture": [route["id"] for route in routes["routes"]],
    }
    for name, have in rosters.items():
        missing, extra = sorted(set(commands) - set(have)), sorted(set(have) - set(commands))
        if missing or extra:
            print(f"rosters {name}: missing {missing} extra {extra}")
    for key, constant in (("admittedRoutes", "CAD_RETAINED_TOOL_IDS"), ("childEditRoutes", "CAD_RETAINED_CHILD_EDIT_TOOL_IDS")):
        if routes[key] != listed(constant):
            print(f"rosters route fixture {key} differs from {constant}")
    mutations = text("🧬️schema/🧬️mutations/🦀️.rs")
    variants = re.findall(r"^\s{4}(\w+)\(", mutations[mutations.index("pub enum CadMutation {"): mutations.index("\n}", mutations.index("pub enum CadMutation {"))], re.M)
    tables = {"every_mutation": re.findall(r"CadMutation::(\w+)\(", text("🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs"))}
    kinds = re.findall(r'"([\w-]+)"', re.search(r"pub const KINDS: &\[&str\] = &\[(.*?)\];", mutations, re.S)[1])
    tables["KINDS"] = ["".join(part.title() for part in kind.split("-")) for kind in kinds]
    adapter = re.search(r"const KINDS: &\[&str\] = &\[(.*?)\];", text("🧪️tests/📐️mutate-cad-1/🦀️.rs"), re.S)[1]
    tables["mutate-cad-1 case"] = ["".join(part.title() for part in kind.split("-")) for kind in re.findall(r'"([\w-]+)"', adapter)]
    for name, have in tables.items():
        missing = [variant for variant in variants if variant not in have]
        if missing:
            print(f"rosters {name}: missing {missing}")


def main():
    checks = set(sys.argv[1:]) or {"fields", "matches", "uses", "arity", "deps", "rosters"}
    all_crates = crates()
    structs, enums, functions = definitions(all_crates)
    print(f"{len(all_crates)} crates, {sum(len(crate.files) for crate in all_crates)} module files")
    if "fields" in checks:
        check_fields(all_crates, structs, enums)
    if "matches" in checks:
        check_matches(all_crates, enums)
    if "uses" in checks:
        check_uses(all_crates)
    if "arity" in checks:
        check_arity(all_crates, functions)
    if "deps" in checks:
        check_deps(all_crates)
    if "rosters" in checks:
        check_rosters()


if __name__ == "__main__":
    main()
