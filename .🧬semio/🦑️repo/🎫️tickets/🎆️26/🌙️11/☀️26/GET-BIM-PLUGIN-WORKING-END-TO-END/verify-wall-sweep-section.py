"""🧱️ Check authored sweep section receipts in both retained IFC captures."""
import json
from pathlib import Path
import runpy

root = Path(__file__).parent
frame = runpy.run_path(str(root / "verify-wall-sweep-run-frame.py"))
fixture = json.loads((root / "ifc-wall-sweep-section-vectors.json").read_text())

def check_section(model, run):
    solid = model.by_id(run["solid"])
    profile = solid.SweptArea
    contour = profile.OuterCurve
    assert profile.is_a("IfcArbitraryClosedProfileDef") and profile.id() == run["profile"]
    assert contour.is_a("IfcPolyline") and contour.id() == run["curve"]
    ring = fixture["pointIds"] + fixture["pointIds"][:1]
    assert [point.id() for point in contour.Points] == ring
    coordinates = fixture["corners"] + fixture["corners"][:1]
    assert [list(point.Coordinates) for point in contour.Points] == coordinates
    assert solid.Depth == run["length"]

for capture in frame["fixture"]["captures"]:
    model = frame["ifcopenshell"].open(str(root / capture["path"]))
    for run in fixture["runs"]:
        check_section(model, run)
    first = fixture["runs"][0]
    contour = model.by_id(first["curve"])
    initial = contour.Points
    contour.Points = (initial[0], initial[3], initial[2], initial[1], initial[4])
    try:
        try:
            check_section(model, first)
        except AssertionError:
            pass
        else:
            raise AssertionError("reversed sweep contour accepted")
    finally:
        contour.Points = initial
    print(capture["path"], "both ordered sweep sections and reversed-contour rejection passed")
