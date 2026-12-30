"""🧪 Verify real Office IFC identities and HEA solids, including damaged-body refusal."""
import importlib.util
from pathlib import Path

import ifcopenshell

path = Path(__file__).with_name("office-profile-oracle.py")
loader = importlib.util.spec_from_file_location("office_profile_oracle", path)
oracle = importlib.util.module_from_spec(loader)
loader.loader.exec_module(oracle)
fixture = Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏢️ifc4/🏢️example-office/🏢️example-office.ifc")
model = ifcopenshell.open(str(fixture))
result = oracle.inspect_model(model)
assert len(result["tags"]) == 156
for tag in oracle.spec["targets"]:
    row = result["targets"][tag]
    assert row["watertight"]
    assert row["type"] == oracle.spec["beamType"] and row["profileKind"] == "Family" and row["family"] == oracle.spec["family"]
    assert abs(row["volume"] - oracle.spec["volume"]) < oracle.spec["tolerance"]
    assert all(abs(a - b) < oracle.spec["tolerance"] for a, b in zip(row["extents"], oracle.spec["extents"]))
    assert all(any(abs(y - a) < oracle.spec["tolerance"] and abs(z - b) < oracle.spec["tolerance"] for a, b in row["section"]) for y, z in oracle.spec["section"])
beam = next(beam for beam in model.by_type("IfcBeam") if beam.Tag == oracle.spec["targets"][0])
mesh = next(rep for rep in beam.Representation.Representations if rep.RepresentationIdentifier == "Body").Items[0]
assert mesh.is_a("IfcTriangulatedFaceSet")
original_points = mesh.Coordinates.CoordList
mesh.Coordinates.CoordList = tuple((x, y, z * 2) for x, y, z in original_points)
try:
    changed = oracle.inspect_model(model)["targets"][beam.Tag]
    assert abs(changed["volume"] - oracle.spec["volume"]) > oracle.spec["tolerance"]
    assert any(abs(a - b) > oracle.spec["tolerance"] for a, b in zip(changed["extents"], oracle.spec["extents"]))
finally:
    mesh.Coordinates.CoordList = original_points
original_faces = mesh.CoordIndex
mesh.CoordIndex = original_faces[1:]
try:
    try:
        damaged = oracle.inspect_model(model)["targets"][beam.Tag]
        assert not damaged["watertight"] or abs(damaged["volume"] - oracle.spec["volume"]) > oracle.spec["tolerance"]
    except (RuntimeError, ValueError):
        pass
finally:
    mesh.CoordIndex = original_faces
body = beam.Representation
beam.Representation = None
try:
    try:
        oracle.inspect_model(model)
    except (RuntimeError, ValueError):
        pass
    else:
        raise AssertionError("Missing beam body accepted")
finally:
    beam.Representation = body
other = next(beam for beam in model.by_type("IfcBeam") if beam.Tag == oracle.spec["targets"][1])
original = other.Tag
other.Tag = beam.Tag
try:
    try:
        oracle.inspect_model(model)
    except ValueError:
        pass
    else:
        raise AssertionError("Duplicate beam identity accepted")
finally:
    other.Tag = original
print("PASS: IfcOpenShell 0.8.4.post1 Office HEA shapes, distorted geometry and missing-body/duplicate-tag refusals")
