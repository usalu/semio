"""🔎️ Walks every committed EN 1993 mutation fixture against the Rust structs and enums (names, order, nullability, scalar kinds, variants) without a compiler."""
import collections, glob, json, os, re, sys

NORM = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/"
SUB = NORM + "🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/"
FIX = SUB + "🧪️tests/🧫️fixtures/🧬️mutations"
structs, enums, clashes = {}, {}, collections.Counter()


def camel(name, rule):
    if rule != "camelCase": return name
    if "_" in name or name[:1].islower():
        head, *tail = name.split("_")
        return head + "".join(part[:1].upper() + part[1:] for part in tail)
    return name[:1].lower() + name[1:]


def balanced(text, start, opening="{", closing="}"):
    depth = 0
    for at in range(start, len(text)):
        depth += (text[at] == opening) - (text[at] == closing)
        if depth == 0: return text[start + 1:at]


def pieces(body):
    out, depth, last = [], 0, 0
    for at, char in enumerate(body):
        depth += (char in "<([{") - (char in ">)]}" and body[at - 1:at + 1] != "->")
        if char == "," and depth == 0: out.append(body[last:at]); last = at + 1
    return [piece.strip() for piece in out + [body[last:]] if piece.strip()]


def strip(text):
    return re.sub(r"^\s*//.*$", "", text, flags=re.M)


def attributes(text):
    out = []
    while text.lstrip().startswith("#["):
        text = text.lstrip(); inner = balanced(text, 1, "[", "]"); out.append(inner); text = text[len(inner) + 3:]
    return " ".join(out), text.strip()


def scan(path, prefer):
    text = strip(open(path, encoding="utf-8").read())
    for found in re.finditer(r"((?:#\[(?:[^\[\]]|\[[^\]]*\])*\]\s*)*)pub (struct|enum) (\w+)\s*\{", text):
        attrs, kind, name = found.groups(); body = balanced(text, found.end() - 1)
        rule = re.search(r'rename_all\s*=\s*"(\w+)"', attrs); rule = rule and rule[1]
        store = structs if kind == "struct" else enums; entries = []
        for piece in pieces(body):
            own, rest = attributes(piece); rename = re.search(r'rename\s*=\s*"([^"]+)"', own)
            if kind == "struct":
                field = re.match(r"(?:pub(?:\([^)]*\))? )?(?:r#)?(\w+)\s*:\s*(.+)$", rest, re.S)
                entries.append((rename[1] if rename else camel(field[1], rule), re.sub(r"\s+", " ", field[2])))
            else:
                variant = re.match(r"(\w+)\s*(?:\((.*)\))?", rest, re.S)
                entries.append((rename[1] if rename else camel(variant[1], rule), variant[2]))
        if name in store and store[name] != entries:
            clashes[name] += 1
            if not prefer: continue
        store[name] = entries


for path in glob.glob(NORM + "⚖️compliance/**/design-case*/**/*.rs", recursive=True) + glob.glob(NORM + "⚖️compliance/**/*design_case*", recursive=True) + glob.glob(NORM + "⚖️compliance/**/*design-case*/*.rs", recursive=True):
    if "🧪️tests" not in path: scan(path, False)
for path in glob.glob(SUB + "🧬️schema/**/*.rs", recursive=True):
    if "🧪️tests" not in path and "💡️inferences" not in path: scan(path, "📸️snapshot" in path)

def deltas(path):
    text = strip(open(path, encoding="utf-8").read())
    for found in re.finditer(r"row_patch!\s*\{", text):
        body = balanced(text, found.end() - 1); head = re.search(r"pub (\w+) of [\w:]+\s*\{", body)
        if not head: continue
        fields = []
        for group in re.finditer(r"\b(set|nest)\s*\{", balanced(body, head.end() - 1)):
            inner = balanced(balanced(body, head.end() - 1), group.end() - 1)
            for piece in pieces(inner):
                name, kind = piece.split(":", 1)
                fields.append((camel(name.strip().removeprefix("r#"), "camelCase"), kind.strip() if group[1] == "nest" else f"Option<{kind.strip()}>"))
        structs[head[1]] = fields
    for found in re.finditer(r"list_delta!\s*\{", text):
        body = balanced(text, found.end() - 1); head = re.search(r"pub (\w+)\s*\{", body)
        if not head: continue
        part = dict(re.findall(r"(removal|insertion|relocation|modification|row|patch|key):\s*([\w:]+)", balanced(body, head.end() - 1)))
        key = "String"
        structs[part["removal"]] = [("id", key), ("index", "usize")]
        structs[part["insertion"]] = [("index", "usize"), ("row", part["row"])]
        structs[part["relocation"]] = [("id", key), ("from", "usize"), ("to", "usize")]
        structs[part["modification"]] = [("id", key), ("patch", part["patch"])]
        structs[head[1]] = [("removed", f"Vec<{part['removal']}>"), ("inserted", f"Vec<{part['insertion']}>"), ("moved", f"Vec<{part['relocation']}>"), ("modified", f"Vec<{part['modification']}>")]


for path in glob.glob(NORM + "⚖️compliance/📜️annex-and-tables/**/*.rs", recursive=True):
    if "🧪️tests" not in path: scan(path, False)
for path in glob.glob(SUB + "🧬️schema/🔺️diff/**/*.rs", recursive=True) + glob.glob(NORM + "⚖️compliance/🧰️design-case/**/*.rs", recursive=True):
    if "🧪️tests" not in path: scan(path, False); deltas(path)

faults, unknown, seen = collections.Counter(), collections.Counter(), collections.Counter()
sample = {}


def fault(where, what):
    key = re.sub(r"\d+", "#", what)
    faults[key] += 1; sample.setdefault(key, where)


def walk(value, kind, where):
    kind = kind.strip().rsplit("::", 1)[-1] if "<" not in kind else kind.strip()
    outer = re.match(r"(?:\w+::)*(\w+)<(.+)>$", kind)
    if outer:
        name, inner = outer.groups()
        if name == "Option": return None if value is None else walk(value, inner, where)
        if name in ("Box", "Arc"): return walk(value, inner, where)
        if name == "Vec":
            if not isinstance(value, list): return fault(where, f"{kind}: not a list")
            for item in value: walk(item, inner, where)
            return
        unknown[kind] += 1; return
    seen[kind] += 1
    if kind in ("f64", "f32"):
        if not isinstance(value, float): fault(where, f"{kind}: {type(value).__name__} literal in the fixture")
    elif re.match(r"[ui](8|16|32|64|size)$", kind):
        if type(value) is not int: fault(where, f"{kind}: {type(value).__name__}")
    elif kind == "String":
        if not isinstance(value, str): fault(where, f"String: {type(value).__name__}")
    elif kind == "bool":
        if not isinstance(value, bool): fault(where, f"bool: {type(value).__name__}")
    elif kind in structs:
        if not isinstance(value, dict): return fault(where, f"{kind}: not an object")
        fields = structs[kind]; want, have = [name for name, _ in fields], list(value)
        if have != want:
            fault(where, f"{kind}: missing {[n for n in want if n not in have]} extra {[n for n in have if n not in want]}" if set(have) != set(want) else f"{kind}: order")
        for name, inner in fields:
            if name in value: walk(value[name], inner, where)
    elif kind in enums:
        variants = dict(enums[kind])
        if isinstance(value, str):
            if value not in variants: fault(where, f"{kind}: unknown variant {value}")
        elif isinstance(value, dict) and len(value) == 1:
            (name, inner), = value.items()
            if name not in variants: fault(where, f"{kind}: unknown variant {name}")
            elif variants[name]: walk(inner, variants[name], where)
        else: fault(where, f"{kind}: shape")
    else: unknown[kind] += 1


def commit(rows, delta):
    rows = [dict(row) for row in rows]
    for entry in delta["removed"]:
        if rows[entry["index"]]["id"] != entry["id"]: raise ValueError(f"removal of {entry['id']} at another index")
    gone = {entry["index"] for entry in delta["removed"]}
    rows = [row for at, row in enumerate(rows) if at not in gone]
    if delta["moved"]: raise NotImplementedError
    for entry in delta["inserted"]: rows.insert(entry["index"], entry["row"])
    for entry in delta["modified"]:
        row = next(row for row in rows if row["id"] == entry["id"])
        for name, value in entry["patch"].items():
            if value is not None: row[name] = commit(row[name], value) if isinstance(value, dict) and set(value) == {"removed", "inserted", "moved", "modified"} else value
    return rows


def replay(folder, where):
    read = lambda role: json.load(open(f"{folder}/🔣️.{role}.json", encoding="utf-8"))
    before, after = read("before"), read("after")
    for name, value in read("diff").items():
        if isinstance(value, dict): before[name] = commit(before[name], value)
        elif value is not None: before[name] = value
    if before != after: fault(where, f"diff does not turn before into after: {[name for name in after if before.get(name) != after[name]]}")


counts, tags, moved = collections.Counter(), set(), 0
for path in sorted(glob.glob(FIX + "/**/🔣️.*.json", recursive=True)):
    role = os.path.basename(path).split(".")[1]
    if role not in ("mutation", "before", "after", "diff"): continue
    value = json.load(open(path, encoding="utf-8")); where = path[len(FIX) + 1:]; counts[role] += 1
    if role == "mutation":
        (tag, inner), = value.items() if len(value) == 1 else [("?", value)]
        tags.add(tag)
        walk(inner, tag, where) if tag in structs else unknown.update([f"mutation {tag}"])
    else: walk(value, "En1993Snapshot" if role in ("before", "after") else "En1993Diff", where)
    if role == "diff":
        try: replay(os.path.dirname(path), where); counts["replayed"] += 1
        except NotImplementedError: moved += 1
        except (KeyError, IndexError, StopIteration, ValueError) as error: fault(where, f"replay: {error!r}")
print("structs", len(structs), "enums", len(enums), "same-name definitions that differ", dict(clashes.most_common(6)))
print("walked", dict(counts), "mutation tags", len(tags), "types reached", len(seen))
print("not modelled", dict(unknown.most_common(15)))
print("diffs with moves, not replayed", moved)
print("faults", sum(faults.values()))
for what, count in faults.most_common(25): print(f"{count:6} {what[:260]}  e.g. {sample[what]}")
