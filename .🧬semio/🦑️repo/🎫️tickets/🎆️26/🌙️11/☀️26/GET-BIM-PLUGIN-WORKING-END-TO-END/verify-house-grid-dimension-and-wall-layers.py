"""📐 Verify original House grid dimension and wall layer semantics against IfcOpenShell."""
import hashlib
import json
from math import isclose, sqrt
from pathlib import Path

import ifcopenshell

ticket = Path(__file__).parent
vectors = json.loads((ticket / "house-grid-dimension-and-wall-layers.vectors.json").read_text())
source_ref = json.loads((ticket / "house-zone-and-wall-frontier.vectors.json").read_text())
raw = Path(source_ref["source"]).read_bytes()
assert hashlib.sha256(raw).hexdigest() == source_ref["sourceSha256"]
source = json.loads(raw)
dim_ref = vectors["dimension"]
dimension = source["dimensions"][dim_ref["key"]]
assert dimension["angle"] == 0
style = source["annotation_styles"][dimension["style"]]
assert style["unit"] == "Metre" and style["terminator"] == "Tick"
anchors = [source["grids"][a["Grid"]["grid"]] for a in dimension["anchors"]]
first = anchors[0]
line = (first["start"]["y"] + first["end"]["y"]) / 2 + dimension["offset"]
marks, feet = [], []
for axis in anchors:
    start, end = axis["start"], axis["end"]
    fraction = (line - start["y"]) / (end["y"] - start["y"])
    x_at = lambda t: start["x"] + (end["x"] - start["x"]) * t
    mark = (x_at(fraction), line)
    t = min(1.0, max(0.0, fraction))
    foot = (x_at(t), start["y"] + (end["y"] - start["y"]) * t)
    marks.append(mark)
    feet.append(foot)
offset = style["mark_size"] / (2 * sqrt(2))
curves = [
    (marks[0], marks[-1]),
    *[((x, y + style["gap"]), (x, line + style["overshoot"])) for x, y in feet],
    *[((x - offset, y - offset), (x + offset, y + offset)) for x, y in marks],
]
texts = [
    ((a[0] + b[0]) / 2, line + style["text_height"] * 0.6, f'{b[0] - a[0]:.{style["precision"]}f}')
    for a, b in zip(marks, marks[1:])
]
wall_type = source["wall_types"][vectors["wallType"]]
expected_layers = [(source["materials"][l["material"]]["name"], l["thickness"]) for l in wall_type["layers"]]

for cut in vectors["captureCuts"]:
    graph = ifcopenshell.open(str(ticket / cut))
    row = graph.by_id(dim_ref["product"])
    assert row.is_a() == "IfcAnnotation" and row.ObjectType == "Dimension"
    assert row.Name == dimension["name"] and row.Description == f'{marks[-1][0] - marks[0][0]:.{style["precision"]}f}'
    shape = row.Representation.Representations[0]
    assert (shape.RepresentationIdentifier, shape.RepresentationType) == ("Annotation", "Annotation2D")
    assert [item.id() for item in shape.Items] == dim_ref["lines"] + dim_ref["literals"]
    for row_id, curve in zip(dim_ref["lines"], curves, strict=True):
        points = graph.by_id(row_id).Points
        assert all(isclose(value, expected, abs_tol=1e-8) for point, pair in zip(points, curve, strict=True)
                   for value, expected in zip(point.Coordinates, pair, strict=True))
    for row_id, (x, y, literal) in zip(dim_ref["literals"], texts, strict=True):
        value = graph.by_id(row_id)
        assert value.is_a() == "IfcTextLiteralWithExtent" and value.Literal == literal
        assert all(isclose(a, b, abs_tol=1e-8) for a, b in zip(value.Placement.Location.Coordinates, (x, y), strict=True))
    sets = [row for row in graph.by_type("IfcMaterialLayerSet") if row.LayerSetName == wall_type["name"]]
    assert len(sets) == 1
    assert [(l.Material.Name, l.LayerThickness) for l in sets[0].MaterialLayers] == expected_layers
    print(f"{cut}: dimension baseline, extensions, ticks, text and four wall layers match authored inputs")

reference = ifcopenshell.file(schema="IFC2X3")
materials = {}
layers = []
for name, thickness in expected_layers:
    if name not in materials:
        materials[name] = reference.create_entity("IfcMaterial", Name=name)
    layers.append(reference.create_entity("IfcMaterialLayer", Material=materials[name], LayerThickness=thickness))
reference.create_entity("IfcMaterialLayerSet", MaterialLayers=layers, LayerSetName=wall_type["name"])
roundtrip = ifcopenshell.file.from_string(reference.to_string())
layers = roundtrip.by_type("IfcMaterialLayerSet")[0].MaterialLayers
assert [(l.Material.Name, l.LayerThickness) for l in layers] == expected_layers
assert layers[1].Material == layers[3].Material and all(l.IsVentilated is None for l in layers)
print("IfcOpenShell round-tripped the IFC2X3 layer schema and repeated material reference")
