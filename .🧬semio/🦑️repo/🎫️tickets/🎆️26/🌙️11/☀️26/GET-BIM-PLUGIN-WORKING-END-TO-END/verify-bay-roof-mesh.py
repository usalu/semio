"""🏠️ Verify the pinned historical Bay roof layer mesh."""
import hashlib
import json
from pathlib import Path
import ifcopenshell

root = Path(__file__).parent
captures = json.loads((root / "ground-bay-history.vectors.json").read_text())["captures"]
vector_path = root / "bay-roof-mesh-vectors.json"

def digest(rows):
    canonical = json.dumps(rows, separators=(",", ":"), ensure_ascii=True)
    return hashlib.sha256(canonical.encode()).hexdigest()

def extract(model):
    points = [list(row) for row in model.by_id(1960).CoordList]
    faces = [list(row) for row in model.by_id(1961).CoordIndex]
    return {"points": len(points), "faces": len(faces), "pointDigest": digest(points), "faceDigest": digest(faces),
            "firstPoint": points[0], "lastPoint": points[-1], "firstFace": faces[0], "lastFace": faces[-1]}

def check(model, expected, flipped=False):
    actual = extract(model)
    if flipped:
        face = list(model.by_id(1961).CoordIndex[0])
        face[1], face[2] = face[2], face[1]
        rows = [list(row) for row in model.by_id(1961).CoordIndex]
        rows[0] = face
        actual["faceDigest"] = digest(rows)
    assert actual == expected
    faces = model.by_id(1961)
    assert faces.Coordinates.id() == 1960
    shape = model.by_id(1962)
    assert shape.RepresentationIdentifier == "Body" and shape.RepresentationType == "Tessellation" and [x.id() for x in shape.Items] == [1961]
    definition = model.by_id(1963)
    assert [x.id() for x in definition.Representations] == [1962]
    placement = model.by_id(1964)
    assert placement.PlacementRelTo.id() == 482 and placement.RelativePlacement.id() == 2
    slab = model.by_id(1965)
    assert slab.is_a("IfcSlab") and slab.Tag == "rf-bay:layer0" and slab.PredefinedType == "ROOF" and slab.ObjectPlacement.id() == 1964 and slab.Representation.id() == 1963

models = []
for capture in captures:
    path = root / capture["path"]
    assert hashlib.sha256(path.read_bytes()).hexdigest() == capture["sha256"]
    models.append((capture["path"], ifcopenshell.open(str(path))))
expected = json.loads(vector_path.read_text())
for path, model in models:
    check(model, expected)
    try: check(model, expected, flipped=True)
    except AssertionError: pass
    else: raise AssertionError("flipped face accepted")
    print(path, "mesh parity passed; flipped face rejected")
