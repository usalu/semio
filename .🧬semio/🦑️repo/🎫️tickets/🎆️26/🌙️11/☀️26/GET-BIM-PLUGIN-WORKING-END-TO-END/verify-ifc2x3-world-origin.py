from pathlib import Path
import json
import ifcopenshell

ticket = Path(__file__).parent
owner = json.loads((ticket / "ifc2x3-owner-history.vectors.json").read_text())[0]["rows"]
expected = json.loads((ticket / "ifc2x3-world-origin.vectors.json").read_text())
blank = ifcopenshell.file(schema="IFC2X3").to_string()
preamble = blank.replace("DATA;\nENDSEC;", "DATA;\n" + "\n".join(owner) + "\nENDSEC;")
graph = ifcopenshell.file.from_string(preamble)
point = graph.create_entity("IfcCartesianPoint", tuple(expected["coordinates"]))
placement = graph.create_entity("IfcAxis2Placement3D", Location=point)
result = ifcopenshell.file.from_string(graph.to_string())
assert [point.id(), placement.id()] == expected["ids"]
assert result[point.id()].Coordinates == tuple(expected["coordinates"])
assert result[placement.id()].Location.id() == point.id()
assert result[placement.id()].Axis is None
assert result[placement.id()].RefDirection is None
assert result[5].is_a("IfcOwnerHistory")
print("IfcOpenShell round-tripped the world point and default axis behind owner history")
