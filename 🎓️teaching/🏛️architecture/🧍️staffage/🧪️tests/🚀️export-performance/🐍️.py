"""🚀 Independent oracle of the exact Euclidean distance transform used by the print-suitability measure: scipy `ndimage.distance_transform_edt` on explicit and seeded pseudo-random images.

`--widths FILE` prints the shapely width (opening, the criterion of the measure) of every feature-width shape of a JSON array. The fixture key `distance` holds, per case, the image (`#` is a source cell), the squared distance of every cell to the nearest source computed by scipy (rounded to integers, exact for squared pixel distances) and
`null` rows for an image without a source (the transform reports 1e20 there). Run `uv run --project 🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/📦️packages/🐍️python --group test python -I 🐍️.py [--write]`.

@see ../../🔨️modules/🖨️representation/📐️measure/🟦️.ts — squaredDistanceTransform
@see https://docs.scipy.org/doc/scipy/reference/generated/scipy.ndimage.distance_transform_edt.html
"""
import hashlib
import json
import math
import re
import sys
import xml.etree.ElementTree as ET
from decimal import Decimal
from functools import lru_cache
from pathlib import Path

import numpy as np
from scipy.ndimage import distance_transform_edt
from shapely.geometry import Polygon

try:
    from semio_repo_test import Adapter, Outcome
except ImportError:
    Adapter = Outcome = None

FIXTURE = Path(__file__).resolve().parents[2] / "🧫️fixtures" / "🚀️export-performance" / "🔣️.json"


def seeded(seed, nx, ny, density):
    state = seed
    rows = []
    for _ in range(ny):
        row = ""
        for _ in range(nx):
            state = (state * 1103515245 + 12345) % 2147483648
            row += "#" if (state >> 8) % 1000 < density else "."
        rows.append(row)
    return rows


IMAGES = {
    "single-source": ["........", "........", "...#....", "........", "........"],
    "two-sources": ["#.......", "........", "........", "........", ".......#"],
    "row-and-column": ["...#....", "...#....", "########", "...#....", "...#...."],
    "diagonal": ["#.......", ".#......", "..#.....", "...#....", "....#...", ".....#..", "......#.", ".......#"],
    "corner": [".......", ".......", ".......", ".......", "......#"],
    "no-source": ["....", "....", "...."],
    "sparse-seeded-31x23": seeded(7, 31, 23, 15),
    "dense-seeded-17x29": seeded(11, 17, 29, 450),
    "single-column-seeded": seeded(5, 1, 20, 100),
    "single-row-seeded": seeded(3, 25, 1, 150),
}


def squared(rows):
    source = np.array([[c == "#" for c in row] for row in rows])
    if not source.any():
        return None
    distance = distance_transform_edt(~source)
    return np.rint(distance * distance).astype(int).tolist()


def polygon(rings):
    return Polygon([(p["x"], p["y"]) for p in rings[0]], [[(p["x"], p["y"]) for p in ring] for ring in rings[1:]])


def erosion(shape):
    low, high = 0.0, max(shape.bounds[2] - shape.bounds[0], shape.bounds[3] - shape.bounds[1])
    for _ in range(40):
        mid = (low + high) / 2
        if shape.buffer(-mid / 2, join_style="mitre").is_empty:
            high = mid
        else:
            low = mid
    return low


def opening(shape, min_feature):
    tolerance = max(0.01 * shape.area, (min_feature / 2) ** 2)

    def thin(width):
        opened = shape.buffer(-width / 2, join_style="round").buffer(width / 2, join_style="round")
        return shape.difference(opened).area > tolerance + 4 * (1 - math.pi / 4) * (width / 2) ** 2

    low, high = 0.0, erosion(shape)
    if not thin(high):
        return high
    for _ in range(40):
        mid = (low + high) / 2
        if thin(mid):
            high = mid
        else:
            low = mid
    return high


def widths(path):
    shapes = json.loads(Path(path).read_text(encoding="utf-8"))
    return {s["name"]: opening(polygon(s["rings"]), s["minFeatureMm"]) for s in shapes}


INF = 10**20
DATA = json.loads(FIXTURE.read_text(encoding="utf-8"))
SHAPES = {shape["name"]: shape for shape in DATA["featureWidth"]}


def raw(ctx):
    return json.loads(ctx.subject_raw_bytes("typescript").decode("utf-8"))


def edt(nx, ny, cells):
    source = np.zeros((ny, nx), dtype=bool)
    for index in cells:
        source[index // nx, index % nx] = True
    if not source.any():
        return [INF] * (nx * ny)
    return np.rint(distance_transform_edt(~source) ** 2).astype(int).flatten().tolist()


def sources(flat):
    return [index for index, cell in enumerate(flat) if cell == 1]


@lru_cache(maxsize=None)
def shapely_width(name, stretch=1.0):
    shape = SHAPES[name]
    rings = [[{"x": p["x"], "y": p["y"] * stretch} for p in ring] for ring in shape["rings"]]
    return opening(polygon(rings), shape["minFeatureMm"])


def near(value, reference):
    return abs(value - reference) <= max(0.03 * reference, 0.05)


def distance_vectors(ctx):
    return Outcome({case["name"]: None if case["squared"] is None else [v for row in squared(case["image"]) for v in row] for case in DATA["distance"]})


def distance_brute_force(ctx):
    rounds = raw(ctx)
    same = all(edt(r["nx"], r["ny"], sources(r["source"])) == r["grid"] for r in rounds)
    reused = all(r["reused"] is None or edt(r["nx"], r["ny"], sources(r["source"])) == r["reused"] for r in rounds)
    return Outcome({"rounds": len(rounds), "equalsReference": same, "reusedScratchEqualsReference": reused})


def distance_window(ctx):
    cases = raw(ctx)
    exact = beyond = True
    for case in cases:
        truth = edt(case["nx"], case["ny"], sources(case["source"]))
        limit = case["cap"] ** 2
        for index, inside in enumerate(case["mask"]):
            if inside != 1:
                continue
            if truth[index] <= limit and case["grid"][index] != truth[index]:
                exact = False
            if truth[index] > limit and not case["grid"][index] > limit:
                beyond = False
    return Outcome({"cases": len(cases), "exactWithinCap": exact, "beyondCapAbove": beyond})


def width_lower_bound(ctx):
    rows = raw(ctx)
    for row in rows:
        reference = shapely_width(row["name"])
        assert near(row["exact"], reference), row
        assert row["bound"] <= row["exact"], row
        assert (row["bound"] == row["exact"]) if row["exact"] < row["atLeast"] else row["bound"] >= row["atLeast"], row
    return Outcome({name: sum(1 for row in rows if row["name"] == name) for name in SHAPES})


def width_pinned(ctx):
    rows = {row["name"]: row["width"] for row in raw(ctx)}
    return Outcome({
        name: {
            "pinned": rows[name] == shape["referenceMm"],
            "nearShapely": near(rows[name], shapely_width(name)),
            "nearAnalytic": shape["analyticMm"] is None or abs(rows[name] - shape["analyticMm"]) < 0.1,
        }
        for name, shape in SHAPES.items()
    })


def width_memo(ctx):
    base = DATA["featureWidth"][0]["name"]
    return Outcome({"movedDiffers": abs(shapely_width(base, 1.5) - shapely_width(base)) > 1e-9, "baseStillPinned": near(SHAPES[base]["referenceMm"], shapely_width(base))})


def session_fields(ctx):
    pairs = raw(ctx)
    assert all(pair["shared"] == pair["alone"] for pair in pairs)
    return Outcome({"identical": True, "frames": len(pairs)})


def session_fewer(ctx):
    counts = raw(ctx)
    return Outcome({"fewerThanFourFifths": counts["shared"] < counts["alone"] * 0.8, "frames": counts["frames"]})


def js_number(value):
    if value == int(value) and abs(value) < 1e21:
        return str(int(value))
    text = repr(value)
    if "e" in text and 1e-6 <= abs(value):
        text = format(Decimal(text), "f")
    return text


def engine_independent(svg):
    svg = re.sub(r'"revision": "sha256:[0-9a-f]{64}"', '"revision": "sha256:0"', svg)
    return re.sub(r'data-value="([^"]*)"', lambda m: 'data-value="%s"' % js_number(float("%.4g" % float(m.group(1)))), svg)


def frames_pinned(ctx):
    casts = raw(ctx)
    projection = {}
    for name, cast in casts.items():
        pinned = DATA["castDigests"][name]
        sizes = set()
        digests = True
        for file, text in cast["files"].items():
            digests = digests and hashlib.sha256(engine_independent(text).encode("utf-8")).hexdigest() == pinned["sha256"][file]
            if file.endswith(".svg"):
                root = ET.fromstring(text)
                width, height = root.attrib["width"], root.attrib["height"]
                sizes.add((width, height, tuple(root.attrib["viewBox"].split())))
        one = len(sizes) == 1 and all(v[2] == ("0", "0", v[0][:-2], v[1][:-2]) for v in sizes)
        projection[name] = {"frames": cast["frames"], "files": sorted(cast["files"]), "oneSizeEqualToViewBox": one, "digestsMatch": digests}
    return Outcome(projection)


def frames_digits(ctx):
    values = raw(ctx)
    digits = lambda v: len(re.sub(r"e.*$", "", re.sub(r"^-?0?\.?0*", "", v)).replace(".", ""))
    return Outcome({"moreThanFive": len(values) > 5, "atMostSixDigits": all(digits(v) <= 6 for v in values)})


def cost_transform(ctx):
    cost = raw(ctx)
    return Outcome({"underBudget": cost["seconds"] < cost["budget"]})


def compact_frame_form(ctx):
    forms = raw(ctx)
    plain, compact = forms["plain"], forms["compact"]
    numbers = lambda svg: [float(n) for d in re.findall(r' d="([^"]*)"', svg) for n in re.findall(r"-?\d*\.?\d+", d)]
    ET.fromstring(compact)
    return Outcome({
        "sameNumbers": numbers(compact) == numbers(plain),
        "presentationOnGroups": re.search(r'<g id="staffage-[^"]*" inkscape:groupmode="layer"[^>]* fill-rule="evenodd" stroke-linecap="round" stroke-linejoin="round">', compact) is not None,
        "noPathPresentation": re.search(r"<path[^>]* stroke-line(cap|join)=", compact) is None,
        "noBarePathIds": re.search(r"<path id=", compact) is None,
    })


def adapter():
    return (
        Adapter("python")
        .oracle("distance-vectors", distance_vectors)
        .oracle("distance-brute-force", distance_brute_force)
        .oracle("distance-window", distance_window)
        .oracle("width-lower-bound", width_lower_bound)
        .oracle("width-pinned", width_pinned)
        .oracle("width-memo", width_memo)
        .oracle("session-shared-fields", session_fields)
        .oracle("session-timeline-fields", session_fields)
        .oracle("session-fewer-evaluations", session_fewer)
        .oracle("frames-pinned", frames_pinned)
        .oracle("frames-digits", frames_digits)
        .oracle("cost-transform", cost_transform)
        .oracle("cost-capped-width", cost_transform)
        .oracle("compact-frame-form", compact_frame_form)
    )


def main():
    if len(sys.argv) == 3 and sys.argv[1] == "--widths":
        print(json.dumps(widths(sys.argv[2])))
        return
    cases = [{"name": name, "image": rows, "squared": squared(rows)} for name, rows in IMAGES.items()]
    if "--write" in sys.argv:
        fixture = json.loads(FIXTURE.read_text(encoding="utf-8")) if FIXTURE.exists() else {}
        fixture["distance"] = cases
        FIXTURE.parent.mkdir(parents=True, exist_ok=True)
        FIXTURE.write_text(json.dumps(fixture, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"{len(cases)} distance cases")


if __name__ == "__main__":
    main()
