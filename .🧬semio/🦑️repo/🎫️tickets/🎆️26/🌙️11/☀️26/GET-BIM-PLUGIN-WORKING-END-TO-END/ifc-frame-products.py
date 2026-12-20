import argparse
from collections import Counter
import json
from pathlib import Path
import re
import tempfile

import ifcopenshell
import ifcopenshell.guid


SUBSET = Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any")
FIXTURES = SUBSET / "🧪️tests/🧫️fixtures"
ALTERNATE_MODELS = {
    "🪧️notated": "💡️inferences/🪧️annotation-layout/🏠️room",
    "🛝️ramps": "💡️inferences/🛝️ramp-runs/🏞️ramps",
    "🧗️wall-depth": "💡️inferences/🧗️wall-depth/🏠️attic",
}
CLASSES = {
    "walls": ("IfcWall",),
    "curtain_walls": ("IfcCurtainWall",),
    "openings": ("IfcOpeningElement", "IfcDoor", "IfcWindow"),
    "columns": ("IfcColumn",),
    "beams": ("IfcBeam",),
    "slabs": ("IfcSlab",),
    "ceilings": ("IfcCovering",),
    "roofs": ("IfcRoof",),
    "stairs": ("IfcStair",),
    "ramps": ("IfcRamp",),
    "railings": ("IfcRailing",),
    "wall_sweeps": ("IfcMember",),
    "components": ("IfcElement",),
    "mep_elements": ("IfcDistributionElement",),
    "spaces": ("IfcSpace",),
    "zones": ("IfcZone", "IfcProxy"),
    "storeys": ("IfcBuildingStorey",),
}
STEP_GUID = re.compile(rb"(?m)^(#(\d+)\s*=\s*[A-Z][A-Z0-9_]*\s*\(\s*')([0-9A-Za-z_$]{22})'")
MASK = (1 << 64) - 1


def global_id(key):
    def fnv(seed):
        for byte in key.encode("utf-8"):
            seed = ((seed ^ byte) * 0x100000001B3) & MASK
        return seed

    def mix(value):
        value = ((value ^ (value >> 30)) * 0xBF58476D1CE4E5B9) & MASK
        value = ((value ^ (value >> 27)) * 0x94D049BB133111EB) & MASK
        return value ^ (value >> 31)

    high = mix(fnv(0xCBF29CE484222325))
    low = mix(fnv(0x84222325CBF29CE4) ^ (((high << 17) | (high >> 47)) & MASK))
    return ifcopenshell.guid.compress(f"{high:016x}{low:016x}")


def snapshot_for(file):
    alternate = ALTERNATE_MODELS.get(file.parent.name)
    folder = FIXTURES / alternate if alternate else file.parent
    return json.loads((folder / "📸️snapshot/🔣️.json").read_text(encoding="utf-8"))


def planned_ids(model, snapshot):
    filled = {row.RelatingOpeningElement.id() for row in model.by_type("IfcRelFillsElement")}
    by_class = {}
    replacements = {}
    assigned = set()
    for product in model.by_type("IfcRoot"):
        kind = product.is_a()
        if kind not in by_class:
            keys = [key for group, classes in CLASSES.items() if any(product.is_a(cls) for cls in classes) for key in snapshot.get(group, {})]
            by_class[kind] = {global_id(f"{kind.upper()}:{key}"): key for key in keys}
        key = by_class[kind].get(product.GlobalId)
        if key is None or product.id() in filled:
            continue
        if key in assigned:
            raise ValueError(f"{kind} #{product.id()} duplicates authored key {key}")
        assigned.add(key)
        replacements[product.id()] = (product.GlobalId, global_id(f"product:{key}"), kind, key)
    return replacements


def refresh(file, apply):
    model = ifcopenshell.open(str(file))
    replacements = planned_ids(model, snapshot_for(file))
    original = file.read_bytes()
    remaining = set(replacements)

    def update(match):
        step_id = int(match[2])
        if step_id not in replacements:
            return match[0]
        before, after, _, _ = replacements[step_id]
        if match[3] != before.encode("ascii") or step_id not in remaining:
            raise ValueError(f"STEP record #{step_id} differs from its parsed GlobalId")
        remaining.remove(step_id)
        return match[1] + after.encode("ascii") + b"'"

    changed = STEP_GUID.sub(update, original)
    if remaining:
        raise ValueError(f"Missing STEP identities {sorted(remaining)} in {file}")
    parsed = ifcopenshell.file.from_string(changed.decode("utf-8"))
    before = {item.id(): item.GlobalId for item in model.by_type("IfcRoot")}
    after = {item.id(): item.GlobalId for item in parsed.by_type("IfcRoot")}
    expected = before | {number: row[1] for number, row in replacements.items()}
    if expected != after or len(set(after.values())) != len(after):
        raise ValueError(f"Incorrect or duplicate GlobalIds in {file}")
    removed = {key for key, value in before.items() if after.get(key) != value}
    if removed != replacements.keys():
        raise ValueError(f"Non-target roots changed in {file}")
    classes = Counter(row[2] for row in replacements.values())
    print(file.name, len(replacements), dict(sorted(classes.items())))
    if apply and changed != original:
        generated = Path(__file__).parent / "🗑️generated"
        generated.mkdir(exist_ok=True)
        with tempfile.TemporaryDirectory(dir=generated) as scratch:
            candidate = Path(scratch) / "model.ifc"
            candidate.write_bytes(changed)
            if file.read_bytes() != original:
                raise ValueError(f"{file} changed during verification")
            candidate.replace(file)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--apply", action="store_true")
    args = parser.parse_args()
    for file in sorted((FIXTURES / "🏗️ifc").rglob("*.ifc")):
        if file.name == "📚️library.ifc":
            continue
        refresh(file, args.apply)


if __name__ == "__main__":
    main()
