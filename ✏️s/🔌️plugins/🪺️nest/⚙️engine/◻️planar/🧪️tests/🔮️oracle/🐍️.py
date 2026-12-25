"""🔮️ Shapely oracle for planar nesting layouts.

Reads the records written by the ignored `export_layouts_for_the_oracle` test from the folder given as
first argument, rebuilds every part from the problem with its own, much finer curve flattening, and
checks overlap area, spacing distance, containment in the usable stock and utilisation.
"""

import json
import math
import sys
from pathlib import Path

from shapely import affinity
from shapely.geometry import Polygon, box
from shapely.ops import unary_union

AREA = 1e-3
LENGTH = 1e-3
UTILISATION = 0.005
SAMPLES = 720


def flatten(c):
    """📐️ Points of one contour of the fixture schema."""
    if "rectangle" in c:
        (w, h), (x, y) = c["rectangle"], c.get("at", [0, 0])
        return [(x, y), (x + w, y), (x + w, y + h), (x, y + h)]
    if "polygon" in c:
        return [tuple(p) for p in c["polygon"]]
    if "circle" in c:
        (x, y), r = c["circle"]["centre"], c["circle"]["radius"]
        return [(x + r * math.cos(math.tau * i / SAMPLES), y + r * math.sin(math.tau * i / SAMPLES)) for i in range(SAMPLES)]
    points = [tuple(c["start"])]
    for edge in c["edges"]:
        (x0, y0), ts = points[-1], [i / SAMPLES for i in range(1, SAMPLES + 1)]
        if "line" in edge:
            points.append(tuple(edge["line"]))
        elif "arc" in edge:
            (x1, y1), b = edge["arc"]["to"], edge["arc"]["bulge"]
            chord = math.hypot(x1 - x0, y1 - y0)
            offset = chord * (1 - b * b) / (4 * b)
            cx = (x0 + x1) / 2 - (y1 - y0) / chord * offset
            cy = (y0 + y1) / 2 + (x1 - x0) / chord * offset
            start, sweep, r = math.atan2(y0 - cy, x0 - cx), 4 * math.atan(b), math.hypot(x0 - cx, y0 - cy)
            points += [(cx + r * math.cos(start + sweep * t), cy + r * math.sin(start + sweep * t)) for t in ts]
        else:
            q = edge.get("quadratic")
            controls = [(x0, y0), q["control"], q["to"]] if q else [(x0, y0), *(edge["cubic"][k] for k in ("first", "second", "to"))]
            n = len(controls) - 1
            points += [tuple(sum(math.comb(n, i) * (1 - t) ** (n - i) * t**i * p[a] for i, p in enumerate(controls)) for a in (0, 1)) for t in ts]
    return points


def material(part, part_in_hole):
    """🧱️ The solid region of a part and its true area."""
    holes = [flatten(h) for h in part.get("holes", [])]
    solid = Polygon(flatten(part["outline"]), holes)
    return (solid if part_in_hole else Polygon(solid.exterior)), solid.area


def usable(sheet, grade):
    """🗒️ Region a part of the given minimum grade may occupy, the box used and the engine's stock area."""
    outline = Polygon(flatten(sheet["outline"]))
    m = {k: sheet.get("margins", {}).get(k, 0) for k in ("left", "right", "bottom", "top")}
    x0, y0, x1, y1 = outline.bounds
    widest = max(m.values())
    rectangle = outline.equals(box(x0, y0, x1, y1))
    inner = box(x0 + m["left"], y0 + m["bottom"], x1 - m["right"], y1 - m["top"]) if rectangle else outline.buffer(-widest)
    holes = [Polygon(flatten(c)) for c in sheet.get("holes", [])]
    defects = [Polygon(flatten(c)) for c in sheet.get("defects", [])]
    zones = [Polygon(flatten(z["contour"])) for z in sheet.get("zones", []) if grade is not None and z["grade"] < grade]
    blocked = unary_union([h.buffer(widest) for h in holes] + defects + zones)
    area = outline.area - sum(s.area for s in holes + defects)
    return inner.difference(blocked), inner, area


def check(record):
    """✅️ Every finding of one solved layout."""
    problem, rules = record["problem"], record["problem"].get("rules", {})
    findings, placed, used, total = [], [], {}, 0.0
    pinned_clash = "overlap" in problem["expect"].get("violations", [])
    for p in record["layout"]:
        part, sheet = problem["parts"][p["part"]], problem["stock"][p["stock"]]
        shape, area = material(part, rules.get("partInHole", True))
        if p["mirrored"]:
            shape = affinity.scale(shape, -1, 1, origin=(0, 0))
        shape = affinity.translate(affinity.rotate(shape, p["angle"], origin=(0, 0)), p["x"], p["y"])
        region, inner, sheet_area = usable(sheet, part.get("minimumGrade"))
        name = f'{p["part"]}/{p["copy"]}'
        outside = shape.difference(region.buffer(LENGTH, join_style="mitre"))
        if outside.area > AREA:
            findings.append(f"containment {name}: {outside.area:.4f} mm2 outside, bounds {[round(v, 3) for v in shape.bounds]}, box {list(inner.bounds)}")
        key = (p["stock"], p["sheet"])
        used[key] = (inner, sheet_area)
        total += area
        for other_name, other_key, other, spacing, hold in placed:
            if other_key != key or (pinned_clash and hold == p["hold"] == "pinned"):
                continue
            common = shape.intersection(other).area
            gap = rules.get("kerf", 0) + (0 if rules.get("commonLine") else max(rules.get("spacing", 0), spacing, part.get("spacing", 0)))
            if common > AREA:
                findings.append(f"overlap {other_name} {name}: {common:.4f} mm2")
            elif shape.distance(other) < gap - LENGTH:
                findings.append(f"spacing {other_name} {name}: {shape.distance(other):.4f} < {gap}")
        placed.append((name, key, shape, part.get("spacing", 0), p["hold"]))
    if rules.get("objective") == "minimise-extent":
        corner = rules.get("corner", "bottom-left")
        reach = []
        for _, key, shape, _, _ in placed:
            x0, _, x1, _ = used[key][0].bounds
            reach.append(x1 - shape.bounds[0] if "right" in corner else shape.bounds[2] - x0)
        length = max(reach, default=0)
        sheets = sum(length * (inner.bounds[3] - inner.bounds[1]) for inner, _ in used.values())
    else:
        sheets = sum(area for _, area in used.values())
    utilisation = total / sheets if sheets else 0.0
    if abs(utilisation - record["utilization"]) > UTILISATION:
        findings.append(f"utilisation {record['utilization']:.5f} engine, {utilisation:.5f} shapely")
    return findings, len(placed)


def main():
    records = sorted(Path(sys.argv[1]).glob("*.json"))
    failed = parts = 0
    for path in records:
        record = json.loads(path.read_text(encoding="utf-8"))
        findings, count = check(record)
        parts += count
        if record["violations"] != record["problem"]["expect"].get("violations", []):
            findings.append(f"engine verify reports {record['violations']}")
        failed += bool(findings)
        for finding in findings:
            print(f"{record['name']}: {finding}")
    print(f"{len(records)} layouts, {parts} placements, {failed} with findings")
    sys.exit(1 if failed or not records else 0)


if __name__ == "__main__":
    main()
