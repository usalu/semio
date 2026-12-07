import hashlib, json, sys, copy
root, out = sys.argv[1], sys.argv[2]
A = root + "/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission"
NOTES = {"description", "title", "$comment"}

def canon(v):
    if isinstance(v, list):
        return "[" + ",".join(canon(i) for i in v) + "]"
    if isinstance(v, dict):
        items = sorted((k, i) for k, i in v.items() if not (k in NOTES and isinstance(i, str)))
        return "{" + ",".join(json.dumps(k, ensure_ascii=False) + ":" + canon(i) for k, i in items) + "}"
    return json.dumps(v, ensure_ascii=False)

def digest(doc):
    names = doc["definitions"]["WireProtocolV1"]["const"]
    return hashlib.sha256(canon({n: doc["definitions"][n] for n in names}).encode("utf8")).hexdigest()

base = {"title": "fixture", "definitions": {
    "WireProtocolV1": {"description": "wire", "const": ["Path", "VerdictV1"]},
    "Path": {"type": "string", "maxLength": 256},
    "VerdictV1": {"type": "object", "required": ["v", "ok"], "properties": {"v": {"const": 1}, "ok": {"type": "boolean"}, "description": {"type": "string", "description": "a property named description"}}},
    "Policy": {"const": {"floorBytes": 1}},
    "Messages": {"const": {"hello": "Grüße"}}}}
def edit(f):
    d = copy.deepcopy(base); f(d); return d
def setp(d, a, b, v): d["definitions"][a][b] = v
cases = [
 ("identical", lambda d: None),
 ("key-order", lambda d: d["definitions"].__setitem__("VerdictV1", dict(reversed(list(d["definitions"]["VerdictV1"].items()))))),
 ("policy-edit", lambda d: d["definitions"]["Policy"]["const"].__setitem__("floorBytes", 2)),
 ("message-edit", lambda d: d["definitions"]["Messages"]["const"].__setitem__("hello", "Hi")),
 ("annotation-edit", lambda d: (d.__setitem__("title", "other"), d["definitions"]["VerdictV1"].__setitem__("description", "prose"), d["definitions"]["WireProtocolV1"].__setitem__("description", "other"))),
 ("wire-field-added", lambda d: d["definitions"]["VerdictV1"]["properties"].__setitem__("zz", {"type": "string"})),
 ("wire-bound-changed", lambda d: d["definitions"]["Path"].__setitem__("maxLength", 255)),
 ("property-named-description-changed", lambda d: d["definitions"]["VerdictV1"]["properties"].__setitem__("description", {"type": "number"})),
 ("wire-set-narrowed", lambda d: d["definitions"]["WireProtocolV1"].__setitem__("const", ["Path"])),
]
rows = []
for name, f in cases:
    d = edit(f); rows.append({"name": name, "document": d, "digest": digest(d), "sameAsBase": digest(d) == digest(base)})
live = digest(json.load(open(A + "/🧬️schema/🔣️.json", encoding="utf8")))
def toml(p): return "[package]\nname = \"x\"\n" + ("[package.metadata.semio.admission]\nprotocol = \"%s\"\n" % p if p else "")
manifests = [
 {"name": "declares-running", "manifest": toml("1" * 64), "outcome": "ok"},
 {"name": "declares-other", "manifest": toml("2" * 64), "outcome": "differs"},
 {"name": "declares-none", "manifest": toml(None), "outcome": "undeclared"},
 {"name": "declares-malformed", "manifest": toml("XYZ"), "outcome": "undeclared"},
 {"name": "unreadable", "manifest": None, "outcome": "unavailable"},
]
json.dump({"running": "1" * 64, "digests": rows, "manifests": manifests}, open(out, "w", encoding="utf8"), ensure_ascii=False, indent=1)
print(live)
