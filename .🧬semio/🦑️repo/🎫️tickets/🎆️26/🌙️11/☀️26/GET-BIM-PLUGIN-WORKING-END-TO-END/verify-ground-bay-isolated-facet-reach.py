from hashlib import sha256
import json
import math
from pathlib import Path

import ifcopenshell
from ifcopenshell.util.placement import get_local_placement
import numpy as np
from shapely.geometry import LineString, Point, Polygon

ticket = Path(__file__).parent
manifest = json.loads((ticket / "ground-bay-history.vectors.json").read_text())
model_path = json.loads((ticket / "house-zone-and-wall-frontier.vectors.json").read_text())["source"]
model = json.loads(Path(model_path).read_text())
wall = model["walls"]["w-g-bay"]
arc = wall["axis"]["Arc"]
a, b = ([arc[key]["x"], arc[key]["y"]] for key in ("start", "end"))
delta = np.array(b) - a
bulge = arc["bulge"]
centre = (np.array(a) + b) / 2 + np.array([-delta[1], delta[0]]) * (1 - bulge * bulge) / (4 * bulge)
radial = np.array(a) - centre
radius, begin = np.linalg.norm(radial), math.atan2(radial[1], radial[0])
sweep = 4 * math.atan(bulge)
thickness = sum(item["thickness"] for item in model["wall_types"][wall["wall_type"]]["layers"])
angles = np.linspace(begin, begin + sweep, 4097)
band = LineString(centre + radius * np.column_stack((np.cos(angles), np.sin(angles)))).buffer(thickness / 2, cap_style=2)

for capture in manifest["captures"]:
    path = ticket / capture["path"]
    assert sha256(path.read_bytes()).hexdigest() == capture["sha256"]
    source = ifcopenshell.open(str(path))
    prop, group, link = (source.by_id(item) for item in (5174, 5175, 5176))
    wall_entity = source.by_id(706)
    assert (wall_entity.Name, wall_entity.Tag) == ("Ground Bay", "w-g-bay")
    assert (prop.Name, prop.NominalValue.is_a(), prop.NominalValue.wrappedValue) == (
        "DerivedRows", "IfcLabel", "Pset_WallCommon.ThermalTransmittance",
    )
    assert group.Name == "Semio_Authoring" and group.HasProperties == (prop,)
    assert link.RelatingPropertyDefinition == group and link.RelatedObjects == (wall_entity,)
    room = next(item for item in source.by_type("IfcSpace") if item.ObjectType == "sp-g4")
    placement = np.linalg.inv(get_local_placement(room.ObjectPlacement))
    ring = [np.array(item.Coordinates[:2]) for item in room.Representation.Representations[0].Items[0].SweptArea.OuterCurve.Points][:-1]
    polygon = Polygon(ring)
    assert polygon.exterior.is_ccw
    openings = []
    for relation in source.by_type("IfcRelVoidsElement"):
        if relation.RelatingBuildingElement.Tag != "w-g-bay":
            continue
        opening = relation.RelatedOpeningElement
        authored = model["openings"][opening.Tag]
        angle = begin + math.copysign(authored["offset"] / radius, sweep)
        xy = centre + radius * np.array([math.cos(angle), math.sin(angle)])
        assert np.allclose(xy, (placement @ get_local_placement(opening.ObjectPlacement))[:2, 3], atol=1e-8, rtol=0)
        width = model["window_types"][authored["kind"]["Window"]["window_type"]]["width"]
        openings.append((opening.Tag, xy, width))
    assert len(openings) == 3
    facets = []
    for index, (first, last) in enumerate(zip(ring, ring[1:] + ring[:1])):
        length = math.dist(first, last)
        if length >= 1e-6:
            facets.append((index, first, last, length, (last - first) / length))
    candidates = []
    for i, (index, first, last, length, tangent) in enumerate(facets):
        if i == 0 or i + 1 == len(facets):
            continue
        corner = min(np.linalg.norm(tangent - facets[i - 1][4]), np.linalg.norm(tangent - facets[i + 1][4]))
        if corner <= 1e-5:
            continue
        normal = np.array([tangent[1], -tangent[0]])
        count = max(1, math.ceil(length / 0.5))
        point = first + (last - first) * (count // 2 + 0.5) / count
        near = point + 0.002 * normal
        far = point + (thickness + 0.002) * normal
        if not band.contains(Point(near)) or polygon.covers(Point(far)):
            continue
        bounds = {}
        for tag, xy, width in openings:
            relative = xy - first
            reach = np.dot(relative, tangent)
            bounds[tag] = max(-reach - width / 2, reach - width / 2 - length)
        clearance = min(bounds.values())
        if clearance > 1e-5:
            candidates.append((clearance, index, length, corner, tuple(point), tuple(near), tuple(far), bounds))
    assert candidates, capture["path"]
    station = begin + sweep / 32
    reference = centre + (radius - thickness / 2) * np.array([math.cos(station), math.sin(station)])
    selected = min(facets, key=lambda row: math.dist((row[1] + row[2]) / 2, reference))
    best, = (candidate for candidate in candidates if candidate[1] == selected[0])
    assert best[0] > 1e-3 and 1e-4 <= best[2] <= 0.5
    assert best[3] > 1e-5
    fraction = (math.atan2(best[4][1] - centre[1], best[4][0] - centre[0]) - begin) / sweep
    print('best station', fraction)
    print(capture["path"], "candidates", len(candidates), "best", best)
