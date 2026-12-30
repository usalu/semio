"""✏️ Lists the drawn shapes of a plant per scale and viewpoint by role, material, region and id stem: shapes.py <asset>"""
import json, re, sys, collections
S = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation/"
a = json.load(open(S + sys.argv[1] + "/🔣️.json"))["asset"]
stem = lambda i: re.sub(r"\d+", "#", i)
for s, rep in a["representations"].items():
    g = rep.get("geometry")
    if not g: print(s, rep.get("status")); continue
    for view, shapes in (g.items() if isinstance(g, dict) else []):
        if not isinstance(shapes, list):
            shapes = shapes.get("shapes", []) if isinstance(shapes, dict) else []
        c = collections.Counter((sh.get("role"), sh.get("material"), sh.get("region") or ",".join(sh.get("regions", [])), sh.get("solid") or sh.get("body"), stem(sh["id"])) for sh in shapes)
        print("1:" + s, view, len(shapes))
        if s == "50" and view in ("elevation",):
            for k, n in sorted(c.items(), key=str): print("    ", n, *k)
            print("     keys", sorted({k for sh in shapes for k in sh.keys()}))
