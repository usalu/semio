"""🧪️ Check the bounded upgrade geometry with the pinned EnergyPlus converter."""
import json
import os
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
FIXTURE = json.loads((HERE / "upgrade-idf-geometry.fixture.json").read_text())
def valid_runtime(path):
    try:
        if not path.is_file():
            return False
        version = subprocess.run([str(path), "--version"], capture_output=True, text=True, check=True, timeout=10)
        return "25.2.0" in version.stdout + version.stderr
    except (OSError, subprocess.SubprocessError):
        return False

RUNTIME = HERE / "🗑️generated/energyplus-oracle/runtime" / ("energyplus.exe" if os.name == "nt" else "energyplus")
if not valid_runtime(RUNTIME):
    locator = HERE / "energyplus-oracle-locator.ts"
    process = subprocess.Popen(["repo", "tools", "exec", "--light", "bun", "--", str(locator)], stdout=subprocess.PIPE, text=True, bufsize=1)
    selected = None
    for line in process.stdout:
        if line.startswith("SEMIO_ENERGYPLUS_PATH="):
            selected = Path(json.loads(line.partition("=")[2]))
        else:
            print(line, end="", file=sys.stderr, flush=True)
    if process.wait() != 0 or selected is None or not valid_runtime(selected):
        raise SystemExit("The pinned EnergyPlus 25.2.0 oracle is unavailable; see the repository toolchain error above")
    RUNTIME = selected
if sys.argv[1:] == ["--check-runtime"]:
    print("EnergyPlus 25.2.0 is ready for the upgrade geometry check")
    raise SystemExit(0)
OUT = Path(sys.argv[2]).resolve() if len(sys.argv) == 3 else HERE / "🗑️generated/upgrade-idf-oracle"
OUT.mkdir(parents=True, exist_ok=True)

def faces(zone):
    x, y, z = zone["min"]
    X, Y, Z = zone["max"]
    return [((x,y,z),(x,Y,z),(X,Y,z),(X,y,z)), ((x,y,Z),(X,y,Z),(X,Y,Z),(x,Y,Z)), ((x,y,z),(X,y,z),(X,y,Z),(x,y,Z)), ((X,y,z),(X,Y,z),(X,Y,Z),(X,y,Z)), ((X,Y,z),(x,Y,z),(x,Y,Z),(X,Y,Z)), ((x,Y,z),(x,y,z),(x,y,Z),(x,Y,Z))]

records = ["Version,25.2;", "Building,Upgrade geometry;", "GlobalGeometryRules,UpperLeftCorner,Counterclockwise,World;"]
for z in FIXTURE["zones"]:
    name = z["name"]
    records.append(f"Zone,{name},0,0,0,0;")
    for i, face in enumerate(faces(z)):
        kind = "Floor" if i == 0 else "Roof" if i == 1 else "Wall"
        coords = ",".join(str(value) for vertex in face for value in vertex)
        records.append(f"BuildingSurface:Detailed,{name} face {i},{kind},Construction,{name},,Outdoors,,SunExposed,WindExposed,,4,{coords};")
if len(sys.argv) == 3:
    source = Path(sys.argv[1]).resolve()
elif len(sys.argv) == 1:
    source = OUT / "upgrade-geometry.idf"
    source.write_text("\n".join(records) + "\n")
else:
    raise SystemExit("expected an IDF path and output directory")
converted_file = OUT / (source.stem + ".epJSON")
converted_file.unlink(missing_ok=True)
run = subprocess.run([str(RUNTIME), "--convert-only", "--output-directory", str(OUT), str(source)], capture_output=True, text=True, timeout=30)
if run.returncode:
    raise RuntimeError(run.stdout + run.stderr)
converted = json.loads(converted_file.read_text())
assert all(z["name"] in converted["Zone"] for z in FIXTURE["zones"])
actual = {}
for surface in converted["BuildingSurface:Detailed"].values():
    points = tuple(sorted(tuple(v["vertex_" + axis + "_coordinate"] for axis in "xyz") for v in surface["vertices"]))
    actual.setdefault(surface["zone_name"], []).append(points)
for zone in FIXTURE["zones"]:
    expected = sorted(tuple(sorted(face)) for face in faces(zone))
    assert sorted(actual[zone["name"]]) == expected
print("PASS: EnergyPlus 25.2 converts both named boxes and their twelve exact faces")
