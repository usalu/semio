"""🏷️ Shared reader of the field-meta choice tables and the schema enums they edit (language-agnostic, standard library only)."""
import json, os, re

HERE = os.path.dirname(os.path.abspath(__file__))
NORM = os.path.normpath(os.path.join(HERE, "..", ".."))
ARTIFACTS_ROOT = os.path.join(NORM, "🗿️artifacts")
EDIT_RULES = os.path.join(NORM, "📇️registry", "🧬️contract", "🖥️app-surface", "✏️edit-rules", "🦀️.rs")
SKIP_PARTS = {"node_modules", "🧫️fixtures", "🧪️tests", "target", "🗑️generated"}
CONST = re.compile(r"\b(?:const|static)\s+([A-Z][A-Z0-9_]*)\s*:\s*&(?:'static\s+)?\[\s*NormFieldChoice\s*\]\s*=\s*&\[")
INLINE = re.compile(r'&\[(?=\s*(?:NormFieldChoice\s*\{|choice\(\s*"))')
ROW = re.compile(r'(?:choice\(|value:)\s*"((?:[^"\\]|\\.)*)"\s*,?\s*(?:label_en:\s*)?"((?:[^"\\]|\\.)*)"\s*,\s*(?:label_de:\s*)?"((?:[^"\\]|\\.)*)"')
OWNER = re.compile(r'^[ \t]*(?:((?:"[^"\n]+"\s*\|\s*)*"[^"\n]+")\s*(?:if\b[^\n]*?)?=>|\(\s*"([^"\n]+)"\s*,)', re.M)
CLOSE = re.compile(r"^(?:[ \t]*\];|\})", re.M)
LEAF = re.compile(r"\.rsplit\(\s*(?:'\.'|\[\s*'\.')")
STRING = re.compile(r'"(?:[^"\\]|\\.)*"')
NAME = re.compile(r"\b([A-Z][A-Z0-9_]*)\b")
SENTINEL = re.compile(r'value == "([^"]+)"[^\n]*?field == "([^"]+)"')
NOT_GIVEN = re.compile(r'^const NOT_GIVEN: &str = "([^"]+)";', re.M)
OPTIONAL = re.compile(r'^[ \t]*"(\w+)" => [^\n]*\boptional_choice\(', re.M)



def walk(root):
    for base, dirs, files in os.walk(root):
        dirs[:] = [d for d in dirs if d not in SKIP_PARTS]
        yield base, files


def artifact_dirs(only):
    for name in sorted(os.listdir(ARTIFACTS_ROOT)):
        key = re.sub(r"^[^a-z]+", "", name)
        if not only or key in only:
            yield key, os.path.join(ARTIFACTS_ROOT, name)


def meta_files(root):
    """🗂️ Every Rust file that holds a choice table, wherever a norm keeps it."""
    found = []
    for base, files in walk(root):
        for name in sorted(files):
            if name.endswith(".rs"):
                path = os.path.join(base, name)
                text = open(path, encoding="utf-8").read()
                if CONST.search(text) or INLINE.search(text):
                    found.append(path)
    return sorted(found)


def clearing_of(text):
    """🧽 Clearing choice per field of one edit-rule file: a rule that names token and field, or every field read by `optional_choice`, which maps `NOT_GIVEN` to `null`."""
    found = {field: token for token, field in SENTINEL.findall(text)}
    token = NOT_GIVEN.search(text)
    return {**found, **{field: token.group(1) for field in OPTIONAL.findall(text)}} if token else found


def sentinels(root):
    """🧹 Clearing choice per field: an edit rule that maps the string token to `null` makes it the offered stand-in of the nullable enum member."""
    found = {}
    for base, files in walk(root):
        if os.path.basename(base) == "🧭️edit-rules" and "🦀️.rs" in files:
            found.update(clearing_of(open(os.path.join(base, "🦀️.rs"), encoding="utf-8").read()))
    return found


def conversions_of(text):
    """🔁️ What the shared `setField` resolver turns from the text of a picker into the declared kind: numbers and yes/no values, or nothing where it hands the text on."""
    return {"number", "boolean"} if re.search(r"self\.picked_value::<", text) else set()


def conversions():
    """🔁️ [`conversions_of`] over the one resolver every norm sets its fields through; a norm needs no conversion of its own."""
    return conversions_of(open(EDIT_RULES, encoding="utf-8").read())


def field_of(path):
    return re.sub(r"\[[^\]]*\]", "", path.split(".")[-1])


def load_schemas(root):
    out = []
    for base, files in walk(root):
        if os.path.basename(base) in ("🧬️schema", "📸️snapshot") and "🔣️.json" in files:
            doc = json.load(open(os.path.join(base, "🔣️.json"), encoding="utf-8"))
            if "properties" in doc:
                out.append(doc)
    return out


def variants(doc, node):
    while isinstance(node, dict) and "$ref" in node:
        node = doc.get("$defs", {}).get(node["$ref"].split("/")[-1], {})
    if not isinstance(node, dict):
        return []
    subs = node.get("anyOf") or node.get("oneOf")
    if subs:
        return [v for s in subs for v in variants(doc, s)]
    return [node]


def nodes_at(doc, path):
    """🧭️ Every schema node a field path reaches."""
    nodes = [doc]
    for seg in [s for s in path.split(".") if s]:
        arrays = seg.endswith("[]")
        key = re.sub(r"\[[^\]]*\]$", "", seg)
        nxt = []
        for n in nodes:
            for v in variants(doc, n):
                prop = (v.get("properties") or {}).get(key)
                if prop is None and isinstance(v.get("additionalProperties"), dict):
                    prop = v["additionalProperties"]
                for pv in variants(doc, prop or {}):
                    if arrays and pv.get("type") == "array":
                        nxt += variants(doc, pv.get("items", {}))
                    elif not arrays:
                        nxt.append(pv)
        nodes = nxt
        if not nodes:
            return []
    return nodes


def scalar_kind(schemas, path):
    """🔢️ `number` or `boolean` when the schemas store the field as nothing else (null aside), otherwise `None`."""
    names = {"integer": "number", "number": "number", "boolean": "boolean"}
    kinds = {names.get(kind, "other") for d in schemas for n in nodes_at(d, path) for kind in ([n["type"]] if isinstance(n.get("type"), str) else n.get("type") or []) if kind != "null"}
    return kinds.pop() if len(kinds) == 1 and kinds != {"other"} else None


def is_token(kind, token):
    """🔤️ Whether a choice text can be read as the stored kind."""
    return token in ("true", "false") if kind == "boolean" else re.fullmatch(r"-?\d+(\.\d+)?", token) is not None


def enum_node(doc, path):
    nodes = nodes_at(doc, path)
    found = next((n for n in nodes if "enum" in n), None)
    nullable = found and None not in found["enum"] and any(n.get("type") == "null" for n in nodes)
    return {**found, "enum": [*found["enum"], None]} if nullable else found


def norm_path(path):
    return re.sub(r"\[[^\]]*\]", "[]", path)


def unquote(s):
    return s.replace('\\"', '"').replace("\\\\", "\\")


def quote(s):
    return s.replace("\\", "\\\\").replace('"', '\\"')


class Table:
    """📇️ One choice table: its name, the span of its body, its rows and the paths it is offered for."""

    def __init__(self, name, start, end, rows):
        self.name, self.start, self.end, self.rows, self.paths = name, start, end, rows, []


def closing(text, start):
    """🔚️ Position of the bracket that closes the one opened just before `start`; brackets inside strings do not count."""
    depth, at = 1, start
    while at < len(text):
        string = STRING.match(text, at) if text[at] == '"' else None
        if string:
            at = string.end()
            continue
        depth += {"[": 1, "]": -1}.get(text[at], 0)
        if depth == 0:
            return at
        at += 1
    raise ValueError("choice table without an end")


def parse_meta(text):
    """📖️ The choice tables of one file: named constants with every entry that names them, and tables written directly into a `match` arm or an entry."""
    def table(name, start):
        end = closing(text, start)
        return Table(name, start, end, [tuple(unquote(x) for x in row) for row in ROW.findall(text[start:end])])

    named = {m[1]: table(m[1], m.end()) for m in CONST.finditer(text)}
    owners = [m for m in OWNER.finditer(text) if not any(t.start <= m.start() < t.end for t in named.values())]
    tables = list(named.values())
    for at, owner in enumerate(owners):
        paths = re.findall(r'"([^"]+)"', owner[1]) if owner[1] else [owner[2]]
        close = CLOSE.search(text, owner.end())
        end = min(owners[at + 1].start() if at + 1 < len(owners) else len(text), close.start() if close else len(text))
        body = STRING.sub(lambda m: " " * len(m[0]), text[owner.end():end])
        for name in dict.fromkeys(NAME.findall(body)):
            if name in named:
                named[name].paths += paths
        for m in INLINE.finditer(text, owner.end(), end):
            inline = table(paths[0], m.end())
            inline.paths = paths
            tables.append(inline)
    unowned = [m for m in INLINE.finditer(text) if not any(t.start == m.end() for t in tables)]
    return tables, [text.count("\n", 0, m.start()) + 1 for m in unowned]


def schema_paths(doc, node=None, prefix="", depth=0):
    """🧭️ Every field path of a schema in the `rows[].field` notation, down to eight levels."""
    if depth > 8:
        return
    for v in variants(doc, doc if node is None else node):
        for key, prop in (v.get("properties") or {}).items():
            path = f"{prefix}{key}"
            yield path
            for pv in variants(doc, prop):
                if pv.get("type") == "array":
                    yield f"{path}[]"
                    yield from schema_paths(doc, pv.get("items", {}), f"{path}[].", depth + 1)
                else:
                    yield from schema_paths(doc, pv, f"{path}.", depth + 1)


def targets(path, text, tables, schemas):
    """🎯️ The schema fields one key describes: itself, or, in a lookup that falls back to the last path segment, every field of that name that has no key of its own."""
    if "." in path or not LEAF.search(text):
        return [path]
    own = {re.sub(r"\[[^\]]*\]", "[]", m) for owner in OWNER.finditer(text) for m in re.findall(r'"([^"]+)"', owner[0])}
    found = dict.fromkeys(p for d in schemas for p in schema_paths(d) if field_of(p) == path and (p == path or p not in own))
    return list(found) or [path]


def key_of(token):
    return re.sub(r"[^a-z0-9]", "", token.lower())


def expected_rows(enum, old_rows, clearing=None):
    options = (enum.get("x-semio-ui") or {}).get("options") or {}
    old = {key_of(t): (en, de) for t, en, de in old_rows}
    rows, fallback = [], []
    members = [m for m in enum["enum"] if m is not None]
    if clearing and None in enum["enum"]:
        rows.append((clearing, *old.get(key_of(clearing), (clearing, clearing))))
    for token in members:
        opt = options.get(token)
        if opt and opt.get("en") and opt.get("de"):
            rows.append((token, opt["en"], opt["de"]))
        elif key_of(token) in old:
            rows.append((token, *old[key_of(token)]))
        else:
            fallback.append(token)
            rows.append((token, token, token))
    return rows, fallback


def render(rows, literal, indent):
    if literal:
        fmt = 'NormFieldChoice {{ value: "{}", label_en: "{}", label_de: "{}" }},'
    else:
        fmt = 'choice("{}", "{}", "{}"),'
    return "".join("\n" + indent + "    " + fmt.format(*(quote(x) for x in r)) for r in rows) + "\n" + indent
