"""🛠️ The bench of futuristic worker c: every part of a futuristic figure is written once by hand in the rest frame of its bone and stands as the
same solid in the 3D body and in the three drawings (a prism, slab or bar as an `extruded` placement, a faceted limb as a `revolved` one), so the
2D and the 3D of a scale are one figure in every pose. A rendition is one script of literal numbers per asset: `python3 <slug>.py`.
See ../🎚️futuristic-scale-rules.md and ../🧑‍🎨️rollout-brief.md.
"""
import glob, json, math, os, subprocess
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[7]
CATALOG = ROOT / "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"
TONES = {"hull-deep": 0.14, "hull": 0.26, "hull-lift": 0.42, "visor": 0.5, "holo": 0.6, "cyan": 0.86, "magenta": 0.62, "glow": 0.97}
ROLES = {"hull-deep": "body", "hull": "body", "hull-lift": "body", "visor": "glazing", "holo": "glazing", "cyan": "detail", "magenta": "detail", "glow": "detail"}
DIM = {"hull-lift": "hull", "hull": "hull-deep"}
PENS = {50: (0.13, 0.09), 100: (0.11, 0.08), 200: (0.09, 0.07), 500: (0.08, 0.06)}
T = math.tan(math.pi / 8)


def r4(n):
    return round(n, 4) + 0.0


def box(x0, y0, x1, y1, c=0.0):
    """⬢️ A rectangle with 45° chamfers; `c` is one size or the four corners lower-left, lower-right, upper-right, upper-left."""
    a, b, d, e = (c, c, c, c) if isinstance(c, (int, float)) else c
    out = []
    out += [[x0, y0 + a], [x0 + a, y0]] if a > 0 else [[x0, y0]]
    out += [[x1 - b, y0], [x1, y0 + b]] if b > 0 else [[x1, y0]]
    out += [[x1, y1 - d], [x1 - d, y1]] if d > 0 else [[x1, y1]]
    out += [[x0 + e, y1], [x0, y1 - e]] if e > 0 else [[x0, y1]]
    return out


def octa(cx, cy, r, ry=None):
    """⯃️ An octagon about a centre with the flat-to-flat half widths `r` and `ry`."""
    ry = r if ry is None else ry
    return [[cx + r, cy - ry * T], [cx + r, cy + ry * T], [cx + r * T, cy + ry], [cx - r * T, cy + ry], [cx - r, cy + ry * T], [cx - r, cy - ry * T], [cx - r * T, cy - ry], [cx + r * T, cy - ry]]


def sym(half):
    """🔷️ A half outline (second coordinate ≥ 0) closed with its mirror image across the first axis."""
    return [list(p) for p in half] + [[p[0], -p[1]] for p in reversed(half)]


class Sheet:
    """📄️ One scale of one figure: the parts of its body and of its three drawings."""

    def __init__(self, fig, scale, dim=True):
        self.fig, self.scale, self.dim = fig, scale, dim
        self.geometry = {"elevation": [], "front": [], "plan": []}
        self.body = []
        self.lo, self.hi = [math.inf] * 3, [-math.inf] * 3
        self.texts = None

    def world(self, bone, p):
        f = self.fig.frames[bone]
        return [f["o"][i] + f["u"][i] * p[0] + f["v"][i] * p[1] + f["w"][i] * p[2] for i in range(3)]

    def _order(self, bone, corners, lift, grow=True):
        pts = [self.world(bone, c) for c in corners]
        if grow:
            for a in range(3):
                self.lo[a] = min(self.lo[a], min(p[a] for p in pts))
                self.hi[a] = max(self.hi[a], max(p[a] for p in pts))
        e, f, p = lift if isinstance(lift, (list, tuple)) else (lift, lift, lift)
        return {"elevation": round(30 - 10 * min(q[2] for q in pts) + 0.02 * e, 4), "front": round(30 + 10 * max(q[0] for q in pts) + 0.02 * f, 4), "plan": round(30 + 10 * max(q[1] for q in pts) + 0.02 * p, 4)}

    def _mat(self, bone, swatch, mat):
        m = mat or self.fig.bone_mat.get(bone) or self.fig.mats[swatch]
        if m not in self.fig.materials:
            raise ValueError(f"unknown material {m}")
        return m

    def _solid(self, bone, sid, swatch, mat, role, geometry):
        if any(s["id"] == sid for s in self.body):
            raise ValueError(f"duplicate solid {sid}")
        if bone not in self.fig.frames:
            raise ValueError(f"unknown bone {bone}")
        self.body.append({"id": sid, "bone": bone, "material": self._mat(bone, swatch, mat), "role": role or ROLES[swatch], "tone": TONES[swatch], "swatch": swatch, **geometry})

    def _shape(self, bone, sid, swatch, role, order, geometry, views="efp", far=None, hatch=None, filled=True):
        body, detail = (0.04, 0.03) if self.scale == 500 and self.fig.asset['category'] == 'humans' else PENS[self.scale]
        role = role or ROLES[swatch]
        for view in ("elevation", "front", "plan"):
            if view[0] not in views:
                continue
            sw = swatch
            if view == "elevation" and self.dim and (bone.endswith("-l") if far is None else far):
                sw = DIM.get(swatch, swatch)
            pen = {"penMm": body} if role == "body" else {"penMm": detail} if role in ("detail", "glazing") else {}
            self.geometry[view].append({"id": sid, "bone": bone, "role": role, "z": order[view], "filled": filled, "tone": TONES[sw], "swatch": sw, **pen, **({"hatch": hatch} if hatch else {}), **geometry})

    def plate(self, bone, sid, swatch, prof, w0, w1, lift=0, mat=None, role=None, far=None, hatch=None, views="efp", solid=True):
        """🛡️ A plate cut in the plane of its bone (u along the bone, v its normal) and pushed across from `w0` to `w1` (bone-local, left is +)."""
        prof = [[r4(a), r4(b)] for a, b in prof]
        order = self._order(bone, [[a, b, w] for a, b in prof for w in (w0, w1)], lift)
        if solid:
            self._solid(bone, sid, swatch, mat, role, {"kind": "extrude", "plane": "xy", "profile": prof, "from": r4(w0), "to": r4(w1)})
        oz = self.fig.frames[bone]["o"][2]
        self._shape(bone, sid, swatch, role, order, {"kind": "poly", "points": prof, "closed": True, "solid": {"kind": "extruded", "sweep": "w", "z0": r4(oz + w0), "z1": r4(oz + w1)}}, views, far, hatch)
        return self

    def slab(self, bone, sid, swatch, prof, v0, v1, lift=0, mat=None, role=None, far=None, hatch=None, views="efp"):
        """🛡️ A plate cut across its bone (u along the bone, w lateral) and pushed along the normal from `v0` to `v1`."""
        prof = [[r4(a), r4(b)] for a, b in prof]
        order = self._order(bone, [[a, v, b] for a, b in prof for v in (v0, v1)], lift)
        self._solid(bone, sid, swatch, mat, role, {"kind": "extrude", "plane": "zx", "profile": [[b, a] for a, b in prof], "from": r4(v0), "to": r4(v1)})
        self._shape(bone, sid, swatch, role, order, {"kind": "poly", "points": prof, "closed": True, "solid": {"kind": "extruded", "sweep": "v", "z0": r4(v0), "z1": r4(v1)}}, views, far, hatch)
        return self

    def bar(self, bone, sid, swatch, prof, u0, u1, lift=0, mat=None, role=None, far=None, views="efp"):
        """📏️ A prism along its bone: the section (v, w) pushed from `u0` to `u1`."""
        prof = [[r4(a), r4(b)] for a, b in prof]
        order = self._order(bone, [[u, a, b] for a, b in prof for u in (u0, u1)], lift)
        self._solid(bone, sid, swatch, mat, role, {"kind": "extrude", "plane": "yz", "profile": prof, "from": r4(u0), "to": r4(u1)})
        self._shape(bone, sid, swatch, role, order, {"kind": "poly", "points": prof, "closed": True, "solid": {"kind": "extruded", "sweep": "u", "z0": r4(u0), "z1": r4(u1)}}, views, far)
        return self

    def tube(self, bone, sid, swatch, prof, ls=1.0, lift=0, mat=None, role=None, far=None, views="efp", at=(0, 0)):
        """🦾️ A faceted shell about the axis of its bone (or a parallel through `at` = (v, w) of an upright sagittal bone): `prof` is (u, half width) from joint to tip, the body octagonal segments, `ls` the lateral flattening."""
        prof = [[r4(a), r4(b)] for a, b in prof]
        cv, cw = at
        frame = self.fig.frames[bone]
        if (cv or cw) and (abs(frame["w"][2] - 1) > 1e-6 or abs(frame["u"][1]) < 1e-6):
            raise ValueError(f"{sid}: an offset axis needs a sagittal bone that does not lie level")
        slide = cv * frame["v"][1] / frame["u"][1] if cv else 0
        order = self._order(bone, [[a, cv + sv * b, cw] for a, b in prof for sv in (-1, 1)] + [[a, cv, cw + sw * b * ls] for a, b in prof for sw in (-1, 1)], lift)
        for i in range(len(prof) - 1):
            (u0, r0), (u1, r1) = prof[i], prof[i + 1]
            if u1 <= u0:
                raise ValueError(f"{sid}: profile must advance along the bone")
            big = max(r0, r1)
            taper = {} if abs(r0 - r1) < 1e-9 else {"taperTo": [r4(r0 / big), r4(r1 / big)]}
            self._solid(bone, sid if i == 0 else f"{sid}-{i}", swatch, mat, role, {"kind": "extrude", "plane": "yz", "profile": [[r4(a), r4(b)] for a, b in octa(cv, cw, big, big * ls)], "from": u0, "to": u1, **taper})
        half = [[prof[0][0], r4(cv)]] + [[a, r4(cv + b)] for a, b in prof] + [[prof[-1][0], r4(cv)]]
        self._shape(bone, sid, swatch, role, order, {"kind": "poly", "points": half, "closed": True, "solid": {"kind": "revolved", "axisBone": bone, "axis": "u", "axisX": r4(cv * frame["v"][0] - slide * frame["u"][0]), "axisZ": r4(cw), "mirror": True, **({} if ls == 1 else {"lateralScale": ls})}}, views, far)
        return self

    def ring(self, bone, sid, swatch, c, outer, inner, w0, w1, lift=0, mat=None, role=None, far=False):
        """⭕️ A light ring about the lateral axis of its bone through `c` (u, v): a true circle, the one round form of the style."""
        order = self._order(bone, [[c[0] + a, c[1] + b, w] for a in (-outer, outer) for b in (-outer, outer) for w in (w0, w1)], lift)
        self._solid(bone, sid, swatch, mat, role, {"kind": "revolve", "profile": [[r4(w0), inner], [r4(w0), outer], [r4(w1), outer], [r4(w1), inner], [r4(w0), inner]], "axis": [0, 0, 1], "origin": [r4(c[0]), r4(c[1]), 0]})
        cx, cy = r4(c[0]), r4(c[1])
        circle = lambda r: f"M {r4(cx - r)} {cy} A {r} {r} 0 1 0 {r4(cx + r)} {cy} A {r} {r} 0 1 0 {r4(cx - r)} {cy} Z"
        self._shape(bone, sid, swatch, role, order, {"kind": "path", "d": f"{circle(outer)} {circle(inner)}"}, "e", far)
        oz = self.fig.frames[bone]["o"][2]
        self._shape(bone, sid, swatch, role, order, {"kind": "ellipse", "cx": cx, "cy": cy, "rx": outer, "ry": outer, "solid": {"kind": "extruded", "sweep": "w", "z0": r4(oz + w0), "z1": r4(oz + w1)}}, "fp", far)
        return self

    def ground(self, bone, sid, swatch, x0, y0, x1, y1, w0, w1, lines=(), mat=None):
        """🧱️ A piece of the setting (a wall the figure leans on): a ground solid, drawn as an outline with light seams at the heights `lines`, outside the envelope like every ground shape."""
        self._solid(bone, sid, swatch, mat, "ground", {"kind": "extrude", "plane": "xy", "profile": box(x0, y0, x1, y1), "from": w0, "to": w1})
        views = {"elevation": (x0, y0, x1, y1), "front": (w0, y0, w1, y1), "plan": (x0, w0, x1, w1)}
        for view, (a0, b0, a1, b1) in views.items():
            self.geometry[view].append({"id": sid, "bone": bone, "role": "ground", "z": 0.1, "filled": False, "tone": TONES[swatch], "swatch": swatch, "kind": "poly", "points": box(a0, b0, a1, b1), "closed": True})
            if view != "plan":
                for i, y in enumerate(lines):
                    self.geometry[view].append({"id": f"{sid}-seam-{i}", "bone": bone, "role": "ground", "z": 0.2, "filled": False, "tone": TONES["cyan"], "swatch": "cyan", "kind": "poly", "points": [[a0, y], [a1, y]], "closed": False})
        return self

    def raw3(self, solid):
        self.body.append(solid)
        return self

    def decide(self, **texts):
        """🪧️ The decisions of the scale: essence, proportions, simplified, omitted, each (en, de)."""
        self.texts = {k: {"en": v[0], "de": v[1]} for k, v in texts.items()}
        return self

    def envelope(self):
        real = self.fig.bounds[str(self.scale)]
        out = []
        for a, name in enumerate(("ahead", "up", "left")):
            extent = real[a + 3] - real[a]
            d = max(abs(self.lo[a] - real[a]), abs(self.hi[a] - real[a + 3])) / extent
            out.append(f"{name} {self.lo[a]:.3f}..{self.hi[a]:.3f} (real {real[a]:.3f}..{real[a + 3]:.3f}) {d * 100:.1f}%{' !' if d > 0.06 else ''}")
        return " | ".join(out)


class Fig:
    """🎨️ One asset in the futuristic style, every scale drawn and modelled by hand."""

    def __init__(self, folder, mats, bone_mat=None):
        self.folder, self.mats, self.bone_mat = folder, mats, bone_mat or {}
        self.asset = json.loads((CATALOG / folder / "🔣️.json").read_text(encoding="utf-8"))["asset"]
        self.materials = {m["id"] for m in self.asset["materials"]}
        bun = sorted(glob.glob(os.path.expanduser("~/Library/Caches/semio/runtimes/bun/*/bun")) + glob.glob(os.path.expanduser("~/.cache/semio/runtimes/bun/*/bun")))[0]
        dump = json.loads(subprocess.run([bun, str(HERE / "🔎️inspect-c.ts"), folder, "--json"], capture_output=True, text=True, check=True).stdout)
        self.frames, self.bounds = dump["frames"], dump["bounds"]
        self.sheets = {}

    def at(self, scale, dim=True):
        self.sheets[scale] = Sheet(self, scale, dim)
        return self.sheets[scale]

    def sag(self, bone, pts):
        """🧭️ Side-elevation points of the rest pose (ahead, up) restated in the plane of a bone (u, v)."""
        f = self.frames[bone]
        return [[(x - f["o"][0]) * f["u"][0] + (y - f["o"][1]) * f["u"][1], (x - f["o"][0]) * f["v"][0] + (y - f["o"][1]) * f["v"][1]] for x, y in pts]

    def write(self, notes):
        """💾️ Writes the scales of this figure into its rendition file; scales it does not draw keep their content."""
        file = CATALOG / self.folder / "🎭️styles" / "futuristic" / "🔣️.json"
        doc = json.loads(file.read_text(encoding="utf-8")) if file.exists() else {"$schema": "../../../../../🧬️schema/🎭️style/🔣️.json", "version": "semio.staffage-style/v1", "rendition": {"asset": self.asset["id"], "style": "futuristic", "provenance": {"author": "semio staffage atelier (futuristic)", "method": "handcrafted", "created": "2026-11-30", "notes": {"en": notes[0], "de": notes[1]}}, "representations": {}, "volumes": {}}}
        r = doc["rendition"]
        for scale, sheet in self.sheets.items():
            real = self.asset["representations"][str(scale)]
            if real["status"] == "authored":
                bones = {s["bone"] for v in real["geometry"].values() for s in v}
                alien = sorted({s["bone"] for v in sheet.geometry.values() for s in v} - bones)
                if alien:
                    print(f"  note 1:{scale}: bones the realistic scale does not use: {alien}")
                r["representations"][str(scale)] = {"status": "authored", "denominator": scale, "validRange": real["validRange"], "geometry": sheet.geometry, "decisions": sheet.texts}
            r["volumes"][str(scale)] = {"status": "authored", "denominator": scale, "body": sheet.body, "decisions": sheet.texts}
            if scale == 500 and self.asset["category"] == "humans":
                r["volumes"]["500"]["outlineMm"] = 0.04
            print(f"1:{scale} shapes {'/'.join(str(len(sheet.geometry[v])) for v in ('elevation', 'front', 'plan'))} solids {len(sheet.body)} | {sheet.envelope()}")
        line = lambda v: json.dumps(v, ensure_ascii=False)
        rows = lambda items, pad: "[\n" + ",\n".join(pad + line(s) for s in items) + "\n" + pad[2:] + "]"
        decided = lambda d: "{\n" + ",\n".join(f'          "{k}": {line(d[k])}' for k in ("essence", "proportions", "simplified", "omitted")) + "\n        }"
        keys = [s for s in ("50", "100", "200", "500") if s in r["representations"]]
        rep = lambda v: f'{{\n        "status": "authored",\n        "denominator": {v["denominator"]},\n        "validRange": {line(v["validRange"])},\n        "geometry": {{\n          "elevation": {rows(v["geometry"]["elevation"], "            ")},\n          "front": {rows(v["geometry"]["front"], "            ")},\n          "plan": {rows(v["geometry"]["plan"], "            ")}\n        }},\n        "decisions": {decided(v["decisions"])}\n      }}'
        outline = lambda v: '\n        "outlineMm": ' + line(v["outlineMm"]) + ',' if "outlineMm" in v else ''
        vol = lambda v: f'{{\n        "status": "authored",\n        "denominator": {v["denominator"]},{outline(v)}\n        "body": {rows(v["body"], "          ")},\n        "decisions": {decided(v["decisions"])}\n      }}'
        text = "{\n" + f'  "$schema": {line(doc["$schema"])},\n  "version": {line(doc["version"])},\n  "rendition": {{\n    "asset": {line(r["asset"])},\n    "style": "futuristic",\n    "provenance": {line(r["provenance"])},\n    "representations": {{\n' + ",\n".join(f'      "{s}": {rep(r["representations"][s])}' for s in keys) + "\n    },\n    \"volumes\": {\n" + ",\n".join(f'      "{s}": {vol(r["volumes"][s])}' for s in ("50","100","200","500") if s in r["volumes"]) + "\n    }\n  }\n}\n"
        json.loads(text)
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text(text, encoding="utf-8")
        print("wrote", file.relative_to(CATALOG))
