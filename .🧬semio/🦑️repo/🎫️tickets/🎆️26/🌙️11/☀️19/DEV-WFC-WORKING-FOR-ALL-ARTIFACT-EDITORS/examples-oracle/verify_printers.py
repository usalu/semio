"""Every existing asset must come out byte-identical when read and printed again."""

import base64, glob, os, sys
import dsl, printers

ROOT = sys.argv[1]
for path in sorted(glob.glob(os.path.join(ROOT, "*", "🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/*/🖼️assets/*/🗣️.dsl.semio"))):
    source = open(path, encoding="utf-8").read()
    d = dsl.read(path)
    kind = source.split()[1].split(".")[1]
    if kind == "bitmap":
        out = printers.bitmap(dict(seed=d["seed"], input_width=d["input-width"], input_height=d["input-height"], pixels=base64.b64decode(d["input-pixels"]), width=d["output-width"], height=d["output-height"], periodic=d["output-periodic"], n=d["pattern-size"], symmetry=d["symmetry"], periodic_input=d["periodic-input"], ground=d.get("ground"), palette=[(p["r"], p["g"], p["b"]) for p in d["palette"]], pinned=[(p["x"], p["y"], p["color"]) for p in d["pinned"]]))
    elif kind == "grid3d":
        out = printers.grid3d(dict(seed=d["seed"], width=d["width"], height=d["height"], depth=d["depth"], periodic=[d["periodic-x"], d["periodic-y"], d["periodic-z"]], sizes_x=d["cell-sizes-x"], sizes_y=d["cell-sizes-y"], sizes_z=d["cell-sizes-z"],
              tiles=[dict(id=t["id"], label=t["label"], weight=t["weight"], positions=t["media"]["positions"], indices=t["media"]["indices"], color=(t["media"]["color"]["r"], *[t["media"]["color"][k] for k in "gba"]) if isinstance(t["media"]["color"], dict) else None) for t in d["tiles"]],
              rules=[(r["id"], r["tile-a-id"], r["tile-b-id"], r["direction"], r["allowed"]) for r in d["rules"]], pinned=[(p["x"], p["y"], p["z"], p["tile-id"]) for p in d["pinned"]], masked=[(p["x"], p["y"], p["z"]) for p in d.get("masked", [])]))
    else:
        out = printers.wfc3d(dict(seed=d["seed"], slots=d["slots"] and [dict(s, restricted=s["restricted"] or []) for s in d["slots"]], edges=[(e["id"], e["from-slot-id"], e["to-slot-id"], e["relation"]) for e in d["edges"]],
              tiles=[dict(id=t["id"], label=t["label"], weight=t["weight"], positions=t["media"]["positions"], indices=t["media"]["indices"], color=tuple(t["media"]["color"][k] for k in "rgba")) for t in d["tiles"]],
              rules=[(r["id"], r["tile-a-id"], r["tile-b-id"], r["relation"], r["allowed"]) for r in d["rules"]]))
    print("IDENTICAL" if out == source else "DIFFERS", os.path.basename(os.path.dirname(path)))
    if out != source:
        import difflib
        print("\n".join(list(difflib.unified_diff(source.split("\n"), out.split("\n"), lineterm=""))[:14])[:900])
