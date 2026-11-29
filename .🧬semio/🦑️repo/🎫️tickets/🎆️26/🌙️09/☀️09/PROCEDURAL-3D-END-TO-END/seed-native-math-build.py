"""🧮 Seed the private Math build with completed compiler units from the same read-only workspace."""
import json
from pathlib import Path
import subprocess

generated = Path(__file__).resolve().parent / "🗑️generated"
brep = generated/"native-brep"
math = generated/"native-math"
assert not math.exists()
units = set()
for line in (generated/"brep-direct-warm.log").open():
    if not line.startswith('{"reason":"compiler-artifact"'):
        continue
    try:
        unit=json.loads(line)
    except json.JSONDecodeError:
        continue
    for name in unit["filenames"]:
        path=Path(name)
        if path.parent.name=="out" and path.is_relative_to(brep/"build") and path.is_file():
            units.add(path.parent.parent.relative_to(brep))
for unit in sorted(units):
    (math/unit.parent).mkdir(exist_ok=True,parents=True)
    subprocess.run(["cp","-cRp",str(brep/unit),str(math/unit)],check=True)
print("Seeded",len(units),"completed compiler units",flush=True)
