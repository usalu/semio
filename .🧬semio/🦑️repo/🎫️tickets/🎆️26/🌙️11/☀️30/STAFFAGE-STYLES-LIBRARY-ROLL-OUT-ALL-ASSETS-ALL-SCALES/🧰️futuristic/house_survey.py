"""🔭 Survey of a realistic house for the futuristic modeller: parts in site metres (ahead, up, left), grouped, terse.

Usage: `python3 house_survey.py <slug> <scale> [filter]` · reads only; see ./house_studio.py
"""
import json, re, subprocess, sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
CATALOG = HERE.parents[7] / "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"
slug, scale = sys.argv[1], sys.argv[2]
only = sys.argv[3] if len(sys.argv) > 3 else ""
folder = "🏠️houses/" + slug
asset = json.loads((CATALOG / folder / "🔣️.json").read_text())["asset"]
out = subprocess.run(["repo", "tools", "exec", "--light", "bun", "--", str(HERE / "🔎️inspect-c.ts"), folder, "--solids", scale, "--frames"], capture_output=True, text=True).stdout
frames, groups, order = {}, {}, []
SKIP = ("plasterboard", "fitout", "screed", "gypsum", "partition", "furniture", "ceramic", "drywall", "joinery", "plaster", "appliance", "insulation", "mineral-wool", "xps", "roof-insulation")
seen = set()
f = lambda n: ("%.2f" % n).rstrip("0").rstrip(".").replace("-0.", "-.").replace("0.", ".", 1) if abs(n) < 1 else ("%.2f" % n).rstrip("0").rstrip(".")
for line in out.splitlines():
    t = line.split()
    if " p " in line and " o " in line and " u " in line:
        i = t.index("o"); frames[t[0]] = [list(map(float, t[j + 1:j + 4])) for j in (i, t.index("u"), t.index("v"), t.index("w"))]
    if line.startswith("   solid"):
        sid, kind, bone, mat, role = t[1:6]
        e = list(map(float, t[7:13]))
        o, u, v, w = frames[bone]
        pts = [[o[a] + u[a] * x + v[a] * y + w[a] * z for a in range(3)] for x in e[0::3] for y in e[1::3] for z in e[2::3]]
        b = [min(p[a] for p in pts) for a in range(3)] + [max(p[a] for p in pts) for a in range(3)]
        if mat in SKIP: continue
        key = (sid if only else re.sub(r"-\d+", "", sid), bone, mat, role)
        if key not in groups:
            groups[key] = [b, 0]; order.append(key)
        g = groups[key]
        g[0] = [min(g[0][a], b[a]) for a in range(3)] + [max(g[0][a + 3], b[a + 3]) for a in range(3)]; g[1] += 1
print("bones", {k: [f(n) for n in v[0]] + ([] if v[1] == [1, 0, 0] else ["u", [f(n) for n in v[1]]]) for k, v in frames.items()})
for key in order:
    if only and only not in " ".join(key):
        continue
    b, n = groups[key]
    print(f"{key[0][:26]:26} {key[1][:9]:9} {key[2][:9]:9} {'x' + str(n) if n > 1 else '':4} x {f(b[0])} {f(b[3])} y {f(b[1])} {f(b[4])} z {f(b[2])} {f(b[5])}")
for s in asset["volumes"][scale]["body"]:
    if only and only not in s["id"]:
        continue
    pre = re.sub(r"-\d+", "", s["id"])
    if s["role"] == "ground" and s["kind"] == "box":
        c, z = s["transform"]["translation"], s["size"]; o = frames[s["bone"]][0]
        print("GROUND", s["id"], s["material"], "x", f(o[0] + c[0] - z[0] / 2), f(o[0] + c[0] + z[0] / 2), "y", f(o[1] + c[1] - z[1] / 2), f(o[1] + c[1] + z[1] / 2), "z", f(o[2] + c[2] - z[2] / 2), f(o[2] + c[2] + z[2] / 2))
    elif s["role"] == "ground":
        g = {k: v for k, v in s.items() if k in ("kind", "plane", "from", "to", "size", "transform", "profile", "holes")}
        print("GROUND", s["id"], s["bone"], s["material"], json.dumps(g, separators=(",", ":"))[:330])
    if pre in seen: continue
    seen.add(pre)
    if s["kind"] in ("loft", "capsule") and ("pipe" in s["id"] or "rail" in s["id"] or "arch" in s["id"] or only):
        o = frames[s["bone"]]
        w = lambda p: [f(o[0][a] + o[1][a] * p[0] + o[2][a] * p[1] + o[3][a] * p[2]) for a in range(3)]
        path = [w(q["at"]) for q in s["sections"]] if s["kind"] == "loft" else [w(s["p0"]), w(s["p1"])]
        r = s["sections"][0].get("rx") if s["kind"] == "loft" else s["r0"]
        print("PATH", s["id"], s["bone"], s["material"], "r", r, " ".join(",".join(p) for p in path)[:900])
