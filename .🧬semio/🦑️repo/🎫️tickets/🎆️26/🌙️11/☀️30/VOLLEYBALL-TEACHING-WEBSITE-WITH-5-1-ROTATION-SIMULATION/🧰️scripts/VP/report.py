"""📝️ Writes the clip contract table of 📝️asset-volleyball-player.md from the measured motion report of the generator and the saved asset.
python3 report.py <motion-report.json> <asset.json>   prints the markdown tables"""
import json, sys
r = json.load(open(sys.argv[1]))["clips"]
a = json.load(open(sys.argv[2]))["asset"]
f = lambda x: "%g" % x
print("| Clip | Duration s | Loop | Keys | Release s (anchor) | Take-off s | Landing s | Ball contact s (on to off) | Contact anchor | Forward m | Height m | Left m | Hip at end (forward, left) m |")
print("|---|---|---|---|---|---|---|---|---|---|---|---|---|")
for cid, c in r.items():
    fl = [x for x in c["flights"] if x[1] - x[0] > 0.2]
    rel = [b for b in c["ball"] if b["fromS"] == 0]
    con = [b for b in c["ball"] if b["fromS"] > 0]
    row = [f"`{cid}`", f(c["durationS"]), "yes" if c["loop"] else "no", str(c["keys"]), f"{f(rel[0]['toS'])} (`{rel[0]['anchors'][0]}`)" if rel else "–", f(fl[0][0]) if fl else "–", f(fl[0][1]) if fl else "–"]
    if con:
        b = con[0]; an = b["anchors"][0]; p = b["at"][an]["from"]
        row += [f"{f(b['fromS'])} to {f(b['toS'])}", f"`{an}`", "%.2f" % p[0], "%.2f" % p[1], "%.2f" % p[2]]
    else:
        row += ["–"] * 5
    row.append("%.2f, %.2f" % (c["endHip"][0], c["endHip"][2]))
    print("| " + " | ".join(row) + " |")
print()
print("| Clip | Planted foot slide mm | Below floor mm | Hand off target mm (worst key) | Peak hand speed m/s |")
print("|---|---|---|---|---|")
for cid, c in r.items():
    print(f"| `{cid}` | {c['plant']['slideM']*1000:.0f} | {c['plant']['sinkM']*1000:.0f} | {c['armErrorM']*1000:.0f} | {c['maxHandSpeedMS']} |")
print()
print("| Anchor | Bone | Kind | x, y, z m (bone frame) | Meaning |")
print("|---|---|---|---|---|")
for x in a["anchors"]:
    print(f"| `{x['id']}` | `{x['bone']}` | {x['kind']} | {x['x']:.3f}, {x['y']:.3f}, {x.get('z', 0):.3f} | {x['title']['en']} |")
