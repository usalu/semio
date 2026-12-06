"""Read-only verification of the asset fixes: JSON parses, ids unique, references resolve, German present, listing wired, embedded Rust paths exist."""
import json, glob, os, re, collections
P = "/Users/ueli/Documents/semio/✏️s/"
S = P + "🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/"
B = S + "📚️examples/🖼️assets/🏗️modelDefinitions/"
bad = []
n = 0
for dp, dn, fn in os.walk(P + "🔌️plugins/📐️cad"):
    dn[:] = [d for d in dn if d not in ("node_modules", "target")]
    for f in fn:
        if f.endswith(".json"):
            n += 1
            try: json.load(open(os.path.join(dp, f), encoding="utf-8"))
            except Exception as e: bad.append(("parse", dp, f))
print("json files", n)
ids = [json.load(open(p, encoding="utf-8"))["id"] for p in glob.glob(B + "*/🏷️attributeDefinitions/*.json")]
print("attribute ids", len(ids), "unique", len(set(ids)))
if len(ids) != len(set(ids)): bad.append(("attribute-duplicates",))
tid = collections.Counter()
for p in glob.glob(B + "*/🔀️transformations/*/*.json"):
    d = json.load(open(p, encoding="utf-8")); md = json.load(open(os.path.join(B, p[len(B):].split("/")[0], "🔣️modelDefinition.json"), encoding="utf-8"))["id"]
    tid[md + "." + d["id"]] += 1
print("qualified transformation ids", len(tid), "duplicates", [k for k, v in tid.items() if v > 1])
acts = {}; ints = {}; typ = []
for p in glob.glob(B + "*/🎬️actions/*.json"): acts[json.load(open(p, encoding="utf-8"))["id"]] = p
for p in glob.glob(B + "*/🕹️interactions/*.json"): ints[json.load(open(p, encoding="utf-8"))["id"]] = p
for p in glob.glob(B + "*/🗂️typologies/*/🔣️typology.json"): typ.append(json.load(open(p, encoding="utf-8")))
for t in typ:
    for a in t["actions"]:
        if a not in acts: bad.append(("typology action missing", t["id"], a))
    for i in t["interactions"]:
        if i not in ints: bad.append(("typology interaction missing", t["id"], i))
    if not t["actions"] or not t["interactions"]: bad.append(("typology needs >=1 action and >=1 interaction", t["id"]))
raw = "".join(open(p, encoding="utf-8").read() for p in glob.glob(B + "*/🕹️interactions/*.json"))
for c in set(re.findall(r'"action": "(command\.[A-Za-z]+)"', raw)):
    if c not in acts: bad.append(("command without definition", c))
print("typologies", len(typ), "unlisted actions", len(set(acts) - {a for t in typ for a in t["actions"]}), "unlisted interactions", len(set(ints) - {i for t in typ for i in t["interactions"]}))
for rs in glob.glob(S + "✏️editor/🗂️catalog/*/🦀️.rs"):
    for m in re.finditer(r'include_str!\("([^"]+)"\)', open(rs, encoding="utf-8").read()):
        if not os.path.exists(os.path.normpath(os.path.join(os.path.dirname(rs), m.group(1)))): bad.append(("include_str missing", rs, m.group(1)[-60:]))
emb = "".join(open(rs, encoding="utf-8").read() for rs in glob.glob(S + "✏️editor/🗂️catalog/*/🦀️.rs"))
folders = glob.glob(B + "*/🗂️typologies/*/")
print("typology folders", len(folders), "embedded", sum(1 for f in folders if "/" + os.path.basename(f.rstrip("/")) + "/🔣️typology.json" in emb))
m = json.load(open(P + "🔌️plugins/📐️cad/🗿️artifacts/📐️cad/📚️examples/⚙️machine/🔣️.json", encoding="utf-8"))
plain = sum(1 for x in m["machines"] for y in [x] + x["edges"] if isinstance(y.get("label"), str))
print("machines", len(m["machines"]), "plain labels", plain)
for t in ("📸️snapshot", "🔺️diff", "💡️inferences", "🧬️mutations"):
    j = json.load(open(S + "🚪️io/📝️text/" + t + "/🔣️.json", encoding="utf-8")); assert "de" in j["x-semio-ui"]["label"], t
print("BAD", bad)
