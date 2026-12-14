"""🌀️ Independently check House Bay window source geometry against IFC captures."""
import hashlib
import json
import math
from pathlib import Path
import ifcopenshell

root = Path(__file__).parent
asset = Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🏡️house/📸️snapshot.json")
assert hashlib.sha256(asset.read_bytes()).hexdigest() == "739888a95a3e846ebf2c05f64c93d4daf098527bfcff26eb01f72a4d69c15a7b"
model = json.loads(asset.read_text())
captures = json.loads((root / "ground-bay-history.vectors.json").read_text())["captures"]
ids = [f"o-{floor}-bay-{i}" for floor in ("g", "u") for i in range(1, 4)]
def close(a, b):
    assert len(a) == len(b) and all(math.isclose(x, y, abs_tol=1e-8, rel_tol=0) for x, y in zip(a, b))
def check(m, key):
    o = model["openings"][key]
    wall = model["walls"][o["host"]]
    assert wall["location"] == "Center" and "StoreyTop" in wall["top"] and "base_slab" not in wall
    arc = wall["axis"]["Arc"]
    a, b, bulge = arc["start"], arc["end"], arc["bulge"]
    dx, dy = b["x"]-a["x"], b["y"]-a["y"]
    cx = (a["x"]+b["x"])/2 - dy*(1-bulge*bulge)/(4*bulge)
    cy = (a["y"]+b["y"])/2 + dx*(1-bulge*bulge)/(4*bulge)
    radius = math.hypot(a["x"]-cx, a["y"]-cy)
    angle = math.atan2(a["y"]-cy,a["x"]-cx) + math.copysign(o["offset"]/radius,bulge)
    point = [cx+radius*math.cos(angle),cy+radius*math.sin(angle)]
    tangent = [-math.copysign(1,bulge)*math.sin(angle),math.copysign(1,bulge)*math.cos(angle),0]
    kind = model["window_types"][o["kind"]["Window"]["window_type"]]
    width, height, sill = o.get("width",kind["width"]), o.get("height",kind["height"]), o.get("sill_override",kind["sill"])
    thickness = sum(layer["thickness"] for layer in model["wall_types"][wall["wall_type"]]["layers"])
    opening, = [e for e in m.by_type("IfcOpeningElement") if e.Tag == key]
    relation, = opening.VoidsElements
    assert relation.RelatingBuildingElement.Tag == o["host"]
    assert opening.ObjectPlacement.PlacementRelTo == relation.RelatingBuildingElement.ObjectPlacement
    frame = opening.ObjectPlacement.RelativePlacement
    close(frame.Location.Coordinates, point+[wall["base_offset"]+sill])
    close(frame.RefDirection.DirectionRatios,tangent)
    solid, = opening.Representation.Representations[0].Items
    close([solid.SweptArea.XDim,solid.SweptArea.YDim,solid.Depth],[width,thickness,height])
    fills, = opening.HasFillings
    fill = fills.RelatedBuildingElement
    assert fill.is_a("IfcWindow") and fill.Tag == key and fill.ObjectPlacement.PlacementRelTo == opening.ObjectPlacement
    close([fill.OverallWidth,fill.OverallHeight],[width,height])
    assert any(fill in rel.RelatedObjects and rel.RelatingType.Tag == o["kind"]["Window"]["window_type"] for rel in m.by_type("IfcRelDefinesByType"))
    return opening
def rejected(fn):
    try:
        fn()
    except AssertionError:
        return
    raise AssertionError("altered IFC passed")
for capture in captures:
    path = root / capture["path"]
    assert hashlib.sha256(path.read_bytes()).hexdigest() == capture["sha256"]
    m = ifcopenshell.open(str(path))
    for key in ids:
        check(m,key)
    opening = check(m,ids[0])
    solid = opening.Representation.Representations[0].Items[0]
    old = solid.SweptArea.XDim
    solid.SweptArea.XDim = old + 0.1
    rejected(lambda: check(m,ids[0]))
    solid.SweptArea.XDim = old
    direction = opening.ObjectPlacement.RelativePlacement.RefDirection
    old = direction.DirectionRatios
    direction.DirectionRatios = (1.0,0.0,0.0)
    rejected(lambda: check(m,ids[0]))
    direction.DirectionRatios = old
    check(m,ids[0])
    print(capture["path"], "six Bay windows and two negative mutations passed")
