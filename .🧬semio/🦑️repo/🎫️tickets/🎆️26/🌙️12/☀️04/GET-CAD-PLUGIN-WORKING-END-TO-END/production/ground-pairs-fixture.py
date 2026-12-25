"""⚖️ Writes the cases of the boolean `ground-pairs` fixture; `ground-pairs-oracle.mjs` adds the expected measures."""
import json, sys

def box(x, y, z, w, d, h): return {"kind": "box", "min": [x, y, z], "size": [w, d, h]}
def cyl(x, y, z, r, h): return {"kind": "cylinder", "base": [x, y, z], "radius": r, "height": h}
def cone(x, y, z, r, h): return {"kind": "cone", "base": [x, y, z], "radius": r, "height": h}
def ball(x, y, z, r, turn=0): return {"kind": "sphere", "centre": [x, y, z], "radius": r, "turnDegrees": turn}
def ring(x, y, z, major, minor): return {"kind": "torus", "centre": [x, y, z], "major": major, "minor": minor}

B = box(-1, -1, 0, 2, 2, 2)
C = cyl(0, 0, 0, 0.8, 2)
K = cone(0, 0, 0, 1, 2)
S = ball(0, 0, 0, 1)
T = ring(0, 0, 0, 1, 0.3)
cases = {
    "box-box-corner": (B, box(0.3, 0.4, 0, 2, 2, 2)),
    "box-box-midplane": (B, box(0.5, -1, 0, 2, 2, 2)),
    "box-box-touching": (B, box(1, -0.5, 0, 1, 1, 1)),
    "box-box-inside": (B, box(-0.5, -0.5, 0, 1, 1, 1)),
    "box-cylinder-corner": (B, cyl(1, 1, 0, 0.6, 2)),
    "box-cylinder-midplane": (B, cyl(1, 0, 0, 0.6, 1.5)),
    "box-cylinder-through": (B, cyl(0.2, 0.1, 0, 0.5, 3)),
    "box-cylinder-inside": (B, cyl(0, 0, 0, 0.5, 1)),
    "box-cylinder-touching": (B, cyl(1.5, 0, 0, 0.5, 2)),
    "box-cone-midplane": (B, cone(1, 0, 0, 0.8, 1.5)),
    "box-cone-through": (B, cone(0, 0, 0, 0.7, 3)),
    "box-cone-inside": (B, cone(0, 0, 0, 0.5, 1)),
    "box-sphere-reported": (box(5.720244384437529, -7.342, 0, 0.973, 1.634, 1.983), ball(6.206744384437529, -6.994570226390906, 0, 1.117215029524361)),
    "box-sphere-reported-turned": (box(5.720244384437529, -7.342, 0, 0.973, 1.634, 1.983), ball(6.206744384437529, -6.994570226390906, 0, 1.117215029524361, 90)),
    "box-sphere-face": (B, ball(1, 0.2, 0, 0.7)),
    "box-sphere-seam": (B, ball(1, 0, 0, 0.7)),
    "box-sphere-midheight": (B, ball(1, 0.1, 1, 0.6)),
    "box-sphere-inside": (B, ball(0, 0, 1, 0.5)),
    "box-sphere-dome": (B, ball(0.1, 0.2, 0, 0.6)),
    "box-torus-ground": (B, ring(1, 0, 0, 0.6, 0.2)),
    "box-torus-inside": (B, ring(0, 0, 1, 0.6, 0.2)),
    "cylinder-cylinder-offset": (C, cyl(0.9, 0.2, 0, 0.6, 2)),
    "cylinder-cylinder-lower": (C, cyl(0.9, 0, 0, 0.6, 1.2)),
    "cylinder-cylinder-coaxial": (C, cyl(0, 0, 0, 0.4, 3)),
    "cylinder-cylinder-inside": (C, cyl(0.1, 0, 0, 0.3, 1)),
    "cylinder-cone-coaxial": (C, cone(0, 0, 0, 1.2, 2)),
    "cylinder-cone-offset": (C, cone(0.7, 0.2, 0, 0.6, 1.5)),
    "cylinder-sphere-coaxial": (C, ball(0, 0, 0, 1)),
    "cylinder-sphere-offset": (C, ball(0.8, 0.1, 0, 0.6)),
    "cylinder-torus-coaxial": (C, ring(0, 0, 0, 0.8, 0.2)),
    "cone-cone-offset": (K, cone(0.8, 0.1, 0, 0.7, 1.4)),
    "cone-sphere-coaxial": (K, ball(0, 0, 0, 0.8)),
    "cone-sphere-offset": (K, ball(0.8, 0.1, 0, 0.5)),
    "cone-torus-coaxial": (K, ring(0, 0, 0.5, 0.7, 0.2)),
    "sphere-sphere-offset": (S, ball(1.1, 0.2, 0, 0.8)),
    "sphere-sphere-inside": (S, ball(0.1, 0, 0, 0.5)),
    "sphere-torus-coaxial": (S, ring(0, 0, 0, 1, 0.3)),
    "sphere-torus-offset": (S, ring(1.2, 0, 0, 0.6, 0.2)),
    "torus-torus-offset": (T, ring(1.2, 0.3, 0, 0.6, 0.2)),
}
json.dump({"circularSegments": 256, "tolerance": {"relative": 2e-3}, "cases": [{"id": k, "a": a, "b": b} for k, (a, b) in cases.items()]}, sys.stdout, indent=1)
