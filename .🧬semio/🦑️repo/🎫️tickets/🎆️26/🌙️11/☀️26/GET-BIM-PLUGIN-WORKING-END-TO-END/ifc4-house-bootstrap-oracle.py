from pathlib import Path
import argparse
import hashlib
import json
import math
import re

import ifcopenshell

parser = argparse.ArgumentParser()
parser.add_argument("source", type=Path)
parser.add_argument("--expected-sha256")
args = parser.parse_args()
raw = args.source.read_bytes()
digest = hashlib.sha256(raw).hexdigest()
if args.expected_sha256:
    assert digest == args.expected_sha256, digest
spec = json.loads(Path(__file__).with_name("ifc4-house-bootstrap-vectors.json").read_text())
model = ifcopenshell.open(str(args.source))
assert model.schema == spec["schema"]
row_ids = [int(value) for value in re.findall(rb"(?m)^#(\d+)\s*=", raw)]
assert row_ids[:7] == list(range(1, 8))

def entity(item, name):
    value = model.by_id(item["id"])
    assert value.is_a(name), value
    return value

origin = entity(spec["origin"], "IfcCartesianPoint")
assert list(origin.Coordinates) == spec["origin"]["coordinates"]
placement = entity(spec["placement"], "IfcAxis2Placement3D")
assert placement.Location.id() == spec["placement"]["location"]
assert placement.Axis is None and placement.RefDirection is None
north = entity(spec["north"], "IfcDirection")
angle = spec["trueNorthRadians"]
expected = [round(-math.sin(angle), spec["decimalPlaces"]), round(math.cos(angle), spec["decimalPlaces"])]
assert list(north.DirectionRatios) == spec["north"]["ratios"] == expected
context = entity(spec["context"], "IfcGeometricRepresentationContext")
assert context.ContextType == spec["context"]["type"]
assert context.CoordinateSpaceDimension == spec["context"]["dimension"]
assert context.Precision == spec["context"]["precision"]
assert context.WorldCoordinateSystem.id() == spec["context"]["worldCoordinateSystem"]
assert context.TrueNorth.id() == spec["context"]["trueNorth"]
for entry in spec["subcontexts"]:
    subcontext = entity(entry, "IfcGeometricRepresentationSubContext")
    assert subcontext.ContextIdentifier == entry["identifier"]
    assert subcontext.ContextType == context.ContextType
    assert subcontext.ParentContext.id() == context.id()
    assert subcontext.TargetView == entry["view"]
assert row_ids[:12] == list(range(1, 13))
for entry in spec["units"]:
    unit = entity(entry, "IfcSIUnit")
    assert unit.UnitType == entry["type"] and unit.Name == entry["name"]
    assert unit.Prefix is None
assignment = entity(spec["unitAssignment"], "IfcUnitAssignment")
assert [unit.id() for unit in assignment.Units] == spec["unitAssignment"]["units"]
print(ifcopenshell.version, model.schema, digest, "verified 12 startup and unit rows")
