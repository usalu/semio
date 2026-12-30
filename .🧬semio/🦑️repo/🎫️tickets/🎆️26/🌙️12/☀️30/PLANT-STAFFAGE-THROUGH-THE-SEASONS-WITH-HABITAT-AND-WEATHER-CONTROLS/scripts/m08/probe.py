"""🔎️ Lists the solids of a plant per scale by material, kind and id stem, and the drawn shapes of the 1:50 elevation by material, region and id stem: probe.py <asset>"""
import json, re, sys, collections
S = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation/"
a = json.load(open(S + sys.argv[1] + "/🔣️.json"))["asset"]
stem = lambda i: re.sub(r"[-.]?\d+", "#", i)
print("dimensions", a["dimensions"])
print("bones", len(a["rig"]["bones"]), [b["id"] for b in a["rig"]["bones"]][:60])
print("thermal", [(r["id"], r["kind"], r["material"]) for r in a["thermal"]["regions"]])
for s, v in a["volumes"].items():
    if v["status"] != "authored": print(s, v["status"]); continue
    c = collections.Counter((b["material"], b["kind"], stem(b["id"])) for b in v["body"])
    print("1:" + s, len(v["body"]))
    for k, n in sorted(c.items()): print("   ", n, *k)
reps = a["representations"]
print(type(reps), list(reps.keys()) if isinstance(reps, dict) else [list(r.keys()) for r in reps[:2]])
