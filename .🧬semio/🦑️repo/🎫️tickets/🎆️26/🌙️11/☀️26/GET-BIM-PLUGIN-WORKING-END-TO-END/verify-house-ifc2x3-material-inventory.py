from pathlib import Path
import hashlib
import json
import ifcopenshell

ticket = Path(__file__).parent
vectors = json.loads((ticket / "house-ifc2x3-material-inventory.vectors.json").read_text())
raw = Path(vectors["source"]).read_bytes()
assert hashlib.sha256(raw).hexdigest() == vectors["sourceSha256"]
materials = json.loads(raw)["materials"]
assert len(materials) == vectors["count"]

def groups(key, mat):
    return [
        ("Pset_MaterialCommon", [("MassDensity","IfcMassDensityMeasure",mat["density"])]),
        ("Pset_MaterialThermal", [("ThermalConductivity","IfcThermalConductivityMeasure",mat["conductivity"]),
            ("SpecificHeatCapacity","IfcSpecificHeatCapacityMeasure",mat["specific_heat"])]),
        ("Semio_Authoring", [("Id","IfcLabel",key),("Category","IfcLabel",mat["category"]),
            ("Red","IfcReal",mat["color"]["r"]),("Green","IfcReal",mat["color"]["g"]),("Blue","IfcReal",mat["color"]["b"])]),
    ]

def property_rows(rows):
    return [(v.Name,v.NominalValue.is_a(),v.NominalValue.wrappedValue) for v in rows]

for capture in json.loads((ticket / "ground-bay-history.vectors.json").read_text())["captures"]:
    p = ticket / capture["path"]
    assert hashlib.sha256(p.read_bytes()).hexdigest() == capture["sha256"]
    model = ifcopenshell.open(str(p))
    order = model.by_type("IfcMaterial")
    assert [m.Name for m in order] == [materials[key]["name"] for key in sorted(materials)]
    for key, actual in zip(sorted(materials), order):
        by_name = {v.Name:v for v in actual.HasProperties}
        for name, props in groups(key, materials[key]):
            assert property_rows(by_name[name].Properties) == props
    print(capture["path"], len(order), "materials have the source order and values")

owner = json.loads((ticket / "ifc2x3-owner-history.vectors.json").read_text())[0]["rows"]
subcontexts = json.loads((ticket / "ifc2x3-subcontexts-material.vectors.json").read_text())["subcontexts"]
blank = ifcopenshell.file(schema="IFC2X3").to_string()
preamble = blank.replace("DATA;\nENDSEC;", "DATA;\n" + "\n".join(owner) + "\nENDSEC;")
graph = ifcopenshell.file.from_string(preamble)
point = graph.create_entity("IfcCartesianPoint", (0.0,0.0,0.0))
world = graph.create_entity("IfcAxis2Placement3D", Location=point)
north = graph.create_entity("IfcDirection", (-0.049979169,0.99875026))
model = graph.create_entity("IfcGeometricRepresentationContext", ContextType="Model",
    CoordinateSpaceDimension=3, Precision=1e-6, WorldCoordinateSystem=world, TrueNorth=north)
for sub in subcontexts:
    graph.create_entity("IfcGeometricRepresentationSubContext", ContextIdentifier=sub["identifier"],
        ContextType="Model", ParentContext=model, TargetView=sub["view"])
expected_groups = []
for ordinal, key in enumerate(sorted(materials)):
    source = materials[key]
    material = graph.create_entity("IfcMaterial", source["name"])
    assert material.id() == vectors["first"] + ordinal * vectors["stride"]
    for name, rows in groups(key, source):
        props = [graph.create_entity("IfcPropertySingleValue", prop,None,graph.create_entity(kind,value),None)
            for prop,kind,value in rows]
        result = graph.create_entity("IfcExtendedMaterialProperties",material,props,None,name)
        expected_groups.append((result.id(),material.id(),name,rows))
assert expected_groups[-1][0] == vectors["final"]
fresh = ifcopenshell.file.from_string(graph.to_string())
for row, owner, name, props in expected_groups:
    material, fields, description, label = fresh[row]
    assert material.id() == owner and description is None and label == name
    assert property_rows(fields) == props
print("IFC2X3 round-trip", len(materials), "materials through row", vectors["final"])
