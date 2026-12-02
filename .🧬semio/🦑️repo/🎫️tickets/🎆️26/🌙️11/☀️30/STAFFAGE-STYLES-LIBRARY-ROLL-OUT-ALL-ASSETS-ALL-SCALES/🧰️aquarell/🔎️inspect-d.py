"""🔬 Compact study of a human asset for aquarell worker d: python3 🔎️inspect-d.py <slug> frames|girth <scale>|ruler. `frames` prints rest and default-pose frames of the non-finger bones, `girth` the extent of every realistic solid in the frame of its bone (a size guide, never geometry), `ruler` the realistic boxes."""
import json, sys, os
HERE = os.path.dirname(os.path.abspath(__file__))
S = os.path.normpath(os.path.join(HERE, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans"))
slug, mode, *rest = sys.argv[1:]
F = json.load(open(f"{HERE}/../🗑️generated/aquarell/frames/{slug}.json"))
f2 = lambda v: "(" + ",".join(f"{c:.2f}" for c in v) + ")"
skip = lambda b: any(k in b for k in ("thumb", "index", "middle", "ring", "little"))
if mode == "frames":
    P = json.load(open(f"{HERE}/../🗑️generated/aquarell/frames/{slug}.pose.json"))["bones"]
    for b, d in F["bones"].items():
        if skip(b): continue
        fr = d["frame"]
        print(f"{b:14} L{d['lengthM']:.3f} rest o{f2(fr['o'])} u{f2(fr['u'])} v{f2(fr['v'])} w{f2(fr['w'])} | pose o{f2(P[b]['o'])} u{f2(P[b]['u'])} v{f2(P[b]['v'])}")
if mode == "ruler":
    for k, r in F["ruler"].items():
        print(k, json.dumps(r)[:600])
    print(sorted(F["materials"]))
if mode == "girth":
    a = json.load(open(f"{S}/{slug}/🔣️.json"))["asset"]
    for s in a["volumes"][rest[0]]["body"]:
        if skip(s["bone"]): continue
        k = s["kind"]; e = ""
        if k == "loft":
            sec = s["sections"]
            e = " ".join(f"[{c['at'][0]:.2f},{c['at'][1]:.2f},{c['at'][2]:.2f}|{c['rx']:.3f},{c['ry']:.3f}]" for c in (sec[0], sec[len(sec)//2], sec[-1])) + f" n{len(sec)}" + (" rot" if "rotation" in sec[0] else "")
        else:
            e = json.dumps({x: s[x] for x in s if x not in ("id", "kind", "bone", "role", "tone", "material", "thermal", "structure")})[:150]
        print(f"{s['id'][:26]:26} {k[:4]} {s['bone']:12} {s.get('material','')[:14]:14} {e}")
