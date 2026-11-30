"""Quick python-only check of the style-schema vectors (schema verdicts), independent of the repo test runner."""
import copy, json, pathlib, subprocess, sys, tempfile
S = pathlib.Path(sys.argv[1])
V = json.loads((S / "🧫️fixtures/🎭️style-schema/🔣️.json").read_text(encoding="utf8"))
def load(p): return json.loads((S / "🧫️fixtures/🎭️style-schema" / p).read_text(encoding="utf8"))
bases = {k: load(v) for k, v in V["bases"].items()}
def step(node, seg):
    if isinstance(node, list):
        if seg == "-": return len(node)
        if seg.startswith("id="): return next(i for i, x in enumerate(node) if x["id"] == seg[3:])
        return int(seg)
    return seg
def patch(doc, ops):
    root = copy.deepcopy(doc)
    for op in ops:
        segs = op["path"].split("/")[1:]
        node = root
        for s in segs[:-1]: node = node[step(node, s)]
        k = step(node, segs[-1])
        if op["op"] == "remove": del node[k]
        elif op["op"] == "add" and isinstance(node, list): node.insert(k, copy.deepcopy(op["value"]))
        else: node[k] = copy.deepcopy(op["value"])
    return root
TARGET = {"style": "StyleDocument", "rendition": "RenditionDocument", "asset": "main:AssetDocument", "manifest": "main:Manifest"}
cases, expected = [], {}
for t in TARGET:
    for c in V.get(t, []):
        d = patch(bases[t], c["patch"]); d = d["manifest"] if t == "manifest" else d
        n = f"{t}: {c['name']}"; cases.append({"name": n, "target": TARGET[t], "document": d}); expected[n] = c["schemaValid"]
job = {"schemas": {"main": str(S / "🧬️schema/🔣️.json"), "style": str(S / "🧬️schema/🎭️style/🔣️.json")}, "cases": cases}
f = pathlib.Path(sys.argv[2]); f.write_text(json.dumps(job), encoding="utf8")
out = json.loads(subprocess.check_output(["uv", "run", "--quiet", "--project", str(S / "🧪️tests/🧰️support/🐍️oracles"), "--locked", "--only-group", "schema", "python", "-I", str(S / "🧪️tests/🎭️style-schema/🐍️.py"), str(f)], env={**__import__("os").environ, "UV_PROJECT_ENVIRONMENT": str(pathlib.Path.home() / "Library/Caches/semio/staffage-oracles/schema")}))
bad = [(n, out[n]) for n in expected if out[n]["valid"] != expected[n]]
print(len(expected), "cases;", len(bad), "disagree")
for b in bad: print(b)
