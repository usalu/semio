"""🔑️ Language-agnostic law: no two interactions active in the same model definition share a key. A key is resolved per model definition (`resolveSpatialInteractionKeyForModelDefinition`), so the interactions a window offers are those the definition owns plus those its typologies list; a repeated key there makes a typed token ambiguous and the first id in sort order silently wins.
Independent oracle: standard-library `json` only, no code of the cad crates. Run by path (`python3 🐍️.py`); exits non-zero with every defect listed."""
import json
import pathlib
import sys

SUBSET = pathlib.Path(__file__).resolve().parents[6]
ASSETS = next(SUBSET.glob("*/*/*modelDefinitions"))
EXPECTED_INTERACTIONS = 60
defects = []
owned = {}
by_id = {}
for folder in sorted(path for path in ASSETS.iterdir() if path.is_dir()):
    definition = json.loads((folder / "🔣️modelDefinition.json").read_text(encoding="utf8"))["id"]
    owned.setdefault(definition, set())
    for path in sorted(folder.glob("🕹️interactions/*.json")):
        spec = json.loads(path.read_text(encoding="utf8"))
        key = spec.get("key")
        if not isinstance(key, str) or not key.strip():
            defects.append(f"{path.name}: no non-blank top-level key")
            continue
        by_id[spec["id"]] = key
        owned[definition].add(spec["id"])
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
