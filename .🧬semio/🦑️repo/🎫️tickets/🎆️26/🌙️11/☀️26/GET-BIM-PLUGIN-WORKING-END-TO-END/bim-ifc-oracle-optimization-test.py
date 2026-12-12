"""🧪 Ensure IFC evidence checks survive optimized Python."""
import json
import subprocess
import tempfile
import unittest
from pathlib import Path

import ifcopenshell

HERE = Path(__file__).parent

class IfcOracleOptimizationTest(unittest.TestCase):
    def test_office_and_edited_demo_checks_survive_optimization(self):
        vectors = json.loads((HERE / "bim-ifc-optimization.vectors.json").read_text())
        generated = HERE / "🗑️generated"
        generated.mkdir(exist_ok=True)
        with tempfile.TemporaryDirectory(dir=generated) as directory:
            for vector in vectors:
                with self.subTest(case=vector["case"]):
                    model = ifcopenshell.file(schema="IFC4")
                    model.create_entity("IfcProject", GlobalId=ifcopenshell.guid.new(), Name=vector["name"])
                    for _ in range(vector["walls"]):
                        model.create_entity("IfcWall", GlobalId=ifcopenshell.guid.new())
                    for index in range(vector["slabs"]):
                        model.create_entity("IfcSlab", GlobalId=ifcopenshell.guid.new(), PredefinedType="FLOOR" if index < vector["floors"] else "BASESLAB")
                    file = Path(directory) / (vector["case"] + ".ifc")
                    def run():
                        model.write(str(file))
                        return subprocess.run(["repo", "tools", "exec", "--light", "python", "--", "-O", str(HERE / "bim-ifc-oracle.py"), str(file), vector["case"]], capture_output=True, text=True)
                    self.assertEqual(run().returncode, 0)
                    model.by_type("IfcProject")[0].Name = "Wrong Project"
                    self.assertNotEqual(run().returncode, 0, "optimized Python accepted the wrong project")
                    model.by_type("IfcProject")[0].Name = vector["name"]
                    model.remove(model.by_type("IfcWall")[0])
                    self.assertNotEqual(run().returncode, 0, "optimized Python accepted a missing wall")
                    model.create_entity("IfcWall", GlobalId=ifcopenshell.guid.new())
                    if vector["slabs"]:
                        slab = model.by_type("IfcSlab")[0]
                        slab.PredefinedType = "BASESLAB"
                        self.assertNotEqual(run().returncode, 0, "optimized Python accepted a missing floor")
                        slab.PredefinedType = "FLOOR"
                        model.remove(slab)
                        self.assertNotEqual(run().returncode, 0, "optimized Python accepted a missing slab")

if __name__ == "__main__":
    unittest.main()
