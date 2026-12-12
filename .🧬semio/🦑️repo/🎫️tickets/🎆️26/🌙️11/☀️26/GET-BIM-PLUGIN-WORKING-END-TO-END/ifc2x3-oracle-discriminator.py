import runpy
import sys
from pathlib import Path
import ifcopenshell
import ifcopenshell.guid

root = Path(__file__).parent
oracle = Path(sys.argv[1]).resolve()
output = root / "🗑️generated" / "ifc2x3-oracle-discriminator.ifc"
output.parent.mkdir(parents=True, exist_ok=True)
model = ifcopenshell.file(schema="IFC2X3")
model.create_entity("IfcProject", GlobalId=ifcopenshell.guid.new(), Name="Family House")
for kind, count in (("IfcWall", 30), ("IfcSlab", 15)):
    for _ in range(count):
        model.create_entity(kind, GlobalId=ifcopenshell.guid.new())
model.write(str(output))

def check(scenario):
    sys.argv = [str(oracle), str(output), scenario]
    runpy.run_path(str(oracle), run_name="__main__")

check("house-ifc2x3")
try:
    check("house")
except AssertionError:
    pass
else:
    raise AssertionError("IFC2X3 accepted as IFC4")
model.remove(model.by_type("IfcWall")[0])
model.write(str(output))
try:
    check("house-ifc2x3")
except AssertionError:
    pass
else:
    raise AssertionError("29 walls accepted")
print("IfcOpenShell schema and count discriminators passed")
