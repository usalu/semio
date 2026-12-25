"""Writes the layer mutation vectors of `📐️mutate-cad-1` and registers them in the oracle catalog, adapters and feature. Run once from the repository root."""
import copy, json, re
from pathlib import Path

ANY = Path("✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any")
FIXTURES = ANY / "🧪️tests/🧫️fixtures/🧬️mutations"
CASE = ANY / "🧪️tests/📐️mutate-cad-1"
BASE = json.loads((FIXTURES / "➕create-node/🌱️appends-node-3/📸️snapshot/⬅️before/🔣️.json").read_text("utf-8"))
NULL_DIFF = json.loads((FIXTURES / "🏷️rename-node/🔁️warns/🔺️diff/🔣️.json").read_text("utf-8"))

WALLS = {"id": "layer-1", "name": "Walls", "hidden": False, "locked": False}
ROOF = {"id": "layer-2", "name": "Roof", "color": "#336699", "material": "steel", "hidden": False, "locked": False}
SLABS = {"id": "layer-3", "name": "Slabs", "hidden": False, "locked": False}

def patch(**values):
    return {"name": None, "color": None, "material": None, "hidden": None, "locked": None, **values}

def delta(**arms):
    return {"removed": [], "inserted": [], "moved": [], "modified": [], **arms}

def patched(at, **values):
    layers = copy.deepcopy([WALLS, ROOF])
    layers[at].update(values)
    return layers

def modified(identity, **values):
    return delta(modified=[{"id": identity, "patch": patch(**values)}])

def refused(code, identity):
    return {"status": "rejected", "code": code, "path": [identity]}

NO_OP = {"status": "no-op", "messages": [{"level": "warning", "code": "mutation.no-op"}]}
missing = refused("mutation.target-missing", "layer-9")

# kind: directory, scenario directory, payload, after layers, delta, no-op payload, rejected (payload, outcome)
KINDS = {
    "create-layer": ("➕create-layer", "🌱️inserts", {"layer": SLABS, "index": 1}, [WALLS, SLABS, ROOF], delta(inserted=[{"index": 1, "row": SLABS}]), None, ({"layer": WALLS}, refused("mutation.duplicate-id", "layer-1"))),
    "delete-layer": ("🗑️delete-layer", "🚫️removes", {"layerId": "layer-1"}, [ROOF], delta(removed=[{"id": "layer-1", "index": 0}]), None, ({"layerId": "layer-9"}, missing)),
    "rename-layer": ("🏷️rename-layer", "🔤️renames", {"layerId": "layer-1", "newName": "Outer walls"}, patched(0, name="Outer walls"), modified("layer-1", name="Outer walls"), {"layerId": "layer-1", "newName": "Walls"}, ({"layerId": "layer-9", "newName": "Attic"}, missing)),
    "reorder-layer": ("🔀️reorder-layer", "🔝️raises", {"layerId": "layer-2", "newIndex": 0}, [ROOF, WALLS], delta(moved=[{"id": "layer-2", "from": 1, "to": 0}]), {"layerId": "layer-2", "newIndex": 1}, ({"layerId": "layer-1", "newIndex": 5}, refused("mutation.invariant", "layer-1"))),
    "change-layer-hidden": ("👁️change-layer-hidden", "🙈️hides", {"layerId": "layer-1", "newHidden": True}, patched(0, hidden=True), modified("layer-1", hidden=True), {"layerId": "layer-1", "newHidden": False}, ({"layerId": "layer-9", "newHidden": True}, missing)),
    "change-layer-locked": ("🔒change-layer-locked", "🔒️locks", {"layerId": "layer-1", "newLocked": True}, patched(0, locked=True), modified("layer-1", locked=True), {"layerId": "layer-1", "newLocked": False}, ({"layerId": "layer-9", "newLocked": True}, missing)),
    "change-layer-color": ("🎨️change-layer-color", "🎨️paints", {"layerId": "layer-1", "newColor": "#aa0000"}, [{**WALLS, "color": "#aa0000"}, ROOF], modified("layer-1", color={"value": "#aa0000"}), {"layerId": "layer-2", "newColor": "#336699"}, ({"layerId": "layer-1", "newColor": "red"}, refused("mutation.invariant", "layer-1"))),
    "change-layer-material": ("🧱️change-layer-material", "🧱️assigns", {"layerId": "layer-1", "newMaterial": "brick"}, [{**WALLS, "material": "brick"}, ROOF], modified("layer-1", material={"value": "brick"}), {"layerId": "layer-2", "newMaterial": "steel"}, ({"layerId": "layer-1", "newMaterial": "cheese"}, refused("mutation.invariant", "layer-1"))),
}

def tag(kind):
    head, *rest = kind.split("-")
    return head + "".join(word.capitalize() for word in rest)

def put(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, indent=2, ensure_ascii=False) + "\n", "utf-8")

def vector(directory, kind, payload, after, outcome, layers_delta):
    before = {**BASE, "layers": [WALLS, ROOF]}
    put(directory / "📸️snapshot/⬅️before/🔣️.json", before)
    put(directory / "📸️snapshot/➡️after/🔣️.json", {**BASE, "layers": after})
    put(directory / "🦠️mutation/🔣️.json", {"mutation": tag(kind), **payload})
    put(directory / "🎯️outcome/🔣️.json", outcome)
    if outcome["status"] == "rejected":
        (directory / "🔺️diff").mkdir(parents=True, exist_ok=True)
        (directory / "🔺️diff/🚫️.absent").touch()
    else:
        put(directory / "🔺️diff/🔣️.json", {**NULL_DIFF, **({"layers": layers_delta} if layers_delta else {})})

catalog, applied_rows, outcome_rows, outcomes = [], [], [], []
for kind, (folder, scenario, payload, after, change, no_op, rejected) in KINDS.items():
    scenarios = [{"id": "applies", "directoryName": scenario}]
    vector(FIXTURES / folder / scenario, kind, payload, after, {"status": "applied"}, change)
    applied_rows.append((kind, f"{folder}/{scenario}"))
    if no_op:
        vector(FIXTURES / folder / "🔁️warns", kind, no_op, [WALLS, ROOF], NO_OP, None)
        scenarios.append({"id": "repeats", "directoryName": "🔁️warns"})
        outcomes.append((kind, "no-op"))
        outcome_rows.append((kind, "no-op", f"{folder}/🔁️warns"))
    vector(FIXTURES / folder / "🚫️refuses", kind, rejected[0], [WALLS, ROOF], rejected[1], None)
    scenarios.append({"id": "refuses", "directoryName": "🚫️refuses"})
    outcomes.append((kind, "rejected"))
    outcome_rows.append((kind, "rejected", f"{folder}/🚫️refuses"))
    catalog.append({"mutationId": kind, "sourceMutationDirectoryName": folder, "mutationDirectoryName": folder, "scenarios": scenarios})

oracle = ANY / "🔮️oracles/🔣️.json"
document = json.loads(oracle.read_text("utf-8"))
document["mutationCatalogs"][0]["vectors"].extend(catalog)
template = next(row for row in document["mutationManifests"][0]["mutations"] if row["id"] == "create-node")
for kind in KINDS:
    row = copy.deepcopy(template)
    row["id"] = kind
    row["productionDispatch"].update(operation=kind, variant="".join(word.capitalize() for word in kind.split("-")))
    document["mutationManifests"][0]["mutations"].append(row)
put(oracle, document)

def edit(path, pattern, addition, count=1):
    text = path.read_text("utf-8")
    matches = list(re.finditer(pattern, text, re.S))
    assert len(matches) == count, (path, pattern, len(matches))
    for match in reversed(matches):
        text = text[: match.end()] + addition + text[match.end():]
    path.write_text(text, "utf-8")

kind_lines = "".join(f'    "{kind}",\n' for kind in KINDS)
python = CASE / "🐍️.py"
rust = CASE / "🦀️.rs"
edit(python, r'KINDS = \(\n.*?(?=\)\n""")', kind_lines)
edit(rust, r"const KINDS: &\[&str\] = &\[\n.*?(?=\];)", kind_lines)
edit(python, r"OUTCOMES = \(\n.*?(?=\)\n\"\"\")", "".join(f'    ("{kind}", "{status}"),\n' for kind, status in outcomes))
edit(rust, r"const OUTCOMES: &\[\(&str, &str\)\] = &\[\n.*?(?=\];)", "".join(f'    ("{kind}", "{status}"),\n' for kind, status in outcomes))

feature = CASE / "🥒️.feature"
edit(feature, r"\| delete-construction-plane      \| 🛫delete-construction-plane/🛫️removes +\|\n", "".join(f"      | {kind:<30} | {vector_path:<82} |\n" for kind, vector_path in applied_rows), 2)
edit(feature, r"\| replace-annotation-no-op \|[^\n]*\n", "".join(f"      | {kind}-{status} | {kind} | {status} | {path} |\n" for kind, status, path in outcome_rows))
print(len(catalog), "kinds,", len(applied_rows), "applied,", len(outcome_rows), "outcome vectors")
