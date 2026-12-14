"""🌀️ Compare authored Bay window fills with retained IFCs via IfcOpenShell."""
import hashlib
import json
from pathlib import Path
import ifcopenshell

root = Path(__file__).parent
captures = json.loads((root / "ground-bay-history.vectors.json").read_text())["captures"]
snapshot = json.loads(Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🏡️house/📸️snapshot.json").read_text())
keys = ["o-g-bay-1", "o-g-bay-2", "o-g-bay-3"]

def close(actual, expected):
    assert len(actual) == len(expected) and all(abs(a - b) < 1e-9 for a, b in zip(actual, expected))

def check(model):
    windows = {w.Tag: w for w in model.by_type("IfcWindow")}
    for key in keys:
        opening = snapshot["openings"][key]
        kind = snapshot["window_types"][opening["kind"]["Window"]["window_type"]]
        assert opening["host"] == "w-g-bay" and opening.get("reveal_depth") is None
        assert not opening["flip_hand"] and not opening["flip_facing"] and kind["panes"] == 3
        width = opening.get("width", kind["width"])
        height = opening.get("height", kind["height"])
        inset, depth = kind["frame_width"], kind["frame_depth"]
        w = windows[key]
        assert w.PartitioningType == "TRIPLE_PANEL_VERTICAL"
        close((w.OverallWidth, w.OverallHeight), (width, height))
        axis = w.ObjectPlacement.RelativePlacement
        close(axis.Axis.DirectionRatios, (0.0, -1.0, 0.0))
        close(axis.RefDirection.DirectionRatios, (1.0, 0.0, 0.0))
        frame, glazing = w.Representation.Representations[0].Items
        outer = [(-width/2, 0), (width/2, 0), (width/2, height), (-width/2, height), (-width/2, 0)]
        inner = [(-width/2+inset, inset), (width/2-inset, inset), (width/2-inset, height-inset), (-width/2+inset, height-inset), (-width/2+inset, inset)]
        for actual, expected in zip(frame.SweptArea.OuterCurve.Points, outer): close(actual.Coordinates, expected)
        for actual, expected in zip(frame.SweptArea.InnerCurves[0].Points, inner): close(actual.Coordinates, expected)
        assert len(frame.SweptArea.OuterCurve.Points) == len(outer) and len(frame.SweptArea.InnerCurves[0].Points) == len(inner)
        close((frame.Depth, glazing.Depth), (depth, 0.024))
        close(frame.Position.Location.Coordinates, (0, 0, -depth/2))
        close(glazing.Position.Location.Coordinates, (0, 0, -0.012))
        close(glazing.SweptArea.Position.Location.Coordinates, (0, height/2))
        close((glazing.SweptArea.XDim, glazing.SweptArea.YDim), (width-2*inset, height-2*inset))

for capture in captures:
    path = root / capture["path"]
    assert hashlib.sha256(path.read_bytes()).hexdigest() == capture["sha256"]
    model = ifcopenshell.open(str(path))
    check(model)
    glass = model.by_id(1099)
    old = glass.XDim
    glass.XDim = old + 0.1
    try:
        try: check(model)
        except AssertionError: pass
        else: raise AssertionError("foreign glazing width accepted")
    finally: glass.XDim = old
    check(model)
    print(capture["path"], "three Bay fills and negative glazing passed")
