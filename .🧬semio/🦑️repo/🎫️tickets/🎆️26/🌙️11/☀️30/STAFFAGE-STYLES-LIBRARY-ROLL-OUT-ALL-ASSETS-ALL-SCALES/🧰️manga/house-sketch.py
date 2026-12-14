"""✏️ Light pencil check of a manga house draft without the engine (lane fable-houses-manga): redraws the three drawings of each scale as flat SVG from the
draft JSON of `author.py --draft` (fills by swatch, key line by role) and prints the 2D and 3D boxes against the realistic facts of `eval.ts`.
It is only a pre-check between engine runs; the engine preview (`house-run.sh`) stays the proof.

Usage: python3 house-sketch.py <slug> [scales, e.g. 50,200] [view,…]   (writes `T2/🗑️generated/manga/house-sketch/<slug>-<scale>-<view>.svg` and, with qlmanage, `.png`)
"""
import json
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
GEN = os.path.join(os.path.dirname(HERE), "🗑️generated/manga")
FILL = {"black": "#0e0e0e", "tone-dark": "#9a9a9a", "tone-light": "#dcdcdc", "white": "#ffffff"}
PENS = {"50": {"body": 0.2, "detail": 0.09, "glazing": 0.09, "ground": 0.2}, "100": {"body": 0.18, "detail": 0.08, "glazing": 0.08, "ground": 0.18}, "200": {"body": 0.15, "detail": 0.07, "glazing": 0.07, "ground": 0.15}, "500": {"body": 0.12, "detail": 0.06, "glazing": 0.06, "ground": 0.12}}


def main():
    slug = sys.argv[1]
    document = json.load(open(os.path.join(GEN, "house-draft", slug + ".json")))["rendition"]
    fact = json.load(open(os.path.join(GEN, "eval", slug + ".json")))
    scales = sys.argv[2].split(",") if len(sys.argv) > 2 else list(document["representations"])
    views = sys.argv[3].split(",") if len(sys.argv) > 3 else ["elevation", "front", "plan"]
    out = os.path.join(GEN, "house-sketch")
    os.makedirs(out, exist_ok=True)
    for scale in scales:
        real = fact["scales"][scale]
        lift = real["lift"]
        for view in ("elevation", "front", "plan"):
            shapes = sorted(document["representations"][scale]["geometry"][view], key=lambda s: s["z"])
            lo, hi, paths, dots = [1e9, 1e9], [-1e9, -1e9], [], 0
            for shape in shapes:
                a = fact["affines"][shape["bone"]] if view == "elevation" else [1, 0, 0, 1, 0, 0]
                world = lambda p: (a[0] * p[0] + a[2] * p[1] + a[4] + (lift[0] if view != "front" else 0), a[1] * p[0] + a[3] * p[1] + a[5] + (lift[1] if view != "plan" else 0))
                if shape["kind"] == "poly":
                    rings = [[world(p) for p in shape["points"]]]
                elif shape["kind"] == "path":
                    rings = [[world((float(x), float(y))) for x, y in re.findall(r"(-?[\d.]+) (-?[\d.]+)", part)] for part in shape["d"].split("Z") if part.strip()]
                else:
                    continue
                for ring in rings:
                    for p in ring:
                        for k in (0, 1):
                            lo[k], hi[k] = min(lo[k], p[k]), max(hi[k], p[k])
                if shape["swatch"].startswith("tone") and shape["role"] != "glazing":
                    us, vs = [p[0] for ring in rings for p in ring], [p[1] for ring in rings for p in ring]
                    dots += (max(us) - min(us)) * (max(vs) - min(vs)) * (1000 / int(scale)) ** 2 / 0.09
                pen = PENS[scale].get(shape["role"])
                d = " ".join("M " + " L ".join(f"{p[0]:.3f} {-p[1]:.3f}" for p in ring) + " Z" for ring in rings)
                stroke = f'stroke="#0e0e0e" stroke-width="{pen * int(scale) / 1000:.4f}" stroke-linejoin="miter"' if pen else 'stroke="none"'
                paths.append(f'<path d="{d}" fill="{FILL[shape["swatch"]]}" fill-rule="evenodd" {stroke}/>')
            box = real["boxRest"][view]
            print(f"{slug} 1:{scale} {view}: {len(shapes)} shapes, box {lo[0]:.3f} {lo[1]:.3f} {hi[0]:.3f} {hi[1]:.3f} real {box}; screentone grid {dots / 1000:.0f}k points{' TOO MANY' if dots > 400000 else ''}")
            if view not in views:
                continue
            w, h = hi[0] - lo[0], hi[1] - lo[1]
            m = 0.02 * max(w, h)
            side = max(w, h) + 2 * m
            svg = f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{lo[0] - m:.3f} {-hi[1] - m - (side - h - 2 * m) / 2:.3f} {side:.3f} {side:.3f}" width="1600" height="1600"><rect x="{lo[0] - m}" y="{-hi[1] - side}" width="{side}" height="{3 * side}" fill="#fff"/>{"".join(paths)}</svg>'
            file = os.path.join(out, f"{slug}-{scale}-{view}.svg")
            open(file, "w").write(svg)
            subprocess.run(["qlmanage", "-t", "-s", "1600", "-o", out, file], capture_output=True)
        body = document["volumes"][scale]["body"]
        print(f"   solids {len(body)}; realistic body {real['body']['min']}..{real['body']['max']}")


main()
