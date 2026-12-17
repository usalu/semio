import json
from pathlib import Path
from runpy import run_path
import sys

sys.dont_write_bytecode = True
ticket = Path(__file__).parent
terrain_mesh = run_path(str(ticket / "gis-isolated-probe.py"))["terrain_mesh"]
fixture = json.loads((ticket / "gis-terrain-mesh-fixture.json").read_text())
document = fixture["document"]
for row in fixture["cases"]:
    candidate = {"schema": row.get("schema", document["schema"]), "mesh": document["mesh"] | row.get("mesh", {})}
    expected = {key: row[key] for key in ("vertices", "triangles") if key in row}
    try:
        actual = terrain_mesh(json.dumps(candidate).encode())
    except ValueError:
        assert not expected, row["name"]
    else:
        assert actual == expected, row["name"]
print(f'Terrain mesh probe passed {len(fixture["cases"])} cases')
