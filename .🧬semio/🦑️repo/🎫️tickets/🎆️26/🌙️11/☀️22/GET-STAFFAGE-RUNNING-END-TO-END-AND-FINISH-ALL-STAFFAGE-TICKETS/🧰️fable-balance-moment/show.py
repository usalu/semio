"""🔎️ Prints what the moment rule reads of an asset: structure supports, contact anchors, and per clip the contacts, phases, loads and key layout. show.py <asset id> [<clip id>]"""
import json, sys, glob
root = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"
path = glob.glob(f"{root}/*/{sys.argv[1]}/🔣️.json")[0]
a = json.load(open(path))["asset"]
print(path.split("catalog/")[1], "mass", sum(b.get("massKg", 0) for b in a["rig"]["bones"]))
print("structure", json.dumps({k: v for k, v in a["structure"].items() if k != "assumptions"})[:600])
print("bones", [(b["id"], b.get("parent"), b["joint"].get("type"), b.get("massKg")) for b in a["rig"]["bones"]][:40])
for x in a["anchors"]:
    if x.get("kind") in ("contact", "support", "grip", "load") or x.get("support"):
        print("  anchor", {k: v for k, v in x.items() if k != "title"})
for p in a["poses"]:
    print("  pose", p["id"], "contacts", p.get("contacts"), "loads", json.dumps(p.get("loads"))[:300], "root", p.get("root"), p.get("ground"))
for c in a["clips"]:
    if len(sys.argv) > 2 and c["id"] != sys.argv[2]: continue
    print("clip", c["id"], c["durationS"], "loop", c.get("loop"), c.get("rootMotion"), c.get("advanceM"), "keys", len(c["keys"]), "t", [k["t"] for k in c["keys"]][:40])
    print("   desc", c["description"]["en"][:500])
    print("   contacts", c.get("contacts"))
    print("   phases", [(p["id"], p["fromS"], p["toS"], p.get("ballistic"), p.get("kind")) for p in c.get("phases", [])])
    print("   tracks", [(t["target"], t.get("ease"), [(k["t"], k["v"]) for k in t["keys"]]) for t in c.get("tracks", [])][:8])
    for k in c["keys"][: (400 if len(sys.argv) > 2 else 3)]:
        print("   key", json.dumps(k)[:700 if len(sys.argv) > 2 else 400])
