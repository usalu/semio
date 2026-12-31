# 🛰️ Independent reading of the unit rule: the note of an own file, else millimetres for an STL of at least ten across.
import json, pathlib, re

for case in json.loads(pathlib.Path(__file__).with_name("🔣️.json").read_text())["cases"]:
    text = case["text"]
    note = re.search(r"semio remodel unit=(\w+) up=(\w)", text)
    points = [tuple(map(float, found)) for found in re.findall(r"(?:^v|vertex) (\S+) (\S+) (\S+)", text, re.M)]
    if note and note.group(2) == "y":
        points = [(x, -z, y) for x, y, z in points]
    extents = [max(axis) - min(axis) for axis in zip(*points)]
    unit = note.group(1) if note else "mm" if case["name"].endswith(".stl") and max(extents) >= 10 else "m"
    per = {"m": 1, "cm": 100, "mm": 1000}[unit]
    assert (unit, bool(note)) == (case["unit"], case["stated"]), case["name"]
    assert " × ".join(f"{extent / per:.3f}" for extent in extents) == case["size"], case["name"]
print("ok")
