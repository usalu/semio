"""📏️ Expression nodes per pointer move of the door and window tools for walls with 0, 5, 20 and 40 openings.

python3 -I interaction-scripts/building-linear-measure.py
@see ../interaction-building-linear.md
"""
import json
import pathlib
import subprocess
import sys
import tempfile

TICKET = pathlib.Path(__file__).resolve().parents[1]
ASSETS = next(TICKET.parents[6].glob("*/*/📐️cad/*/📐️cad/*/*/*/*/*/*/*/🏢️aec.building/🕹️interactions"))
for name in ("🚪️placeDoor", "🪟️placeWindow"):
    for count in (0, 5, 20, 40):
        holes = [{"from": (2 + 4 * i) / 200, "to": (3.5 + 4 * i) / 200, "sill": 0.0, "head": 2.2} for i in range(count)]
        scene = {"grid": 0.0001, "objects": [{"id": "w", "typology": "building.building.wall", "origin": [0, -0.15, 0], "extent": [200, 0.3, 2.75], "yaw": 0, "openings": holes}]}
        events = [["pointer.move", [2.75, 0, 0]], ["pointer.move", [1.0, 0, 0]]]
        with tempfile.TemporaryDirectory() as folder:
            paths = [pathlib.Path(folder, f) for f in ("scene.json", "events.json")]
            for path, value in zip(paths, (scene, events)):
                path.write_text(json.dumps(value), encoding="utf8")
            out = subprocess.run([sys.executable, "-I", str(TICKET / "simulate-interaction.py"), str(ASSETS / f"{name}.json"), "--scene", str(paths[0]), "--script", str(paths[1])], capture_output=True, text=True, timeout=600).stdout
        moves = [line.split(": ", 1)[1] for line in out.splitlines() if "expression nodes: event" in line][1:]
        print(f"{name} openings={count}: on an opening [{moves[0]}], free spot [{moves[1]}]")
