"""🧮️ Independent oracle of the WFC graph fill delta transport (wfc2d, wfc3d): replays the flips of every fixture case with plain dicts, re-derives each published tick by comparing the live state against the last published snapshot (the Rust ledger records touched slots instead), folds the wire payloads and checks the fold against the full snapshot.
Third-party checks (jsonschema for the fixture and both tick schemas, numpy index diffs over the slot vector) run when the libraries import; the pure replay always runs."""
import json
import sys
from pathlib import Path

root = Path(__file__).resolve()
while not (root / ".git").exists():
    root = root.parent
wfc = root / "✏️s/🔌️plugins/🀄️wfc"
tests = wfc / "🧪️tests/🧫️graph-fill-delta"
fixture = json.loads((tests / "🔣️.json").read_text(encoding="utf-8"))
schema = json.loads((tests / "🧬️schema.json").read_text(encoding="utf-8"))
tick_schemas = {
    "wfc2d": json.loads((wfc / "🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🔣️fill/🧬️schema/🔣️.json").read_text(encoding="utf-8")),
    "wfc3d": json.loads((wfc / "🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/📑️fill/🧬️schema/🔣️.json").read_text(encoding="utf-8")),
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

RING = 512


def wire_of(derived, done):
    return {
        "assignments": dict(derived["assignments"]),
        "removed": list(derived["removed"]),
        "contradiction": False,
        "done": done,
        "delta": derived["kind"] == "delta",
        "run": 1,
        "revision": derived["revision"],
        "base": derived["base"],
        "decided": derived["decided"],
        "sourceRevision": [7] * 32,
    }


def replay(case):
    order = {slot: index for index, slot in enumerate(case["slots"])}
    live, published, ring, since_key, revision = {}, {}, 0, 0, 0
    fold, fold_revision = {}, 0
    out = []
    for tick in case["ticks"]:
        for flip in tick["flips"]:
            ring = min(ring + 1, RING)
            if flip["discarded"]:
                live.pop(flip["slot"], None)
            else:
                live[flip["slot"]] = flip["tile"]
        if "resync" in tick:
            live = {row["slot"]: row["tile"] for row in tick["resync"]}
        done = tick.get("done", False)
        is_key = done or revision == 0 or since_key >= case["keyframeInterval"]
        revision += 1
        if is_key:
            assignments, removed, base, since_key, events = dict(live), [], 0, 0, ring
        else:
            assignments = {slot: tile for slot, tile in live.items() if published.get(slot) != tile}
            removed = sorted((slot for slot in published if slot not in live), key=order.get)
            base, since_key, events = revision - 1, since_key + 1, len(tick["flips"])
        published = dict(live)
        derived = {
            "kind": "key" if is_key else "delta",
            "revision": revision,
            "base": base,
            "assignments": {slot: assignments[slot] for slot in sorted(assignments, key=order.get)},
            "removed": removed,
            "decided": len(live),
            "traceLen": events,
        }
        wire = wire_of(derived, done)
        admitted = False
        if not tick.get("drop", False):
            if not wire["delta"]:
                fold, fold_revision, admitted = dict(wire["assignments"]), wire["revision"], True
            elif fold_revision and wire["base"] == fold_revision:
                for slot in wire["removed"]:
                    fold.pop(slot, None)
                fold.update(wire["assignments"])
                fold_revision, admitted = wire["revision"], True
        derived["admitted"] = admitted
        derived["folded"] = {slot: fold[slot] for slot in sorted(fold, key=order.get)}
        out.append((derived, wire, dict(live)))
    return out


def numpy_diff(case, before, after):
    names = {name: i for i, name in enumerate(fixture["tiles"], 1)}
    vectors = []
    for state in (before, after):
        vector = np.zeros(len(case["slots"]), dtype=np.int64)
        for slot, tile in state.items():
            vector[case["slots"].index(slot)] = names[tile]
        vectors.append(vector)
    return sorted(case["slots"][int(i)] for i in np.argwhere(vectors[0] != vectors[1]).ravel())


checked = admitted_total = 0
for case in fixture["cases"]:
    previous = {}
    for index, (derived, wire, live) in enumerate(replay(case)):
        tick = case["ticks"][index]
        assert derived == tick["expect"], (case["id"], index, derived, tick["expect"])
        if derived["admitted"]:
            assert derived["folded"] == live, (case["id"], index, "the fold must equal the full snapshot", derived["folded"], live)
            admitted_total += 1
        if np is not None and derived["kind"] == "delta":
            moved = numpy_diff(case, previous, live)
            reported = sorted(set(derived["assignments"]) | set(derived["removed"]))
            assert reported == moved, (case["id"], index, reported, moved)
        previous = live
        if jsonschema:
            for name, tick_schema in tick_schemas.items():
                jsonschema.Draft7Validator(tick_schema).validate(wire)
        checked += 1
print(json.dumps({"oracle": "python-replay", "ticks": checked, "cases": len(fixture["cases"]), "admittedFolds": admitted_total, "jsonschema": bool(jsonschema), "numpy": bool(np)}))
if not (jsonschema and np):
    print("jsonschema/numpy not importable here; the pure replay and the fold-equals-snapshot checks ran", file=sys.stderr)
