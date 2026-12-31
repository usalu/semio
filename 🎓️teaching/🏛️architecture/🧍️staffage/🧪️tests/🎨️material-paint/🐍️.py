"""🎨️ Oracle of the material paint: numpy mixes the colours (linear in sRGB, WCAG luminance) and projects the isometric box, shapely unions the boxes of one surface and measures their outlines.

@see https://shapely.readthedocs.io/en/stable/manual.html#shapely.ops.unary_union
@see https://www.w3.org/TR/WCAG21/#dfn-relative-luminance
@see ./🥒️.feature
"""
import json
from pathlib import Path

import numpy as np
from shapely.geometry import box
from shapely.ops import unary_union

from semio_repo_test import Adapter, Outcome

ROOT = Path(__file__).resolve().parents[2]
DATA = json.loads((ROOT / "🧫️fixtures" / "🎨️material-paint" / "🔣️.json").read_text(encoding="utf8"))
PAPER = {"light": "#f7f3e3", "dark": "#001117"}
INK = {"light": "#001117", "dark": "#f7f3e3"}
TONES = {"light": ("#243235", "#d3d2c5"), "dark": ("#2e3c3d", "#f1edde")}
GROUND = {"soil"}
K = 1000.0 / DATA["denominator"]


def rgb(colour):
    return np.array([int(colour[i : i + 2], 16) for i in (1, 3, 5)], dtype=float)


def mix(a, b, t):
    return "#" + "".join(f"{int(v):02x}" for v in np.floor(rgb(a) + (rgb(b) - rgb(a)) * t + 0.5))


def luminance(colour):
    c = rgb(colour) / 255
    linear = np.where(c <= 0.03928, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)
    return float(linear @ np.array([0.2126, 0.7152, 0.0722]))


def themed(theme, colour):
    if theme == "light":
        return colour
    dimmed = mix(colour, PAPER["dark"], 0.12)
    steps = [dimmed] + [mix(dimmed, INK["dark"], i * 0.05) for i in range(1, 21)]
    return next((s for s in steps if luminance(s) >= 0.09), steps[-1])


def cut(theme, colour, ground):
    return mix(themed(theme, colour), INK[theme], 0.45 if ground else 0.8)


def beyond(theme, colour):
    return mix(colour, PAPER[theme], 0.22)


def palette(ctx):
    colours = [[[themed(t, c), cut(t, c, False), cut(t, c, True), beyond(t, themed(t, c))] for t in ("light", "dark")] for c in DATA["palette"]["colours"]]
    first = DATA["palette"]["colours"][0]
    deepened = [mix(first, "#001117", min(0.35, max(0.0, reference - tone) * 0.6)) for tone, reference in DATA["palette"]["tones"]]
    return Outcome({"colours": colours, "deepened": deepened})


def surfaces(ctx):
    out = []
    for surface in DATA["surfaces"]:
        groups = {}
        for b in surface["boxes"]:
            key = (b["material"], None if b["material"] in GROUND else b["tone"])
            groups.setdefault(key, []).append(box(b["x"] * K, b["y"] * K, (b["x"] + b["w"]) * K, (b["y"] + b["h"]) * K))
        length = round(float(sum(unary_union(g).length for g in groups.values())), 2)
        out.append({"id": surface["id"], "line": length, "solid": length})
    return Outcome(out)


def fills(ctx):
    materials = {m["id"]: m for m in DATA["materials"]}
    out = []
    for theme in ("light", "dark"):
        by_material, by_tone = [], []
        for b in DATA["fills"]["boxes"]:
            m = materials[b["material"]]
            opacity = m.get("opacity", 1)
            colour = cut(theme, m["colour"], b["material"] in GROUND) if b.get("cut") else beyond(theme, themed(theme, m["colour"]))
            by_material.append({"id": b["id"], "colour": colour, "opacity": opacity})
            by_tone.append({"id": b["id"], "colour": mix(*TONES[theme], b["tone"]), "opacity": 0.45 if b.get("role") == "glazing" else 1})
        out.append([by_material, by_tone])
    return Outcome(out)


def width_tone(ctx):
    widths, fill = DATA["widths"], {m["id"]: m for m in DATA["materials"]}
    out = []
    for theme in ("light", "dark"):
        rows = []
        for b in widths["boxes"]:
            shape = box(b["x"] * K, b["y"] * K, (b["x"] + b["w"]) * K, (b["y"] + b["h"]) * K)
            pens = 2 * shape.area / shape.length / widths["penMm"]
            share = max(0.0, (pens - widths["narrowPens"]) / (widths["inkedPens"] - widths["narrowPens"]))
            tinted = mix(themed(theme, fill[b["material"]]["colour"]), INK[theme], widths["narrowInk"])
            rows.append({"id": b["id"], "colour": INK[theme] if share >= 1 else mix(tinted, INK[theme], float(share)), "widthMm": widths["penMm"]})
        out.append(rows)
    return Outcome(out)


def axonometric_seam(ctx):
    a = DATA["axonometric"]
    azimuth, elevation = np.radians(45.0), np.arctan(1 / np.sqrt(2))
    right = np.array([np.cos(azimuth), 0.0, -np.sin(azimuth)])
    up = np.array([-np.sin(elevation) * np.sin(azimuth), np.cos(elevation), -np.sin(elevation) * np.cos(azimuth)])
    screen = np.vstack([right, up]) / np.cos(elevation)
    axis = [float(np.linalg.norm(screen[:, i])) for i in range(3)]
    ahead, height, lateral = a["widthM"], a["heightM"], a["depthM"]
    one = 3 * (ahead * axis[0] + height * axis[1] + lateral * axis[2]) * K
    seam = (height * axis[1] + lateral * axis[2]) * K
    return Outcome({"one": round(one, 2), "two": round(one + seam, 2)})


def validation(ctx):
    out = []
    for case in DATA["validation"]:
        bare = [m for m in case["materials"] if "colour" not in m]
        codes = []
        for m in bare:
            codes += ["material-opacity-colourless"] if "opacity" in m else []
            codes += ["house-material-colour"] if case["category"] == "houses" else []
        out.append({"id": case["id"], "codes": codes})
    return Outcome(out)


def adapter() -> Adapter:
    return Adapter("python").oracle("palette", palette).oracle("surfaces", surfaces).oracle("fills", fills).oracle("width-tone", width_tone).oracle("axonometric-seam", axonometric_seam).oracle("validation", validation)
