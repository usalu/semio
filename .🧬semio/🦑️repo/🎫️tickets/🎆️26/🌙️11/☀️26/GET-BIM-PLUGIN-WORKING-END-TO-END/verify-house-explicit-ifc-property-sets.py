import hashlib
import json
import sys
from pathlib import Path
import ifcopenshell

root = Path(sys.argv[1])
vectors = json.loads((root / "ground-bay-history.vectors.json").read_text())
source = Path.cwd() / "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🏡️house/📸️snapshot.json"
assert hashlib.sha256(source.read_bytes()).hexdigest() == "739888a95a3e846ebf2c05f64c93d4daf098527bfcff26eb01f72a4d69c15a7b"
data = json.loads(source.read_text())
bindings = [("o-g-entry", "Pset_DoorCommon", 5646), ("o-g-living", "Pset_WindowCommon", 5650),
            ("rf-main", "Pset_RoofCommon", 5654), ("sp-g4", "Pset_SpaceCommon", 5658),
            ("sp-g4", "Semio_Energy", 5662), ("w-g-south", "Pset_WallCommon", 5666),
            ("w-g-spine", "Pset_WallCommon", 5672)]
assert [(holder, group) for holder, group, _ in bindings] == [
    (holder, group) for holder, sets in sorted(data["properties"].items())
    if not holder.startswith("wt-") for group in sorted(sets)
]
history = []
for artifact in vectors["captures"]:
    p = root / artifact["path"]
    assert hashlib.sha256(p.read_bytes()).hexdigest() == artifact["sha256"]
    model = ifcopenshell.open(str(p))
    groups = []
    for holder, name, n in bindings:
        rel = model.by_id(n)
        assert rel.is_a("IfcRelDefinesByProperties") and len(rel.RelatedObjects) == 1
        group = rel.RelatingPropertyDefinition
        product = rel.RelatedObjects[0]
        assert group.is_a("IfcPropertySet") and group.Name == name
        values = {prop.Name: [prop.NominalValue.is_a(), prop.NominalValue.wrappedValue] for prop in group.HasProperties}
        wanted = data["properties"][holder][name]
        for prop, value in wanted.items():
            assert values[prop][1] == next(iter(value.values()))["value"], (holder, prop, values[prop], value)
        groups.append([holder, name, n, product.id(), product.GlobalId, {prop: values[prop] for prop in sorted(wanted)}])
    history.append(groups)
assert len(history) == 2 and history[0] == history[1]
print(json.dumps(history[0], ensure_ascii=False))
