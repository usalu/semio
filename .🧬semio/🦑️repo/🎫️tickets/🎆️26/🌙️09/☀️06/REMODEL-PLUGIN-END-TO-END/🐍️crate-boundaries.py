"""📏️ Compares the source closure of every remodel crate with the repository source boundary before a component build does. Counts modules reached without cfg(test); embedded data is not counted. Exits 1 on a file or byte excess; lines include comments and blanks and are only reported. Usage: crate-boundaries.py <tree> [--overlay <folder of staged files>]... [--touching <file listing repo paths>] [folder...]
Without folders the remodel crates are checked. An overlay file stands in for the tree's file of the same repo path, so a staged set is measured before it is applied; --touching keeps only crates whose closure holds a listed file."""
import json, os, re, sys

arguments = sys.argv[1:]
root = arguments.pop(0)
overlays, touched, folders = [], None, []
while arguments:
    argument = arguments.pop(0)
    if argument == "--overlay":
        overlays.append(arguments.pop(0))
    elif argument == "--touching":
        touched = {os.path.normpath(os.path.join(root, line)) for line in open(arguments.pop(0), encoding="utf8").read().splitlines() if line}
    else:
        folders.append(os.path.join(root, argument))

def actual(path):
    relative = os.path.relpath(path, root)
    for overlay in overlays:
        staged = os.path.join(overlay, relative)
        if os.path.isfile(staged):
            return staged
    return path
top = os.path.join(root, "✏️s/🔌️plugins/📸️remodel")
hub = os.path.join(root, "🌎️hub/🧩️compositions/📸️remodel")
MODULE = re.compile(r'((?:#\[[^\]]*\]\s*)*)(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;')
INCLUDE = re.compile(r'include!\(\s*"([^"]+)"\s*\)')

def holds(predicate, features):
    """Whether a cfg predicate can hold in a build of the default features without tests; a predicate about the target may."""
    predicate = predicate.strip()
    head = re.match(r'(any|all|not)\s*\((.*)\)$', predicate, re.S)
    if head:
        parts, depth, start = [], 0, 0
        for index, character in enumerate(head[2] + ","):
            depth += character == "("
            depth -= character == ")"
            if character == "," and depth == 0:
                parts.append(head[2][start:index])
                start = index + 1
        parts = [part for part in parts if part.strip()]
        if head[1] == "not":
            inner = parts[0].strip()
            return inner == "test" or (inner.startswith("feature") and not holds(inner, features)) or not (inner.startswith("feature") or inner == "test")
        return (any if head[1] == "any" else all)(holds(part, features) for part in parts)
    if predicate == "test":
        return False
    feature = re.match(r'feature\s*=\s*"([^"]+)"', predicate)
    return feature[1] in features if feature else True

def built(text, features):
    """The text without the items such a build leaves out: what they declare or include is not part of it."""
    pieces, at = [], 0
    for found in re.finditer(r'#\[cfg\(((?:[^()\]]|\((?:[^()]|\((?:[^()]|\([^()]*\))*\))*\))*)\)\]', text):
        if found.start() < at or holds(found[1], features):
            continue
        depth, end = 0, found.end()
        while end < len(text):
            character = text[end]
            end += 1
            if character in "{([":
                depth += 1
            elif character in "})]":
                depth -= 1
                if depth == 0 and character == "}":
                    break
            elif character == ";" and depth == 0:
                break
        pieces.append(text[at:found.start()])
        at = end
    return "".join(pieces) + text[at:]

def defaults(manifest):
    """The features a crate's own default set turns on."""
    table = re.search(r'^\[features\]([^\[]*(?:\[[^\]]*\][^\[]*)*?)(?=^\[|\Z)', manifest, re.M)
    sets = {name: re.findall(r'"([^"]+)"', words) for name, words in re.findall(r'^([\w-]+)\s*=\s*\[([^\]]*)\]', table[1] if table else "", re.M)}
    active, pending = set(), list(sets.get("default", []))
    while pending:
        name = pending.pop()
        if name in sets and name not in active:
            active.add(name)
            pending += sets[name]
    return active

def closure(entry, features=frozenset()):
    seen, queue, missing = {}, [entry], []
    while queue:
        path = os.path.normpath(queue.pop())
        if path in seen:
            continue
        if not os.path.isfile(actual(path)):
            missing.append(path)
            continue
        text = open(actual(path), encoding="utf8").read()
        seen[path] = (len(text.encode()), text.count("\n") + 1)
        folder = os.path.dirname(path)
        text = built(text, features)
        for attributes, name in MODULE.findall(text):
            if re.search(r"cfg\((?:all\()?test", attributes):
                continue
            explicit = re.search(r'path\s*=\s*"([^"]+)"', attributes)
            if explicit:
                queue.append(os.path.join(folder, explicit[1]))
            else:
                queue += [p for p in (os.path.join(folder, name + ".rs"), os.path.join(folder, name, "mod.rs")) if os.path.isfile(actual(p))][:1]
        queue += [os.path.join(folder, target) for target in INCLUDE.findall(text)]
    return seen, missing

POLICY = json.load(open(os.path.join(os.path.abspath(__file__).split("/.🧬semio/")[0], "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json"), encoding="utf8"))

def boundary(value):
    if isinstance(value, dict):
        if "unitLimits" in value:
            return value
        value = list(value.values())
    if isinstance(value, list):
        for item in value:
            found = boundary(item)
            if found:
                return found
    return None

LIMIT = boundary(POLICY)
UNITS = {row["packageName"]: row for row in LIMIT["unitLimits"]}

over = total = 0
for base in folders or (top, hub):
    for folder, names, files in os.walk(base):
        names[:] = [name for name in names if name not in ("node_modules", "target", "🗑️generated")]
        if "Cargo.toml" not in files:
            continue
        manifest = open(actual(os.path.join(folder, "Cargo.toml")), encoding="utf8").read()
        name = re.search(r'\[package\][^\[]*?^name\s*=\s*"([^"]+)"', manifest, re.S | re.M)
        library = re.search(r'\[lib\][^\[]*?^path\s*=\s*"([^"]+)"', manifest, re.S | re.M)
        if not name or not library:
            continue
        name, limit = name[1], dict(UNITS.get(name[1], LIMIT))
        own = re.search(r'\[package\.metadata\.semio\.rust-source-boundary\]([^\[]*)', manifest)
        for key, value in re.findall(r'(max\w+)\s*=\s*(\d+)', own[1] if own else ""):
            limit[key] = min(limit.get(key, int(value)), int(value))
        entry = os.path.join(folder, library[1])
        seen, missing = closure(entry, defaults(manifest))
        if touched is not None and not touched & set(seen):
            continue
        total += 1
        size, lines = sum(b for b, _ in seen.values()), sum(n for _, n in seen.values())
        rows = [("files", len(seen), limit.get("maxSourceFiles")), ("bytes", size, limit.get("maxSourceBytes")), ("lines", lines, limit.get("maxActiveLines"))]
        for label, value, maximum in rows:
            if maximum and value > maximum * 0.9:
                state = "OVER" if value > maximum else "near"
                over += state == "OVER" and label != "lines"
                print(state, name, label, value, "of", maximum)
        if missing:
            print("missing", name, missing[:2])
print(f"{total} crates checked, {over} file or byte limits exceeded")
sys.exit(over > 0)
