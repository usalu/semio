#!/usr/bin/env python3
"""🪟 Verify the separate west host, void and window fill in the pinned House exports."""

from pathlib import Path
import hashlib
import json
import ifcopenshell

root = Path(__file__).parent
fixture = json.loads((root / "ifc-house-west-void-fill-vectors.json").read_text())
common = fixture["common"]
rows = fixture["rows"]

def load_verified(path, expected):
    content = path.read_bytes()
    assert hashlib.sha256(content).hexdigest() == expected
    return content

def validate(model):
    wall, wall_body, wall_place, opening, void_body, void_place, window, void, fill = (model.by_id(rows[key]) for key in ("wall", "wall_body", "wall_place", "opening", "void_body", "void_place", "window", "void", "fill"))
    assert wall.is_a("IfcWall") and wall.Tag == fixture["host"]
    assert opening.is_a("IfcOpeningElement") and opening.Tag == fixture["opening"]
    assert window.is_a("IfcWindow") and window.Tag == opening.Tag
    assert wall.ObjectPlacement == wall_place
    assert wall_body.Depth == fixture["host_depth"] and wall_body.ExtrudedDirection.id() == rows["up"]
    assert any(item == wall_body for shape in wall.Representation.Representations for item in shape.Items)
    assert opening.ObjectPlacement == void_place and void_place.PlacementRelTo == wall_place
    assert any(item == void_body for shape in opening.Representation.Representations for item in shape.Items)
    assert void_body.Depth == fixture["void_depth"] and void_body.ExtrudedDirection.id() == rows["up"]
    assert [void_body.SweptArea.XDim, void_body.SweptArea.YDim] == fixture["void_profile_dims"]
    assert void.is_a("IfcRelVoidsElement") and void.RelatingBuildingElement == wall and void.RelatedOpeningElement == opening
    assert list(wall.HasOpenings) == [void]
    assert fill.is_a("IfcRelFillsElement") and fill.RelatingOpeningElement == opening and fill.RelatedBuildingElement == window
    assert list(opening.HasFillings) == [fill] and window.ObjectPlacement.PlacementRelTo == void_place
    assert [window.OverallWidth, window.OverallHeight] == fixture["window_dims"]
    assert wall.id() < opening.id() < void.id() < window.id() < fill.id()

def mutate(model, case):
    if case == "void_wrong_host":
        model.by_id(rows["void"]).RelatingBuildingElement = model.by_id(659)
    elif case == "fill_wrong_opening":
        model.by_id(rows["fill"]).RelatingOpeningElement = next(row for row in model.by_type("IfcOpeningElement") if row.id() != rows["opening"])
    elif case == "void_reparented":
        model.by_id(rows["void_place"]).PlacementRelTo = model.by_id(486)
    elif case == "host_extrusion_replaced":
        model.by_id(rows["wall_body"]).Depth = fixture["void_depth"]
    else:
        raise ValueError(case)

source = json.loads(load_verified(Path(common["source"]), common["source_sha256"]))
authoring = source["openings"][fixture["opening"]]
assert authoring["host"] == fixture["host"]
for capture in common["captures"]:
    path = root / capture["path"]
    load_verified(path, capture["sha256"])
    validate(ifcopenshell.open(str(path)))
    for case in fixture["reject"]:
        model = ifcopenshell.open(str(path))
        mutate(model, case)
        try:
            validate(model)
        except AssertionError:
            continue
        raise AssertionError("accepted mutation " + case)
    print(json.dumps({"ifcopenshell": ifcopenshell.version, "capture": capture["sha256"], "opening": fixture["opening"], "rejected": fixture["reject"]}))
