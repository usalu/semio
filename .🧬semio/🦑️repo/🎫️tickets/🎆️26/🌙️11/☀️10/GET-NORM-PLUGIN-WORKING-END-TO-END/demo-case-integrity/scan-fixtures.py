import json, os, sys, glob
ART = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts"
def ids(o, out):
    if isinstance(o, dict):
        for k, v in o.items():
            if k == "id" and isinstance(v, str): out.add(v)
            else: ids(v, out)
    elif isinstance(o, list):
        for v in o: ids(v, out)
def refs(o, depth, out, intro):
    if isinstance(o, dict):
        for k, v in o.items():
            if isinstance(v, str):
                if k == "id" and depth == 0: out.append((k, v))
                elif k == "id": intro.add(v)
                elif k not in ("newId",) and (k.endswith("Id") or k.endswith("_id")): out.append((k, v))
            else: refs(v, depth + 1, out, intro)
    elif isinstance(o, list):
        for v in o: refs(v, depth + 1, out, intro)
tot = {}
for art in sorted(os.listdir(ART)):
    d = os.path.join(ART, art)
    if not os.path.isdir(d): continue
    cases = glob.glob(d + "/**/🧫️fixtures/🧬️mutations/*/✅apply", recursive=True) + glob.glob(d + "/**/🧬️mutations/*/✅apply", recursive=True)
    cases = sorted(set(cases))
    bad = []; noop = 0; n = 0
    for c in cases:
        try:
            m = json.load(open(c + "/🔣️.mutation.json")); b = json.load(open(c + "/🔣️.before.json")); a = json.load(open(c + "/🔣️.after.json"))
        except Exception as e:
            continue
        n += 1
        known = set(); ids(b, known)
        r = []; intro = set(); refs({k: v for k, v in m.items() if k != "mutation"}, 0, r, intro)
        miss = [(k, v) for k, v in r if v and v not in known and v not in intro]
        if miss: bad.append((os.path.basename(os.path.dirname(c)), miss))
        if a == b: noop += 1
    print(art, "cases", n, "dangling", len(bad), "noop", noop)
    for name, miss in bad[:int(sys.argv[1]) if len(sys.argv) > 1 else 3]:
        print("   ", name, miss)
