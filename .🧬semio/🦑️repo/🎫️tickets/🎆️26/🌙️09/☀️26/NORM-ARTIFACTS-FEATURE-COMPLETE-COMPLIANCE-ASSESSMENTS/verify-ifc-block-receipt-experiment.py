from pathlib import Path
import json, math, tempfile
import ifcopenshell, ifcopenshell.validate

fixture = json.loads(Path(__file__).with_name("🔣️ifc-block-receipt.json").read_text())
def document(dimensions):
    if len(dimensions) != 3 or any(not isinstance(n, (int, float)) or not math.isfinite(n) or n <= 0 for n in dimensions):
        raise ValueError("positive finite box dimensions required")
    xyz = [format(n, ".17e").replace("e+00", "e0") for n in dimensions]
    return ("ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('Geometry receipt'),'2;1');\nFILE_NAME('geometry.ifc','2025-01-01T00:00:00',('semio'),('semio'),'','','');\nFILE_SCHEMA(('IFC4'));\nENDSEC;\nDATA;\n" +
        "#1=IFCCARTESIANPOINT((0.,0.,0.));\n#2=IFCAXIS2PLACEMENT3D(#1,$,$);\n#3=IFCGEOMETRICREPRESENTATIONCONTEXT($,'Model',3,1.E-5,#2,$);\n#4=IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.);\n#5=IFCUNITASSIGNMENT((#4));\n#6=IFCPROJECT('0AAAAAAAAAAAAAAAAAAAAA',$,'Geometry receipt',$,$,$,$,(#3),#5);\n" +
        f"#7=IFCBLOCK(#2,{xyz[0]},{xyz[1]},{xyz[2]});\n#8=IFCCSGSOLID(#7);\n#9=IFCSHAPEREPRESENTATION(#3,'Body','CSG',(#8));\n#10=IFCREPRESENTATIONMAP(#2,#9);\nENDSEC;\nEND-ISO-10303-21;\n")
for case in fixture["cases"]:
    text = document(case["dimensions"])
    model = ifcopenshell.file.from_string(text)
    logger = ifcopenshell.validate.json_logger()
    ifcopenshell.validate.validate(model, logger, express_rules=True)
    assert not logger.statements, logger.statements
    block = model.by_type("IfcCsgSolid")[0].TreeRootExpression
    assert [block.XLength, block.YLength, block.ZLength] == case["dimensions"]
    assert list(block.Position.Location.Coordinates) == [0., 0., 0.]
    assert model.by_type("IfcSIUnit")[0].Name == "METRE"
    with tempfile.TemporaryDirectory(dir=Path(__file__).parent / "🗑️generated") as folder:
        path = Path(folder) / "receipt.ifc"; model.write(str(path)); assert len(ifcopenshell.open(str(path)).by_type("IfcBlock")) == 1
for dims in fixture["invalid"]:
    try: document(dims)
    except ValueError: continue
    raise AssertionError(dims)
print(f"IfcOpenShell {ifcopenshell.version} validates and reopens {len(fixture['cases'])} experimental IFC4 block documents")
