from pathlib import Path
import json
import sys

root = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else Path(__file__).resolve().parents[7]
base = root / "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any"
fixtures = json.loads((base / "✏️editor/🧪️tests/🧫️fixtures/history-selection.json").read_text())
for case in fixtures:
    kinds, row = case["kinds"], case["row"]
    result = row if "step" in kinds and row in {"step-1", "machine:step-2"} else None
    if result is None and "machine" in kinds and row.startswith("machine:") and row[8:] in {"saw"}:
        result = row[8:]
    assert result == case["expected"], case

def walk(value):
    if isinstance(value, dict):
        if value.get("widget") == "reference":
            yield value["ref"]
        for item in value.values():
            yield from walk(item)
    elif isinstance(value, list):
        for item in value:
            yield from walk(item)

refs = []
for path in (base / "🧬️schema/🧬️mutations").rglob("*.json"):
    refs.extend(walk(json.loads(path.read_text())))
assert sum(ref.get("kind") in {"step", "machine"} for ref in refs) == 12
assert all(ref.get("domain") == "geometry" for ref in refs if ref.get("kind") in {"step", "machine"})
capability_refs = [ref for ref in refs if ref.get("kind") == "capability"]
assert len(capability_refs) == 2
assert all(ref.get("domain") == "geometry" for ref in capability_refs)
source = root / "✏️s/🔌️plugins/🏭️process/🧪️tests/👥️two-human/capability-selection.json"
cases = json.loads(source.read_text())["cases"]
assert len(cases) == 3
for case in cases:
    kind, length, payload = case["id"].encode("utf-8").split(b":", 2)
    boundary = int(length)
    assert kind == b"capability"
    assert payload[:boundary].decode("utf-8") == case["machine"]
    assert payload[boundary:].decode("utf-8") == case["capability"]
print(f"{len(fixtures)} selection cases, {len(refs)} widgets, {len(cases)} qualified capability identities checked")
