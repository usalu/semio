"""📐️ Calls, struct literals and enum variants of norm code whose shape differs from the one definition they resolve to; reading only.

Same arguments as rustB-names.py, whose module tree this uses: `python3 -I rustB-shapes.py [--before FILE OLD NEW] [path-part]...`.
"""
import os, re, sys

HERE = os.path.dirname(os.path.abspath(__file__))
source = open(os.path.join(HERE, "rustB-names.py"), encoding="utf-8").read()
exec(source[:source.index("\nimport time\nmacros()")])
macros()

OPENERS = {"(": ")", "[": "]", "{": "}"}


def matched(text, at):
    return closing(text, at, text[at], OPENERS[text[at]])


def split(text, angles=False):
    """✂️ The top level comma parts of `text`; `angles` also nests `<>` (types)."""
    parts, depth, part, previous = [], 0, "", ""
    for c in text:
        depth += c in "([{" or angles and c == "<"
        depth -= c in ")]}" or angles and c == ">" and previous not in "-="
        previous = c
        if c == "," and not depth:
            parts.append(part)
            part = ""
        else:
            part += c
    parts.append(part)
    return [p.strip() for p in parts if p.strip()]


def bare(text):
    return re.sub(r"#!?\[(?:[^\[\]]|\[[^\]]*\])*\]", lambda m: re.sub(r"[^\n]", " ", m.group(0)), text)


def angle_end(text, at):
    depth = 0
    for i in range(at, len(text)):
        if text[i] == "<":
            depth += 1
        elif text[i] == ">" and text[i - 1] not in "-=":
            depth -= 1
            if not depth:
                return i
    return len(text) - 1


def without_turbofish(text):
    while True:
        at = text.find("::<")
        if at < 0:
            return text
        end = angle_end(text, at + 2)
        text = text[:at] + re.sub(r"[^\n]", " ", text[at:end + 1]) + text[end + 1:]


def shapes_of(raw):
    """🗂️ `("unit" | "tuple", count)` or `("named", fields)` of a struct or variant body, `None` when a member is conditional."""
    raw = raw.strip()
    if not raw or raw[0] not in "({":
        return ("unit", 0)
    inner = raw[1:matched(raw, 0)]
    if "#[cfg" in inner:
        return None
    parts = split(bare(inner), True)
    if raw[0] == "(":
        return ("tuple", len(parts))
    names = [re.match(r"(?:pub(?:\s*\([^)]*\))?\s+)?(?:r#)?(\w+)\s*:", p) for p in parts]
    return ("named", {n.group(1) for n in names if n}) if all(names) else None


def arity(params):
    parts = split(bare(params), True)
    own = bool(parts) and bool(re.match(r"(?:&\s*(?:'\w+\s+)?)?(?:mut\s+)?self\b", parts[0]))
    return len(parts), own


def functions(text):
    for m in re.finditer(r"\bfn\s+([A-Za-z_]\w*)\s*", text):
        at = m.end()
        if at < len(text) and text[at] == "<":
            at = angle_end(text, at) + 1
            while at < len(text) and text[at].isspace():
                at += 1
        if at < len(text) and text[at] == "(":
            yield m.group(1), arity(text[at + 1:matched(text, at)])


def declare(module):
    """📇️ The functions, structs, enums and inherent members a module declares itself."""
    text = getattr(module, "source", "")
    module.fns, module.structs, module.enums, module.impls, module.inner, module.traits, module.visibilities = {}, {}, {}, [], set(), [], []
    for m in re.finditer(r"\buse\s+([^;]+);", text):
        if text.count("{", 0, m.start()) != text.count("}", 0, m.start()):
            leaves = []
            use_tree(m.group(1), [], leaves)
            module.inner |= {alias for _, alias in leaves}
    while True:
        m = re.search(r"(?m)^[ \t]*(?:pub(?:\([^)]*\))?\s+)?(?:unsafe\s+)?(impl|trait)\b", text)
        if not m:
            break
        brace = text.find("{", m.end())
        semicolon = text.find(";", m.end())
        if brace < 0 or 0 <= semicolon < brace:
            text = text[:m.start(1)] + "    " + text[m.start(1) + 4:]
            continue
        end = matched(text, brace)
        header = text[m.end():brace].strip()
        if header.startswith("<"):
            header = header[angle_end(header, 0) + 1:].strip()
        header = header.split(" where ")[0]
        if m.group(1) == "impl" and not re.search(r"\bfor\b", header):
            target = re.match(r"((?:\w+::)*)(\w+)", header)
            if target:
                body = text[brace + 1:end]
                module.impls.append((header.split("<")[0].strip(), list(functions(body)), set(re.findall(r"\bconst\s+(\w+)", body))))
                module.visibilities.append((header.split("<")[0].strip(), re.findall(r"(?m)^\s*(pub(?:\s*\([^)]*\))?\s*)?(?:const\s+|async\s+|unsafe\s+)*fn\s+(\w+)", body)))
        else:
            module.traits += list(functions(text[brace + 1:end]))
        text = blank(text, m.start(), end + 1)
    for name, shape in functions(text):
        module.fns.setdefault(name, set()).add(shape)
    for m in re.finditer(r"\bstruct\s+(\w+)\s*", text):
        at = m.end()
        if at < len(text) and text[at] == "<":
            at = angle_end(text, at) + 1
        rest = text[at:].lstrip()
        if rest.startswith("where"):
            rest = rest[rest.find("{"):]
        shape = shapes_of(rest) if rest[:1] in "({;" else None
        module.structs.setdefault(m.group(1), []).append(shape)
    for m in re.finditer(r"\benum\s+(\w+)[^{;]*\{", text):
        body = text[m.end():matched(text, m.end() - 1)]
        variants = {}
        for part in split(bare(body), True) if "#[cfg" not in body and "$" not in body else []:
            v = re.match(r"(\w+)\s*(.*)", part, re.S)
            if v:
                variants[v.group(1)] = shapes_of(v.group(2))
        module.enums.setdefault(m.group(1), []).append(variants or None)


def every(module):
    yield module
    for child in module.children.values():
        yield from every(child)


FOUND = {}


def locate(module, name, kind, seen=frozenset()):
    """🎯️ The one module whose `kind` table declares what `name` means in `module`, as `(module, name)`."""
    if not hasattr(module, "inner"):
        return None
    if name in module.inner:
        return None
    key = (id(module), name, kind)
    if key in FOUND:
        return FOUND[key]
    if key in seen:
        return None
    seen = seen | {key}
    found = None
    if name in getattr(module, kind, {}):
        found = (module, name)
    elif name in module.items or name in module.children:
        found = None
    elif name in module.uses and name not in module.inner:
        found = locate_path(module, module.uses[name][0], kind, seen)
    else:
        hits = set()
        for path, _ in module.globs:
            target = glob_target(module, path)
            if not target or target is OPEN:
                hits.add(None)
            elif target[0] == "mod":
                if lookup(target[1], name, frozenset(), target[1].root is module.root) not in (None, OPEN):
                    hits.add(locate(target[1], name, kind, seen))
        found = next(iter(hits)) if len(hits) == 1 and not module.open else None
    if found or len(seen) == 1:
        FOUND[key] = found
    return found


def locate_path(module, path, kind, seen=frozenset()):
    if len(path) == 1:
        return None if path[0] == module.name else locate(module, path[0], kind, seen)
    target = resolve(module, path[:-1], frozenset())
    if not target or target is OPEN or target[0] != "mod":
        return None
    return locate(target[1], path[-1], kind, seen)


def only(values):
    distinct = []
    for v in values:
        if v not in distinct:
            distinct.append(v)
    return distinct[0] if len(distinct) == 1 else None


time_started = __import__("time").time()
roots = [crate(name, root) for name, package in sorted(PACKAGES.items()) if package["dir"].startswith(NORM) and package["lib"] for root in [None, *package["tests"]]]
for root in list(CRATES.values()):
    for module in every(root):
        if module.file.startswith(NORM):
            declare(module)
MEMBERS, METHODS = {}, {}
for root in list(CRATES.values()):
    for module in every(root):
        for name, shape in getattr(module, "traits", []):
            if shape[1]:
                METHODS.setdefault(name, set()).add(shape[0] - 1)
        for header, fns, consts in getattr(module, "impls", []):
            path = [s for s in header.split("::") if s]
            owner = locate_path(module, path, "structs") or locate_path(module, path, "enums")
            for name, shape in fns:
                if shape[1]:
                    METHODS.setdefault(name, set()).add(shape[0] - 1)
                if owner:
                    MEMBERS.setdefault((id(owner[0]), owner[1]), {}).setdefault(name, set()).add(shape[0])
            if owner:
                for name in consts:
                    MEMBERS.setdefault((id(owner[0]), owner[1]), {}).setdefault(name, set())

FOREIGN = set("new get get_mut insert remove push pop len map filter find position any all fold sum min max clamp abs sqrt iter next collect contains extend join split replace format write read parse from into with take set add sub mul div default clone eq cmp first last chain zip rev step_by chunks windows entry or_insert and_then unwrap_or unwrap_or_else ok_or ok_or_else is_some_and then then_some count flat_map filter_map find_map max_by min_by sort_by sort_by_key retain truncate split_once starts_with ends_with trim rsplit splitn total_cmp powi powf rem_euclid atan2 hypot mul_add to_string push_str strip_prefix strip_suffix copy_from_slice extend_from_slice dedup_by_key binary_search_by reduce scan inspect product partition unzip cycle".split())
for base in ("🧰️framework", "✏️s/🔨️modules"):
    for d, ds, fs in os.walk(os.path.join(ROOT, base)):
        ds[:] = [x for x in ds if x not in ("target", "node_modules", "🗑️generated")]
        for f in fs:
            if f.endswith(".rs"):
                FOREIGN.update(re.findall(r"\bfn\s+(\w+)", open(os.path.join(d, f), encoding="utf-8", errors="ignore").read()))

CALL = re.compile(r"(?<![\w$.'])((?:[A-Za-z_]\w*\s*::\s*)*)([A-Za-z_]\w*)\s*([\(\{])")
TYPED = re.compile(r"(?<!:):\s*(?:&\s*(?:'\w+\s+)?(?:mut\s+)?)?$")
METHOD = re.compile(r"(?<!\.)\.\s*([a-z_]\w*)\s*\(")
DECLARING = re.compile(r"(?:\b(?:fn|struct|enum|union|trait|impl|for|dyn|as|mod)|->|(?<!:):|\+|(?<!=)>)\s*(?:&\s*(?:'\w+\s+)?(?:mut\s+)?)?$")


def arguments(text, at):
    inner = text[at + 1:matched(text, at)]
    inner = re.sub(r"(?:(?<=[(,=&{])|(?<=\bmove)|(?<=&mut)|^)(\s*(?:move\s+)?)\|[^|]*\|", r"\1 ", inner)
    return split(inner)


def fields(text, at):
    """🧾️ `(names, rest)` of a braced literal or pattern, `None` when it is no such thing."""
    inner = text[at + 1:matched(text, at)]
    if ";" in re.sub(r"\[[^\]]*\]", "", inner):
        return None
    inner = re.sub(r"\|[^|{}]*\|", " ", inner)
    names, rest = [], False
    for part in split(inner):
        if part.startswith(".."):
            rest = True
            continue
        m = re.match(r"(?:ref\s+)?(?:mut\s+)?(?:r#)?([a-z_]\w*)\s*(?::(?!:)|@|$)", part)
        if not m:
            return None
        names.append(m.group(1))
    return names, rest


JUDGED = {"call": set(), "shape": set(), "method": set()}


def differs(shape, opener, text, at):
    """⚖️ Why the use at `at` does not fit `shape`, else `None`."""
    JUDGED["shape"].add((text, at))
    if shape[0] == "tuple" and opener == "(":
        given = arguments(text, at)
        if ".." not in given and len(given) != shape[1]:
            return f"takes {shape[1]} values, given {len(given)}"
    if shape[0] == "named" and opener == "{":
        found = fields(text, at)
        if found is None:
            return None
        names, rest = found
        unknown, missing = sorted(set(names) - shape[1]), sorted(shape[1] - set(names))
        if unknown:
            return "has no field " + ", ".join(unknown)
        if missing and not rest:
            return "misses " + ", ".join(missing)


def shape_judge(module, hits):
    text = without_turbofish(bare(module.body))
    text = re.sub(r"\b(matches!\s*\([^;{]*?),", r"\1,", text)
    bound = set(re.findall(r"\blet\s+(?:mut\s+)?(\w+)|\b(\w+)\s*:(?!:)|\|\s*(?:mut\s+)?(\w+)\s*[,|]|\bfor\s+(\w+)\s+in\b|\(\s*(\w+)\s*,|,\s*(\w+)\s*\)\s*=", text))
    bound = {n for group in bound for n in group if n}

    def report(at, why):
        hits.setdefault((module.file, text.count("\n", 0, at) + 1, why), set()).add(module.root.crate["name"])

    for m in CALL.finditer(text):
        path = [s.strip() for s in m.group(1).split("::") if s.strip()]
        name, opener, at = m.group(2), m.group(3), m.end() - 1
        before = text[max(0, m.start() - 40):m.start()]
        if DECLARING.search(before) and not (opener == "{" and TYPED.search(before)) or "Self" in path:
            continue
        written = "::".join(path + [name])
        if path:
            enum = locate_path(module, path, "enums")
            if enum:
                variants = only(enum[0].enums[enum[1]])
                if variants and name in variants:
                    why = variants[name] and differs(variants[name], opener, text, at)
                    if why:
                        report(m.start(), f"{written} {why}")
                    continue
        if name[0].islower() or name[0] == "_":
            if opener != "(" or not path and name in bound:
                continue
            owner = path and (locate_path(module, path, "structs") or locate_path(module, path, "enums"))
            if owner:
                counts = MEMBERS.get((id(owner[0]), owner[1]), {}).get(name)
            else:
                target = locate_path(module, path + [name], "fns")
                counts = target and {shape[0] for shape in target[0].fns[target[1]]}
            if counts and len(counts) == 1:
                JUDGED["call"].add((module.file, m.start()))
                given = len(arguments(text, at))
                if given != next(iter(counts)):
                    report(m.start(), f"{written} takes {next(iter(counts))} arguments, given {given}")
            continue
        target = locate_path(module, path + [name], "structs")
        shape = target and only(target[0].structs[target[1]])
        if shape:
            why = differs(shape, opener, text, at)
            if why:
                report(m.start(), f"{written} {why}")
    for m in re.finditer(r"(?<![\w$.'])((?:[A-Za-z_]\w*\s*::\s*)+)([A-Z]\w*[a-z]\w*)\b", text):
        path = [s.strip() for s in m.group(1).split("::") if s.strip()]
        enum = "Self" not in path and locate_path(module, path, "enums")
        if not enum:
            continue
        variants = only(enum[0].enums[enum[1]])
        if variants and m.group(2) not in variants and m.group(2) not in MEMBERS.get((id(enum[0]), enum[1]), {}):
            report(m.start(), f"{'::'.join(path + [m.group(2)])} is no variant of {enum[1]}")
    for m in METHOD.finditer(text):
        name = m.group(1)
        counts = METHODS.get(name)
        if counts and len(counts) == 1 and name not in FOREIGN:
            JUDGED["method"].add((module.file, m.start()))
            given = len(arguments(text, m.end() - 1))
            if given != next(iter(counts)):
                report(m.start(), f".{name} takes {next(iter(counts))} arguments, given {given}")


hits = {}
for root in roots:
    for module in every(root):
        if module.file.startswith(NORM) and (not args or any(w in module.file for w in args)):
            shape_judge(module, hits)
for (file, line, why), crates in sorted(hits.items()):
    print(f"{file[len(NORM) + 1:]}:{line} {why} [{', '.join(sorted(c.replace('semio-s-', '') for c in crates))}]")
print("judged " + ", ".join(f"{len(v)} {k}s" for k, v in JUDGED.items()))
print("hits", len(hits))
