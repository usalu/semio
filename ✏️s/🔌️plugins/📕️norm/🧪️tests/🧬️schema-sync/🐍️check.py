#!/usr/bin/env python3
"""🧬 Schema-sync checker: the JSON schema (source of truth) against the Rust, TypeScript, proto and GraphQL twins.

Usage: python3 -I 🐍️check.py [--root DIR] [--artifact en1991 ...] [--facet snapshot ...] [--no-shared] [--shared-only] [--list] [--limit N] [--summary] [--json OUT]
Exit code 1 when any mismatch is reported, 2 when an argument or an `--artifact` name is unknown. --list prints the number of units per artifact and shared root that the same arguments would check.

Compared per type: field names (wire camelCase), order, type, optional/required, enum members and order, state class.
A field is compared by structure where the twins cannot copy the JSON spelling: a map (`additionalProperties`) against a Rust or protobuf map or GraphQL
entry types, a fixed-length array against `[T; N]`, a scalar against a transparent Rust newtype or alias, an inline object against the record each twin names, a `oneOf` branch
against its helper type, a list or map against a single-field protobuf wrapper, a type referenced from a sibling schema against the copy a twin declares, and an imported
TypeScript interface. A JSON field with a `default` may be mandatory in a twin, in Rust only when Rust itself defaults it.

Category `missing-accepted`: the JSON schema requires a nullable field and the TypeScript reader takes a document without it.
"""
import json, os, re, sys

def find_norm():
    env = os.environ.get("SEMIO_NORM_ROOT")
    if env: return env
    here = os.path.dirname(os.path.abspath(__file__))
    while True:
        if os.path.basename(here) == "📕️norm": return here
        up = os.path.dirname(here)
        if up == here: break
        here = up
    return os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), *[".."] * 9, "✏️s", "🔌️plugins", "📕️norm"))


NORM = find_norm()
SKIP_PARTS = {"node_modules", "🧫️fixtures", "🧪️tests", "target", "🗑️generated"}
INT_RUST = {"u8", "u16", "u32", "u64", "usize", "i8", "i16", "i32", "i64", "isize", "u128", "i128"}
INT_BOUNDS = {"u8": (0, 255), "u16": (0, 65535), "u32": (0, 4294967295), "u64": (0, None), "usize": (0, None)}
FLOAT_RUST = {"f32", "f64"}
RUST_MAP = re.compile(r"^(?:\w+::)*(?:BTreeMap|HashMap|IndexMap|RetainedOrderedMap|IdMap)<(.*)>$", re.S)
OPAQUE_RECORDS = ("Value", "NormJson", "Json", "JsonValue", "DslValue", "Map", "HashMap", "BTreeMap")
ALIASES = {}


def words(s):
    s = s.replace("-", "_")
    out = []
    for part in s.split("_"):
        out += re.findall(r"[A-Z]+\d*(?![a-z])|[A-Z]?[a-z]+\d*|\d+", part) or ([part] if part else [])
    return out


def camel(s):
    segs = s.split("_")
    return segs[0] + "".join(x[:1].upper() + x[1:] for x in segs[1:])


def apply_case(name, rule):
    w = [x.lower() for x in words(name)]
    if rule == "camelCase": return camel(name) if "_" in name or name[:1].islower() else name[:1].lower() + name[1:]
    if rule == "PascalCase": return "".join(x.capitalize() for x in w)
    if rule == "snake_case": return "_".join(w)
    if rule == "kebab-case": return "-".join(w)
    if rule == "SCREAMING_SNAKE_CASE": return "_".join(w).upper()
    if rule == "lowercase": return name.lower()
    if rule == "UPPERCASE": return name.upper()
    return name


def norm_member(s):
    return re.sub(r"[^a-z0-9]", "", s.lower())


class Ty:
    """🏷️ Canonical type: kind in string|number|integer|boolean|array|enum|ref|opaque|any|object|map|record; `size` is a fixed array length, `rec` an inline record."""
    __slots__ = ("kind", "inner", "members", "name", "size", "rec")

    def __init__(self, kind, inner=None, members=None, name=None, size=None, rec=None):
        self.kind, self.inner, self.members, self.name, self.size, self.rec = kind, inner, members, name, size, rec

    def show(self):
        if self.kind == "array": return f"[{self.inner.show() if self.inner else '?'}]"
        if self.kind == "enum": return "enum(" + "|".join(self.members) + ")" + (f":{self.name}" if self.name else "")
        if self.kind in ("ref", "opaque"): return self.name
        if self.kind == "map": return f"map<{self.inner.show() if self.inner else '?'}>"
        if self.kind == "record": return "object"
        return self.kind


PREFIX = re.compile(r"^(?:En\d{4}|Din\d+|Iso\d+|Vdi\d+)(?=[A-Z])")


def find_rec(recs, name):
    if name in recs: return recs[name]
    for n, r in recs.items():
        if PREFIX.sub("", n) == name or n.endswith(name) and PREFIX.match(n) and PREFIX.sub("", n) == name: return r
    return None


def compatible(a, b):
    """⚖️ Soft equality: opaque and any match everything of a plausible kind; refs compare by name; enums by members."""
    if a.kind == "any" or b.kind == "any": return True
    if a.kind == "opaque" or b.kind == "opaque":
        o = b if a.kind == "opaque" else a
        return o.kind in ("string", "enum", "ref", "opaque", "integer", "number", "boolean", "array")
    if a.kind == "ref" and b.kind == "enum" or a.kind == "enum" and b.kind == "ref":
        e, r = (a, b) if a.kind == "enum" else (b, a)
        return not e.name or norm_member(e.name) == norm_member(r.name)
    if a.kind != b.kind: return False
    if a.kind == "array": return compatible(a.inner, b.inner) if a.inner and b.inner else True
    if a.kind == "enum": return a.members == b.members
    if a.kind == "ref": return norm_member(a.name) == norm_member(b.name)
    return True


class Field:
    __slots__ = ("name", "ty", "optional", "state", "extra")

    def __init__(self, name, ty, optional=False, state=None, extra=None):
        self.name, self.ty, self.optional, self.state, self.extra = name, ty, optional, state, extra or {}


class Rec:
    def __init__(self, name, fields, origin="", tag=None):
        self.name, self.fields, self.origin, self.tag = name, fields, origin, tag


class Module:
    def __init__(self):
        self.recs = {}
        self.enums = {}
        self.unions = {}


def split_top(s, sep=","):
    out, depth, cur, i, instr = [], 0, [], 0, False
    while i < len(s):
        c = s[i]
        if instr:
            cur.append(c)
            if c == "\\": cur.append(s[i + 1]); i += 1
            elif c == '"': instr = False
        elif c == '"': instr = True; cur.append(c)
        elif c in "<([{": depth += 1; cur.append(c)
        elif c in ">)]}":
            if c == ">" and i > 0 and s[i - 1] in "-=": cur.append(c)
            else: depth -= 1; cur.append(c)
        elif c == sep and depth == 0: out.append("".join(cur)); cur = []
        else: cur.append(c)
        i += 1
    if "".join(cur).strip(): out.append("".join(cur))
    return out


def strip_line_comments(s):
    return re.sub(r"(^|\s)//[^\n]*", r"\1", s)


def strip_comments(s):
    return strip_line_comments(re.sub(r"/\*.*?\*/", "", s, flags=re.S))


def statements(body):
    """🔪️ The non-empty statements of a brace block without comments."""
    return [s for s in (x.strip() for x in re.split(r"[;{}]", body)) if s]


_documents = {}


def schema_by_id(address):
    """🪪️ The schema document of an `$id`, indexed over the framework and norm schemas on first need."""
    if not _documents:
        for root in (os.path.join(NORM, "..", "..", "..", "🧰️framework", "🔨️modules"), NORM):
            for path in walk_files(root, lambda f: f == "🔣️.json"):
                found = load_document(path)
                if isinstance(found, dict) and isinstance(found.get("$id"), str): _documents.setdefault(found["$id"].rstrip("#"), found)
    return _documents.get(address)


def external_enum(ref):
    """🔗️ The members of an enum another schema document declares, else None."""
    address, _, pointer = ref.partition("#")
    node = schema_by_id(address)
    for segment in pointer.strip("/").split("/") if pointer.strip("/") else []:
        node = node.get(segment) if isinstance(node, dict) else None
    return [str(x) for x in node["enum"]] if isinstance(node, dict) and "enum" in node else None


def resolve_ref(name, enums):
    e = enums.get(name)
    return Ty("enum", members=e, name=name) if e is not None else Ty("ref", name=name)


# ------------------------------------------------------------------ JSON
REF_CTX = {"dir": None}
_ref_cache = {}


def ref_document(ref):
    """📄️ `.../<facet>.json#…` or `.../<facet>/schema.json#…`: the schema file of that facet next to the current unit."""
    m = re.search(r"/([a-z]+)(?:/schema)?\.json#", ref)
    d = REF_CTX["dir"]
    if not m or not d: return None
    facet = {"snapshot": "📸️snapshot", "diff": "🔺️diff", "artifact": ""}.get(m.group(1))
    if facet is None: return None
    base = d
    if os.path.basename(d) in ("📸️snapshot", "🔺️diff", "💡️inferences"): base = os.path.dirname(d)
    while facet and base and not os.path.exists(os.path.join(base, facet, "🔣️.json")) and os.path.dirname(base) != base: base = os.path.dirname(base)
    return os.path.join(base, facet, "🔣️.json") if facet else os.path.join(base, "🔣️.json")


def load_document(path):
    if path not in _ref_cache:
        try: _ref_cache[path] = json.load(open(path, encoding="utf-8"))
        except Exception: _ref_cache[path] = {}
    return _ref_cache[path]


def resolve_property_ref(ref):
    """🧭️ The node a JSON pointer names in a sibling facet schema of the current unit."""
    p = ref_document(ref)
    if p is None: return None
    node = load_document(p)
    for seg in ref.split("#", 1)[1].strip("/").split("/"):
        if not isinstance(node, dict) or seg not in node: return None
        node = node[seg]
    return node


def standard_slug(d):
    found = re.search(r"🗿️artifacts/([^/]+)/", d.replace(os.sep, "/")) if d else None
    return re.sub(r"^[^a-z0-9]+", "", found.group(1)) if found else None


def external_types(path):
    """🌐️ The records and unions a unit reaches through `$ref` into sibling schema files of its standard, which a twin of that unit may have to declare again."""
    recs, unions, seen = {}, {}, set()
    standard = standard_slug(path)
    todo = [(load_document(path), None)]
    while todo:
        node, owner = todo.pop()
        if isinstance(node, list): todo += [(x, owner) for x in node]; continue
        if not isinstance(node, dict): continue
        todo += [(x, owner) for x in node.values()]
        ref = node.get("$ref")
        if not isinstance(ref, str) or "#/" not in ref: continue
        if ref.startswith("#"): target = owner
        else: target = ref_document(ref) if standard is None or f"/{standard}/" in ref else None
        parts = ref.split("#/", 1)[1].split("/")
        if target is None or len(parts) < 2 or parts[0] not in ("$defs", "definitions", "properties") or (target, parts[0], parts[1]) in seen: continue
        seen.add((target, parts[0], parts[1]))
        todo.append(((load_document(target).get(parts[0]) or {}).get(parts[1]), target))
        if parts[0] == "properties": continue
        module = parse_json(target)
        if module is None: continue
        if parts[1] in module.recs: recs[parts[1]] = module.recs[parts[1]]
        if parts[1] in module.unions: unions[parts[1]] = module.unions[parts[1]]
    return recs, unions


EMPTY_ARRAY = {"type": "array", "maxItems": 0}


def intersection_ref(branches):
    """🧩️ `allOf` of one referenced record of the same standard and one object that only forces array properties of that record empty: the typed reference, else None."""
    if not isinstance(branches, list) or len(branches) != 2 or not all(isinstance(x, dict) for x in branches): return None
    ref, limit = branches
    if "$ref" not in ref or set(ref) != {"$ref"}: return None
    if set(limit) != {"type", "properties"} or limit["type"] != "object" or not isinstance(limit["properties"], dict) or not limit["properties"]: return None
    d = REF_CTX["dir"]
    standard = standard_slug(d)
    if standard is None or "/" + standard + "/" not in ref["$ref"]: return None
    target = resolve_property_ref(ref["$ref"])
    if not isinstance(target, dict) or not isinstance(target.get("properties"), dict): return None
    for name, constraint in limit["properties"].items():
        field = target["properties"].get(name)
        if constraint != EMPTY_ARRAY or type(constraint["maxItems"]) is not int or not isinstance(field, dict) or field.get("type") != "array": return None
    return Ty("ref", name=ref["$ref"].split("/")[-1])


def json_type(node, defs, enums):
    """🧩️ Returns (Ty, nullable, bounds)."""
    nullable = False
    for key in ("anyOf", "oneOf"):
        br = node.get(key)
        if isinstance(br, list) and any(isinstance(x, dict) and x.get("type") == "null" for x in br):
            rest = [x for x in br if not (isinstance(x, dict) and x.get("type") == "null")]
            if len(rest) == 1:
                ty, _, bo = json_type(rest[0], defs, enums)
                return ty, True, bo
        if isinstance(br, list) and len(br) == 1: return json_type(br[0], defs, enums)
    ref = intersection_ref(node.get("allOf"))
    if ref is not None: return ref, nullable, None
    t = node.get("type")
    if isinstance(t, list):
        nullable = "null" in t
        kinds = [x for x in t if x != "null"]
        if len(kinds) > 1: return Ty("scalars", members=sorted(kinds)), nullable, None
        t = next(iter(kinds), None)
    if "$ref" in node:
        if "/properties/" in node["$ref"]:
            ref = node["$ref"].split("/")
            tgt = ((defs.get(ref[2]) or {}).get("properties") or {}).get(ref[4]) if node["$ref"].startswith("#/") and len(ref) == 5 else resolve_property_ref(node["$ref"])
            if tgt is None: return Ty("unparsed", name=node["$ref"]), nullable, None
            ty, nl, bo = json_type(tgt, defs, enums)
            return ty, nullable or nl, bo
        n = node["$ref"].split("/")[-1]
        members = None if node["$ref"].startswith("#") or n in enums else external_enum(node["$ref"])
        if members is not None: return Ty("enum", members=members, name=n), nullable, None
        return resolve_ref(n, enums), nullable, None
    if "enum" in node:
        return Ty("enum", members=[str(x) for x in node["enum"]]), nullable, None
    if "const" in node and isinstance(node["const"], str):
        return Ty("enum", members=[node["const"]]), nullable, None
    if t == "array":
        it = node.get("items")
        inner = json_type(it, defs, enums)[0] if isinstance(it, dict) else None
        size = node.get("minItems") if node.get("minItems") == node.get("maxItems") else None
        return Ty("array", inner=inner, size=size), nullable, None
    if t in ("string", "number", "integer", "boolean"):
        return Ty(t), nullable, (node.get("minimum"), node.get("maximum")) if t == "integer" else None
    if t == "object":
        values = node.get("additionalProperties")
        if node.get("properties"): return Ty("record", rec=Rec("", json_fields(node, defs, enums))), nullable, None
        if values is True or isinstance(values, dict): return Ty("map", inner=json_type(values, defs, enums)[0] if isinstance(values, dict) else Ty("any")), nullable, None
        return Ty("object"), nullable, None
    branches = node.get("oneOf") or []
    if branches and len(union_branches(node, defs, enums)) == len(branches) and all(b.tag for b in union_branches(node, defs, enums)):
        return Ty("union", rec=union_branches(node, defs, enums), name="oneOf"), nullable, None
    composed = [k for k in ("anyOf", "oneOf", "allOf", "not", "if") if k in node]
    return Ty("unparsed", name=f"{composed[0]} {json.dumps(node[composed[0]], ensure_ascii=False)[:120]}") if composed else Ty("any"), nullable, None


def json_fields(node, defs, enums):
    req = set(node.get("required", []))
    fs = []
    for k, v in (node.get("properties") or {}).items():
        ty, nullable, bounds = json_type(v, defs, enums)
        fs.append(Field(k, ty, optional=(k not in req) or nullable, state=v.get("x-semio-state"), extra={"bounds": bounds, "schema": v, "required": k in req, "nullable": nullable}))
    return fs


def union_branches(node, defs, enums):
    """🔀️ The object branches of a `oneOf`/`anyOf` definition, each without its constant discriminator, named after its title."""
    out = []
    for branch in node.get("oneOf") or node.get("anyOf") or []:
        if not isinstance(branch, dict) or not branch.get("properties"): continue
        constant = {k: str(v["const"] if "const" in v else v["enum"][0]) for k, v in branch["properties"].items() if "const" in v or len(v.get("enum", [])) == 1}
        out.append(Rec(branch.get("title", ""), [f for f in json_fields(branch, defs, enums) if f.name not in constant], tag=next(iter(constant.items()), None)))
    return out


_json_cache = {}


def parse_json(path):
    """📐️ The JSON types of one schema file, read once per process; property references resolve against the current unit."""
    key = (path, REF_CTX["dir"])
    if key not in _json_cache: _json_cache[key] = read_json(path)
    return _json_cache[key]


def read_json(path):
    j = json.load(open(path, encoding="utf-8"))
    if "$schema" not in j: return None
    defs = j.get("$defs") or j.get("definitions") or {}
    enums = {n: [str(x) for x in d["enum"]] for n, d in defs.items() if isinstance(d, dict) and "enum" in d}
    m = Module()
    m.enums = enums
    if j.get("properties") is not None: m.recs[j.get("title") or "Root"] = Rec(j.get("title") or "Root", json_fields(j, defs, enums))
    for n, d in defs.items():
        if not isinstance(d, dict): continue
        if "properties" in d: m.recs[n] = Rec(n, json_fields(d, defs, enums))
        elif union_branches(d, defs, enums): m.unions[n] = union_branches(d, defs, enums)
    m.title = j.get("title")
    return m


# ------------------------------------------------------------------ Rust
RS_ITEM = re.compile(r"((?:[ \t]*(?:#\[[^\n]*\]|///[^\n]*)?[ \t]*\n)*)[ \t]*pub(?:\([a-z]+\))?[ \t]+(struct|enum)[ \t]+(\w+)(?:<[^>{]*>)?[ \t]*(\{|\(|;)", re.M)
_rs_cache = {}


def rust_attr_rename_all(attrs):
    m = re.findall(r'rename_all\s*=\s*"([^"]+)"', attrs)
    return m[0] if m else None


def rust_ty(t, enums, structs_known=None):
    t = t.strip()
    t = re.sub(r"^&?'?\w*\s*", "", t) if t.startswith("&") else t
    m = re.match(r"^(?:std::)?(?:option::)?Option<(.*)>$", t, re.S)
    if m:
        ty, _, rt = rust_ty(m.group(1), enums)
        return ty, True, rt
    m = re.match(r"^\[(.+);\s*(\w+)\]$", t, re.S)
    if m: return Ty("array", inner=rust_ty(m.group(1), enums)[0], size=int(m.group(2)) if m.group(2).isdigit() else None), False, "array"
    m = RUST_MAP.match(t)
    if m: return Ty("map", inner=rust_ty(split_top(m.group(1))[-1], enums)[0]), False, "map"
    m = re.match(r"^(?:std::vec::)?Vec<(.*)>$", t, re.S)
    if m: return Ty("array", inner=rust_ty(m.group(1), enums)[0]), False, "Vec"
    m = re.match(r"^(?:Box|Arc|Rc)<(.*)>$", t, re.S)
    if m: return rust_ty(m.group(1), enums)
    if t in ("String", "&str", "str") or t.endswith("::String"): return Ty("string"), False, "String"
    if t == "bool": return Ty("boolean"), False, "bool"
    if t in FLOAT_RUST: return Ty("number"), False, t
    if t in INT_RUST: return Ty("integer"), False, t
    name = re.sub(r"<.*", "", t, flags=re.S).split("::")[-1]
    if name in enums: return Ty("enum", members=enums[name], name=name), False, name
    if name in ALIASES and ALIASES[name].split("::")[-1] != name: return rust_ty(ALIASES[name], enums)
    return Ty("ref", name=name), False, name


def rust_aliases(text):
    """🏷️ Names that serialise as another type: `pub type` aliases without parameters and transparent tuple structs."""
    if "transparent" not in text and " type " not in text: return {}
    text = strip_line_comments(text)
    out = dict(re.findall(r"\bpub(?:\([a-z]+\))?[ \t]+type[ \t]+(\w+)[ \t]*=\s*([^;]+);", text))
    for m in RS_ITEM.finditer(text):
        if m.group(2) != "struct" or m.group(4) != "(" or not re.search(r"\b(?:serde|value)\([^\n]*\btransparent\b", m.group(1)): continue
        inner = re.match(r"\s*(?:pub(?:\([a-z]+\))?\s+)?([^();]+?)\s*\)", text[m.end():])
        if inner: out[m.group(3)] = inner.group(1)
    return out


def manual_wire(text, name):
    """✍️ The wire keys and source fields of a hand-written `ToValue` that builds one object from the fields of `name`, else None."""
    found = re.search(r"\bToValue for " + name + r"\b[^{]*\{\s*fn to_value\(&self\)\s*->\s*\w+\s*\{\s*\w+::object\(\[(.*?)\]\)\s*\}", text, re.S)
    if not found: return None
    return re.findall(r'\(\s*"(\w+)"\.\w+\(\)\s*,\s*(?:\w+::)*to_value\(&self\.(\w+)\)\s*\)', found.group(1)) or None


def parse_rust_text(text, global_enums=None):
    """📇️ Returns (structs name->(fields raw), enums name->members wire list)."""
    text = strip_line_comments(text)
    structs, enums_raw = {}, {}
    for m in RS_ITEM.finditer(text):
        attrs, kind, name, opener = m.group(1), m.group(2), m.group(3), m.group(4)
        if opener != "{": continue
        i = m.end()
        depth, j = 1, i
        while j < len(text) and depth:
            if text[j] == "{": depth += 1
            elif text[j] == "}": depth -= 1
            j += 1
        body = text[i:j - 1]
        rule = rust_attr_rename_all(attrs)
        if kind == "enum":
            members, complex_ = [], False
            for it in split_top(body):
                it = it.strip()
                if not it: continue
                ats = "".join(re.findall(r"#\[[^\]]*(?:\[[^\]]*\][^\]]*)*\]", it))
                head = re.sub(r"#\[[^\n]*\]\s*", "", it).strip()
                mm = re.match(r"(?:r#)?(\w+)", head)
                if not mm: continue
                vn = mm.group(1)
                if re.match(r"\w+\s*[\(\{]", head): complex_ = True
                ren = re.findall(r'(?:serde|value)\s*\([^\n]*?rename\s*=\s*"([^"]+)"', ats)
                wire = ren[0] if ren else apply_case(vn, rule) if rule else vn
                if re.search(r"serde\([^)]*skip\b", ats): continue
                members.append(wire)
            enums_raw[name] = (members, complex_)
        else:
            fs = []
            wire = bool(re.search(r"\b(?:Serialize|Deserialize|ToValue|FromValue)\b", attrs))
            visibility = r"(?:pub(?:\([a-z]+\))?\s+)?" if wire else r"pub(?:\([a-z]+\))?\s+"
            for it in split_top(body):
                it = it.strip()
                if not it: continue
                ats = "".join(re.findall(r"#\[(?:[^\[\]]|\[[^\]]*\])*\]", it))
                head = re.sub(r"#\[(?:[^\[\]]|\[[^\]]*\])*\]\s*", "", it).strip()
                mm = re.match(visibility + r"(?:r#)?(\w+)\s*:\s*(.*)$", head, re.S)
                if not mm: continue
                fname, ftype = mm.group(1), re.sub(r"\s+", " ", mm.group(2).strip())
                if re.search(r"(serde|value)\([^)]*\bskip\b", ats) or "#[serde(skip" in ats: continue
                ren = re.findall(r'(?:serde|value)\s*\([^\n]*?\brename\s*=\s*"([^"]+)"', ats)
                st = re.findall(r"#\[state\((\w+)\)\]", ats)
                spelled = ren[0] if ren else apply_case(fname, rule) if rule else fname
                defaulted = bool(re.search(r"\b(?:serde|value)\([^\n]*\bdefault\b", attrs + ats))
                fs.append((spelled, ftype, st[0] if st else None, fname, "flatten" in ats, defaulted))
            manual = manual_wire(text, name)
            if manual:
                raw = {f[3]: f for f in fs}
                private = dict(re.findall(r"^\s*(?:pub(?:\([a-z]+\))?\s+)?(\w+)\s*:\s*([^\n]+?),?\s*$", body, re.M))
                fs = [(wire, (raw[src][1] if src in raw else private.get(src, "")), None, src, False, False) for wire, src in manual]
            dflt = name.endswith("Patch") and bool(re.search(r"serde\([^\n]*\bdefault\b", attrs))
            structs[name] = (fs, bool(rule), dflt, wire or bool(manual) or bool(re.search(r"\bToValue for " + name + r"\b", text)))
    return structs, enums_raw


RS_ATTRS = r"#\[(?:[^\[\]]|\[[^\]]*\])*\]"


def rust_rename(attrs):
    found = re.findall(r'(?:serde|value)\s*\([^\n]*?\brename\s*=\s*"([^"]+)"', attrs)
    return found[0] if found else None


def parse_rust_tagged(text):
    """🏷️ The internally tagged enums: name -> {wire tag: the variant's fields, or the name of the record a newtype variant flattens}."""
    text = strip_line_comments(text)
    out = {}
    for m in RS_ITEM.finditer(text):
        attrs, kind, name = m.group(1), m.group(2), m.group(3)
        if kind != "enum" or m.group(4) != "{" or not re.search(r'\b(?:serde|value)\([^\n]*\btag\s*=', attrs): continue
        rule = rust_attr_rename_all(re.sub(r'rename_all_fields\s*=\s*"[^"]+"', "", attrs))
        fields_rule = re.findall(r'rename_all_fields\s*=\s*"([^"]+)"', attrs)
        variants = {}
        for item in split_top(block_body(text, m.end())):
            own = "".join(re.findall(RS_ATTRS, item.split("{")[0].split("(")[0]))
            head = re.sub(r"^(?:\s*" + RS_ATTRS + r")*\s*", "", item).strip()
            found = re.match(r"(?:r#)?(\w+)\s*([({])?", head)
            if not found: continue
            wire = rust_rename(own) or (apply_case(found.group(1), rule) if rule else found.group(1))
            body = head[found.end():].rstrip()[:-1] if found.group(2) else ""
            if found.group(2) == "(":
                variants[wire] = re.sub(r"<.*", "", re.sub(r"^(?:Box|Arc)<(.*)>$", r"\1", body.strip().rstrip(",")), flags=re.S).split("::")[-1]
                continue
            variant_rule = rust_attr_rename_all(own) or (fields_rule[0] if fields_rule else None)
            fields = []
            for field in split_top(body):
                ats = "".join(re.findall(RS_ATTRS, field))
                spelled = re.match(r"(?:r#)?(\w+)\s*:\s*(.*)$", re.sub(RS_ATTRS + r"\s*", "", field).strip(), re.S)
                if not spelled or re.search(r"(serde|value)\([^)]*\bskip\b", ats): continue
                wire_field = rust_rename(ats) or (apply_case(spelled.group(1), variant_rule) if variant_rule else spelled.group(1))
                fields.append((wire_field, re.sub(r"\s+", " ", spelled.group(2).strip()), None, spelled.group(1), False, bool(re.search(r"\bdefault\b", ats))))
            variants[wire] = fields
        out[name] = variants
    return out


_tagged_cache = {}


def rust_tagged(roots):
    """🗂️ The tagged enums of the first root that declares each name."""
    out = {}
    for root in roots:
        if root not in _tagged_cache:
            _tagged_cache[root] = {}
            for p in rust_files(root):
                for name, variants in parse_rust_tagged(open(p, encoding="utf-8").read()).items(): _tagged_cache[root].setdefault(name, variants)
        for name, variants in _tagged_cache[root].items(): out.setdefault(name, variants)
    return out


def rust_files(d):
    out = []
    for r, ds, fs in os.walk(d):
        ds[:] = [x for x in ds if x not in SKIP_PARTS]
        if "🦀️.rs" in fs: out.append(os.path.join(r, "🦀️.rs"))
    return out


_global = {"enums": None}


def global_enums():
    if _global["enums"] is None:
        enums = {}
        for r, ds, fs in (w for root in (os.path.join(NORM, "⚖️compliance"), NORM) for w in os.walk(root)):
            ds[:] = [x for x in ds if x not in SKIP_PARTS and x != "📦️packages"]
            for f in fs:
                if f != "🦀️.rs": continue
                p = os.path.join(r, f)
                try: t = open(p, encoding="utf-8").read()
                except Exception: continue
                if "pub enum" not in t: continue
                _, er = parse_rust_text(t)
                for n, (mem, cx) in er.items():
                    if not cx: enums.setdefault(n, mem)
        _global["enums"] = enums
    return _global["enums"]


def artifact_index(base):
    if base in _rs_cache: return _rs_cache[base]
    structs, enums = {}, {}
    for p in rust_files(base):
        try: t = open(p, encoding="utf-8").read()
        except Exception: continue
        if "pub struct" not in t and "pub enum" not in t: continue
        s, e = parse_rust_text(t)
        for n, v in s.items(): structs.setdefault(n, []).append((p, v))
        for n, (mem, cx) in e.items():
            if not cx: enums.setdefault(n, mem)
    _rs_cache[base] = (structs, enums)
    return structs, enums


def rust_module(unit_dir, art_base, wanted):
    """🗂️ Collects structs for the wanted type names: first the unit's own Rust files, then the artifact index."""
    cands = {}
    own = [os.path.join(unit_dir, "🦀️.rs")]
    if os.path.basename(unit_dir) == "🧬️schema" and "🧬️mutations" in unit_dir: own.append(os.path.join(os.path.dirname(unit_dir), "🦀️.rs"))
    own_structs, own_enums = {}, {}
    for p in own:
        if os.path.exists(p):
            s, e = parse_rust_text(open(p, encoding="utf-8").read())
            for n, v in s.items(): own_structs.setdefault(n, []).append((p, v))
            for n, (mem, cx) in e.items():
                if not cx: own_enums[n] = mem
    return own_structs, own_enums


_shared = {}


def shared_index():
    if "ix" not in _shared:
        ix = {}
        for r, ds, fs in os.walk(NORM):
            ds[:] = [x for x in ds if x not in SKIP_PARTS and x != "🗿️artifacts" and x != "📦️packages"]
            if "🦀️.rs" in fs:
                p = os.path.join(r, "🦀️.rs")
                try: t = open(p, encoding="utf-8").read()
                except Exception: continue
                if "pub struct" in t:
                    for n, v in parse_rust_text(t)[0].items(): ix.setdefault(n, []).append((p, v))
        _shared["ix"] = ix
    return _shared["ix"]


_framework = {}


def framework_index(name):
    """🧱️ Framework structs a norm model names but does not declare, indexed on first need."""
    if "files" not in _framework:
        files = {}
        for r, ds, fs in os.walk(os.path.join(NORM, "..", "..", "..", "🧰️framework")):
            ds[:] = [x for x in ds if x not in SKIP_PARTS and x != "📦️packages"]
            if "🦀️.rs" not in fs: continue
            p = os.path.join(r, "🦀️.rs")
            try: t = open(p, encoding="utf-8").read()
            except Exception: continue
            for n in set(re.findall(r"\bpub struct (\w+)", t)): files.setdefault(n, []).append(p)
        _framework["files"] = files
    out = []
    for p in _framework["files"].get(name, []):
        structs = parse_rust_text(open(p, encoding="utf-8").read())[0]
        if name in structs: out.append((p, structs[name]))
    return out


_alias_cache = {}


def collect_aliases(unit_dir, art_base):
    """🏷️ Loads the aliases a unit sees: those of the shared compliance crate, its artifact and itself."""
    ALIASES.clear()
    for root in [os.path.join(NORM, "⚖️compliance")] + ([art_base] if art_base else []) + [unit_dir]:
        if root not in _alias_cache: _alias_cache[root] = {n: t for p in rust_files(root) for n, t in rust_aliases(open(p, encoding="utf-8").read()).items()}
        ALIASES.update(_alias_cache[root])


def build_rust(unit_dir, art_base, wanted_names):
    collect_aliases(unit_dir, art_base)
    own_structs, own_enums = rust_module(unit_dir, art_base, wanted_names)
    ix_structs, ix_enums = artifact_index(art_base) if art_base else ({}, {})
    enums = dict(global_enums())
    enums.update(ix_enums)
    enums.update(own_enums)
    m = Module()
    m.enums = enums
    sources = {}
    for n in wanted_names:
        c = own_structs.get(n) or ix_structs.get(n) or shared_index().get(n)
        if not c: continue
        sources[n] = c
    m.cands = sources
    m.own = own_structs
    m.enums = enums
    return m


def rust_fields(cand, enums):
    fs, has_rule, dflt = cand[:3]
    out = []
    for wire, ftype, st, raw, flat, defaulted in fs:
        ty, opt, rt = rust_ty(ftype, enums)
        out.append(Field(wire, ty, optional=opt or dflt, state=st, extra={"rust": rt, "raw": raw, "defaulted": defaulted}))
    return out


# ------------------------------------------------------------------ TypeScript
def ts_type(t, aliases, interfaces):
    t = t.strip()
    while t.startswith("(") and t.endswith(")") and len(split_top(t[1:-1], "|")) >= 1 and t.count("(") == t.count(")") and split_top(t, "|") == [t]: t = t[1:-1].strip()
    nullable = False
    parts = [p.strip() for p in split_top(t, "|")]
    parts2 = []
    for p in parts:
        if p in ("null", "undefined"): nullable = True
        else: parts2.append(p)
    if not parts2: return Ty("any"), nullable
    if len(parts2) > 1 and all(re.match(r'^"[^"]*"$', p) or re.match(r"^'[^']*'$", p) for p in parts2):
        return Ty("enum", members=[p[1:-1] for p in parts2]), nullable
    if len(parts2) == 1:
        t = parts2[0]
        if t.startswith("(") and t.endswith(")"):
            ty, nl2 = ts_type(t[1:-1], aliases, interfaces)
            return ty, nullable or nl2
    elif all(p in ("string", "number", "boolean") for p in parts2): return Ty("scalars", members=sorted(parts2)), nullable
    else: return Ty("unparsed", name=t), nullable
    m = re.match(r"^(?:readonly\s+)?(.*)\[\]$", t, re.S)
    if m: return Ty("array", inner=ts_type(m.group(1).strip("() "), aliases, interfaces)[0]), nullable
    m = re.match(r"^(?:Readonly)?Array<(.*)>$", t, re.S)
    if m: return Ty("array", inner=ts_type(m.group(1), aliases, interfaces)[0]), nullable
    m = re.match(r"^Readonly<(.*)>$", t, re.S)
    if m: return ts_type(m.group(1), aliases, interfaces)[0], nullable
    if t in ("string", "number", "boolean"): return Ty(t), nullable
    if t in ("bigint",): return Ty("integer"), nullable
    if t in aliases: return Ty("enum", members=aliases[t], name=t), nullable
    if re.match(r"^[A-Z]\w*$", t): return Ty("ref", name=t), nullable
    literal = re.match(r"""^(["'])([^"']*)\1$""", t)
    if literal: return Ty("enum", members=[literal.group(2)]), nullable
    m = re.match(r"^(?:\{\s*\[\w+\s*:\s*string\]\s*:\s*(.*?);?\s*\}|(?:Readonly<)?Record<string,\s*(.*?)>>?)$", t, re.S)
    if m: return Ty("map", inner=ts_type(m.group(1) or m.group(2), aliases, interfaces)[0]), nullable
    if t in ("unknown", "any"): return Ty("any"), nullable
    if t.startswith("{") and t.endswith("}"): return Ty("record", rec=Rec("", ts_fields(t[1:-1], aliases))), nullable
    return Ty("unparsed", name=t), nullable


def imported_interfaces(path, text, seen):
    """📥️ The interfaces a TypeScript twin takes over from the files it imports or re-exports, with every interface those name."""
    out = {}
    for found in re.finditer(r'\b(?:import|export)\s+(?:type\s+)?(\{[^}]*\}|\*)\s*from\s*"(\.[^"]+)"', text):
        target = os.path.normpath(os.path.join(os.path.dirname(path), found.group(2)))
        if target in seen or not os.path.isfile(target): continue
        module = parse_ts(target, seen)
        known = {**module.imported, **module.recs}
        items = [(n, n) for n in known] if found.group(1) == "*" else [(x[0].strip(), x[-1].strip()) for x in (item.replace("type ", "").split(" as ") for item in found.group(1).strip("{}").split(","))]
        todo = [(source, local) for source, local in items if source in known]
        while todo:
            source, local = todo.pop()
            if local in out: continue
            out[local] = known[source]
            types = [f.ty for f in known[source].fields]
            while types:
                ty = types.pop()
                if ty.kind == "array" and ty.inner: types.append(ty.inner)
                if ty.kind == "ref" and ty.name in known: todo.append((ty.name, ty.name))
    return out


_ts_cache = {}


def union_body(text, i):
    """✂️ The right side of a type alias: up to the first `;` outside every bracket."""
    depth = 0
    for j in range(i, len(text)):
        if text[j] in "({[<": depth += 1
        elif text[j] in ")}]" or text[j] == ">" and text[j - 1] not in "=-": depth -= 1
        elif text[j] == ";" and depth == 0: return text[i:j]
    return text[i:]


def ts_fields(body, aliases):
    """🧾️ The members of an interface or object type body."""
    fields = []
    for item in split_top(body, ";"):
        st = re.findall(r"@state (\w+)", item)
        clean = re.sub(r"/\*.*?\*/", "", item, flags=re.S)
        clean = strip_line_comments(clean).strip()
        mm = re.match(r'^(?:readonly\s+)?(?:"([^"]+)"|(\w+))(\?)?\s*:\s*(.*)$', clean, re.S)
        if not mm: continue
        name = mm.group(1) or mm.group(2)
        spelled = re.sub(r"\s+", " ", mm.group(4)).strip()
        ty, nullable = ts_type(spelled, aliases, None)
        docm = re.search(r"/\*\*.*?\*/", item, flags=re.S)
        fields.append(Field(name, ty, optional=bool(mm.group(3)) or nullable, state=st[0] if st else None, extra={"raw": re.sub(r"\s+", " ", clean), "doc": docm.group(0) if docm else None, "literal": spelled.strip("\"'") if re.match(r"^([\"'])[^\"']*\1$", spelled) else None}))
    return fields


def ts_branch(part, aliases):
    """🌿️ One member of a union: its own object members and the names of the types it intersects."""
    while part.startswith("(") and part.endswith(")"): part = part[1:-1].strip()
    fields, names = [], []
    for piece in (p.strip() for p in split_top(part, "&")):
        if piece.startswith("{"): fields += ts_fields(piece[1:-1], aliases)
        elif piece: names.append(piece)
    return fields, names


def parse_ts(path, seen=frozenset()):
    path = os.path.normpath(path)
    if path not in _ts_cache: _ts_cache[path] = read_ts(path, seen | {path})
    return _ts_cache[path]


def read_ts(path, seen):
    text = open(path, encoding="utf-8").read()
    aliases = {}
    for m in re.finditer(r"export type (\w+)\s*=\s*([^;]+);", text):
        parts = [p.strip() for p in split_top(m.group(2), "|")]
        if parts and all(re.match(r'^"[^"]*"$', p) for p in parts): aliases[m.group(1)] = [p[1:-1] for p in parts]
    m = Module()
    m.aliases = aliases
    m.imported = imported_interfaces(path, text, seen)
    for source in re.findall(r'\b(?:import|export)\s+(?:type\s+)?(?:\{[^}]*\}|\*)\s*from\s*"(\.[^"]+)"', text):
        target = os.path.normpath(os.path.join(os.path.dirname(path), source))
        if target not in seen and os.path.isfile(target): aliases.update({k: v for k, v in parse_ts(target, seen).aliases.items() if k not in aliases})
    m.broken = set()
    m.readers = {}
    states = {}
    for im in re.finditer(r"export interface (\w+)(?:<[^>]*>)?(?:\s+extends [^{]+)?\s*\{", text):
        i = im.end()
        depth, j = 1, i
        while j < len(text) and depth:
            if text[j] == "{": depth += 1
            elif text[j] == "}": depth -= 1
            j += 1
        m.recs[im.group(1)] = Rec(im.group(1), ts_fields(text[i:j - 1], aliases))
    for om in re.finditer(r"export type (\w+)\s*=\s*(?:Readonly<\s*)?\{", text):
        body = block_body(text, om.end())
        if re.match(r"\s*>?\s*(?:;|$|\n)", text[om.end() + len(body) + 1:]): m.recs.setdefault(om.group(1), Rec(om.group(1), ts_fields(body, aliases), origin="alias"))
    m.unions = {}
    for um in re.finditer(r"export type (\w+)\s*=", text):
        parts = [p.strip() for p in split_top(split_top(text[um.end():], ";")[0] if "{" not in text[um.end():].split(";")[0] else union_body(text, um.end()), "|") if p.strip()]
        if any("{" in p for p in parts): m.unions[um.group(1)] = [ts_branch(p, aliases) for p in parts]
    for rm in re.finditer(r"export const parse(\w+):\s*NormWireReader<(\w+)>\s*=\s*normWireObject(?:<\w+>)?\(\{", text):
        i = rm.end()
        depth, j = 1, i
        while j < len(text) and depth:
            if text[j] == "{": depth += 1
            elif text[j] == "}": depth -= 1
            j += 1
        rf = []
        seg = re.sub(r'"[^"]*"', '""', text[i:j - 1])
        if seg.count("(") != seg.count(")"): m.broken.add(rm.group(2))
        for it in split_top(text[i:j - 1]):
            mm = re.match(r'^\s*(?:"([^"]+)"|(\w+))\s*:\s*(.*)$', it, re.S)
            if not mm: continue
            val = mm.group(3).strip()
            lit = re.search(r"normWireLiteral\(([^)]*)\)", val)
            rb = re.search(r"normWireRange\(\w+,\s*(\{[^}]*\})\)", val)
            try: rbd = json.loads(rb.group(1)) if rb else None
            except Exception: rbd = None
            rf.append((mm.group(1) or mm.group(2), val.startswith("normWireRequired("), [x.strip().strip('"') for x in lit.group(1).split(",")] if lit else None, rbd, val))
        m.readers[rm.group(2)] = rf
    return m


# ------------------------------------------------------------------ proto
PROTO_SCALAR = {"double": "number", "float": "number", "string": "string", "bool": "boolean", "bytes": "string"}
PROTO_INT = {"int32", "int64", "uint32", "uint64", "sint32", "sint64", "fixed32", "fixed64", "sfixed32", "sfixed64"}


def block_body(text, i):
    depth, j = 1, i
    while j < len(text) and depth:
        if text[j] == "{": depth += 1
        elif text[j] == "}": depth -= 1
        j += 1
    return text[i:j - 1]


def own_body(body):
    """✂️ A message body without the messages and enums declared inside it."""
    while True:
        nested = re.search(r"\b(?:message|enum)\s+\w+\s*\{", body)
        if not nested: return body
        body = body[:nested.start()] + body[nested.end() + len(block_body(body, nested.end())) + 1:]


def proto_ty(t, enums):
    if t in PROTO_SCALAR: return Ty(PROTO_SCALAR[t])
    if t in PROTO_INT: return Ty("integer")
    if t in enums: return Ty("enum", members=enums[t], name=t)
    return Ty("ref", name=t.split(".")[-1])


def parse_proto(path):
    text = open(path, encoding="utf-8").read()
    m = Module()
    m.tags, m.enum_tags, m.unparsed = {}, {}, []
    spans = [(x.end(), x.end() + len(block_body(text, x.end())), x.group(1)) for x in re.finditer(r"\bmessage\s+(\w+)\s*\{", text)]

    def qualified(found):
        return ".".join([n for start, end, n in spans if start <= found.start() < end] + [found.group(1)])

    enums = {}
    for em in re.finditer(r"\benum\s+(\w+)\s*\{", text):
        body = strip_comments(block_body(text, em.end()))
        m.unparsed += [(em.group(1), s) for s in statements(body) if not re.fullmatch(r"\w+\s*=\s*-?\d+\s*(?:\[[^\]]*\])?", s)]
        values = re.findall(r"(\w+)\s*=\s*(-?\d+)", body)
        mem = [x for x, _ in values if not x.endswith("_UNSPECIFIED")]
        own = "_".join(words(em.group(1))).upper() + "_"
        if mem and all(x.startswith(own) and len(x) > len(own) for x in mem): mem = [x[len(own):] for x in mem]
        elif len(mem) > 1 and all("_" in x for x in mem) and len({x.split("_")[0] for x in mem}) == 1: mem = [x.split("_", 1)[1] for x in mem]
        elif len(mem) > 1:
            pre = os.path.commonprefix(mem)
            if "_" in pre and not any(x == pre for x in mem): mem = [x[pre.rindex("_") + 1:] for x in mem]
        enums[em.group(1)] = mem
        spelled = dict(zip((x for x, _ in values if not x.endswith("_UNSPECIFIED")), mem))
        m.enum_tags[qualified(em)] = [(spelled.get(x, x), int(n)) for x, n in values]
    m.enums = enums
    for mm in re.finditer(r"\bmessage\s+(\w+)\s*\{", text):
        body = own_body(block_body(text, mm.end()))
        fs, tags = [], []
        pat = re.compile(r"(?:(?://|/\*)\s*@state\s+(\w+)\s*(?:\*/)?\s*)?(?:(?://[^\n]*\n|/\*(?!\s*@state).*?\*/)\s*)*(repeated\s+|optional\s+)?(map\s*<\s*\w+\s*,\s*[\w.]+\s*>|[\w.]+)\s+(\w+)\s*=\s*(\d+)\s*(?:\[[^\]]*\])?\s*;", re.S)
        for fm in pat.finditer(body):
            st, mod, t, name, num = fm.groups()
            if t in ("reserved", "option", "syntax", "package", "import"): continue
            entry = re.match(r"map\s*<\s*\w+\s*,\s*([\w.]+)", t)
            ty = Ty("map", inner=proto_ty(entry.group(1), enums)) if entry else proto_ty(t, enums)
            if mod and mod.strip() == "repeated": ty = Ty("array", inner=ty)
            fs.append(Field(camel(name), ty, optional=bool(mod and mod.strip() == "optional"), state=st, extra={"snake": name}))
            tags.append((name, int(num)))
        m.recs[mm.group(1)] = Rec(mm.group(1), fs, tag="oneof" if re.fullmatch(r"\s*oneof\s+\w+\s*\{[^{}]*\}\s*", strip_comments(body)) else None)
        m.tags[qualified(mm)] = tags
        read = {name for name, _ in tags}
        for s in statements(re.sub(r"\boneof\s+\w+\s*\{", ";", strip_comments(body))):
            found = re.search(r"(\w+)\s*=\s*\d+\s*(?:\[[^\]]*\])?$", s)
            if not s.startswith(("reserved", "option")) and not (found and found.group(1) in read): m.unparsed.append((mm.group(1), s))
    return m


# ------------------------------------------------------------------ GraphQL
GQL_SCALAR = {"JSON": "json", "String": "string", "ID": "string", "Float": "number", "Int": "integer", "UInt32": "integer", "UInt64": "integer", "Int64": "integer", "Long": "integer", "Boolean": "boolean"}


def gql_ty(t, enums):
    t = t.strip()
    optional = not t.endswith("!")
    t = t.rstrip("!")
    if t.startswith("["):
        inner, _ = gql_ty(t[1:-1], enums)
        return Ty("array", inner=inner), optional
    if t in GQL_SCALAR: return Ty(GQL_SCALAR[t]), optional
    if t in enums: return Ty("enum", members=enums[t], name=t), optional
    return Ty("ref", name=t), optional


def parse_graphql(path):
    text = open(path, encoding="utf-8").read()
    text = re.sub(r"(^|\n)\s*#[^\n]*", r"\1", text)
    m = Module()
    enums = {}
    for em in re.finditer(r"\benum\s+(\w+)\s*\{([^}]*)\}", text):
        enums[em.group(1)] = em.group(2).split()
    m.enums = enums
    m.scalars = set(re.findall(r"^\s*scalar\s+(\w+)", text, re.M))
    m.unions = {u.group(1): re.findall(r"\w+", u.group(2)) for u in re.finditer(r"\bunion\s+(\w+)\s*=\s*\|?\s*(\w+(?:\s*\|\s*\w+)*)", text)}
    m.unparsed = []
    for tm in re.finditer(r"\b(?:type|input)\s+(\w+)(?:\s+implements [^{@]+)?(?:\s*@\w+(?:\([^)]*\))?)*\s*\{([^}]*)\}", text):
        fs = []
        field = r"(\w+)\s*(?:\([^)]*\))?\s*:\s*([\[\]\w!]+)\s*((?:@\w+(?:\([^)]*\))?\s*)*)"
        rest = re.sub(r'"""[\s\S]*?"""|"[^"\n]*"(?!\))', "", re.sub(field, "", tm.group(2))).strip(" \n\t,")
        if rest: m.unparsed.append((tm.group(1), rest))
        for fm in re.finditer(field, tm.group(2)):
            ty, opt = gql_ty(fm.group(2), enums)
            sm = re.search(r"@state\(class:\s*(\w+)\)", fm.group(3))
            fs.append(Field(fm.group(1), ty, optional=opt, state=sm.group(1).lower() if sm else None))
        m.recs[tm.group(1)] = Rec(tm.group(1), fs)
    return m


# ------------------------------------------------------------------ comparison
def strict_enum_ok(a, b):
    return a == b


class Shapes:
    """🧱️ One twin of one unit as the structural walk sees it: its records by name, the JSON type names, the twin types the walk consumed and the pairs it compared."""

    def __init__(self, unit, twin, lookup, named, out):
        self.carriers = {}
        self.unit, self.twin, self.lookup, self.named, self.out = unit, twin, lookup, {PREFIX.sub("", n) for n in named}, out
        self.used, self.seen, self.tagged, self.enums, self.declared, self.scalars = set(), set(), {}, {}, set(), set()

    def records(self, name):
        found = self.lookup(name)
        self.used.update(r.name for r in found)
        return found

    def compare(self, jrec, name):
        """⚖️ Compares one JSON shape with the best twin record of that name; None when the record exists."""
        cands = self.records(name)
        if not cands: return f"inline object where {self.twin} has unknown record {name}"
        key = (name, tuple((f.name, f.ty.show(), f.optional) for f in jrec.fields))
        if key in self.seen: return None
        self.seen.add(key)
        out, seen, best = self.out, set(self.seen), None
        for cand in cands:
            self.out, self.seen = [], set(seen)
            compare_type(self.unit, name, jrec, self.twin, cand, self.out, rust_meta=self.twin == "rust", shapes=self)
            if best is None or len(self.out) < len(best[0]): best = (self.out, self.seen)
            if not self.out: break
        self.out, self.seen = out, best[1]
        out.extend(best[0])
        return None

    def wrapped(self, name):
        """🎁️ The one list or map field of a protobuf message that stands for no JSON type of its own."""
        if PREFIX.sub("", name) in self.named: return None
        found = self.lookup(name)
        if len(found) != 1 or len(found[0].fields) != 1 or found[0].fields[0].ty.kind not in ("array", "map"): return None
        self.used.add(found[0].name)
        return found[0].fields[0].ty

    def entry(self, name):
        """🗝️ The value type of a `{key, value}` record that stands for one map entry."""
        found = self.lookup(name)
        if len(found) != 1: return None
        fields = {f.name: f.ty for f in found[0].fields}
        if set(fields) != {"key", "value"} or fields["key"].kind != "string": return None
        self.used.add(found[0].name)
        return fields["value"]


def cmp_field_types(j, o, twin, shapes=None):
    """💬️ Returns a message or None."""
    if j.kind == "unparsed": return f"cannot parse json type `{j.name}`"
    if o.kind == "opaque": return None
    if o.kind == "unparsed": return None if j.kind == "any" else f"cannot parse {twin} type `{o.name}`"
    if o.kind == "record" and j.kind in ("record", "ref", "object"):
        if j.kind != "record": return None if j.kind == "object" else f"cannot compare inline {twin} object with json {j.show()}"
        if [f.name for f in j.rec.fields] != [f.name for f in o.rec.fields]: return f"inline fields json={[f.name for f in j.rec.fields]} {twin}={[f.name for f in o.rec.fields]}"
        return next((f"{a.name}: {found}" for a, b in zip(j.rec.fields, o.rec.fields) if (found := cmp_field_types(a.ty, b.ty, twin, shapes))), None)
    if shapes and twin == "proto" and o.kind == "ref" and j.kind in ("array", "map"):
        wrapped = shapes.wrapped(o.name)
        if wrapped is not None: return cmp_field_types(j, wrapped, twin, shapes)
    if twin in ("proto", "graphql") and (o.kind == "json" or (twin == "proto" and o.kind == "string" and j.kind in ("array", "ref", "map", "record")) or (twin == "graphql" and o.kind == "string" and j.kind == "ref")): return None
    if twin == "ts" and j.kind == "integer" and o.kind == "number": return None
    if j.kind == "any" or o.kind == "any": return None
    if j.kind == "scalars" and o.kind == "ref" and shapes and twin == "proto":
        choice = shapes.lookup(o.name)
        if len(choice) == 1 and choice[0].tag == "oneof":
            shapes.used.add(choice[0].name)
            kinds = sorted(f.ty.kind for f in choice[0].fields)
            return None if kinds == j.members else f"type json={j.members} proto oneof={kinds}"
    if j.kind == "union" and o.kind == "ref":
        variants = shapes.tagged.get(o.name) if shapes else None
        if variants is None: return f"cannot read {twin} type `{o.name}` as the tagged enum of the inline union"
        compare_tagged(shapes, o.name, j.rec, variants)
        return None
    if j.kind == "record":
        if o.kind == "ref" and o.name not in OPAQUE_RECORDS:
            return shapes.compare(j.rec, o.name) if shapes else f"untyped json object where {twin} has record {o.name}"
        if o.kind == "ref" or o.kind == "object": return None
        return f"type json=object {twin}={o.show()}"
    if j.kind == "map":
        if o.kind == "map": return cmp_field_types(j.inner, o.inner, twin, shapes)
        value = shapes.entry(o.inner.name) if shapes and twin in ("proto", "graphql") and o.kind == "array" and o.inner and o.inner.kind == "ref" else None
        if value is not None: return cmp_field_types(j.inner, value, twin, shapes)
        if o.kind == "ref": return None if o.name in OPAQUE_RECORDS else f"json map where {twin} has record {o.name}"
        return f"type json={j.show()} {twin}={o.show()}"
    if j.kind == "object":
        if o.kind == "ref" and o.name not in OPAQUE_RECORDS: return f"untyped json object where {twin} has record {o.name}"
        return None
    if j.kind == "array" and o.kind == "array":
        if o.size is not None and j.size != o.size: return f"fixed length json={j.size} {twin}={o.size}"
        if j.inner and o.inner: return cmp_field_types(j.inner, o.inner, twin, shapes)
        return None
    if j.kind == "enum" and o.kind == "enum":
        if j.members != o.members:
            if sorted(j.members) == sorted(o.members): return f"enum order json={j.members} {twin}={o.members}"
            if [norm_member(x) for x in j.members] == [norm_member(x) for x in o.members] and twin in ("rust", "ts"): return f"enum spelling json={j.members} {twin}={o.members}"
            if [norm_member(x) for x in j.members] == [norm_member(x) for x in o.members]: return None
            return f"enum members json={j.members} {twin}={o.members}"
        return None
    if j.kind == "enum" and o.kind in ("string", "ref"):
        if twin in ("rust",) and o.kind == "ref": return f"unresolved enum type {o.name} (json enum {j.members})"
        if o.kind == "string": return None if twin in ("proto", "graphql") else f"json enum {j.members} vs {twin} string"
        members = shapes.enums.get(o.name) if shapes else None
        if members is None and twin == "graphql" and o.name in shapes.scalars and any(not re.fullmatch(r"[_A-Za-z]\w*", str(x), re.A) for x in j.members): return None
        if members is None: return f"cannot read {twin} type `{o.name}` as an enum (json enum {j.members})"
        return cmp_field_types(j, Ty("enum", members=members, name=o.name), twin, shapes)
    if j.kind == "string" and o.kind == "enum": return None
    if j.kind == "ref" and o.kind == "ref":
        carried = shapes is not None and shapes.carriers.get(j.name) == o.name
        return None if carried or PREFIX.sub("", j.name) == PREFIX.sub("", o.name) else f"ref json={j.name} {twin}={o.name}"
    if j.kind == "ref" and o.kind == "enum": return None
    if j.kind == "enum" and o.kind == "ref": return None
    if j.kind != o.kind:
        if j.kind == "number" and o.kind == "integer" and twin in ("graphql",): return f"type json={j.show()} {twin}={o.show()}"
        return f"type json={j.show()} {twin}={o.show()}"
    return None


def compare_type(unit, tname, jrec, twin, trec, out, check_state=True, rust_meta=None, shapes=None):
    jn = [f.name for f in jrec.fields if not (twin in ("proto", "graphql") and not re.match(r"[A-Za-z_]", f.name))]
    if twin == "proto": trec = Rec(trec.name, [Field(f.extra["snake"] if f.name not in jn and f.extra.get("snake") in jn else f.name, f.ty, f.optional, f.state, f.extra) for f in trec.fields])
    tn = [f.name for f in trec.fields]
    base = f"{unit} {tname} [{twin}]"
    if jn != tn:
        miss = [x for x in jn if x not in tn]
        extra = [x for x in tn if x not in jn]
        if miss or extra:
            out.append((base, "fields", f"json-only={miss} {twin}-only={extra}"))
        else:
            out.append((base, "order", f"json={jn} {twin}={tn}"))
    tmap = {f.name: f for f in trec.fields}
    for f in jrec.fields:
        o = tmap.get(f.name)
        if not o: continue
        msg = cmp_field_types(f.ty, o.ty, twin, shapes)
        if msg: out.append((base, "type", f"{f.name}: {msg}"))
        defaulted = "default" in f.extra.get("schema", {}) and not f.extra["required"] and not f.extra["nullable"] and not o.optional and (twin != "rust" or o.extra.get("defaulted"))
        if f.optional != o.optional and not defaulted and not (twin == "proto" and o.ty.kind in ("array", "map")):
            if twin == "graphql" and f.ty.kind == "array" and not f.optional: pass
            out.append((base, "optional", f"{f.name}: json optional={f.optional} {twin} optional={o.optional}"))
        if f.ty.kind == "integer" and rust_meta and twin == "rust":
            b = f.extra.get("bounds")
            rt = o.extra.get("rust")
            if rt in INT_BOUNDS and not bounds_within(b, INT_BOUNDS[rt]):
                out.append((base, "bounds", f"{f.name}: json bounds={b} rust {rt}={INT_BOUNDS[rt]}"))
        if check_state and f.state and o.state and norm_member(f.state) != norm_member(o.state):
            out.append((base, "state", f"{f.name}: json={f.state} {twin}={o.state}"))
        elif check_state and f.state and twin in ("rust", "ts", "proto", "graphql") and o.state is None and twin != "ts":
            pass


def bounds_within(b, limit):
    lo, hi = b if b else (None, None)
    if lo is None or lo < limit[0]: return False
    if limit[1] is not None and (hi is None or hi > limit[1]): return False
    return True


def walk_files(root, keep, skip=SKIP_PARTS):
    for r, ds, fs in os.walk(root):
        ds[:] = sorted(x for x in ds if x not in skip)
        yield from (os.path.join(r, f) for f in sorted(fs) if keep(f))


def stated_tags(root):
    """🔖️ The field and enum numbers TypeScript states: the `tags` of the fixture a protobufjs test compares with a looked-up message or enum."""
    for path in walk_files(root, lambda f: f.endswith(".ts"), {"node_modules", "target", "🗑️generated"}):
        text = open(path, encoding="utf-8").read()
        if "protobufjs" not in text or not re.search(r"\.tags\b", text): continue
        fixtures = dict(re.findall(r'import\s+(\w+)\s+from\s+"(\.[^"]+\.json)"', text))
        used = re.findall(r"Object\.entries\((\w+)\.tags\)", text)
        looked = re.findall(r'lookup(Type|Enum)\("([\w.]+)"\)', text)
        kind = "Enum" if re.search(r"\.values\[", text) else "Type"
        names = [n.split(".")[-1] for k, n in looked if k == kind]
        if len(used) != 1 or used[0] not in fixtures or len(names) != 1: yield path, None, None, None
        else: yield path, kind, names[0], json.load(open(os.path.join(os.path.dirname(path), fixtures[used[0]]), encoding="utf-8"))["tags"]


def check_numbering(root, label, out):
    """🔢️ Protobuf numbers of one artifact: unique and valid inside a declaration, one meaning per number across every `.proto` that declares it, and equal wherever the schema annotations or TypeScript tests state them."""
    declared = {}
    for path in walk_files(root, lambda f: f == "🛰️.proto"):
        rel = os.path.relpath(path, root)
        module = parse_proto(path)
        for kind, table in (("Type", module.tags), ("Enum", module.enum_tags)):
            for name, rows in table.items():
                where = f"{label} {name} [proto]"
                numbers = [n for _, n in rows]
                double = sorted({n for n in numbers if numbers.count(n) > 1})
                if double: out.append((where, "numbering", f"{rel}: number used twice: " + "; ".join(f"{n}={[f for f, x in rows if x == n]}" for n in double)))
                wrong = [(f, n) for f, n in rows if kind == "Type" and not (0 < n < 19000 or 19999 < n < 2 ** 29)]
                if wrong: out.append((where, "numbering", f"{rel}: invalid field numbers {wrong}"))
                for field, number in rows: declared.setdefault((kind, name), {}).setdefault((norm_member(field), number), rel)
    for (kind, name), rows in declared.items():
        numbers, fields = {}, {}
        for (field, number), rel in rows.items():
            numbers.setdefault(number, []).append((field, rel))
            fields.setdefault(field, []).append((number, rel))
        clashes = [f"number {n} means " + " and ".join(f"{f} ({rel})" for f, rel in found) for n, found in sorted(numbers.items()) if len({rel for _, rel in found}) > 1] + [f"{f} has numbers " + " and ".join(f"{n} ({rel})" for n, rel in found) for f, found in sorted(fields.items()) if len({rel for _, rel in found}) > 1]
        if clashes: out.append((f"{label} {name} [proto]", "numbering", f"{len(clashes)} clash(es): " + "; ".join(clashes[:4])))

    def compare(kind, name, stated, source):
        rows = declared.get((kind, name))
        if rows is None: out.append((f"{label} {name} [proto]", "numbering", f"{source}: states numbers of a {kind.lower()} no .proto declares")); return
        for field, number in stated.items():
            found = sorted(n for f, n in rows if f == norm_member(field))
            if found != [number]: out.append((f"{label} {name} [proto]", "numbering", f"{source}: {field} is {number}, .proto says {found or 'nothing'}"))

    for path in walk_files(root, lambda f: f == "🔣️.json"):
        with open(path, encoding="utf-8") as file: schema = json.load(file)
        if not isinstance(schema, dict): continue
        for name, node in [(schema.get("title"), schema), *(schema.get("$defs") or {}).items()]:
            if not isinstance(node, dict): continue
            for kind, keyword in (("Type", "x-semio-protobuf-field-numbers"), ("Enum", "x-semio-protobuf-enum-numbers")):
                if keyword in node: compare(kind, name, node[keyword], os.path.relpath(path, root))
    for path, kind, name, tags in stated_tags(root):
        source = os.path.relpath(path, root)
        if tags is None: out.append((f"{label} {os.path.basename(path)} [ts]", "unparsed", f"{source}: cannot tell which message or enum its tags belong to"))
        else: compare(kind, name, tags, source)


def artifact_key(folder):
    """🔑️ The `--artifact` name of an artifact folder."""
    return re.sub(r"[^a-z0-9]", "", folder)


def artifact_keys():
    """📇️ Every norm artifact, derived from the folders that hold a standard, so that a new norm is checked without being listed anywhere."""
    arts = os.path.join(NORM, "🗿️artifacts")
    return [artifact_key(a) for a in sorted(os.listdir(arts)) if os.path.isdir(os.path.join(arts, a, "🏅️standards"))]


def unknown_artifacts(names):
    """🚫️ The refusal, in English and German, of `--artifact` names that are no norm artifact, else None: a run that checks nothing must not pass."""
    known = artifact_keys()
    unknown = [n for n in names if n not in known]
    if not unknown: return None
    return f"Unknown artifact: {', '.join(unknown)}. Known artifacts: {', '.join(known)}.\nUnbekanntes Artefakt: {', '.join(unknown)}. Bekannte Artefakte: {', '.join(known)}."


def artifact_roots(artifacts, include_shared):
    roots = []
    arts_dir = os.path.join(NORM, "🗿️artifacts")
    for a in sorted(os.listdir(arts_dir)):
        key = artifact_key(a)
        if key in artifacts: roots.append((key, os.path.join(arts_dir, a)))
    if include_shared:
        for n in sorted(os.listdir(NORM)):
            if n == "🗿️artifacts" or n.startswith(".") or not os.path.isdir(os.path.join(NORM, n)): continue
            roots.append(("shared:" + n, os.path.join(NORM, n)))
    return roots


def discover_units(artifacts, include_shared, facets):
    units = []
    for key, base in artifact_roots(artifacts, include_shared):
        for r, ds, fs in os.walk(base):
            ds[:] = [x for x in ds if x not in SKIP_PARTS]
            if "🔣️.json" not in fs: continue
            twins = [t for t in ("🟦️.ts", "🛰️.proto", "🔗️.graphql") if t in fs]
            leaf_rs = os.path.basename(r) == "🧬️schema" and os.path.exists(os.path.join(os.path.dirname(r), "🦀️.rs")) and "🧬️mutations" in r
            if "🦀️.rs" in fs or leaf_rs: twins.append("🦀️.rs")
            if facets and os.path.basename(r) not in facets and not any(f in r for f in facets): continue
            units.append((key, base, r, twins))
    return units


def rust_exceptions():
    """🕳️ The root's declared exceptions: json types no Rust struct of their name stands for, each with its reason and, where another struct carries it, that struct."""
    path = os.path.join(NORM, "🧪️tests", "🧬️schema-sync", "🕳️rust-exceptions", "🔣️.json")
    if not os.path.exists(path): return {}
    entries = json.load(open(path, encoding="utf-8"))["exceptions"]
    declared = {e["type"]: e for e in entries if str(e.get("reason", "")).strip()}
    if len(declared) != len(entries): raise ValueError(f"{path}: every exception needs a unique type and a reason")
    return declared


def macro_defined(d, name):
    p = os.path.join(d, "🦀️.rs")
    if not os.path.exists(p): return False
    return re.search(r"\b" + re.escape(name) + r"\b", open(p, encoding="utf-8").read()) is not None


def unit_types(d):
    """📦️ The parsed JSON types of one unit, or None for a unit the check does not count (no types or unparsable)."""
    REF_CTX["dir"] = d
    try: return parse_json(os.path.join(d, "🔣️.json"))
    except Exception: return None


def compare_unions(shapes, unions, members):
    """🔀️ Compares every helper type a twin declares for the branches of a union with the branch it is named after, or else the closest one."""
    for name, branches in unions.items():
        helpers = members(name)
        if helpers is None: continue
        shapes.used.add(helpers[0])
        for helper in helpers[1]:
            if PREFIX.sub("", helper) in shapes.named or not shapes.lookup(helper): continue
            spelled = norm_member(PREFIX.sub("", helper))
            titled = sorted((b for b in branches if b.name and spelled.startswith(norm_member(b.name))), key=lambda b: -len(b.name))
            best = None
            for branch in titled[:1] or branches:
                probe, saved = [], (shapes.out, set(shapes.seen))
                shapes.out = probe
                shapes.compare(branch, helper)
                shapes.out, shapes.seen = saved
                if best is None or len(probe) < len(best): best = probe
            shapes.out.extend(best or [])


def compare_tagged(shapes, name, branches, variants):
    """🔀️ Compares every branch of a discriminated union with the variant of the same tag in a twin that spells the union itself (`variants`: tag -> record, None when the twin has no such union)."""
    base = f"{shapes.unit} {name} [{shapes.twin}]"
    tags = [b.tag[1] for b in branches]
    if list(variants) != tags:
        missing, extra = [t for t in tags if t not in variants], [t for t in variants if t not in tags]
        shapes.out.append((base, "variants" if missing or extra else "order", f"json-only={missing} {shapes.twin}-only={extra}" if missing or extra else f"json={tags} {shapes.twin}={list(variants)}"))
    for branch in branches:
        record = variants.get(branch.tag[1])
        if record is not None: compare_type(shapes.unit, f"{name}.{branch.tag[1]}", branch, shapes.twin, record, shapes.out, rust_meta=shapes.twin == "rust", shapes=shapes)


def tagged_unions(unions):
    """🧷️ The unions whose every branch carries a constant under one shared key."""
    return {name: branches for name, branches in unions.items() if all(b.tag for b in branches) and len({b.tag[0] for b in branches}) == 1}


def composed_folders(d):
    """🔗️ The schema folders a unit's GraphQL and protobuf twins compose with: the subset's snapshot and whatever its protobuf files import, transitively."""
    parts = d.split(os.sep)
    folders = [os.sep.join(parts[:parts.index("🧬️schema") + 1] + ["📸️snapshot"])] if "🧬️schema" in parts else []
    todo, seen = [os.path.join(f, "🛰️.proto") for f in [d, *folders]], set()
    while todo:
        path = todo.pop()
        if not os.path.isfile(path): continue
        for name in re.findall(r'^import\s+"([^"]+)"', open(path, encoding="utf-8").read(), re.M):
            target = os.path.normpath(os.path.join(NORM, "..", "..", "..", name))
            if target not in seen: seen.add(target); todo.append(target)
    return [f for f in folders if f != d] + sorted({os.path.dirname(p) for p in seen})


def composed_records(module, d, file, parse, name):
    """📇️ The records of one name in a twin, or else in the first folder it composes with that declares it."""
    for source in [module, *(parse(os.path.join(f, file)) for f in composed_folders(d) if os.path.isfile(os.path.join(f, file)))]:
        found = find_rec(source.recs, name)
        if found: return [found]
    return []


_declared = {}


def declared_twins(base, file, parse):
    """🗃️ The record names and enums that the twins of one artifact and of the shared norm folders declare."""
    key = (base, file)
    if key not in _declared:
        names, enums = set(), {}
        for root in (base, NORM):
            for path in walk_files(root, lambda f: f == file, SKIP_PARTS | ({"🗿️artifacts"} if root == NORM else set())):
                module = parse(path)
                names |= set(module.recs) | set(getattr(module, "unions", {}))
                for name, members in module.enums.items(): enums.setdefault(name, members)
        _declared[key] = names, enums
    return _declared[key]


def composed_enums(module, d, base, file, parse):
    """🔢️ The enums a proto or GraphQL twin sees: its own, else those of the folders it composes with, else those its artifact or the shared norm folders declare."""
    found = dict(declared_twins(base, file, parse)[1])
    for folder in composed_folders(d):
        if os.path.isfile(os.path.join(folder, file)): found.update(parse(os.path.join(folder, file)).enums)
    return {**found, **module.enums}


def walk_twin(shapes, jm, external, module, union_members):
    """🚶️ Compares the types a proto or GraphQL twin declares, including its own copies of referenced types and its union helpers."""
    for n, jr in [*jm.recs.items(), *((n, r) for n, r in external[0].items() if n not in jm.recs)]:
        tr = find_rec(module.recs, n)
        if tr is None:
            if n in jm.recs and jr.fields and n not in shapes.declared and not shapes.lookup(n): shapes.out.append((f"{shapes.unit} {n} [{shapes.twin}]", "missing-type", f"no {shapes.twin} file of the artifact declares this json type"))
            continue
        shapes.used.add(tr.name)
        compare_type(shapes.unit, n, jr, shapes.twin, tr, shapes.out, rust_meta=False, shapes=shapes)
    compare_unions(shapes, {**external[1], **jm.unions}, union_members)


def unread(module, unit, d, twin, out):
    """🚨️ Reports every declaration of one twin file that its parser could not read."""
    for name, text in getattr(module, "unparsed", []):
        out.append((f"{unit} {name} [{twin}]", "unparsed", f"{os.path.relpath(os.path.join(d, TWIN_FILES[twin]), NORM)}: cannot parse `{' '.join(text.split())[:160]}`"))


TWIN_FILES = {"ts": "🟦️.ts", "proto": "🛰️.proto", "graphql": "🔗️.graphql", "rust": "🦀️.rs"}


def declares(path, name):
    return os.path.exists(path) and re.search(r"\b(?:struct|enum|interface|type)\s+" + re.escape(name) + r"\b", strip_comments(open(path, encoding="utf-8").read())) is not None


def name_unread(out, rel):
    """📍️ Files every comparison that met an unreadable type under `unparsed`, naming the file that holds it."""
    for i, (where, category, detail) in enumerate(out):
        found = re.search(r"cannot (?:parse|read|compare inline) (json|rust|ts|proto|graphql)", detail)
        if category == "type" and found: out[i] = (where, "unparsed", f"{rel}/{TWIN_FILES.get(found.group(1), '🔣️.json')}: {detail}")


def check_unit(key, base, d, twins, out, stats):
    rel = os.path.relpath(d, NORM)
    short = key + ":" + re.sub(r"🏅️standards/🔖️1/🪆️subsets/✳️any/?", "", rel.split("/", 2)[-1] if rel.startswith("🗿️artifacts") else rel)
    try: jm = parse_json(os.path.join(d, "🔣️.json"))
    except Exception as e:
        out.append((short, "json", f"unparsable: {e}")); return
    if jm is None:
        raw = json.load(open(os.path.join(d, "🔣️.json"), encoding="utf-8"))
        if "properties" in raw or "$defs" in raw: out.append((short, "unparsed", f"{rel}/🔣️.json: {raw.get('title')} declares types without $schema"))
        return
    stats["units"] += 1
    stats["checked"].add(short)
    REF_CTX["dir"] = d
    jm = parse_json(os.path.join(d, "🔣️.json"))
    wanted, mark = list(jm.recs), len(out)
    reftxt = open(os.path.join(d, "🔣️.json"), encoding="utf-8").read()
    jm.refd = {x.split("/")[-1] for x in re.findall(r'"\$ref":\s*"([^"]+)"', reftxt)}
    known = {PREFIX.sub("", x) for x in jm.recs} | {PREFIX.sub("", x) for x in jm.refd}
    rm = None
    if jm.recs:
        rm = build_rust(d, base, wanted)

        def rust_record(name):
            found = rm.own.get(name) or artifact_index(base)[0].get(name) or shared_index().get(name) or framework_index(name)
            return [Rec(name, rust_fields(c[1], rm.enums)) for c in found]

        shapes = Shapes(short, "rust", rust_record, jm.recs, out)
        shapes.carriers = {n: e["struct"] for n in wanted for e in [stats["exceptions"].get(f"{short} {n}", {})] if "struct" in e}
        def variant_records(variants):
            records = {}
            for wire, fields in variants.items():
                found = rust_record(fields) if isinstance(fields, str) else None
                records[wire] = Rec(wire, rust_fields((fields, False, False), rm.enums)) if not isinstance(fields, str) else found[0] if found else None
            return records

        shapes.tagged = {name: variant_records(variants) for name, variants in rust_tagged([os.path.join(d, ""), base, os.path.join(NORM, "⚖️compliance")]).items()}
        for n in wanted:
            c = rm.cands.get(n)
            owner = (base or os.path.dirname(d)) + os.sep
            if c is not None and "🦀️.rs" not in twins:
                c = [x for x in c if x[1][3] and x[0].startswith(owner)] or None
            if c is None and "🦀️.rs" not in twins:
                declared = stats["exceptions"].get(f"{short} {n}")
                if declared is None:
                    if stats["rust"]: out.append((f"{short} {n} [rust]", "missing-type", "no Rust struct stands for this json type and no exception says why"))
                    continue
                stats["excepted"].add(f"{short} {n}")
                carrier = declared.get("struct")
                if carrier is None: continue
                c = rm.own.get(carrier) or artifact_index(base)[0].get(carrier) or shared_index().get(carrier)
                if c is None:
                    out.append((f"{short} {n} [rust]", "missing-type", f"its exception names Rust struct `{carrier}`, which no file declares")); continue
            if c is None and not jm.recs[n].fields: continue
            if c is None and (os.path.basename(d) == "🔺️diff" or macro_defined(d, n)): stats["macro"] = stats.get("macro", 0) + 1; continue
            if c is None:
                out.append((f"{short} {n} [rust]", "missing-type", "no Rust struct found for json type"))
                continue
            best = None
            for cand in c:
                rec = Rec(n, rust_fields(cand[1], rm.enums))
                probe = []
                jr0 = jm.recs[n]
                jr1 = Rec(n, [f for f in jr0.fields if not (f.name == "mutation" and f.ty.kind == "enum" and len(f.ty.members) == 1)])
                shapes.out, shapes.seen = probe, set()
                compare_type(short, n, jr1, "rust", rec, probe, rust_meta=True, shapes=shapes)
                if best is None or len(probe) < len(best[1]): best = (cand, probe, rec)
                if not probe: break
            out.extend(best[1])
            stats["types"] += 1
            if len(c) > 1 and best[1]: stats["ambiguous"] += 1
        for name, branches in tagged_unions(jm.unions).items():
            variants = shapes.tagged.get(name) or next((v for n, v in shapes.tagged.items() if PREFIX.sub("", n) == PREFIX.sub("", name)), None)
            if variants is None:
                if declares(os.path.join(d, "🦀️.rs"), name): out.append((f"{short} {name} [rust]", "unparsed", f"{rel}/🦀️.rs: cannot read {name} as a tagged enum"))
                continue
            shapes.out, shapes.seen = out, set()
            compare_tagged(shapes, name, branches, variants)
    external = external_types(os.path.join(d, "🔣️.json"))
    if "🟦️.ts" in twins:
        tm = parse_ts(os.path.join(d, "🟦️.ts"))
        known_ts = {**tm.imported, **tm.recs}
        shapes = Shapes(short, "ts", lambda name: [r for r in [find_rec(known_ts, name)] if r], jm.recs, out)
        shapes.enums = tm.aliases
        for n, jr in jm.recs.items():
            tr = find_rec(tm.recs, n) or find_rec(tm.imported, n)
            if tr is None and not jr.fields: continue
            if tr is None and declares(os.path.join(d, "🟦️.ts"), n):
                out.append((f"{short} {n} [ts]", "unparsed", f"{rel}/🟦️.ts: cannot read type {n}")); continue
            if tr is None: out.append((f"{short} {n} [ts]", "missing-type", "no TS interface for json type")); continue
            compare_type(short, n, jr, "ts", tr, out, shapes=shapes)
            if tr.name in tm.broken:
                out.append((f"{short} {n} [ts-reader]", "syntax", "reader has unbalanced parentheses"))
                continue
            rd = tm.readers.get(tr.name)
            if rd is None: continue
            names = [x[0] for x in rd]
            if names != [f.name for f in jr.fields]: out.append((f"{short} {n} [ts-reader]", "fields", f"json={[f.name for f in jr.fields]} reader={names}"))
            else:
                for f, (rn, req, lit, rbd, _raw) in zip(jr.fields, rd):
                    jb = f.extra.get("bounds") if f.ty.kind == "integer" else None
                    want = {k: v for k, v in (("minimum", jb[0]), ("maximum", jb[1])) if v is not None} if jb else None
                    if rbd and f.ty.kind == "integer" and rbd != (want or {}): out.append((f"{short} {n} [ts-reader]", "bounds", f"{f.name}: json bounds={want} reader={rbd}"))
                    if req != f.extra["required"]: out.append((f"{short} {n} [ts-reader]", "missing-accepted" if f.extra["required"] and f.optional else "optional", f"{f.name}: json required={f.extra['required']} nullable={f.optional and f.extra['required']} reader required={req}"))
                    if lit and f.ty.kind == "enum" and lit != f.ty.members: out.append((f"{short} {n} [ts-reader]", "type", f"{f.name}: literal {lit} vs json {f.ty.members}"))
        for name, branches in tagged_unions(jm.unions).items():
            members = tm.unions.get(name) or next((v for n, v in tm.unions.items() if PREFIX.sub("", n) == PREFIX.sub("", name)), None)
            if members is None:
                if declares(os.path.join(d, "🟦️.ts"), name): out.append((f"{short} {name} [ts]", "unparsed", f"{rel}/🟦️.ts: cannot read {name} as a union of object branches"))
                continue
            key, records = branches[0].tag[0], {}
            for fields, names in members:
                whole = list(fields)
                for n in names:
                    found = find_rec(known_ts, n)
                    whole += found.fields if found else []
                literal = next((f.extra["literal"] for f in whole if f.name == key and f.extra.get("literal") is not None), None)
                if literal is not None: records[literal] = Rec(literal, [f for f in whole if f.name != key])
            compare_tagged(shapes, name, branches, records)
        for n in tm.recs:
            if jm.recs and tm.recs[n].origin != "alias" and PREFIX.sub("", n) not in known and n not in jm.recs and n not in ("Empty",): out.append((f"{short} {n} [ts]", "extra-type", "TS interface without json type"))
    if "🛰️.proto" in twins:
        pm = parse_proto(os.path.join(d, "🛰️.proto"))
        unread(pm, short, d, "proto", out)
        shapes = Shapes(short, "proto", lambda name: composed_records(pm, d, "🛰️.proto", parse_proto, name), [*jm.recs, *external[0]], out)

        def proto_members(name):
            union = find_rec(pm.recs, name)
            return (union.name, [t.name for t in (f.ty.inner if f.ty.kind == "array" else f.ty for f in union.fields) if t.kind == "ref"]) if union else None

        shapes.enums = composed_enums(pm, d, base, "🛰️.proto", parse_proto)
        shapes.declared = declared_twins(base, "🛰️.proto", parse_proto)[0]
        walk_twin(shapes, jm, external, pm, proto_members)
        for n in pm.recs:
            if n not in shapes.used and jm.recs and "🧬️mutations" not in d.replace("🧬️mutations/", "/x/", 0).split("🧬️schema")[-1] and PREFIX.sub("", n) not in known and n not in jm.recs and n != "Empty": out.append((f"{short} {n} [proto]", "extra-type", "proto message without json type"))
    if "🔗️.graphql" in twins:
        gm = parse_graphql(os.path.join(d, "🔗️.graphql"))
        unread(gm, short, d, "graphql", out)
        shapes = Shapes(short, "graphql", lambda name: composed_records(gm, d, "🔗️.graphql", parse_graphql, name), [*jm.recs, *external[0]], out)

        def graphql_members(name):
            union = next((n for n in gm.unions if PREFIX.sub("", n) == PREFIX.sub("", name)), None)
            return (union, gm.unions[union]) if union else None

        shapes.enums = composed_enums(gm, d, base, "🔗️.graphql", parse_graphql)
        shapes.scalars = gm.scalars
        shapes.declared = declared_twins(base, "🔗️.graphql", parse_graphql)[0]
        walk_twin(shapes, jm, external, gm, graphql_members)
        for n in gm.recs:
            if n not in shapes.used and jm.recs and PREFIX.sub("", n) not in known and n not in jm.recs: out.append((f"{short} {n} [graphql]", "extra-type", "graphql type without json type"))
    found = out[mark:]
    name_unread(found, rel)
    out[mark:] = found


def main(argv):
    arts, facets, limit, summary, jout, shared, shared_only, listing = [], [], 60, False, None, True, False, False
    i = 0
    while i < len(argv):
        a = argv[i]
        if a == "--artifact": arts.append(argv[i + 1]); i += 1
        elif a == "--facet": facets.append(argv[i + 1]); i += 1
        elif a == "--limit": limit = int(argv[i + 1]); i += 1
        elif a == "--json": jout = argv[i + 1]; i += 1
        elif a == "--summary": summary = True
        elif a == "--shared-only": shared_only = True
        elif a == "--list": listing = True
        elif a == "--no-shared": shared = False
        elif a == "--root":
            global NORM
            NORM = argv[i + 1]; i += 1
        else:
            print(f"Unknown argument: {a}\nUnbekanntes Argument: {a}", file=sys.stderr)
            return 2
        i += 1
    refusal = unknown_artifacts(arts)
    if refusal:
        print(refusal, file=sys.stderr)
        return 2
    selected = [] if shared_only else arts or artifact_keys()
    units = discover_units(selected, shared, facets)
    if listing:
        counts = dict.fromkeys(selected, 0)
        for key, _, d, _ in units:
            if unit_types(d) is not None: counts[key] = counts.get(key, 0) + 1
        print(json.dumps(counts))
        return 0
    out, stats = [], {"units": 0, "types": 0, "ambiguous": 0, "checked": set(), "excepted": set(), "exceptions": rust_exceptions(), "rust": bool(rust_files(NORM))}
    for u in units: check_unit(*u, out, stats)
    if not facets:
        for key, root in artifact_roots(selected, shared): check_numbering(root, key, out)
    complete = shared and not (arts or shared_only or facets)
    for name in stats["exceptions"]:
        if name not in stats["excepted"] and (complete or name.split(" ", 1)[0] in stats["checked"]):
            out.append((f"{name} [rust]", "stale-exception", "the declared exception is not needed: the type is gone, renamed or has a Rust struct"))
    by = {}
    for base, cat, msg in out: by.setdefault(cat, 0); by[cat] += 1
    print(f"units checked={stats['units']} rust types={stats['types']} excepted from Rust={len(stats['excepted'])} mismatches={len(out)} by category={by}")
    if not summary:
        for base, cat, msg in out[: limit if limit else None]: print(f"{cat:13} {base}: {msg[:400]}")
        if limit and len(out) > limit: print(f"... {len(out) - limit} more (use --limit 0)")
    if jout: json.dump([{"where": b, "category": c, "detail": m} for b, c, m in out], open(jout, "w"), ensure_ascii=False, indent=1)
    return 1 if out else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
