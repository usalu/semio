from pathlib import Path
import hashlib
import json
import math
import ifcopenshell

ticket = Path(__file__).parent
owner = json.loads((ticket / "ifc2x3-owner-history.vectors.json").read_text())[0]["rows"]
expected = json.loads((ticket / "ifc2x3-geometric-context.vectors.json").read_text())
source = Path(expected["source"]).read_bytes()
assert hashlib.sha256(source).hexdigest() == expected["sourceSha256"]
sites = json.loads(source)["sites"]
angle = sites[min(sites)]["true_north"]
north = (-math.sin(angle), math.cos(angle))
assert all(abs(a - b) < 1e-9 for a, b in zip(north, expected["trueNorth"]))
blank = ifcopenshell.file(schema="IFC2X3").to_string()
preamble = blank.replace("DATA;\nENDSEC;", "DATA;\n" + "\n".join(owner) + "\nENDSEC;")
graph = ifcopenshell.file.from_string(preamble)
origin = graph.create_entity("IfcCartesianPoint", (0.0, 0.0, 0.0))
world = graph.create_entity("IfcAxis2Placement3D", Location=origin)
direction = graph.create_entity("IfcDirection", north)
context = graph.create_entity("IfcGeometricRepresentationContext", ContextType="Model",
    CoordinateSpaceDimension=3, Precision=expected["precision"], WorldCoordinateSystem=world, TrueNorth=direction)
res = ifcopenshell.file.from_string(graph.to_string())
assert [direction.id(), context.id()] == expected["ids"]
model = res[context.id()]
assert model.ContextIdentifier is None and model.ContextType == "Model"
assert model.CoordinateSpaceDimension == 3 and model.Precision == expected["precision"]
assert model.WorldCoordinateSystem.id() == world.id()
assert model.TrueNorth.id() == direction.id()
assert all(abs(a - b) < 1e-9 for a, b in zip(model.TrueNorth.DirectionRatios, expected["trueNorth"]))
print("IfcOpenShell round-tripped the authored House north and IFC2X3 Model context")
