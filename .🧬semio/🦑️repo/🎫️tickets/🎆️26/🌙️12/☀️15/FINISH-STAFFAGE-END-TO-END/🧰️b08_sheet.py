"""🗒️ What every sheet of batch b08 does with its hand-typed drawings: measure, look, write. No geometry lives here.

A sheet `🧰️<slug>.py` states `SLUG`, `real(b)` (the realistic representation object) and `styled(b)` (a dict style -> representation
object) and calls `run`. `python3 <sheet>` measures and rasters a look sheet; `python3 <sheet> write` also writes the catalog files.
"""
import importlib.util
import os
import sys

_spec = importlib.util.spec_from_file_location("b08_kit", os.path.dirname(os.path.abspath(__file__)) + "/🧰️b08_kit.py")
kit = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(kit)

RANGE = {"minDenominator": 350, "maxDenominator": 1000}


def T2(en, de):
    return {"en": en, "de": de}


def representation(pens, geometry, decisions, hatches=()):
    return {"status": "authored", "denominator": 500, "validRange": dict(RANGE), "pens": pens, "hatches": list(hatches), "geometry": geometry, "decisions": decisions}


def rendition(geometry, decisions):
    return {"status": "authored", "denominator": 500, "validRange": dict(RANGE), "geometry": geometry, "decisions": decisions}


class Draw:
    """Collects the shapes of one styled drawing; `pen` is the `penMm` every shape states (None: the pen of the style)."""

    def __init__(self, b, pen=None):
        self.b, self.pen = b, pen
        b.typed = "posed"
        self.geometry = {"elevation": [], "front": [], "plan": []}

    def _add(self, view, shape, swatch, more):
        shape["swatch"] = swatch
        if self.pen is not None and shape["role"] != "ground":
            shape["penMm"] = self.pen
        shape.update(more)
        self.geometry[view].append(shape)

    def poly(self, view, sid, bone, z, tone, swatch, pts, role="body", **more):
        self._add(view, kit.P(self.b, view, sid, bone, z, tone, pts, role), swatch, more)

    def ell(self, view, sid, bone, z, tone, swatch, cx, cy, rx, ry, role="body", **more):
        self._add(view, kit.E(self.b, view, sid, bone, z, tone, cx, cy, rx, ry, role), swatch, more)

    def cap(self, view, sid, bone, z, tone, swatch, x0, y0, x1, y1, r0, r1=None, role="body", **more):
        self._add(view, kit.C(self.b, view, sid, bone, z, tone, x0, y0, x1, y1, r0, r1, role), swatch, more)

    def wash(self, view, sid, bone, z, tone, swatch, pts, role="body", **more):
        self._add(view, kit.W(self.b, view, sid, bone, z, tone, pts, role), swatch, more)

    def mass(self, sid, bone, tone, swatch, X, Y, Z, forms="rrr", role="body", lift=(0, 0, 0), cut=0.0, sway=None, **more):
        """One mass typed as its extents (metres: X ahead, Y up, Z left), drawn once per view in the form named for that
        view (elevation, front, plan): r rectangle, e ellipse, c capsule along its longer side, h rectangle with corners
        cut by `cut`, w a wash of eight brush points pulled in by the typed `sway` (mm, one per point), - not drawn.
        Paper order follows the eye: nearer masses lie on top; `lift` moves a mass up or down per view."""
        n = sum(len(v) for v in self.geometry.values())
        boxes = {"elevation": (X, Y, 5 - 4 * (Z[0] + Z[1]) / 2), "front": (Z, Y, 5 + 4 * (X[0] + X[1]) / 2), "plan": (X, Z, 5 + 4 * (Y[0] + Y[1]) / 2)}
        for i, view in enumerate(("elevation", "front", "plan")):
            form = forms[i]
            if form == "-":
                continue
            (a0, a1), (b0, b1), z = boxes[view]
            z = round(z + lift[i] + 0.001 * n, 3)
            if form == "r":
                self.poly(view, sid, bone, z, tone, swatch, [[a0, b0], [a1, b0], [a1, b1], [a0, b1]], role, **more)
            elif form == "h":
                c = cut
                self.poly(view, sid, bone, z, tone, swatch, [[a0 + c, b0], [a1 - c, b0], [a1, b0 + c], [a1, b1 - c], [a1 - c, b1], [a0 + c, b1], [a0, b1 - c], [a0, b0 + c]], role, **more)
            elif form == "e":
                self.ell(view, sid, bone, z, tone, swatch, round((a0 + a1) / 2, 4), round((b0 + b1) / 2, 4), round((a1 - a0) / 2, 4), round((b1 - b0) / 2, 4), role, **more)
            elif form == "c":
                if a1 - a0 >= b1 - b0:
                    r = (b1 - b0) / 2
                    self.cap(view, sid, bone, z, tone, swatch, round(a0 + r, 4), round(b0 + r, 4), round(a1 - r, 4), round(b0 + r, 4), round(r, 4), None, role, **more)
                else:
                    r = (a1 - a0) / 2
                    self.cap(view, sid, bone, z, tone, swatch, round(a0 + r, 4), round(b0 + r, 4), round(a0 + r, 4), round(b1 - r, 4), round(r, 4), None, role, **more)
            elif form == "w":
                s = [v / 1000 for v in (sway or (2, 0, 3, 1, 0, 2, 1, 3))]
                s = s[i * 3:] + s[:i * 3]
                am, bm = (a0 + a1) / 2, (b0 + b1) / 2
                da, db = (a1 - a0) * 0.12, (b1 - b0) * 0.12
                pts = [[a0 + da, b0 + s[0]], [am, b0], [a1 - da, b0 + s[1]], [a1 - s[2], bm - db], [a1, bm + db], [a1 - da, b1 - s[3]], [am + da, b1], [a0 + da, b1 - s[4]], [a0, bm + db], [a0 + s[5], bm - db]]
                self.wash(view, sid, bone, z, tone, swatch, [[round(q, 4) for q in p] for p in pts], role, **more)
            else:
                raise ValueError(form)

    def dash(self, bone, X, Zc, front, y=0.0):
        """The aquarell ground stroke: a blue dash under the lower right, about 200 mm thick on the plan and a brush
        width below the ground line in the two upright views (typed: its run `X` ahead, `front` across, at `Zc`)."""
        for view, (a0, a1) in (("elevation", X), ("front", front)):
            self.wash(view, "ground-dash", bone, 0, 0.8, "shadow-blue", [[a0, y + 0.001], [(a0 + a1) / 2, y + 0.002], [a1, y], [(a0 + 2 * a1) / 3, y - 0.011], [(2 * a0 + a1) / 3, y - 0.009]], "ground", groundProjection=True)
        a0, a1 = X
        self.wash("plan", "ground-dash", bone, 0, 0.8, "shadow-blue", [[a0, Zc - 0.09], [(a0 + a1) / 2, Zc - 0.1], [a1, Zc - 0.08], [a1 - 0.01, Zc + 0.09], [(a0 + a1) / 2, Zc + 0.1], [a0 + 0.01, Zc + 0.08]], "ground", groundProjection=True)

    def solid(self, sid, bone, zs, tone, swatch, pts, sweep, z0, z1, role="body"):
        """One extruded solid for the three views (paper order `zs` per view), for a bone too twisted for flat shapes."""
        for view, z in zip(("elevation", "front", "plan"), zs):
            self._add(view, kit.SOL(sid, bone, z, tone, pts, sweep, z0, z1, role), swatch, {})

    def done(self, essence, proportions, simplified, omitted):
        return rendition(self.geometry, {"essence": essence, "proportions": proportions, "simplified": simplified, "omitted": omitted})


def run(slug, real, styled, k="500"):
    b = kit.Board(slug)
    b.typed = "rest"
    rep = real(b)
    reps = styled(b)
    report = [f"## {slug} 1:{k}"]
    rows = []
    if b.dump is not None:
        lines = kit.measure(b, "realistic", rep["geometry"])
        report += ["realistic " + line for line in lines]
        report += ["realistic THIN " + line for line in kit.thin(b, rep["geometry"], rep["pens"])]
        rows.append(("realistic", "realistic", rep["geometry"], kit.grey))
        ref = {v: kit.drawn(b, v, rep["geometry"][v]) for v in kit.VIEWS}
        for style, r in reps.items():
            info = b.dump["styles"][style]
            sw = info["swatches"]
            for v in kit.VIEWS:
                for s in r["geometry"][v]:
                    assert s["swatch"] in sw, (style, s["id"], s["swatch"])
            report += [style + " " + line for line in kit.measure(b, style, r["geometry"], info["tolerance"], ref)]
            rows.append((style, style, r["geometry"], lambda s, sw=sw: tuple(kit._hex(sw[s["swatch"]]))))
        kit.look(b, rows, kit.GEN + "/look/" + slug + ".png", px=300)
    print("\n".join(report))
    if "write" in sys.argv[1:]:
        if "styles-only" not in sys.argv[1:]:
            kit.write_asset(b, k, rep)
        for style, r in reps.items():
            kit.write_rendition(b, style, k, r)
        print("written:", slug, "realistic +", ", ".join(reps))
    return report
