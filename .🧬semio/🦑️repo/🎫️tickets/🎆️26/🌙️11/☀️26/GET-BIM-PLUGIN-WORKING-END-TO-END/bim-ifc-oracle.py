import json
import sys
from pathlib import Path

import ifcopenshell

path = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).parent / "🗑️generated" / "Family-House.ifc"
examples = json.loads((Path(__file__).parent / "bim-browser-expectations.json").read_text(encoding="utf-8"))
expected = examples[sys.argv[2]] if len(sys.argv) > 2 else next(example for example in examples.values() if example["file"] == path.name)
model = ifcopenshell.open(str(path))
assert model.schema == "IFC4", model.schema
projects = [project.Name for project in model.by_type("IfcProject")]
assert projects == [expected["name"]], projects
walls = model.by_type("IfcWall")
slabs = model.by_type("IfcSlab")
assert len(walls) == expected["walls"], len(walls)
assert len(slabs) == expected["slabs"], len(slabs)
floors = sum(slab.PredefinedType == "FLOOR" for slab in slabs)
assert floors == expected["floors"], floors
print(f"IfcOpenShell parsed {path}: {projects[0]}, {len(walls)} walls, {len(slabs)} slabs, {floors} floors")
