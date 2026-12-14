"""🪟️ Verify historical window products and typed fills through IfcOpenShell."""
import hashlib
import json
from pathlib import Path
import ifcopenshell

root = Path(__file__).parent
captures = json.loads((root / "ground-bay-history.vectors.json").read_text())["captures"]
expected = [
    (996, 997, 970, 975, 995, "o-b-light-n1", "Cellar Light North East", "3$76ncyxA5TiDu7B$cs7zC", "21X$64rs$L8qWNjAZYrheJ"),
    (1016, 1017, 1005, 1007, 1015, "o-b-light-n2", "Cellar Light North West", "0mDm6ZMxWjaF6Dzm80j5mq", "3dRsTHcpXafVsyHVfPUOpz"),
]

def check(model):
    for wid, rid, oid, pid, did, key, label, guid, rel_guid in expected:
        w, r = model.by_id(wid), model.by_id(rid)
        assert w.is_a("IfcWindow") and w.GlobalId == guid and w.Tag == key and w.Name == label
        assert w.OverallHeight == 0.5 and w.OverallWidth == 0.8
        assert w.PredefinedType == "WINDOW" and w.PartitioningType == "DOUBLE_PANEL_VERTICAL"
        assert w.ObjectPlacement.id() == pid and w.Representation.id() == did
        assert r.is_a("IfcRelFillsElement") and r.GlobalId == rel_guid
        assert r.RelatingOpeningElement.id() == oid and r.RelatedBuildingElement.id() == wid

def rejects(model, obj, attr, value):
    old = getattr(obj, attr)
    setattr(obj, attr, value)
    try:
        try:
            check(model)
        except AssertionError:
            return
        raise AssertionError("accepted changed " + attr)
    finally:
        setattr(obj, attr, old)

for capture in captures:
    path = root / capture["path"]
    assert hashlib.sha256(path.read_bytes()).hexdigest() == capture["sha256"]
    model = ifcopenshell.open(str(path))
    check(model)
    w, r = model.by_id(996), model.by_id(997)
    rejects(model, w, "Name", "Foreign")
    rejects(model, w, "PartitioningType", "SINGLE_PANEL")
    rejects(model, w, "GlobalId", "0000000000000000000000")
    rejects(model, w, "Tag", "foreign")
    rejects(model, r, "RelatingOpeningElement", model.by_id(1005))
    rejects(model, r, "RelatedBuildingElement", model.by_id(1016))
    check(model)
    print(capture["path"], "product and six negative checks passed")
