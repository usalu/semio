"""🧭️ Writes the placed-building gesture cases: where a camera and its rays on the working plane lie in the world, with numpy as the independent third party."""
import json, sys
import numpy as np

PLAN = {"column": [2.0, 3.0], "columnTop": 3.0, "raise": 0.5, "camera": [10.0, -10.0, 12.0], "walls": [[10.0, 10.0], [14.0, 10.0]], "move": [[5.0, 5.0], [6.0, 7.0]]}
PLACEMENTS = {"unplaced": ([0.0, 0.0], 0.0, 0.0, 0.0), "placed": ([40.0, -25.0], 30.0, 1.2, 430.0)}

def case(name, origin, degrees, building, site):
    angle = np.radians(degrees)
    turn = np.array([[np.cos(angle), -np.sin(angle), 0.0], [np.sin(angle), np.cos(angle), 0.0], [0.0, 0.0, 1.0]])
    shift = np.array([origin[0], origin[1], building + site])
    world = lambda x, y, z: turn @ np.array([x, y, z]) + shift
    camera = world(*PLAN["camera"])
    floor = shift[2]
    def ground(x, y, z):
        seen = world(x, y, z)
        return (camera + (seen - camera) * (camera[2] - floor) / (camera[2] - seen[2]))[:2].tolist()
    top, column = PLAN["columnTop"], PLAN["column"]
    return {"name": name, "origin": origin, "rotation": float(angle), "buildingElevation": building, "siteElevation": site, "plane": float(floor), "camera": camera.tolist(), "target": world(column[0], column[1], 0.0).tolist(),
            "columnTopSeen": ground(*column, top), "columnRaisedSeen": ground(*column, top + PLAN["raise"]), "wallFloor": [world(*at, 0.0).tolist() for at in PLAN["walls"]], "moveSeen": [ground(*at, 0.0) for at in PLAN["move"]]}

text = json.dumps({"$oracle": "numpy", "plan": PLAN, "cases": [case(name, *placement) for name, placement in PLACEMENTS.items()]}, indent=2) + "\n"
for path in sys.argv[1:]:
    open(path, "w", encoding="utf-8").write(text)
