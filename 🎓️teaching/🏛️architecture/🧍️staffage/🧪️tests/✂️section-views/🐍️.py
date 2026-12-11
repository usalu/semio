"""✂️ Oracle of the section cut-line marker: shapely builds the cut line, cuts its thick ends with `substring` and moves the end points along the viewing direction.

Python reads the authored sections of the catalog assets with its own code (the catalog JSON), places the markers of the hand-computed fixture and of the evaluated extents of the curtain wall bay and the cooking pot, and states the captions, planes and labels the owned depiction must draw.
Paper millimetres, y down, relative to the model origin.

@see https://shapely.readthedocs.io/en/stable/manual.html#shapely.ops.substring
@see ./🥒️.feature
"""
import glob
import json
from pathlib import Path

from shapely import affinity
from shapely.geometry import LineString, Point, box
from shapely.ops import substring

from semio_repo_test import Adapter, Outcome

ROOT = Path(__file__).resolve().parents[2]
DATA = json.loads((ROOT / "🧫️fixtures" / "✂️section-views" / "🔣️.json").read_text(encoding="utf8"))
EXTENTS = json.loads((Path(__file__).resolve().parent / "🧫️fixtures" / "🔣️.json").read_text(encoding="utf8"))["extents"]
REACH, END, ARROW = 6.0, 4.0, 5.0


def r3(value):
    return round(value, 3) + 0.0


def flat(pairs):
    return [r3(v) for pair in pairs for v in pair]


def coords(g):
    return [[p[0], p[1]] for p in g.coords]


def place(marker, bounds):
    k = marker["k"]
    if marker["viewpoint"] == "front":
        line = LineString([(marker["plane"] * k, -bounds["maxY"] * k - REACH), (marker["plane"] * k, -bounds["minY"] * k + REACH)])
        direction = (-ARROW, 0.0)
    else:
        line = LineString([(bounds["minX"] * k - REACH, -marker["plane"] * k), (bounds["maxX"] * k + REACH, -marker["plane"] * k)])
        direction = (0.0, -ARROW if marker["viewpoint"] == "elevation" else ARROW)
    ends = [substring(line, 0, END), substring(line, line.length - END, line.length)]
    tips = [affinity.translate(Point(line.coords[i]), *direction) for i in (0, 1)]
    return {"line": coords(line), "ends": [coords(e) for e in ends], "tips": [[t.x, t.y] for t in tips]}


def asset(asset_id):
    path = glob.glob(str(ROOT / "🗂️catalog" / "*" / asset_id / "🔣️.json"))[0]
    return json.loads(Path(path).read_text(encoding="utf8"))["asset"]


def authored(asset_id):
    return {k: r for k, r in asset(asset_id)["representations"].items() if r.get("status") == "authored"}


def marker_by_id(marker_id):
    return next(m for m in DATA["markers"] if m["id"] == marker_id)


def letters(asset_id, scale, viewpoint):
    return authored(asset_id)[str(scale)]["sections"][viewpoint]["label"]["en"].split("-")


def marker_vectors(ctx):
    out = {}
    for m in DATA["markers"]:
        placed = place(m, DATA["bounds"])
        out[m["id"]] = {"line": flat(placed["line"]), "ends": [flat(e) for e in placed["ends"]], "tips": flat(placed["tips"])}
    return Outcome(out)


def drawn(marker_id, bounds, reach_axis, asset_id, scale, viewpoint):
    placed = place(marker_by_id(marker_id), bounds)
    return {"line": flat(placed["line"]), "ends": [flat(e) for e in placed["ends"]], "tips": [r3(t[reach_axis]) for t in placed["tips"]], "letters": letters(asset_id, scale, viewpoint)}


def side_view_marker(ctx):
    return Outcome({f"{vp}-{d}": drawn(f"{vp}-{d}", EXTENTS["curtain-wall-bay"][str(d)], 0 if vp == "front" else 1, "curtain-wall-bay", d, vp) for d in (100, 50) for vp in ("front", "plan")})


def plan_marker(ctx):
    return Outcome({f"elevation-{d}": drawn(f"elevation-{d}", EXTENTS["cooking-pot"][str(d)], 1, "cooking-pot", d, "elevation") for d in (100, 50)})


def marker_items(asset_id, scale, textless, view):
    sections = authored(asset_id).get(str(scale), next(iter(authored(asset_id).values()))).get("sections", {})
    drawable = {"elevation": [v for v in ("front", "plan") if v in sections], "plan": [v for v in ("elevation",) if v in sections]}.get(view, [])
    return len(drawable) * 5 if scale in (100, 50) and not textless else 0


def marker_absent(ctx):
    return Outcome({
        "scale200": marker_items("curtain-wall-bay", 200, False, "elevation"),
        "textless": marker_items("curtain-wall-bay", 100, True, "elevation"),
        "frontView": marker_items("curtain-wall-bay", 100, False, "front"),
        "planView": marker_items("curtain-wall-bay", 100, False, "plan"),
        "withoutSections": marker_items("solar-thermal-collector", 100, False, "elevation"),
    })


def captions(ctx):
    return Outcome([{"viewpoint": c["viewpoint"], "label": c["label"], "en": c["en"], "de": c["de"]} for c in DATA["captions"]])


def caption_of(viewpoint, label):
    return next(c["en"] for c in DATA["captions"] if c["viewpoint"] == viewpoint and c["label"] == label)


def caption_titles(ctx):
    sections = authored("curtain-wall-bay")["100"]["sections"]
    return Outcome({"frontSection": caption_of("front", sections["front"]["label"]["en"]), "planSection": caption_of("plan", sections["plan"]["label"]["en"]), "unsectioned": caption_of("front", None)})


def section_catalog(ctx):
    rows = []
    for asset_id in DATA["catalog"]:
        reps = authored(asset_id)
        planes = {}
        for rep in reps.values():
            current = {v: s["plane"] for v, s in rep.get("sections", {}).items()}
            planes = current if not planes else (planes if planes == current else {"mixed": True})
        rows.append({"id": asset_id, "planes": planes, "authoredScales": sorted(int(k) for k in reps)})
    return Outcome(rows)


def elevation_section_catalog(ctx):
    rows = []
    for asset_id in DATA["elevationCatalog"]:
        rows.append({"id": asset_id, "planes": {k: r.get("sections", {}).get("elevation", {}).get("plane") for k, r in authored(asset_id).items() if "front" not in r.get("sections", {})}})
    return Outcome(rows)


def outside(asset_id, plane):
    dims = asset(asset_id)["dimensions"]
    reach = max(dims["heightM"], dims["widthM"], dims["depthM"])
    return not box(-reach, -reach, reach, reach).contains(Point(plane, plane))


def plane_outside(ctx):
    return Outcome({"slidingDoorPlanePlane9Reported": outside("sliding-door", 9), "cookingPotElevationPlane9Reported": outside("cooking-pot", 9)})


def label_language(ctx):
    long = {"en": "Longitudinal door section", "de": "Türlängsschnitt"}
    short = {"en": "B-B", "de": "B-B"}
    return Outcome({"differentLabelsRefused": long["en"] != long["de"], "equalLabelsAccepted": short["en"] == short["de"], "shapesDifferForDifferentLabels": long["en"] != long["de"], "shapesEqualForEqualLabels": short["en"] == short["de"]})


def declared_sections(ctx):
    ids = [*DATA["catalog"], *DATA["elevationCatalog"]]
    languages, planes = True, True
    for asset_id in ids:
        dims = asset(asset_id)["dimensions"]
        reach = max(dims["heightM"], dims["widthM"], dims["depthM"])
        for rep in authored(asset_id).values():
            for section in rep.get("sections", {}).values():
                languages = languages and section["label"]["en"] == section["label"]["de"]
                planes = planes and abs(section["plane"]) <= reach
    return Outcome({"ids": sorted(ids), "noLabelLanguageIssues": languages, "noPlaneIssues": planes})


def cast_index(ctx):
    plan = authored("sliding-door")["100"]["sections"]["plan"]
    side = authored("sliding-door")["100"]["sections"].get("elevation")
    return Outcome({"plan": plan, "sideHasSection": side is not None, "indexFilePlane": plan["plane"]})


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("marker-vectors", marker_vectors)
        .oracle("side-view-marker", side_view_marker)
        .oracle("plan-marker", plan_marker)
        .oracle("marker-absent", marker_absent)
        .oracle("captions", captions)
        .oracle("caption-titles", caption_titles)
        .oracle("section-catalog", section_catalog)
        .oracle("elevation-section-catalog", elevation_section_catalog)
        .oracle("plane-outside", plane_outside)
        .oracle("label-language", label_language)
        .oracle("declared-sections", declared_sections)
        .oracle("cast-index", cast_index)
    )
