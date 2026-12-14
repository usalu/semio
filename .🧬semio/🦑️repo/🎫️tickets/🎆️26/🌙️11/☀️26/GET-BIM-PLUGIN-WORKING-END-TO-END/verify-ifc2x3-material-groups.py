from pathlib import Path
import json
import ifcopenshell

ticket = Path(__file__).parent
owner = json.loads((ticket / "ifc2x3-owner-history.vectors.json").read_text())[0]["rows"]
subcontexts = json.loads((ticket / "ifc2x3-subcontexts-material.vectors.json").read_text())["subcontexts"]
groups = json.loads((ticket / "ifc2x3-material-groups.vectors.json").read_text())
blank = ifcopenshell.file(schema="IFC2X3").to_string()
preamble = blank.replace("DATA;\nENDSEC;", "DATA;\n" + "\n".join(owner) + "\nENDSEC;")
graph = ifcopenshell.file.from_string(preamble)
point = graph.create_entity("IfcCartesianPoint", (0.0, 0.0, 0.0))
world = graph.create_entity("IfcAxis2Placement3D", Location=point)
north = graph.create_entity("IfcDirection", (-0.049979169, 0.99875026))
model = graph.create_entity("IfcGeometricRepresentationContext", ContextType="Model",
    CoordinateSpaceDimension=3, Precision=1e-6, WorldCoordinateSystem=world, TrueNorth=north)
for sub in subcontexts:
    graph.create_entity("IfcGeometricRepresentationSubContext", ContextIdentifier=sub["identifier"],
        ContextType="Model", ParentContext=model, TargetView=sub["view"])
material = graph.create_entity("IfcMaterial", "Clay Block")
assert material.id() == 13
for group in groups:
    props = [graph.create_entity("IfcPropertySingleValue", name, None, graph.create_entity(kind, value), None)
        for name, kind, value in group["properties"]]
    entity = graph.create_entity("IfcExtendedMaterialProperties", material, props, None, group["name"])
    assert entity.id() == group["id"]
fresh = ifcopenshell.file.from_string(graph.to_string())
for group in groups:
    m, props, description, name = fresh[group["id"]]
    assert m.id() == 13 and name == group["name"] and description is None
    assert [(p.Name, p.NominalValue.is_a(), p.NominalValue.wrappedValue) for p in props] == [tuple(v) for v in group["properties"]]
print("IfcOpenShell round-tripped all three IFC2X3 Clay Block property groups and their eight typed values")
