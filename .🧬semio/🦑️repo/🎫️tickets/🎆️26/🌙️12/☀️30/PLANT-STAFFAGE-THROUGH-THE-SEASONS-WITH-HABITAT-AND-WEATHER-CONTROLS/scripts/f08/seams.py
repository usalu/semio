"""🪡️ Lists where the end of a stage differs from the begin of the next (share, size, material of every tissue and part), around the whole year, courses of any length: seams.py <asset>…"""
import json, sys
V = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation/"
ends = lambda c: (c, c) if not isinstance(c, list) else (c[0], c[-1])
for asset in sys.argv[1:]:
    season = json.load(open(V + asset + "/🍂️season/🔣️.json"))["season"]
    stages = season["stages"]
    print("==", asset)
    for i, now in enumerate(stages):
        nxt = stages[(i + 1) % len(stages)]
        for group in ("tissues", "parts"):
            for key in sorted(set(now[group]) | set(nxt[group])):
                a, b = now[group].get(key), nxt[group].get(key)
                absent = {"share": 0, "size": 1} if group == "parts" else {"share": 1, "size": 1}
                a, b = a or absent, b or absent
                share = (ends(a["share"])[1], ends(b["share"])[0])
                size = (ends(a["size"])[1], ends(b["size"])[0])
                mat = (ends(a.get("material"))[1], ends(b.get("material"))[0])
                shown = share[0] > 0 and share[1] > 0
                notes = []
                if abs(share[0] - share[1]) > 0.011: notes.append(f"share {share[0]}→{share[1]}")
                if shown and abs(size[0] - size[1]) > 0.011: notes.append(f"size {size[0]}→{size[1]}")
                if shown and mat[0] != mat[1]: notes.append(f"material {mat[0]}→{mat[1]}")
                if notes: print(f"  {now['stage']} → {nxt['stage']}: {group[:-1]} {key}: " + ", ".join(notes))
