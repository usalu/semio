import json, os, re, sys
root = "✏️s/🔌️plugins/📕️norm/🗿️artifacts"
ex = {"⚖️en1990":"🏢️high-consequence-office","🏛️en1992":"🛢️liquid-retaining-fem-anchor","🔩️en1993":"🔩️high-strength-connection","🧩️en1994":"🌉️composite-bridge-girder","🪨️en1996":"🧱️loadbearing-wall","🪵️en1995":"🌉️glulam-footbridge","🪶️en1999":"🏠️aluminium-roof-purlin","🫨️en1998":"🏢️seismic-rc-frame"}
only = sys.argv[1] if len(sys.argv) > 1 else None
def refs(v, depth=0, out=None):
    out = [] if out is None else out
    if isinstance(v, dict):
        for k, c in v.items():
            if isinstance(c, str) and (k == "id" and depth <= 1 or k.endswith("Id") or k.endswith("_id")):
                out.append(c)
            else: refs(c, depth+1, out)
    elif isinstance(v, list):
        for c in v: refs(c, depth+1, out)
    return out
for a, e in ex.items():
    if only and only not in a: continue
    base = f"{root}/{a}/🏅️standards/🔖️1/🪆️subsets/✳️any"
    dsl = open(f"{base}/🖼️assets/{e}/{e}/🗣️.dsl.semio").read()
    toks = set(re.findall(r'[^\s\[\]{}=]+', dsl))
    mdir = f"{base}/🧪️tests/🧫️fixtures/🧬️mutations"
    print("####", a)
    for leaf in sorted(os.listdir(mdir)):
        p = f"{mdir}/{leaf}/✅apply/🔣️.mutation.json"
        if not os.path.exists(p): continue
        m = json.load(open(p))
        ids = [i for i in refs(m) if i]
        if ids and all(i in toks for i in ids) and not leaf.startswith(("➕","➖")):
            print(leaf, json.dumps(m, separators=(",", ":")))
