from pathlib import Path
import json
import ifcopenshell

ticket = Path(__file__).parent
owner = json.loads((ticket / "ifc2x3-owner-history.vectors.json").read_text())[0]["rows"]
expected = json.loads((ticket / "ifc2x3-subcontexts-material.vectors.json").read_text())
blank = ifcopenshell.file(schema="IFC2X3").to_string()
preamble = blank.replace("DATA;\nENDSEC;", "DATA;\n" + "\n".join(owner) + "\nENDSEC;")
graph = ifcopenshell.file.from_string(preamble)
origin = graph.create_entity("IfcCartesianPoint", (0.0, 0.0, 0.0))
world = graph.create_entity("IfcAxis2Placement3D", Location=origin)
direction = graph.create_entity("IfcDirection", (-0.049979169, 0.99875026))
context = graph.create_entity("IfcGeometricRepresentationContext", ContextType="Model",
    CoordinateSpaceDimension=3, Precision=1e-6, WorldCoordinateSystem=world, TrueNorth=direction)
for case in expected["subcontexts"]:
    sub = graph.create_entity("IfcGeometricRepresentationSubContext", ContextIdentifier=case["identifier"],
        ContextType="Model", ParentContext=context, TargetView=case["view"])
    assert sub.id() == case["id"]
material = graph.create_entity("IfcMaterial", expected["material"]["name"])
assert material.id() == expected["material"]["id"]
actual = ifcopenshell.file.from_string(graph.to_string())
for case in expected["subcontexts"]:
    sub = actual[case["id"]]
    assert [sub.ContextIdentifier, sub.ContextType, sub.ParentContext.id(), sub.TargetView] == [case["identifier"], "Model", 9, case["view"]]
assert tuple(actual[material.id()]) == (expected["material"]["name"],)
print("IfcOpenShell round-tripped the three IFC2X3 subcontexts and single-argument Clay Block material")
