import subprocess
import sys
from pathlib import Path
import ifcopenshell

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
reference = generated / "acceptance-1796803866284-2d4b3063" / "Family-House.ifc"
output = generated / "house-content-preview"
def review(path):
    return subprocess.run([sys.argv[1], "tools", "exec", "--light", "python", "--",
                           str(ticket / "bim-ifc-oracle.py"), str(path), "house"],
                          capture_output=True, text=True, timeout=30)

def without_body(model):
    stair, = [item for item in model.by_type("IfcStair") if item.Name == "Main Stair"]
    flight = next(item for rel in stair.IsDecomposedBy for item in rel.RelatedObjects if item.is_a("IfcStairFlight"))
    flight.Representation = None

def without_landing(model):
    stair, = [item for item in model.by_type("IfcStair") if item.Name == "Main Stair"]
    rel, = stair.IsDecomposedBy
    rel.RelatedObjects = tuple(item for item in rel.RelatedObjects if not item.is_a("IfcMember"))

correct = review(reference)
assert correct.returncode == 0, correct.stderr
for name, mutate, reason in (("ifc-flight-without-body", without_body, "has no IFC Body"),
                             ("ifc-stair-without-landing", without_landing, "IfcStair decomposition")):
    model = ifcopenshell.open(str(reference))
    mutate(model)
    control = output / f"{name}.ifc"
    model.write(str(control))
    failed = review(control)
    assert failed.returncode != 0, f"House IFC gate accepted {name}"
    assert reason in failed.stderr, failed.stderr
print("Retained House passed; IFC with a missing flight body or landing was rejected.")
