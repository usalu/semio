import json, sys, importlib.util
R = "/Users/ueli/Documents/semio"
spec = importlib.util.spec_from_file_location("scan", R + "/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/schema-drift-scan-lib.py")
d = json.load(open(sys.argv[1]))
def liveNames(p):
    names = {}
    def walk(n, path=""):
        if isinstance(n, dict):
            for k, v in n.items():
                if k == "properties" and isinstance(v, dict):
                    for pk in v: names.setdefault(("prop", pk), []).append(f"{path}/properties/{pk}")
                if k in ("definitions", "$defs") and isinstance(v, dict):
                    for dk in v: names.setdefault(("def", dk), []).append(f"{path}/{k}/{dk}")
                if k == "enum" and isinstance(v, list):
                    for e in v: names.setdefault(("enum", json.dumps(e)), []).append(f"{path}/enum")
                walk(v, f"{path}/{k}")
        elif isinstance(n, list):
            for i, v in enumerate(n): walk(v, f"{path}/{i}")
    walk(json.load(open(R + "/" + p)))
    return names
for p, e in d.items():
    names = liveNames(p)
    seen = {}
    for c in e["copies"]:
        for m in c["missing"]:
            seen.setdefault((m["kind"], m["at"], m.get("id")), (c["hlc"], m))
    tops = [k for k in seen if k[0] in ("prop", "def")]
    covered = lambda k: any(t != k and (k[1] + "/").startswith(t[1] + "/") for t in tops)
    print(p, "copies:", len(e["copies"]), [c["hlc"][:13] for c in e["copies"]])
    for k, (h, m) in seen.items():
        if covered(k): continue
        last = k[1].rsplit("/", 1)[1]
        if m["kind"] in ("prop", "def"): other = names.get((m["kind"], last))
        elif m["kind"] == "enum": other = names.get(("enum", k[2]))
        elif m["kind"] == "required": other = names.get(("prop", k[2]))
        else: other = None
        extra = m.get("id") if m["kind"] in ("enum", "required") else (f'{m.get("lostValue")} vs live {m.get("liveValue")}' if m["kind"] in ("loosened", "num") else "")
        print("   ", h[:13], m["kind"], k[1], extra, "| LIVE-ELSEWHERE:" + str(other[:3]) if other else "")
