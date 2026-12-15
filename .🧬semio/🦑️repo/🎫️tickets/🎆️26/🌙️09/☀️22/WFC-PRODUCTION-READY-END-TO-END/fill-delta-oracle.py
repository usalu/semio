"""🧮️ Independent oracle of the WFC fill delta transport: replays the flips of every fixture case with plain dicts, re-derives each published tick by comparing against the last published snapshot (the Rust ledger records touched cells instead), folds the deltas and checks the fold against the full snapshots.
Third-party checks (jsonschema for the fixture and the tick payloads, numpy index diffs for the cell grids) run when the libraries import; the pure replay always runs."""
import json
import sys
from pathlib import Path

root = Path(__file__).resolve()
while not (root / ".git").exists():
    root = root.parent
tests = root / "✏️s/🔌️plugins/🀄️wfc/🧪️tests/🧫️fill-delta"
fixture = json.loads((tests / "🔣️.json").read_text(encoding="utf-8"))
schema = json.loads((tests / "🧬️schema.json").read_text(encoding="utf-8"))
tick_schemas = {
    "grid2d": json.loads((root / "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣fill/🧬️schema/🔣️.json").read_text(encoding="utf-8")),
    "grid3d": json.loads((root / "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣️fill/🧬️schema/🔣️.json").read_text(encoding="utf-8")),
}
try:
    import jsonschema
except ImportError:
    jsonschema = None
try:
    import numpy as np
except ImportError:
    np = None

if jsonschema:
    jsonschema.Draft7Validator(schema).validate(fixture)


def key_of(cell):
    return (cell["x"], cell["y"], cell["z"])


def sorted_cells(state):
    return [{"x": x, "y": y, "z": z, "tile": tile} for (x, y, z), tile in sorted(state.items(), key=lambda item: item[0][::-1])]


def node_of(dims, cell):
    return cell[0] + cell[1] * dims["width"] + cell[2] * dims["width"] * dims["height"]


def payload_of(tick, dims, dimensions):
    keys = ("x", "y") if dimensions == 2 else ("x", "y", "z")
    def project(cell, extra=()):
        return {**{k: cell[k] for k in keys}, **{k: cell[k] for k in extra}}
    body = {
        "assignments": [project(c, ("tileId",)) if "tileId" in c else project(c) for c in tick["assignments"]],
        "removed": [project(c) for c in tick["removed"]],
        "contradiction": False,
        "done": tick["done"],
        "delta": tick["kind"] == "delta",
        "run": 1,
        "revision": tick["revision"],
        "base": tick["base"],
        "decided": tick["decided"],
    }
    if dimensions == 3:
        body["sourceRevision"] = [7] * 32
    return body


def replay(case):
    dims = case["dims"]
    live, published, ring, since_key, revision = {}, {}, 0, 0, 0
    fold, fold_revision = {}, 0
    out = []
    for index, tick in enumerate(case["ticks"]):
        for flip in tick["flips"]:
            cell = key_of(flip)
            ring += 1
            if flip["discarded"]:
                live.pop(cell, None)
            else:
                live[cell] = flip["tile"]
        if "resync" in tick:
            live = {key_of(c): c["tile"] for c in tick["resync"]}
        done = tick.get("done", False)
        is_key = done or revision == 0 or since_key >= case["keyframeInterval"]
        revision += 1
        if is_key:
            changed = {c: t for c, t in live.items()}
            removed = []
            base, since_key = 0, 0
            events = ring
        else:
            changed = {c: t for c, t in live.items() if published.get(c) != t}
            removed = sorted((c for c in published if c not in live), key=lambda c: c[::-1])
            base, since_key = revision - 1, since_key + 1
            events = len(tick["flips"])
        published = dict(live)
        derived = {
            "kind": "key" if is_key else "delta",
            "revision": revision,
            "base": base,
            "changed": sorted_cells(changed),
            "removed": [{"x": x, "y": y, "z": z} for x, y, z in removed],
            "decided": len(live),
            "traceLen": events,
        }
        admitted = False
        if not tick.get("drop", False):
            if is_key:
                fold, fold_revision, admitted = dict(changed), revision, True
            elif fold_revision and base == fold_revision:
                for c in removed:
                    fold.pop(c, None)
                fold.update(changed)
                fold_revision, admitted = revision, True
        derived["admitted"] = admitted
        derived["folded"] = sorted_cells(fold)
        out.append((derived, dict(live), set(fold) == set(live) and fold == live))
    return out


def numpy_diff(case, before, after):
    dims = case["dims"]
    shape = (dims["depth"], dims["height"], dims["width"])
    names = {name: i for i, name in enumerate(fixture["tiles"], 1)}
    grids = []
    for state in (before, after):
        grid = np.zeros(shape, dtype=np.int64)
        for (x, y, z), tile in state.items():
            grid[z, y, x] = names[tile]
        grids.append(grid)
    return sorted((int(x), int(y), int(z)) for z, y, x in np.argwhere(grids[0] != grids[1]))


checked = 0
for case in fixture["cases"]:
    dims = case["dims"]
    previous = {}
    for index, (derived, live, consistent) in enumerate(replay(case)):
        expected = case["ticks"][index]["expect"]
        assert derived == expected, (case["id"], index, derived, expected)
        if not case["ticks"][index].get("drop", False) and derived["admitted"]:
            assert consistent, (case["id"], index, "the fold must equal the full snapshot", derived["folded"], live)
        if np is not None:
            moved = numpy_diff(case, previous, live)
            if derived["kind"] == "delta":
                reported = sorted(key_of(c) for c in derived["changed"] + derived["removed"])
                assert reported == moved, (case["id"], index, reported, moved)
        previous = live
        if jsonschema:
            dimensions = 3 if dims["depth"] > 1 else 2
            body = payload_of({"assignments": [{**{k: c[k] for k in "xyz"}, "tileId": c["tile"]} for c in derived["changed"]], "removed": derived["removed"], "done": case["ticks"][index].get("done", False), "kind": derived["kind"], "revision": derived["revision"], "base": derived["base"], "decided": derived["decided"]}, dims, dimensions)
            jsonschema.Draft7Validator(tick_schemas["grid3d" if dimensions == 3 else "grid2d"]).validate(body)
        checked += 1
print(json.dumps({"oracle": "python-replay", "ticks": checked, "cases": len(fixture["cases"]), "jsonschema": bool(jsonschema), "numpy": bool(np)}))
if not (jsonschema and np):
    print("jsonschema/numpy not importable here; the pure replay and the fold-equals-snapshot checks ran", file=sys.stderr)
