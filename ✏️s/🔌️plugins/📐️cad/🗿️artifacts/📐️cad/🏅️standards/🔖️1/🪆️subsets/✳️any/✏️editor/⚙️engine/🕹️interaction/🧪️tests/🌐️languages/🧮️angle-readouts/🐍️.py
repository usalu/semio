"""📐️ Every angle readout an interaction declares on a stored context value shows that value's angle once, in English and German: the
readout takes radians, so a value kept in degrees is read through `radians()` and one kept in radians is read as it is. Independent
oracle with the standard library only; the units and the expected texts are the table `🧫️fixtures/📐️angle-readouts/🔣️.json`.
Run by path (`python3 🐍️.py`)."""
import json
import math
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve()
TABLE = json.loads((HERE.parents[2] / "🧫️fixtures" / "📐️angle-readouts" / "🔣️.json").read_text(encoding="utf8"))["rows"]
ASSETS = next(HERE.parents[6].glob("*/*/*modelDefinitions"))


def readouts(node):
    if isinstance(node, dict):
        if node.get("quantity") == "angle" and "value" in node:
            yield node
        for child in node.values():
            yield from readouts(child)
    elif isinstance(node, list):
        for child in node:
            yield from readouts(child)


def stored_path(value):
    """The context field a readout value reads and whether it converts it, looking through the branches of a condition."""
    if not isinstance(value, dict):
        return []
    if value.get("kind") == "path" and value.get("root") == "context":
        return [(value["segments"][0]["name"], False)]
    if value.get("kind") == "call" and value.get("function") == "radians":
        return [(field, True) for field, _ in stored_path(value["args"][0])]
    if value.get("kind") == "if":
        return stored_path(value.get("then")) + stored_path(value.get("else"))
    return []


specs = {spec["id"]: spec for spec in (json.loads(path.read_text(encoding="utf8")) for path in ASSETS.rglob("*.json")) if spec.get("schema") == "spatial.interaction"}
defects = []
listed = set()
for row in TABLE:
    interaction, field = row["interaction"], row["field"]
    listed.add((interaction, field))
    reads = [(name, converted, node) for node in readouts(specs.get(interaction, {})) for name, converted in stored_path(node["value"]) if name == field]
    if not reads:
        defects.append(f"{interaction}: no angle readout of {field}")
    for _, converted, node in reads:
        if converted != (row["stored"] == "degrees"):
            defects.append(f"{interaction}: {field} is kept in {row['stored']} and read {'through' if converted else 'without'} radians()")
        radians = math.radians(row["value"]) if converted else row["value"]
        digits = f"{math.degrees(radians):.{node.get('precision', 1)}f}"
        for locale, text in (("en", f"{digits}°"), ("de", digits.replace(".", ",") + "°")):
            if text != row[locale]:
                defects.append(f"{interaction}.{field}.{locale}: shows {text}, expected {row[locale]}")
for interaction, spec in specs.items():
    for node in readouts(spec):
        for field, _ in stored_path(node["value"]):
            if (interaction, field) not in listed:
                defects.append(f"{interaction}: the angle readout of {field} is not in the table")
for defect in sorted(set(defects)):
    print(defect)
print(f"{len(TABLE)} rows, {len(set(defects))} defects")
sys.exit(1 if defects else 0)
