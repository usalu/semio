"""⚖️ For every construct case of the commit fixture, replays the asset in the simulator and checks that the previewed parts equal the committed parts and the body the commit oracle expects, in bounds and volume.

Usage: `python3 -I verify-preview-law.py`"""
import importlib.util, json, math, pathlib, sys

HERE = pathlib.Path(__file__).resolve().parent
ROOT = next(p for p in HERE.parents if (p / "✏️s").is_dir())
PLUGIN = ROOT / "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any"
spec = importlib.util.spec_from_file_location("sim", HERE / "simulate-interaction.py")
sim = importlib.util.module_from_spec(spec)
spec.loader.exec_module(sim)
fixture = json.loads((PLUGIN / "✏️editor/⚙️engine/🕹️interaction/🧪️tests/🧫️fixtures/🧾️interaction-commits/🔣️.json").read_text(encoding="utf8"))
assets = {json.loads(p.read_text(encoding="utf8"))["id"]: p for p in (PLUGIN / "📚️examples/🖼️assets/🏗️modelDefinitions").glob("*/🕹️interactions/*.json")}
WIRES = [{"typology": "spatial.shape.curve.polyline", **wire} for wire in fixture["scene"]["wires"]]


def measure(parts):
    """World bounds and total volume of a list of parts."""
    corners = [c for part in parts for c in sim.part_corners(part)]
    volume = sum(sim.part_volume(part) for part in parts)
    return [min(c[i] for c in corners) for i in range(3)] + [max(c[i] for c in corners) for i in range(3)], volume


def same(a, b):
    return all(math.isclose(x, y, abs_tol=1e-6) for x, y in zip(a[0], b[0])) and math.isclose(a[1], b[1], abs_tol=1e-6)


def built(params, name):
    parts = sim.box_parts(params.get(name)) or []
    return sim.raised(parts, params["height"]) if name == "parts" and params.get("height") is not None else parts


def member(objects, name):
    """The scene object `name`, or the `<wire>/<n>` segment of a wire."""
    for obj in objects:
        if obj["id"] == name:
            return obj
    wire, index = name.rsplit("/", 1)
    points = next(o for o in objects if o["id"] == wire)["points"]
    return {"id": name, "object": wire, "points": points[int(index):int(index) + 2]}


def replay(interaction, steps, objects):
    """The commit parameters and the parts last previewed before them."""
    path = assets[interaction]
    session = sim.Session(json.loads(path.read_text(encoding="utf8")), {"objects": objects}, sim.load_registry(path))
    if steps[0].get("event") != "start" and any(h["event"] == "start" for h in sim.state_of(session.spec, session.state).get("on", [])):
        session.apply("start", None)
    shown = []
    for step in steps:
        if "select" in step:
            session.apply("selection.changed", {"targets": [sim.selection_record(member(objects, i)) for i in step["select"]]})
        else:
            payload = {k: v for k, v in step.items() if k != "event"} or None
            session.apply(step["event"], payload.get("payload", payload) if payload else None)
        for item, row in sim.display(session.spec, session.state, session.context):
            if item["kind"] == "parts" and row and row.get("parts"):
                shown.append(row["parts"])
        if session.can_commit():
            return session.spec["commit"]["operation"]["action"], session.commit_params(), shown
    raise AssertionError(f"{interaction}: no commit, state {session.state}")


failures, checked, hosted = [], 0, 0
for number, case in enumerate(fixture["cases"]):
    if ".construct" not in case["interaction"] and ".place" not in case["interaction"]:
        continue
    objects = fixture["scene"]["objects"] + WIRES
    for step in case.get("prelude", []):
        _, params, _ = replay(step["interaction"], step["steps"], objects)
        objects = objects + [{"id": f"made{i}", "typology": params.get("typology"), "body": "box", **part} for i, part in enumerate(built(params, "parts"))]
    action, params, shown = replay(case["interaction"], case["steps"], objects)
    if action not in ("construct.parts", "construct.hosted"):
        continue
    checked += 1
    parts = built(params, "parts")
    if any(sim.body_of(part) == "sphere" for part in parts):
        failures.append((number, "a previewed box would commit a sphere"))
    if not parts:
        failures.append((number, case["interaction"], action, "commits no parts", sorted(params)))
        continue
    body = measure(parts)
    previews = [sim.raised(rows, params["height"]) if params.get("height") is not None else rows for rows in shown]
    if not any(same(measure(rows), body) and len(rows) == len(parts) for rows in previews + shown):
        failures.append((number, "no preview matches the committed parts", body, [measure(rows) for rows in shown[-2:]]))
    expect = case["expect"]
    if "objects" in expect:
        wanted = [{**o, "yaw": o.get("yaw", 0)} for o in expect["objects"]]
        if len(wanted) != len(parts) or any(not same(measure([a]), measure([b])) for a, b in zip(parts, wanted)):
            failures.append((number, case["interaction"], "preview differs from the oracle's bodies", measure(parts), measure(wanted)))
    if action == "construct.hosted":
        hosted += 1
        low, high = expect["bounds"]
        if any(body[0][i] < low[i] - 1e-6 or body[0][i + 3] > high[i] + 1e-6 for i in range(3)):
            failures.append((number, "a previewed part leaves the host bounds", body[0]))
for failure in failures:
    print(failure)
print(f"{checked} construct cases ({hosted} hosted): {checked - len({f[0] for f in failures})} hold")
sys.exit(1 if failures else 0)
