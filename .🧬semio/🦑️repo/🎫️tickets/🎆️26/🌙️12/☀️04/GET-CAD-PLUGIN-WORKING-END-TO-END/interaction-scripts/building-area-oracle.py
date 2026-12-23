"""⚖️ Replays the building-area rows of the interaction-commits fixture in the simulator and compares every committed box."""
import importlib.util, json, math, pathlib, sys

root = pathlib.Path(__file__).resolve().parents[8]
cad = root / "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any"
spec = importlib.util.spec_from_file_location("simulator", pathlib.Path(__file__).resolve().parents[1] / "simulate-interaction.py")
sim = importlib.util.module_from_spec(spec)
spec.loader.exec_module(sim)
fixture = json.loads((cad / "✏️editor/⚙️engine/🕹️interaction/🧪️tests/🧫️fixtures/🧾️interaction-commits/🔣️.json").read_text())
scene = {"objects": fixture["scene"]["objects"] + fixture["scene"]["wires"]}
assets = {}
for path in (cad / "📚️examples/🖼️assets/🏗️modelDefinitions").glob("*/🕹️interactions/*.json"):
    data = json.loads(path.read_text())
    assets[data["id"]] = data
mine = ("placeSlab", "placeCeiling", "placeRoof", "placeStair", "placeFoundation", "placeColumn", "placeMushroomColumn", "placeConcreteWall")
close = lambda a, b: all(abs(x - y) < 1e-6 for x, y in zip(a, b))
failures = total = 0
for case in fixture["cases"]:
    if case["interaction"].rsplit(".", 1)[1] not in mine:
        continue
    total += 1
    session = sim.Session(assets[case["interaction"]], scene, assets)
    for step in case["steps"]:
        payload = {key: value for key, value in step.items() if key != "event"}
        session.apply(step["event"], payload or None)
    params = session.commit_params() if session.can_commit() else {}
    boxes = [{**{k: v for k, v in box.items() if k != "shape" or v}, "extent": [*box["extent"][:2], params.get("height", box["extent"][2])]} for box in params.get("parts", [])]
    wanted = case["expect"]["objects"]
    same = len(boxes) == len(wanted)
    for box, row in zip(boxes, wanted):
        origin = box["origin"]
        same = same and close(origin, row["origin"]) and close(box["extent"], row["extent"]) and abs(box.get("yaw", 0) - row.get("yaw", 0)) < 1e-6 and close(box.get("mitre", [0, 0]), row.get("mitre", [0, 0]))
    if not same:
        failures += 1
        print("FAIL", case["interaction"], session.state, json.dumps(boxes)[:600], "wanted", json.dumps(wanted)[:600])
print(f"{total} fixture cases, {failures} failures")
sys.exit(1 if failures else 0)
