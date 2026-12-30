"""🔑️ Keys and enum words that committed norm documents lack, misspell or invent, judged against the Rust snapshot types and the JSON schema; reading only.

`python3 -I rustB-documents.py [norm]...` from the repository root; `--calibrate` also judges damaged copies of each norm's first good document.
Text documents are read with the reader of iso16757-missing-keys.py, the Rust types with the module tree of rustB-names.py.
"""
import copy, glob, json, os, re, sys

HERE = os.path.dirname(os.path.abspath(__file__))
argv = sys.argv[1:]
CALIBRATE = "--calibrate" in argv
wanted = [a for a in argv if not a.startswith("--")]
sys.argv = ["x"]
__file__ = os.path.join(HERE, "rustB-shapes.py")
source = open(__file__, encoding="utf-8").read()
exec(source[: source.index("\nhits = {}\nfor root in roots:")])

reader = open(os.path.join(HERE, "iso16757-missing-keys.py"), encoding="utf-8").read()
ISO = {"__name__": "iso"}
for a, b in (
    ("names, out = {kebab(k): k for k in properties}, {}", "names, out = {properties[k].get('x-key', kebab(k)): k for k in properties}, {}"),
    ("names, out = {kebab(k): k for k in properties}, []", "names, out = {properties[k].get('x-key', kebab(k)): k for k in properties}, []"),
    ('if "enum" in node:', 'if "x-words" in node:\n            return node["x-words"].get(text, "!" + text)\n        if "enum" in node:'),
    ('text = self.take()\n        if node.get("type") == "array":', 'if token == "child_id=":\n            while self.peek() in ("child_id=", "target=", "artifact-id=", "artifact-kind=", "standard=", "subset="):\n                if self.take() != "target=":\n                    self.take()\n            return None\n        if not set(node) & {"type", "enum", "const", "$defs"} and token in ("{", "[", "child_id="):\n            depth = 0\n            while True:\n                word = self.take()\n                depth += (word in "{[") - (word in "}]")\n                if not depth:\n                    return None\n        text = self.take()\n        if node.get("type") == "array":'),
    ('return float(text) if "." in text else int(text)', 'number = re.match(r"-?\\d+(\\.\\d+)?([eE][-+]?\\d+)?", text).group(0)\n            return float(number) if set(number) & set(".eE") else int(number)'),
):
    assert a in reader, a
    reader = reader.replace(a, b)
exec(reader[: reader.index("\nSCHEMAS = {}")] + "\nSCHEMAS = {}\n" + reader[reader.index("\nBASE = ") :].replace("SNAPSHOT = SCHEMAS[BASE + \"snapshot.json\"]", "SNAPSHOT = {}").replace("\ncollect(SNAPSHOT)\n", "\n").replace("\nfor path in glob.glob(glob.escape(A) + \"/🧬️schema/📸️snapshot/**/🦀️.rs\"", "\nfor path in []:#").replace("\nmain()\n", "\n"), ISO)
judge, kebab = ISO["judge"], ISO["kebab"]


def scalar_word(name):
    """🔤️ The DSL word the derive gives a variant without `dsl(key)`."""
    return re.sub(r"(?<=[a-z0-9])(?=[A-Z])|(?<=[A-Z])(?=[A-Z][a-z])", "-", name.replace("_", "-")).lower()


def renamed(name, rule):
    words = re.findall(r"[A-Z]+(?=[A-Z][a-z]|\d|$)|[A-Z]?[a-z]+|[A-Z]+|\d+", name) if name[:1].isupper() else name.split("_")
    low = [w.lower() for w in words]
    if rule == "camelCase":
        return (name[0].lower() + name[1:]) if name[:1].isupper() else low[0] + "".join(w.capitalize() for w in words[1:])
    if rule == "kebab-case":
        return "-".join(low)
    if rule == "snake_case":
        return "_".join(low)
    if rule == "lowercase":
        return name.lower()
    if rule == "SCREAMING_SNAKE_CASE":
        return "_".join(low).upper()
    return name


def attributes(text, strings):
    """🏷️ The `value`, `dsl` attributes of a member or item with their string values restored."""
    found = {"value": "", "dsl": ""}
    for m in re.finditer(r"#\[\s*(value|dsl)\(((?:[^\[\]]|\[[^\]]*\])*)\)\]", text):
        found[m.group(1)] += re.sub(r'"(\d+)"', lambda s: '"' + strings[int(s.group(1))] + '"', m.group(2)) + ","
    return found


def option(found, key):
    m = re.search(r'\b%s\s*=\s*"([^"]*)"' % key, found)
    return m and m.group(1)


WORDS, DEFS, UNKNOWN = {}, {}, set()


def anywhere(near, name):
    """🔭️ The module that declares `name`, the file or norm of `near` first."""
    declares = re.compile(r"\b(struct|enum)\s+%s\b" % name)
    homes = [m for root in [near, *CRATES.values()] for m in every(root) if declares.search(getattr(m, "source", ""))]
    norm = str(near.file).split("🏅️standards")[0]
    homes.sort(key=lambda m: (m.file != near.file, not str(m.file).startswith(norm)))
    return (homes[0], name) if homes else None


def definition(module, name):
    """📐️ The document shape of the Rust type `name` as a schema node, `{}` when it is not derived from its declaration."""
    if re.search(r"\b(struct|enum)\s+%s\b" % name, getattr(module, "source", "")):
        target = (module, name)
    else:
        target = locate_path(module, [name], "structs") or locate_path(module, [name], "enums") or anywhere(module, name)
    if not target:
        UNKNOWN.add(name)
        return {}
    home, name = target
    key = f"{name}@{id(home)}"
    if key in DEFS:
        return {"$ref": "#/$defs/" + key}
    DEFS[key] = {}
    text, strings = home.source, clean(home.file)[1]
    m = re.search(r"((?:#\[(?:[^\[\]]|\[[^\]]*\])*\]\s*)*)(?:pub(?:\([^)]*\))?\s+)?\b(struct|enum)\s+%s\b\s*(?:<[^{(;]*>)?\s*([{(;])" % name, text)
    if not m or "FromValue" not in m.group(1):
        UNKNOWN.add(name)
        return {"$ref": "#/$defs/" + key}
    head = attributes(m.group(1), strings)["value"]
    rule = option(head, "rename_all")
    start = m.end() - 1
    body = text[start + 1 : matched(text, start)] if m.group(3) != ";" else ""
    if m.group(3) == "(":
        if "transparent" in head:
            DEFS[key].update(shape(home, split(bare(body), True)[0].removeprefix("pub ")))
    elif m.group(2) == "struct":
        DEFS[key].update(record(home, body, strings, rule, re.search(r"(?<![\w=])default\b(?!\s*=)", head)))
    else:
        tag, variants, every, words = option(head, "tag"), [], [], {}
        for part in split(body, True):
            found = attributes(part, strings)
            v = re.match(r"(\w+)\s*(.*)", bare(part).strip(), re.S)
            if not v:
                continue
            word = option(found["value"], "rename") or renamed(v.group(1), rule)
            WORDS[word] = option(found["dsl"], "key") or scalar_word(v.group(1))
            words[WORDS[word]] = word
            every.append(word)
            if tag:
                inner = v.group(2).strip()
                if inner.startswith("{"):
                    node = record(home, part[part.index("{") + 1 : part.rindex("}")], strings, option(head, "rename_all_fields") or option(found["value"], "rename_all"), None)
                elif inner.startswith("("):
                    node = dict(resolved(shape(home, split(inner[1:-1], True)[0])))
                    node = dict(node) if "properties" in node else {"type": "object", "properties": {}, "required": []}
                else:
                    node = {"type": "object", "properties": {}, "required": [], "additionalProperties": False}
                node["properties"] = {tag: {"const": word}, **node.get("properties", {})}
                node["required"] = [tag, *node.get("required", [])]
                variants.append(node)
            elif v.group(2).strip().startswith(("(", "{")):
                UNKNOWN.add(name)
                return {"$ref": "#/$defs/" + key}
        DEFS[key].update({"oneOf": variants} if tag else {"enum": every, "type": "string", **({"x-words": words} if "DslScalar" in m.group(1) else {})})
    return {"$ref": "#/$defs/" + key}


def resolved(node):
    return DEFS[node["$ref"].split("/")[-1]] if "$ref" in node else node


def record(home, body, strings, rule, every_default):
    properties, required = {}, []
    for part in split(body, True):
        found = attributes(part, strings)
        m = re.match(r"(?:pub(?:\s*\([^)]*\))?\s*)?(?:r#)?(\w+)\s*:\s*(.+)", bare(part).strip(), re.S)
        if not m or re.search(r"\bskip\b", found["value"]):
            continue
        key = option(found["value"], "rename") or renamed(m.group(1), rule)
        kind = m.group(2).strip()
        properties[key] = {**shape(home, kind), "x-key": option(found["dsl"], "key") or m.group(1).replace("_", "-")}
        if not every_default and "required" in found["value"] or not (every_default or re.search(r"\bdefault\b", found["value"]) or re.match(r"(?:\w+::)*Option\s*<", kind)):
            required.append(key)
    return {"type": "object", "properties": properties, "required": required, "additionalProperties": False}


def shape(home, kind):
    kind = kind.strip()
    m = re.match(r"(?:\w+::)*(\w+)\s*(?:<(.*)>)?$", kind, re.S)
    if not m:
        return {}
    name, inner = m.group(1), split(m.group(2) or "", True)
    if name == "Option":
        return {"anyOf": [shape(home, inner[0]), {"type": "null"}]}
    if name in ("Vec", "VecDeque", "BTreeSet", "RetainedOrderedSet"):
        return {"type": "array", "items": shape(home, inner[0])}
    if name in ("BTreeMap", "HashMap", "RetainedOrderedMap", "IdMap"):
        return {"type": "object", "additionalProperties": shape(home, inner[-1])}
    if name == "Box":
        return shape(home, inner[0])
    if name == "String":
        return {"type": "string"}
    if name == "bool":
        return {"type": "boolean"}
    if name in ("f32", "f64"):
        return {"type": "number"}
    if re.fullmatch(r"[ui](8|16|32|64|size)", name):
        return {"type": "integer"}
    return definition(home, name)


def rust_snapshots():
    found = {}
    for root in list(CRATES.values()):
        for module in every(root):
            text = getattr(module, "source", "")
            for m in re.finditer(r'#\[dsl\((?:id|extension)\s*=\s*"(\d+)"', text):
                word = clean(module.file)[1][int(m.group(1))]
                s = re.compile(r"\bstruct\s+(\w+Snapshot)\b").search(text, m.end())
                if s:
                    found.setdefault(word.removeprefix("norm."), (module, s.group(1)))
    return found


SKIP = ("/node_modules/", "/target/", "/🗑️generated/")
HUB = os.path.join(ROOT, "🌎️hub/🧩️compositions/📕️norm/🧩️component/🔣️.json")


def objects(value, at="$"):
    yield at, value
    for key, entry in value.items() if isinstance(value, dict) else enumerate(value) if isinstance(value, list) else []:
        yield from objects(entry, f"{at}.{key}")


def main():
    snapshots = rust_snapshots()
    hub = json.load(open(HUB, encoding="utf-8"))
    embedded = [(at, v) for at, v in objects(hub) if isinstance(v, str) and v.startswith("semio norm.")]
    for folder in sorted(glob.glob(glob.escape(NORM) + "/🗿️artifacts/*")):
        norm = re.sub(r"^\W+", "", os.path.basename(folder))
        if wanted and norm not in wanted:
            continue
        if norm not in snapshots:
            print(f"{norm}: no Rust snapshot found")
            continue
        DEFS.clear(), WORDS.clear(), UNKNOWN.clear()
        module, name = snapshots[norm]
        rust = dict(resolved(definition(module, name)))
        rust["$defs"] = DEFS
        schemas = {}
        for path in glob.glob(glob.escape(folder) + "/**/🧬️schema/**/🔣️.json", recursive=True):
            value = json.load(open(path, encoding="utf-8"))
            if isinstance(value, dict) and value.get("$id"):
                schemas[value["$id"]] = value
        ISO["SCHEMAS"].clear(), ISO["SCHEMAS"].update(schemas)
        ids = {i.rsplit("/", 1)[-1]: s for i, s in schemas.items() if f"/{norm}/" in i}
        for table in ("NAMES", "MAPS"):
            ISO[table].clear()
        ISO["TAGGED"].clear()
        ISO["collect"](rust)
        ISO["SNAPSHOT"] = rust
        ISO["WORDS"].clear(), ISO["WORDS"].update(WORDS)
        schema = ids.get("snapshot.json")
        if schema:
            ISO["collect"](schema)
        required = set(rust["required"]) | set(rust["properties"])
        found, seen = [], {"text": 0, "json": 0}

        def snapshot(label, value, against_schema=True):
            seen["json"] += 1
            found.extend((label, "rust", f) for f in judge(value, rust, rust))
            if schema and against_schema:
                found.extend((label, "schema", f) for f in judge(value, schema, schema))

        def text(label, raw):
            seen["text"] += 1
            try:
                value = ISO["Reader"](raw).document()
            except (AssertionError, StopIteration, KeyError, ValueError, IndexError) as error:
                found.append((label, "text", f"does not read: {str(error)[:300]}"))
                return
            found.extend((label, "rust", f) for f in judge(value, rust, rust))

        def document(label, value):
            for at, entry in objects(value):
                if isinstance(entry, str) and entry.startswith(f"semio norm.{norm}.dsl "):
                    text(f"{label} {at}", entry)
                elif isinstance(entry, dict) and not (at == "$" and label.endswith(".diff.json")) and len(set(entry) & required) >= max(3, len(required) * 0.6):
                    snapshot(f"{label} {at}", entry)

        for path in sorted(glob.glob(glob.escape(folder) + "/**/*", recursive=True)):
            if not os.path.isfile(path) or any(s in path for s in SKIP) or path.endswith((".rs", ".py", ".toml", ".ts", ".feature", ".md", ".pack.semio")):
                continue
            label = path[len(folder) + 1 :].split("✳️any/")[-1]
            try:
                raw = open(path, encoding="utf-8").read()
            except UnicodeDecodeError:
                continue
            if raw.startswith(f"semio norm.{norm}.dsl "):
                text(label, raw)
            elif path.endswith(".json") and "/🧬️schema/" not in path or path.endswith(".json") and "🧫️fixtures" in path:
                try:
                    value = json.loads(raw)
                except ValueError:
                    continue
                if isinstance(value, dict) and "$schema" in value:
                    continue
                for suffix, kind in ((".mutation.json", "mutations.json"), (".diff.json", "diff.json")):
                    if path.endswith(suffix) and kind in ids:
                        seen["json"] += 1
                        found.extend((label, "schema", f) for f in judge(value, ids[kind], ids[kind]))
                document(label, value)
        for at, raw in embedded:
            if raw.startswith(f"semio norm.{norm}.dsl "):
                text("hub " + at, raw)
        print(f"== {norm}: {seen['text']} texts, {seen['json']} JSON documents, {len(found)} findings; unknown types: {sorted(UNKNOWN)}")
        groups = {}
        for label, source_name, what in found:
            groups.setdefault((source_name, re.sub(r"\[\d+\]|^\$\.\d+", "[]", what)), []).append(label)
        for (source_name, what), labels in sorted(groups.items()):
            print(f"  {source_name}: {what}  ({len(labels)}: {'; '.join(sorted(set(labels))[:3])})")
        if CALIBRATE:
            good = next((json.load(open(p, encoding="utf-8")) for p in sorted(glob.glob(glob.escape(folder) + "/**/*.before.json", recursive=True)) if set(rust["required"]) <= set(json.load(open(p, encoding="utf-8")))), None)
            if not good or judge(good, rust, rust):
                print("  calibration: no clean document to damage")
                continue
            damaged, silent = 0, []
            for key in rust["required"]:
                twin = copy.deepcopy(good)
                twin[key + "_x"] = twin.pop(key)
                damaged += 1
                if len(judge(twin, rust, rust)) < 2:
                    silent.append(key)
            print(f"  calibration: {damaged} renamed required keys, silent: {silent}")


main()
