"""↔️ Independent implementation of `move-selection` over the snapshot JSON: writes (`--write`) and verifies the language-agnostic fixtures, checks exact restoration, and cross-checks translations and volumes with numpy."""
import copy, json, math, pathlib, sys
import numpy as np

ROOT = pathlib.Path(__file__).resolve()
while not (ROOT / "✏️s").is_dir():
    ROOT = ROOT.parent
ANY = ROOT / "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any"
FIXTURES = ANY / "🧪️tests/🧫️fixtures/🧬️mutations"
OUT = FIXTURES / "🧭️selection/↔️move"
NEAR, FLAT, SMALL = 0.01, 0.001, 0.01


class Refused(Exception):
    def __init__(self, code):
        self.code = code


def add(a, b): return [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
def sub(a, b): return [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
def mul(a, f): return [a[0] * f, a[1] * f, a[2] * f]
def dot(a, b): return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
def cross(a, b): return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
def size(a): return math.sqrt(dot(a, a))
def unit(a): return mul(a, 1.0 / size(a))
def gap(a, b): return math.sqrt((a[0] - b[0]) * (a[0] - b[0]) + (a[1] - b[1]) * (a[1] - b[1]))


def area_vector(ring):
    total = [0.0, 0.0, 0.0]
    for i in range(len(ring)):
        total = add(total, cross(ring[i], ring[(i + 1) % len(ring)]))
    return mul(total, 0.5)


def frame(ring):
    n = unit(area_vector(ring))
    u = cross([0.0, 0.0, 1.0], n)
    u = unit(u) if size(u) > 1e-12 else [1.0, 0.0, 0.0]
    return ring[0], u, cross(n, u), n


def flat(f, p):
    o = sub(p, f[0])
    return [dot(o, f[1]), dot(o, f[2])]


def lift(f, q): return add(f[0], add(mul(f[1], q[0]), mul(f[2], q[1])))
def box(ring): return [min(p[0] for p in ring), min(p[1] for p in ring)], [max(p[0] for p in ring), max(p[1] for p in ring)]


def volume(model, zone):
    total = 0.0
    for s in model["surfaces"]:
        if s["zone_id"] == zone:
            centre = [0.0, 0.0, 0.0]
            for p in s["vertices_m"]:
                centre = add(centre, p)
            total += dot(mul(centre, 1.0 / len(s["vertices_m"])), area_vector(s["vertices_m"]))
    return abs(total) / 3.0


def footprint_box(model, zone):
    points = [p for s in model["surfaces"] if s["zone_id"] == zone for p in s["vertices_m"]]
    return [min(p[i] for p in points) for i in range(3)], [max(p[i] for p in points) for i in range(3)]


def overlapping(model, a, b):
    """Zones of these fixtures are axis-aligned boxes, so common volume is box intersection."""
    (lo_a, hi_a), (lo_b, hi_b) = footprint_box(model, a), footprint_box(model, b)
    return all(min(hi_a[i], hi_b[i]) - max(lo_a[i], lo_b[i]) > NEAR for i in range(3))


def partner(surface):
    condition = surface["outside_boundary_condition"]
    return condition["Interzone"] if isinstance(condition, dict) else None


def coupled(model, zone, moved):
    zones = [zone]
    by_id = {s["id"]: s for s in model["surfaces"]}
    for current in zones:
        for s in model["surfaces"]:
            if s["zone_id"] == current and partner(s) is not None and any(moved(p) for p in s["vertices_m"]):
                other = by_id[partner(s)]["zone_id"]
                if other not in zones:
                    zones.append(other)
    return zones


def shift(model, zones, moved, delta):
    for s in model["surfaces"]:
        if s["zone_id"] in zones:
            s["vertices_m"] = [add(p, delta) if moved(p) else p for p in s["vertices_m"]]


def same_plane_pair(a, b):
    f = frame(a["vertices_m"])
    if dot(f[3], unit(area_vector(b["vertices_m"]))) > -0.999 or any(abs(dot(sub(p, f[0]), f[3])) > NEAR for p in b["vertices_m"]):
        return False
    one, two = [flat(f, p) for p in a["vertices_m"]], [flat(f, p) for p in b["vertices_m"]]
    return len(one) == len(two) and all(any(gap(p, q) < NEAR for q in two) for p in one)


def move(model, ids, delta):
    """The document after `move-selection`, or `Refused`."""
    if not ids:
        raise Refused("mutation.invariant")
    zones = [i for i in ids if any(z["id"] == i for z in model["zones"])]
    faces = [i for i in ids if i not in zones and any(s["id"] == i for s in model["surfaces"])]
    windows = [i for i in ids if i not in zones + faces and any(w["id"] == i for w in model["fenestrations"])]
    if set(ids) - set(zones + faces + windows):
        raise Refused("mutation.target-missing")
    after = copy.deepcopy(model)
    everything = lambda p: True
    for zone in dict.fromkeys(zones):
        shift(after, [zone], everything, delta)
    for face in dict.fromkeys(faces):
        s = next(s for s in model["surfaces"] if s["id"] == face)
        if s["zone_id"] in zones:
            continue
        ring = s["vertices_m"]
        n = unit(area_vector(ring))
        if abs(n[2]) < 0.1:
            across = unit([n[0], n[1], 0.0])
            push = mul(across, dot(delta, across))
            if size(push) <= FLAT:
                continue
            moved = lambda p, ring=ring: any(gap(c, p) < NEAR for c in ring)
            shift(after, coupled(model, s["zone_id"], moved), moved, push)
        elif abs(delta[2]) > FLAT:
            moved = lambda p, ring=ring: any(size(sub(c, p)) < NEAR for c in ring)
            shift(after, coupled(model, s["zone_id"], moved), moved, [0.0, 0.0, delta[2]])
        else:
            shift(after, [s["zone_id"]], everything, [delta[0], delta[1], 0.0])
    hosts = {s["id"]: s for s in model["surfaces"]}
    new_hosts = {s["id"]: s for s in after["surfaces"]}
    for w in after["fenestrations"]:
        old, new = hosts[w["surface_id"]]["vertices_m"], new_hosts[w["surface_id"]]["vertices_m"]
        if old == new or not w["vertices_m"]:
            continue
        was, now = frame(old), frame(new)
        shifts = [sub(b, a) for a, b in zip(old, new)]
        uniform = all(size(sub(shifts[0], other)) < FLAT for other in shifts)
        was_low, now_low = box([flat(was, p) for p in old])[0], box([flat(now, p) for p in new])[0]
        low, high = box([flat(now, p) for p in new])
        held = all(abs(dot(sub(p, now[0]), now[3])) <= FLAT and all(low[i] - FLAT <= flat(now, p)[i] <= high[i] + FLAT for i in range(2)) for p in w["vertices_m"])
        if uniform:
            w["vertices_m"] = [add(p, shifts[0]) for p in w["vertices_m"]]
        elif held:
            continue
        else:
            w["vertices_m"] = [lift(now, [flat(was, p)[0] - was_low[0] + now_low[0], flat(was, p)[1] - was_low[1] + now_low[1]]) for p in w["vertices_m"]]
        sill = max(box([flat(now, p) for p in w["vertices_m"]])[0][1] - now_low[1], 0.0)
        if abs(sill - w["sill_height_m"]) > 1e-9:
            w["sill_height_m"] = sill
    for window in dict.fromkeys(windows):
        w = next(w for w in after["fenestrations"] if w["id"] == window)
        host = hosts[w["surface_id"]]
        if host["id"] in faces or host["zone_id"] in zones:
            continue
        f = frame(host["vertices_m"])
        ring = w["vertices_m"] or rectangle(host["vertices_m"], w)
        low, high = box([flat(f, p) for p in host["vertices_m"]])
        at_low, at_high = box([flat(f, p) for p in ring])
        step = [min(max(dot(delta, f[i + 1]), min(low[i] - at_low[i], 0.0)), max(high[i] - at_high[i], 0.0)) for i in range(2)]
        by = add(mul(f[1], step[0]), mul(f[2], step[1]))
        w["vertices_m"] = [add(p, by) for p in ring]
        w["sill_height_m"] = max(w["sill_height_m"] + step[1], 0.0)
    release(after)
    changed = {s["zone_id"] for s, o in zip(after["surfaces"], model["surfaces"]) if s["vertices_m"] != o["vertices_m"]}
    for zone in changed:
        for other in model["zones"]:
            if other["id"] != zone and overlapping(after, zone, other["id"]) and not overlapping(model, zone, other["id"]):
                raise Refused("mutation.target-mismatch")
    for z in after["zones"]:
        was, now = volume(model, z["id"]), volume(after, z["id"])
        if was > NEAR and abs(now - was) > 1e-6:
            z["volume_m3"] = z["volume_m3"] * now / was
    return after


def rectangle(host, w):
    """Polygon of a window the document stores only as area, height and sill."""
    f = frame(host)
    low, high = box([flat(f, p) for p in host])
    width = w["area_m2"] / w["height_m"]
    left = (low[0] + high[0] - width) / 2.0
    bottom = low[1] + w["sill_height_m"]
    return [lift(f, q) for q in ([left, bottom], [left + width, bottom], [left + width, bottom + w["height_m"]], [left, bottom + w["height_m"]])]


def release(model):
    by_id = {s["id"]: s for s in model["surfaces"]}
    broken = [s["id"] for s in model["surfaces"] if partner(s) is not None and not same_plane_pair(s, by_id[partner(s)])]
    for i in broken:
        s = by_id[i]
        s["class"] = {"InteriorWall": "ExteriorWall", "Interzone": "ExteriorWall", "Ceiling": "Roof"}.get(s["class"], s["class"])
        grounded = unit(area_vector(s["vertices_m"]))[2] < -0.9 and all(p[2] <= 0.001 for p in s["vertices_m"])
        s["outside_boundary_condition"] = "Ground" if grounded else "OutdoorAir"
        s["sun_exposed"] = s["wind_exposed"] = not grounded
    model["adjacency_pairs"] = [p for p in model["adjacency_pairs"] if p["surface_a_id"] not in broken and p["surface_b_id"] not in broken]


def diff_of(before, after):
    patch = {}
    for key in ("zones", "surfaces", "fenestrations"):
        rows = [{"id": n["id"], **{f: n[f] for f in n if n[f] != o[f]}} for o, n in zip(before[key], after[key]) if n != o]
        if rows:
            patch[key] = {"modified": sorted(rows, key=lambda row: row["id"])}
    gone = [{"index": i, "key": [p["surface_a_id"], p["surface_b_id"]]} for i, p in enumerate(before["adjacency_pairs"]) if p not in after["adjacency_pairs"]]
    if gone:
        patch["adjacency_pairs"] = {"removed": gone}
    return {"model": patch} if patch else {}


def restore(after, before, patch):
    """The inverse: every rewritten value copied back from BASE, no arithmetic."""
    model = copy.deepcopy(after)
    for key, edit in patch.get("model", {}).items():
        if key == "adjacency_pairs":
            for cut in edit["removed"]:
                model[key].insert(cut["index"], before[key][cut["index"]])
            continue
        base = {row["id"]: row for row in before[key]}
        for row in edit["modified"]:
            target = next(t for t in model[key] if t["id"] == row["id"])
            target.update({f: base[row["id"]][f] for f in row})
    return model


def prism(zone, first, x, width=4.0, depth=5.0, height=3.0):
    x0, x1 = x, x + width
    faces = [
        ("South", "ExteriorWall", [[x0, 0.0, 0.0], [x1, 0.0, 0.0], [x1, 0.0, height], [x0, 0.0, height]]),
        ("East", "ExteriorWall", [[x1, 0.0, 0.0], [x1, depth, 0.0], [x1, depth, height], [x1, 0.0, height]]),
        ("North", "ExteriorWall", [[x1, depth, 0.0], [x0, depth, 0.0], [x0, depth, height], [x1, depth, height]]),
        ("West", "ExteriorWall", [[x0, depth, 0.0], [x0, 0.0, 0.0], [x0, 0.0, height], [x0, depth, height]]),
        ("Floor", "Floor", [[x0, 0.0, 0.0], [x0, depth, 0.0], [x1, depth, 0.0], [x1, 0.0, 0.0]]),
        ("Roof", "Roof", [[x0, 0.0, height], [x1, 0.0, height], [x1, depth, height], [x0, depth, height]]),
    ]
    return [{"id": first + i, "name": f"{name} {zone}", "zone_id": zone, "class": kind, "vertices_m": ring, "construction_id": 2,
             "outside_boundary_condition": "Ground" if kind == "Floor" else "OutdoorAir", "sun_exposed": kind != "Floor", "wind_exposed": kind != "Floor", "multiplier": 1}
            for i, (name, kind, ring) in enumerate(faces)]


def scene(zones=1, windows=(), joined=False):
    template = json.loads((FIXTURES / "🧱️surface/🔺️replace-vertices/✅️narrows/📸️snapshot/⬅️before/🔣️.json").read_text())
    m = template["model"]
    row = m["zones"][0]
    m["zones"] = [dict(row, id=i + 1, name=f"ZONE {i + 1}", volume_m3=60.0) for i in range(zones)]
    m["surfaces"] = [s for i in range(zones) for s in prism(i + 1, 10 * (i + 1), 4.0 * i)]
    if joined:
        east, west = m["surfaces"][1], m["surfaces"][9]
        for one, two in ((east, west), (west, east)):
            one.update({"class": "InteriorWall", "outside_boundary_condition": {"Interzone": two["id"]}, "sun_exposed": False, "wind_exposed": False})
        m["adjacency_pairs"] = [{"surface_a_id": east["id"], "surface_b_id": west["id"]}]
    window = {"u_value_w_m2k": 3.0, "shgc": 0.787, "vlt": 0.86, "frame_conductance_w_k": 0.0, "divider_conductance_w_k": 0.0, "overhang_depth_m": 0.0, "overhang_offset_m": 0.0, "fin_depth_m": 0.0, "fin_offset_m": 0.0, "glazing_construction_id": None}
    m["fenestrations"] = [dict(window, id=i, name=f"WINDOW {i}", surface_id=host, area_m2=2.0, height_m=1.0, sill_height_m=1.0, vertices_m=ring) for i, host, ring in windows]
    return template


SOUTH = [[1.0, 0.0, 1.0], [3.0, 0.0, 1.0], [3.0, 0.0, 2.0], [1.0, 0.0, 2.0]]
EAST = [[4.0, 1.5, 1.0], [4.0, 3.5, 1.0], [4.0, 3.5, 2.0], [4.0, 1.5, 2.0]]
CASES = {
    "✅️translates": (scene(windows=[(70, 10, SOUTH), (71, 11, [])]), [1], [0.1, 0.2, 0.0]),
    "✅️dissolves": (scene(zones=2, joined=True), [2], [3.1, 0.0, 0.0]),
    "✅️pushes": (scene(windows=[(70, 11, EAST)]), [11], [0.7, 0.4, 0.0]),
    "✅️slides": (scene(windows=[(70, 10, SOUTH)]), [70], [40.0, 0.0, 0.0]),
    "⛔️overlaps": (scene(zones=2), [2], [-1.0, 0.0, 0.0]),
    "⛔️missing": (scene(), [99], [1.0, 0.0, 0.0]),
}


def quintet(before, ids, delta):
    mutation = {"mutation": "moveSelection", "ids": ids, "offsetM": delta}
    try:
        after_model = move(before["model"], ids, delta)
    except Refused as refused:
        return mutation, before, {}, {"status": "rejected", "code": refused.code, "path": [str(i) for i in ids]}
    return mutation, dict(before, model=after_model), diff_of(before["model"], after_model), {"status": "applied", "messages": []}


FILES = ("📸️snapshot/⬅️before", "🦠️mutation", "📸️snapshot/➡️after", "🔺️diff", "🎯️outcome")


def main():
    write = "--write" in sys.argv
    failures = 0
    for name, (scene_before, ids, delta) in CASES.items():
        mutation, after, diff, outcome = quintet(scene_before, ids, delta)
        documents = (scene_before, mutation, after, diff, outcome)
        for leaf, document in zip(FILES, documents):
            path = OUT / name / leaf / "🔣️.json"
            text = json.dumps(document, indent=2, ensure_ascii=False) + "\n"
            if write:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(text)
            elif json.loads(path.read_text()) != document:
                failures += 1
                print(f"{name}: {leaf} differs")
        before_model, after_model = scene_before["model"], after["model"]
        exact = json.dumps(restore(after_model, before_model, diff)) == json.dumps(before_model)
        failures += not exact
        for z in after_model["zones"]:
            rings = [np.array(s["vertices_m"]) for s in after_model["surfaces"] if s["zone_id"] == z["id"]]
            third = abs(sum(np.dot(r.mean(axis=0), np.cross(r, np.roll(r, -1, axis=0)).sum(axis=0) / 2) for r in rings)) / 3
            failures += not np.isclose(third, volume(after_model, z["id"]))
        if name == "✅️translates":
            for o, n in zip(before_model["surfaces"], after_model["surfaces"]):
                failures += not np.array_equal(np.array(o["vertices_m"]) + np.array(delta), np.array(n["vertices_m"]))
        print(f"{name}: {outcome['status']}, exact inverse {exact}, patched {sorted(diff.get('model', {}))}")
    drift = sum((value + 0.1) - 0.1 != value for value in (i / 10 for i in range(1000)))
    print(f"add-then-subtract of 0.1 changes {drift} of 1000 coordinates; restoring base values changes 0")
    print(f"{len(CASES)} cases, {failures} failures")
    sys.exit(1 if failures else 0)


main()
