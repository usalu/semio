"""🔬️ Reads the IFC the model-from-scratch scenario downloaded with the installed IfcOpenShell and compares its element counts with the model the scenario saw."""
import json
import os
import sys

import ifcopenshell


def differences(expected, found):
    """⚖️ One line per class whose count differs."""
    return [f"{name}: expected {count}, found {found.get(name, 0)}" for name, count in sorted(expected.items()) if found.get(name, 0) != count]


def main(path):
    """🧾️ Counts every expected class in the file, subtypes included."""
    with open(os.path.join(os.path.dirname(path), "model-from-scratch", "model.json"), encoding="utf-8") as stream:
        expected = json.load(stream)["ifc"]
    model = ifcopenshell.open(path)
    wrong = differences(expected, {name: len(model.by_type(name)) for name in expected})
    print("\n".join(wrong) if wrong else f"IFC matches the model: {expected}")
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
