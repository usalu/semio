"""🔍 Check South annotation geometry and the authored House note against IFC."""
import hashlib
import json
from math import cos, isclose, sin, sqrt
from pathlib import Path

import ifcopenshell

ticket = Path(__file__).parent
provenance = json.loads((ticket / "house-zone-and-wall-frontier.vectors.json").read_text())
vectors = json.loads((ticket / "house-grid-dimension-and-wall-layers.vectors.json").read_text())
raw = Path(provenance["source"]).read_bytes()
assert hashlib.sha256(raw).hexdigest() == provenance["sourceSha256"]
source = json.loads(raw)

def anchor_x(anchor):
    if "WallEnd" in anchor:
        authored = anchor["WallEnd"]
        return source["walls"][authored["wall"]]["axis"]["Line"][authored["end"].lower()]["x"]
    opening = source["openings"][anchor["OpeningCentre"]["opening"]]
    line = source["walls"][opening["host"]]["axis"]["Line"]
    assert line["start"]["y"] == line["end"]["y"] == 0
    return line["start"]["x"] + opening["offset"]

for cut in vectors["captureCuts"]:
    graph = ifcopenshell.open(str(ticket / cut))
    for key, row in (("dim-g-south", 3457), ("dim-g-south-chain", 3498)):
        dimension = source["dimensions"][key]
        style = source["annotation_styles"][dimension["style"]]
        assert dimension["angle"] == 0 and style["terminator"] == "Tick"
        xs = [anchor_x(anchor) for anchor in dimension["anchors"]]
        y = dimension["offset"]
        tick = style["mark_size"] / (2 * sqrt(2))
        curves = [((min(xs), y), (max(xs), y))]
        curves.extend(((x, -style["gap"]), (x, y - style["overshoot"])) for x in xs)
        curves.extend(((x - tick, y - tick), (x + tick, y + tick)) for x in xs)
        annotation = graph.by_id(row)
        assert annotation.Name == dimension["name"]
        assert annotation.Description == f'{abs(xs[-1] - xs[0]):.{style["precision"]}f}'
        shape = annotation.Representation.Representations[0]
        for item, expected in zip(shape.Items[:len(curves)], curves, strict=True):
            for point, pair in zip(item.Points, expected, strict=True):
                assert all(isclose(a, b, abs_tol=1e-8) for a, b in zip(point.Coordinates, pair, strict=True))
        for item, (a, b) in zip(shape.Items[len(curves):], zip(xs, xs[1:]), strict=True):
            assert item.Literal == f'{abs(b - a):.{style["precision"]}f}'
            expected = ((a + b) / 2, y + style["text_height"] * 0.6)
            assert all(isclose(a, b, abs_tol=1e-8)
                       for a, b in zip(item.Placement.Location.Coordinates, expected, strict=True))
            assert item.Path == "LEFT" and item.BoxAlignment == "bottom-middle"
    note = source["text_notes"]["note-g-site"]
    height = source["annotation_styles"][note["style"]]["text_height"]
    annotation = graph.by_id(3585)
    assert annotation.is_a("IfcAnnotation") and annotation.ObjectType == "TextNote"
    assert annotation.Name == "note-g-site" and annotation.Description == note["text"]
    assert annotation.ObjectPlacement.PlacementRelTo.id() == 488
    item, = annotation.Representation.Representations[0].Items
    assert item.Literal == note["text"] and item.Path == "LEFT" and item.BoxAlignment == "bottom-middle"
    assert tuple(item.Placement.Location.Coordinates) == (note["position"]["x"], note["position"]["y"])
    assert tuple(item.Placement.RefDirection.DirectionRatios) == (cos(note["rotation"]), sin(note["rotation"]))
    assert isclose(item.Extent.SizeInX, len(note["text"]) * height * 0.55) and item.Extent.SizeInY == height
    print(f"{cut}: both South dimensions and authored note agree with the snapshot")
