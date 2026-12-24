"""🔑️ Language-agnostic laws over every interaction asset. A pane offers the tools of its model definition and of every definition naming it in `presentedBy`, and resolves a typed key across all of them, so no two of those share a key. Inside one state a key means one event, and no transition key is a digit, minus, point or comma, which always start a typed value.
Independent oracle: standard-library `json` only, no code of the cad crates. Run by path (`python3 🐍️.py`); exits non-zero with every defect listed."""
import json
import pathlib
import sys

SUBSET = pathlib.Path(__file__).resolve().parents[6]
ASSETS = next(SUBSET.glob("*/*/*modelDefinitions"))
EXPECTED_INTERACTIONS = 94
defects = []
owned = {}
by_id = {}
for folder in sorted(path for path in ASSETS.iterdir() if path.is_dir()):
    manifest = json.loads((folder / "🔣️modelDefinition.json").read_text(encoding="utf8"))
    definition = manifest.get("presentedBy", manifest["id"])
    owned.setdefault(definition, set())
    for path in sorted(folder.glob("🕹️interactions/*.json")):
        spec = json.loads(path.read_text(encoding="utf8"))
        key = spec.get("key")
        if not isinstance(key, str) or not key.strip():
            defects.append(f"{path.name}: no non-blank top-level key")
            continue
        by_id[spec["id"]] = key
        owned[definition].add(spec["id"])
        states = spec.get("machine", {}).get("states", {})
        for name, state in states.items() if isinstance(states, dict) else ((row["name"], row) for row in states):
            handlers = state.get("on", [])
            if isinstance(handlers, dict):
                handlers = [{"event": event, "transitions": transitions} for event, transitions in handlers.items()]
            meanings = {}
            for handler in handlers:
                for transition in handler.get("transitions", []):
                    if transition.get("key"):
                        meanings.setdefault(transition["key"].lower(), set()).add(handler["event"])
            for bound, events in sorted(meanings.items()):
                if len(events) > 1:
                    defects.append(f"{spec['id']} {name}: key {bound!r} means {sorted(events)}")
                if bound in "0123456789-.,":
                    defects.append(f"{spec['id']} {name}: key {bound!r} starts a typed value")
    for path in sorted(folder.glob("🗂️typologies/*/🔣️typology.json")):
        owned[definition].update(json.loads(path.read_text(encoding="utf8")).get("interactions", []))
for definition, ids in sorted(owned.items()):
    holders = {}
    for interaction in sorted(ids & set(by_id)):
        holders.setdefault(by_id[interaction].lower(), []).append(interaction)
    for key, interactions in sorted(holders.items()):
        if len(interactions) > 1:
            defects.append(f"{definition}: key {key!r} is shared by {interactions}")
if len(by_id) != EXPECTED_INTERACTIONS:
    defects.append(f"{len(by_id)} interactions found, expected {EXPECTED_INTERACTIONS}")
print(f"{len(by_id)} interactions in {len(owned)} model definitions, {len(defects)} defects")
for defect in defects:
    print(defect)
sys.exit(1 if defects else 0)
