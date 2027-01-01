"""🚪 Checks the new IDF omission fixture with the pinned EnergyPlus converter."""
import json
import os
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

ticket = Path(__file__).parent.resolve()
directory = ticket / "🗑️generated"
runtime = directory / "energyplus-oracle" / "runtime" / ("energyplus.exe" if os.name == "nt" else "energyplus")
source = Path(sys.argv[1])
law = json.loads(Path(sys.argv[2]).read_text(encoding="utf-8"))["energyPlus"]
version = subprocess.run([runtime, "--version"], capture_output=True, text=True, check=True)
assert "25.2.0" in version.stdout + version.stderr
with TemporaryDirectory(prefix="opening-", dir=directory) as work:
    completed = subprocess.run([runtime, "--convert-only", "--output-directory", work, source.resolve()],
                               cwd=work, capture_output=True, text=True)
    assert completed.returncode == 0, completed.stdout + completed.stderr
    files = list(Path(work).glob("*.epJSON"))
    assert len(files) == 1, files
    document = json.loads(files[0].read_text(encoding="utf-8"))
    door = document["FenestrationSurface:Detailed"][law["omittedName"]]
    assert door["surface_type"] == "Door", door
    assert door["building_surface_name"] == law["idfHost"], door
    assert door["construction_name"] == law["missingConstruction"], door
    vertices = [[door[f"vertex_{i}_{axis}_coordinate"] for axis in "xyz"] for i in range(1, 5)]
    assert vertices == law["ring"], vertices
    assert law["idfHost"] in document["BuildingSurface:Detailed"]
    assert law["missingConstruction"] not in document["Construction"]
print("EnergyPlus 25.2.0 independently read the exact skipped-door fixture and all four IDF vertices")
