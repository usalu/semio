"""🛴️ The 1:500 refit of `e-scooter-rider` for the office-laser print profile: `e-scooter-rider.py <catalog file> <out>`.

Finding: `suitability-feature 1:500 shoe-toe-sole-r: 0.168 mm < 0.2 mm`. Since the re-derivation of 2 December every scale draws a shoe as four lofts (rear upper, rear sole, toe upper, toe sole). The 11 mm sole is 0.022 mm on paper at 1:500, so wherever the upper covers most of it only a sliver is left to print.
Decision of a draughtsman at 1:500: sole and upper are one mass. Each foot keeps two shapes, the shoe on the foot bone and the toe box on the forefoot bone (so the kicking foot still rolls off), and each takes its sole in: every section of the upper grows down to the underside of its sole section and takes the width of the sole. The drawing and the body volume of 1:500 are the same lofts (D54), so both are rewritten with the same sections and stay one definition. Flat on the ground the toe box is 35 mm high, 0.07 mm on paper, exactly the least a 0.13 mm outline carries to 0.2 mm; the four shoe shapes are therefore drawn with a 0.16 mm pen (as the shoes of the drawing of 25 November were), which leaves a margin of 0.03 mm. Nothing else of the file changes (clips, poses, rig and the other scales are kept byte for byte).
"""
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from splice import splice

SCALE = "500"
PAIRS = [("shoe-rear-l", "shoe-sole-l"), ("shoe-toe-l", "shoe-toe-sole-l"), ("shoe-rear-r", "shoe-sole-r"), ("shoe-toe-r", "shoe-toe-sole-r")]
EXPONENT = 2.8
PEN_MM = 0.16


def rotate(q, v):
    x, y, z, w = q
    u = (x, y, z)
    cross = lambda a, b: (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])
    t = cross(u, tuple(c + w * vi for c, vi in zip(cross(u, v), v)))
    return tuple(vi + 2 * ti for vi, ti in zip(v, t))


def merged(upper, sole):
    """🥿️ The section that holds the section of the upper and the section of its sole: the box of both in the section's own x, y plane."""
    if upper["rotation"] != sole["rotation"]:
        raise ValueError("upper and sole sections are not parallel")
    ex, ey, ez = (rotate(upper["rotation"], axis) for axis in ((1, 0, 0), (0, 1, 0), (0, 0, 1)))
    d = tuple(b - a for a, b in zip(upper["at"], sole["at"]))
    dx, dy, dz = (sum(a * b for a, b in zip(d, axis)) for axis in (ex, ey, ez))
    if abs(dz) > 1e-6:
        raise ValueError("upper and sole sections are not in one plane")
    x0, x1 = min(-upper["rx"], dx - sole["rx"]), max(upper["rx"], dx + sole["rx"])
    y0, y1 = min(-upper["ry"], dy - sole["ry"]), max(upper["ry"], dy + sole["ry"])
    cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
    at = [round(a + cx * bx + cy * by, 6) for a, bx, by in zip(upper["at"], ex, ey)]
    return {"at": at, "rx": round((x1 - x0) / 2, 6), "ry": round((y1 - y0) / 2, 6), "exponent": EXPONENT, "rotation": upper["rotation"]}


def refit(shapes, pen=None):
    by_id = {shape["id"]: shape for shape in shapes}
    for upper, sole in PAIRS:
        if len(by_id[upper]["sections"]) != len(by_id[sole]["sections"]):
            raise ValueError(f"{upper} and {sole} have different section counts")
        by_id[upper]["sections"] = [merged(a, b) for a, b in zip(by_id[upper]["sections"], by_id[sole]["sections"])]
        if pen is not None:
            by_id[upper]["penMm"] = pen
    soles = {sole for _, sole in PAIRS}
    shapes[:] = [shape for shape in shapes if shape["id"] not in soles]


source, out = sys.argv[1:3]
text = Path(source).read_text(encoding="utf-8")
doc = json.loads(text)
asset = doc["asset"]
representation, volume = asset["representations"][SCALE], asset["volumes"][SCALE]
refit(volume["body"])
for view in ("elevation", "front", "plan"):
    refit(representation["geometry"][view], PEN_MM)
    drawn = {shape["id"]: shape["sections"] for shape in representation["geometry"][view] if shape["id"].startswith("shoe-")}
    body = {solid["id"]: solid["sections"] for solid in volume["body"] if solid["id"].startswith("shoe-")}
    if drawn != body:
        raise ValueError(f"{view}: the drawn shoes are not the body shoes")

decisions = representation["decisions"]


def reword(text_pair, old_en, new_en, old_de, new_de):
    if old_en not in text_pair["en"] or old_de not in text_pair["de"]:
        raise ValueError(f"text not found: {old_en} / {old_de}")
    text_pair["en"] = text_pair["en"].replace(old_en, new_en)
    text_pair["de"] = text_pair["de"].replace(old_de, new_de)


reword(
    decisions["merged"],
    "toe box into the shoe;",
    "sole and upper into one mass per foot bone, the shoe on the foot and the toe box on the forefoot, so the kicking foot still rolls off;",
    "Zehenkappe in den Schuh;",
    "Sohle und Schaft zu einer Masse je Fußknochen, der Schuh am Fuß und die Zehenkappe am Vorfuß, sodass der abstoßende Fuß weiter abrollt;",
)
reword(
    decisions["thinElements"],
    "Rider: the line weight stands for the section.",
    "Rider: the line weight stands for the section; the 11 mm sole, 0.02 mm on paper, is not drawn on its own but is the underside of the shoe mass, and the shoe masses, 0.07 mm high at the toe, are outlined with a 0.16 mm pen so they print at 0.23 mm and more.",
    "Person: die Strichstärke steht für den Querschnitt.",
    "Person: die Strichstärke steht für den Querschnitt; die 11-mm-Sohle, 0,02 mm auf dem Papier, wird nicht eigens gezeichnet, sondern ist die Unterseite der Schuhmasse, und die Schuhmassen, an der Zehe 0,07 mm hoch, erhalten einen 0,16-mm-Umriss, sodass sie mit 0,23 mm und mehr drucken.",
)
reword(
    volume["decisions"][1],
    "the toe box merged into the shoe;",
    "sole and upper one loft per foot bone, the shoe on the foot and the toe box on the forefoot, each section grown down to the underside of the 11 mm sole and out to its width;",
    "die Zehenkappe im Schuh;",
    "Sohle und Schaft ein Loft je Fußknochen, der Schuh am Fuß und die Zehenkappe am Vorfuß, jeder Schnitt bis zur Unterseite der 11-mm-Sohle und auf deren Breite erweitert;",
)
paths = [["asset", "volumes", SCALE, "body"], ["asset", "volumes", SCALE, "decisions", 1], ["asset", "representations", SCALE, "geometry"], ["asset", "representations", SCALE, "decisions", "merged"], ["asset", "representations", SCALE, "decisions", "thinElements"]]
Path(out).write_text(splice(text, doc, paths), encoding="utf-8")
print(f"wrote {out}: four soles merged into their uppers at 1:{SCALE}, drawing and body")
