"""🔮️ Standard-library oracle for the energy 3d window views (wave A row 8).

Run from the repository root: `python3 -I <this file>` checks the fixtures, `--write` regenerates them.
"""
import json, math, sys
from pathlib import Path

W = Path("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️model")
FIXTURES = W / "🧪️tests/🧫️fixtures"
CONFIG = W / "🎚️config/🧪️tests/🧫️fixtures"
TOLERANCE = 1e-9


def box(x0, y0, z0, x1, y1, z1):
    return [[[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]],
            [[x1, y1, z0], [x0, y1, z0], [x0, y1, z1], [x1, y1, z1]],
            [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]]]


def geometry():
    rows = [("empty", [], [], []), ("bestest-box", box(0, 0, 0, 8, 6, 2.7), [], []), ("offset-negative-elevated", box(-30, -12, 3, -18, -2, 6), [], []),
            ("elongated-north-south", box(0, 0, 0, 4, 60, 3), [], []), ("tiny", box(1, 1, 0, 2, 2, 1), [], []),
            ("window-and-shading-widen-box", box(0, 0, 0, 8, 6, 2.7), [[[1, -0.2, 0.2], [4, -0.2, 0.2], [4, -0.2, 2.2]]], [[[8, 0, 3], [20, 0, 3], [20, 6, 4]]])]
    return [{"name": n, "surfaces": s, "fenestrations": f, "shading": h} for n, s, f, h in rows]


def extremes(rings):
    columns = list(zip(*[point for ring in rings for point in ring]))
    return ([min(c) for c in columns], [max(c) for c in columns]) if columns else None


def pose(position, target, zoom):
    return {"position": [float(v) for v in position], "target": [float(v) for v in target], "zoom": float(zoom)}


def plan_pose(case):
    low, high = extremes(case["surfaces"] + case["fenestrations"] + case["shading"]) or ([0, 0, 0], [0, 0, 0])
    cx, cy = (low[0] + high[0]) / 2, (low[1] + high[1]) / 2
    return pose([cx, cy, high[2] + max(high[0] - low[0], high[1] - low[1], 10)], [cx, cy, low[2]], 50)


def model_pose(case):
    found = extremes(case["surfaces"] + case["shading"])
    if found:
        low, high = found
        centre = [(a + b) / 2 for a, b in zip(low, high)]
        distance = 1.8 * max(1.0, *(b - a for a, b in zip(low, high)))
    else:
        centre, distance = [0.0, 0.0, 0.0], 8.0
    return pose([centre[0] + distance, centre[1] - distance, centre[2] + 0.7 * distance], centre, 1)


def nudged(value, revision):
    back = [p - t for p, t in zip(value["position"], value["target"])]
    length = math.sqrt(sum(v * v for v in back))
    direction = [v / length for v in back] if length > 0 else [0.0, 0.0, 1.0]
    step = (revision % 1000 + 1) * 1e-5
    return {**value, "position": [p + d * step for p, d in zip(value["position"], direction)]}


def state(plan=False, framed=False, revision=0, published=None, saved=None):
    return {"plan": plan, "framed": framed, "revision": revision, **({"published": published} if published else {}), **({"saved": saved} if saved else {})}


def show(plan, preset, camera, view):
    echo_of_preset = view["framed"] and view.get("published") == camera
    left = None if echo_of_preset else camera
    three = view.get("saved") if view["plan"] else left
    revision = view["revision"] + 1
    published = nudged(preset if plan else three or preset, revision)
    return published, state(plan, not plan and three is None, revision, published, three if plan else None)


def auto_fit(camera, view):
    return not view["plan"] and (view["framed"] or view.get("published") != camera)


def transitions():
    case = geometry()[1]
    orbit, pan = pose([20, -15, 11], [4, 3, 1], 1), pose([5.5, 2, 12.7], [5.5, 2, 0], 71)
    camera, view, rows, sent = None, state(), [], None
    for name, action in [("never-moved-plan", "view-plan"), ("never-moved-back", "view-3d"), ("3d-again-unmoved", "view-3d"), ("orbit", orbit), ("plan", "view-plan"),
                         ("plan-again", "view-plan"), ("pan-in-plan", pan), ("plan-after-pan", "view-plan"), ("back-to-orbit", "view-3d"), ("plan-once-more", "view-plan"), ("back-again", "view-3d")]:
        if isinstance(action, dict):
            camera = sent = action
            row = {"name": name, "action": "set-camera", "camera": action}
        else:
            before = camera
            plan = action == "view-plan"
            camera, view = show(plan, plan_pose(case) if plan else model_pose(case), camera, view)
            assert before is None or max(abs(a - b) for a, b in zip(before["position"], camera["position"])) > 1e-6 or before["target"] != camera["target"], name
            assert sent is None or camera["target"] != sent["target"] or max(abs(a - b) for a, b in zip(sent["position"], camera["position"])) > 1e-6, f"{name}: the host would take it for its own echo"
            row = {"name": name, "action": action}
        rows.append({**row, "expected": {"camera": camera, "plan": view["plan"], "autoFit": auto_fit(camera, view)}})
    by_name = {row["name"]: row["expected"]["camera"] for row in rows}
    assert max(abs(a - b) for a, b in zip(by_name["back-to-orbit"]["position"], orbit["position"])) < 1e-3 and by_name["back-to-orbit"]["target"] == orbit["target"]
    return rows


def screen(position, target, up, point, perspective):
    def unit(a):
        return [x / math.sqrt(sum(y * y for y in a)) for x in a]

    def cross(a, b):
        return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]

    forward = unit([t - p for t, p in zip(target, position)])
    right = unit(cross(forward, up))
    top = cross(right, forward)
    relative = [a - b for a, b in zip(point, position)]
    depth = sum(a * b for a, b in zip(relative, forward)) if perspective else 1
    return [sum(a * b for a, b in zip(relative, axis)) / depth for axis in (right, top)]


def walls_stay_parallel(case, view):
    corners = [point for ring in case["surfaces"] for point in ring]
    edges = [(a, b) for a in corners for b in corners if a[:2] == b[:2] and a[2] < b[2]]
    for a, b in edges:
        low, high = (screen(view["position"], view["target"], [0, 1, 0], p, False) for p in (a, b))
        assert math.dist(low, high) < TOLERANCE, f"{case['name']}: a vertical edge leans"
    east, north = (screen(view["position"], view["target"], [0, 1, 0], [view["target"][0] + x, view["target"][1] + y, view["target"][2]], False) for x, y in ((1, 0), (0, 1)))
    assert east[0] > 0.999999 and north[1] > 0.999999, f"{case['name']}: east is not right or north is not up"
    if edges:
        assert any(math.dist(*(screen(view["position"], view["target"], [0, 1, 0], p, True) for p in edge)) > 1e-3 for edge in edges), "a perspective would have leaned"


def targets(window_id, focused, windows):
    models = [w["id"] for w in windows if w["kind"] == "energy.model.3d"]
    chosen = next((i for i in (window_id, focused) if i in models), None)
    return [chosen] if chosen else models


COMMANDS = [{"action": "view-plan", "keybinding": "shift+p", "label": {"en": "View plan", "de": "Draufsicht"}},
            {"action": "view-3d", "keybinding": "shift+o", "label": {"en": "View 3D", "de": "3D-Ansicht"}}]


HINTS = {"en": "Walls are edge-on in the plan view. Press Shift+O for the 3D view, or use the command “Add window by values”.",
         "de": "In der Draufsicht stehen die Wände hochkant. Mit Umschalt+O zur 3D-Ansicht wechseln oder den Befehl „Fenster nach Werten hinzufügen“ verwenden."}


def hints():
    back = COMMANDS[1]["keybinding"].removeprefix("shift+").upper()
    assert f"Shift+{back}" in HINTS["en"] and f"Umschalt+{back}" in HINTS["de"], "the hint names another key than the 3d view has"
    return [{"utility": u, "plan": p, "locale": locale, "expected": HINTS[locale] if u == "draw-window" and p else None}
            for u in ("select", "draw-zone", "draw-window") for p in (False, True) for locale in ("en", "de")]


def fixtures():
    cases = geometry()
    plan = {"command": COMMANDS[0], "tolerance": TOLERANCE, "cases": [{**c, "expected": plan_pose(c)} for c in cases]}
    for case in plan["cases"]:
        walls_stay_parallel(case, case["expected"])
    left, right, table = ({"id": i, "kind": k} for i, k in (("left", "energy.model.3d"), ("right", "energy.model.3d"), ("table", "energy.zones")))
    rows = [("calling-model-window", "right", "left", [left, right, table]), ("focused-model-window", "table", "right", [left, right, table]),
            ("every-model-window", "table", None, [left, right, table]), ("no-caller", None, None, [left, table]), ("no-model-window", "table", "table", [table])]
    commands = {"commands": COMMANDS, "tolerance": TOLERANCE, "poses": [{**c, "expected": model_pose(c)} for c in cases],
                "targets": [{"name": n, "windowId": w, "focusedWindowId": f, "windows": ws, "expected": targets(w, f, ws)} for n, w, f, ws in rows], "transitions": transitions(), "hints": hints()}
    files = {FIXTURES / "🧭️plan-pose/🔣️.json": plan, FIXTURES / "🧭️view-commands/🔣️.json": commands}
    preset, moved = plan_pose(cases[1]), pose([20, -15, 11], [4, 3, 1], 1)
    camera, view = show(True, preset, moved, state())
    applied = {"status": "applied", "messages": []}
    before, after = {"camera": moved}, {"camera": camera, "view": view}
    vectors = [("🧭️show-view/✅️plan", {"kind": "show-view", "plan": True, "preset": preset}, before, after, {"camera": camera, "view": view}, applied),
               ("🧭️restore-view/✅️restore", {"kind": "restore-view", "camera": moved, "view": state()}, after, {"camera": moved}, {"camera": moved, "view": state()}, applied)]
    for folder, mutation, was, now, diff, outcome in vectors:
        for name, value in (("🦠️mutation", mutation), ("📸️snapshot/⬅️before", was), ("📸️snapshot/➡️after", now), ("🔺️diff", diff), ("🎯️outcome", outcome)):
            files[CONFIG / folder / name / "🔣️.json"] = value
    return files


for path, built in fixtures().items():
    document = json.loads(json.dumps(built))
    if "--write" in sys.argv:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(document, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    assert json.loads(path.read_text(encoding="utf-8")) == document, f"fixture differs: {path}"
    assert len(str(path.resolve())) <= 256, f"path too long: {path}"
print(f"ok {len(fixtures())} fixture files, {len(geometry())} poses per view, {len(transitions())} transitions")
