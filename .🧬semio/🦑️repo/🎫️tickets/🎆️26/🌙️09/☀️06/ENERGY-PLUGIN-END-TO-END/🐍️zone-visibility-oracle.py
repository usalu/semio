"""🔮️ Independent stdlib oracle for wave A row 14: the zone visibility cases and the `set-hidden-zones` vectors.

Run from the repository root: `python3 -I <this file>` checks the fixtures, `--write` regenerates them,
`--evidence` prints the `testEvidence` rows of the window config oracle catalogue.
"""
import hashlib, json, math, sys
from pathlib import Path

W = Path("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️model")
CASES = W / "👁️visibility/🧪️tests/🧫️fixtures/👁️zone-visibility/🔣️.json"
VECTORS = W / "🎚️config/🧪️tests/🧫️fixtures/👁️set-hidden-zones"


def box(x):
    floor = [[x, 0, 0], [x, 3, 0], [x + 3, 3, 0], [x + 3, 0, 0]]
    wall = [[x, 0, 0], [x + 3, 0, 0], [x + 3, 0, 3], [x, 0, 3]]
    return floor, wall


def model():
    surfaces, windows = [], []
    for index, zone in enumerate((1, 2, 3)):
        x = 4 * index
        floor, wall = box(x)
        surfaces += [{"id": 10 * zone + 1, "zone": zone, "vertices": floor}, {"id": 10 * zone + 2, "zone": zone, "vertices": wall}]
        windows.append({"id": 100 + zone, "surface": 10 * zone + 2, "vertices": [[x + 1, 0, 1], [x + 2, 0, 1], [x + 2, 0, 2], [x + 1, 0, 2]]})
    shading = [{"id": 900, "vertices": [[0, -2, 3], [3, -2, 3], [3, -1, 3], [0, -1, 3]]}]
    return {"zones": [1, 2, 3], "surfaces": surfaces, "windows": windows, "shading": shading}


def zones_of(data, selection):
    hosts = {row["surface"] for row in data["windows"] if row["id"] in selection}
    return (set(data["zones"]) & selection) | {row["zone"] for row in data["surfaces"] if row["id"] in selection | hosts}


def expect(data, verb, selection, hidden):
    zones, selected = set(data["zones"]), zones_of(data, set(selection))
    if verb != "show-all-zones" and not selected:
        return {"refusal": "energy.model.3d.visibility.no-zone"}
    after = {"hide-zones": zones & (set(hidden) | selected), "isolate-zones": zones - selected, "show-all-zones": set()}[verb]
    surfaces = {row["id"] for row in data["surfaces"] if row["zone"] in after}
    concealed = after | surfaces | {row["id"] for row in data["windows"] if row["surface"] in surfaces}
    drawn = {row["id"] for key in ("surfaces", "windows", "shading") for row in data[key]} | zones
    count = len(after)
    notice = {"en": None, "de": None} if not count else {
        "en": f"{count} zone{'' if count == 1 else 's'} hidden (Shift+H shows all)",
        "de": f"{count} Zone{'' if count == 1 else 'n'} ausgeblendet (Umschalt+H zeigt alle)"}
    return {"hidden": sorted(after), "drawn": sorted(drawn - concealed), "grabbable": [id for id in selection if id not in concealed], "notice": notice}


def snap(data, at, hidden, base=0.0, reach=0.2, grid=0.1):
    rings = [row["vertices"] for row in data["surfaces"] if row["zone"] not in hidden]
    edges = [(a, ring[(i + 1) % len(ring)]) for ring in rings for i, a in enumerate(ring)]

    def onto(a, b):
        d = (b[0] - a[0], b[1] - a[1])
        length = d[0] ** 2 + d[1] ** 2
        t = 0.0 if length == 0 else max(0.0, min(1.0, ((at[0] - a[0]) * d[0] + (at[1] - a[1]) * d[1]) / length))
        return [a[0] + t * d[0], a[1] + t * d[1]]

    for found in ([p[:2] for ring in rings for p in ring if abs(p[2] - base) < 1e-6], [onto(a, b) for a, b in edges if abs(a[2] - base) < 1e-6 and abs(b[2] - base) < 1e-6]):
        near = [(math.dist(at, p), p) for p in found if math.dist(at, p) <= reach]
        if near:
            return min(near, key=lambda pair: pair[0])[1]
    return [round(value / grid) * grid for value in at]


def snaps(data):
    rows = [
        ("a visible corner catches the point", [7.04, 3.06], []),
        ("a hidden corner does not", [7.04, 3.06], [2]),
        ("a visible edge catches the point", [5.24, 3.06], []),
        ("a hidden edge does not", [5.24, 3.06], [2]),
        ("hiding another zone keeps the corner", [7.04, 3.06], [1]),
    ]
    return [{"name": name, "at": at, "hidden": hidden, "base": 0.0, "reach": 0.2, "expect": snap(data, at, set(hidden))} for name, at, hidden in rows]


def overlap(data, low, high, hidden, base, height=3.0):
    def span(zone, axis):
        values = [point[axis] for row in data["surfaces"] if row["zone"] == zone for point in row["vertices"]]
        return min(values), max(values)

    box = ((low[0], high[0]), (low[1], high[1]), (base, base + height))
    hit = {zone for zone in data["zones"] if all(min(box[axis][1], span(zone, axis)[1]) - max(box[axis][0], span(zone, axis)[0]) > 1e-6 for axis in range(3))}
    if not hit:
        return {"refusal": None, "message": None}
    if hit <= hidden:
        return {"refusal": "energy.gesture.hidden-zone-overlaps", "message": {"en": "A hidden zone overlaps here.", "de": "Hier überlappt eine ausgeblendete Zone."}}
    return {"refusal": "energy.gesture.zone-overlaps", "message": {"en": "Zones must not overlap.", "de": "Zonen dürfen sich nicht überschneiden."}}


def overlaps(data):
    rows = [
        ("a footprint over a hidden zone", [5.0, 2.0], [7.5, 4.0], [2], 0.0),
        ("the same footprint with every zone shown", [5.0, 2.0], [7.5, 4.0], [], 0.0),
        ("a footprint over a visible and a hidden zone", [2.0, 2.0], [5.0, 4.0], [2], 0.0),
        ("a footprint beside the hidden zone", [5.0, 5.0], [7.5, 6.0], [2], 0.0),
        ("a footprint above the hidden zone", [5.0, 2.0], [7.5, 4.0], [2], 3.5),
    ]
    return [{"name": name, "from": low, "to": high, "hidden": hidden, "base": base, "height": 3.0, "expect": overlap(data, low, high, set(hidden), base)} for name, low, high, hidden, base in rows]


def cases():
    data = model()
    rows = [
        ("hide a selected zone", "hide-zones", [2], []),
        ("hide through a surface adds to the hidden set", "hide-zones", [31], [1]),
        ("hide through a window", "hide-zones", [101], []),
        ("hiding drops deleted zones", "hide-zones", [2], [77]),
        ("hide without a zone", "hide-zones", [900], []),
        ("isolate one zone", "isolate-zones", [2], []),
        ("isolate reveals a hidden selected zone", "isolate-zones", [12, 3], [1]),
        ("isolate every zone hides nothing", "isolate-zones", [1, 2, 3], []),
        ("isolate without a selection", "isolate-zones", [], [1]),
        ("show all", "show-all-zones", [], [1, 3]),
    ]
    return {"model": data, "snaps": snaps(data), "overlaps": overlaps(data), "cases": [{"name": name, "verb": verb, "selection": selection, "hidden": hidden, "expect": expect(data, verb, selection, hidden)} for name, verb, selection, hidden in rows]}


def vectors():
    camera = {"position": [4.0, -6.0, 5.0], "target": [1.0, 2.0, 0.5], "zoom": 2.0}
    found = {}
    for folder, before, after_zones in (("✅️hide", {"camera": camera}, [2, 5]), ("🟰️hide", {"camera": camera, "hiddenZones": [2, 5]}, [2, 5])):
        applied = before.get("hiddenZones", []) != after_zones
        after = {**before, "hiddenZones": after_zones} if applied else before
        outcome = {"status": "applied", "messages": []} if applied else {"status": "no-op", "messages": [{"level": "warning", "code": "mutation.no-op"}]}
        found.update({
            f"{folder}/📸️snapshot/⬅️before": before, f"{folder}/📸️snapshot/➡️after": after,
            f"{folder}/🦠️mutation": {"kind": "set-hidden-zones", "hiddenZones": after_zones},
            f"{folder}/🔺️diff": {"hiddenZones": after_zones}, f"{folder}/🎯️outcome": outcome})
    return {VECTORS / name / "🔣️.json": value for name, value in found.items()}


def evidence():
    roles = (("expected-before", "📸️snapshot/⬅️before"), ("mutation", "🦠️mutation"), ("expected-after", "📸️snapshot/➡️after"), ("expected-diff", "🔺️diff"), ("declared-outcome", "🎯️outcome"))
    rows = []
    for folder, outcome in (("✅️hide", "applied"), ("🟰️hide", "no-op")):
        files = []
        for role, part in roles:
            raw = (VECTORS / folder / part / "🔣️.json").read_bytes()
            files.append({"role": role, "path": f"../🧪️tests/🧫️fixtures/👁️set-hidden-zones/{folder}/{part}/🔣️.json", "mediaType": "application/json", "sha256": "sha256:" + hashlib.sha256(raw).hexdigest(), "bytes": len(raw)})
        rows.append({"id": f"set-hidden-zones-{outcome}", "mutation": "set-hidden-zones", "outcome": outcome, "files": files})
    return rows


def main():
    expected = {CASES: cases(), **vectors()}
    if "--write" in sys.argv:
        for path, value in expected.items():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(json.dumps(value, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    stale = [str(path) for path, value in expected.items() if not path.is_file() or json.loads(path.read_text(encoding="utf-8")) != value]
    long = [str(path) for path in expected if len(str(path)) > 256]
    if "--evidence" in sys.argv:
        print(json.dumps(evidence(), indent=2, ensure_ascii=False))
    print(f"{len(expected) - len(stale)}/{len(expected)} fixtures match" + "".join(f"\nstale {path}" for path in stale) + "".join(f"\ntoo long {path}" for path in long), file=sys.stderr)
    sys.exit(1 if stale or long else 0)


main()
