import json, glob, os, re, collections
B = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions"
acts = {}; ints = {}; typ = {}; md = {}
for p in glob.glob(B + "/*/🔣️modelDefinition.json"): md[os.path.basename(os.path.dirname(p))] = json.load(open(p, encoding="utf-8"))
for p in glob.glob(B + "/*/🎬️actions/*.json"): d = json.load(open(p, encoding="utf-8")); acts[d["id"]] = (p, d)
for p in glob.glob(B + "/*/🕹️interactions/*.json"): d = json.load(open(p, encoding="utf-8")); ints[d["id"]] = (p, d)
for p in glob.glob(B + "/*/🗂️typologies/*/🔣️typology.json"): d = json.load(open(p, encoding="utf-8")); typ[d["id"]] = (p, d)
la = {a for _, (p, d) in typ.items() for a in d.get("actions", [])}
li = {a for _, (p, d) in typ.items() for a in d.get("interactions", [])}
ua = sorted(set(acts) - la); ui = sorted(set(ints) - li)
print(len(ua), "actions unlisted"); print(len(ui), "interactions unlisted")
refs = collections.defaultdict(list)
ALL = {}
for p in glob.glob(B + "/**/*.json", recursive=True):
    ALL[p] = open(p, encoding="utf-8").read()
for i in ua + ui:
    pat = re.compile(r'"%s"' % re.escape(i))
    for p, s in ALL.items():
        if pat.search(s) and p != (acts.get(i) or ints.get(i))[0] and not ("🗂️typologies" in p and False): refs[i].append(os.path.relpath(p, B))
src = {}
for root in ["/Users/ueli/Documents/semio/✏️s/🔌️plugins/📐️cad", "/Users/ueli/Documents/semio/✏️s/🔨️modules/🌐️spatial-kernel"]:
    for dp, dn, fn in os.walk(root):
        dn[:] = [d for d in dn if d not in ("node_modules", "target", "dist", "🏷️assets")]
        for f in fn:
            if f.endswith((".ts", ".rs", ".tsx")) and "/🧪️tests/" not in dp:
                src[os.path.join(dp, f)] = open(os.path.join(dp, f), encoding="utf-8", errors="ignore").read()
def code_refs(i): return sum(1 for s in src.values() if '"%s"' % i in s)
for kind, lst, dd in (("ACTION", ua, acts), ("INTERACTION", ui, ints)):
    for i in lst:
        r = refs[i]
        print(kind, i, "| json-refs:", len(r), "| code-files:", code_refs(i), "|", os.path.relpath(dd[i][0], B).split("/")[0], "|", sorted(set(x.split("/")[-1] for x in r))[:3])
