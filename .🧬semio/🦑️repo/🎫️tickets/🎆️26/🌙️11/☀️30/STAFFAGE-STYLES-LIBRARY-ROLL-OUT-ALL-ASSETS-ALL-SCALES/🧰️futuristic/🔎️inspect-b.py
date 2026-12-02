"""🔎️ Prints the rig, materials, poses, clips and per-scale realistic summary of one asset: python3 🔎️inspect-b.py <category/slug> [--bones] [--shapes <scale> <view>] [--solids <scale>]"""
import json, sys
from pathlib import Path

S = Path(__file__).resolve().parents[8] / "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"
folder = sys.argv[1]
a = json.loads((S / folder / "🔣️.json").read_text(encoding="utf-8"))["asset"]
print("keys", list(a.keys()))
print("id", a["id"], "dims", json.dumps(a.get("dimensions"), ensure_ascii=False)[:400])
print("materials", [m["id"] for m in a["materials"]])
print("poses", [p["id"] for p in a.get("poses", [])])
print("clips", [c["id"] for c in a.get("clips", [])])
print("bones", len(a["rig"]["bones"]))
if "--bones" in sys.argv:
    for b in a["rig"]["bones"]:
        print("  ", json.dumps(b, ensure_ascii=False))
for k, r in a["representations"].items():
    g = r["geometry"]
    print("rep", k, r.get("validRange"), {v: len(g[v]) for v in g}, "bones", sorted({s["bone"] for v in g for s in g[v]}))
for k, v in a["volumes"].items():
    print("vol", k, list(v.keys()), len(v["body"]), "bones", sorted({s["bone"] for s in v["body"]}))
if "--shapes" in sys.argv:
    i = sys.argv.index("--shapes")
    for s in a["representations"][sys.argv[i + 1]]["geometry"][sys.argv[i + 2]]:
        print("  ", json.dumps(s, ensure_ascii=False)[:600])
if "--solids" in sys.argv:
    i = sys.argv.index("--solids")
    for s in a["volumes"][sys.argv[i + 1]]["body"]:
        print("  ", json.dumps(s, ensure_ascii=False)[:600])
