"""🔬️ Measures the IFC file of the scenario small-house, and the one exported after reading it back, with the installed IfcOpenShell: element counts, the wall lengths of every storey and the outline. usage: python3 bim-small-house-ifc.py <Small-House.ifc> (small-house.json lies beside it or in small-house/)"""
import json
import os
import sys

import ifcopenshell
import ifcopenshell.geom
import ifcopenshell.util.element
import ifcopenshell.util.shape
import ifcopenshell.util.unit

TOLERANCE = 0.35


def findings(model, expected):
    """⚖️ One line for everything that is not as drawn. A wall may be longer or shorter than its drawn axis by about its thickness, where joints cut it."""
    wrong = [f"{name}: expected {count}, found {len(model.by_type(name))}" for name, count in sorted(expected["classes"].items()) if len(model.by_type(name)) != count]
    settings, boxes = ifcopenshell.geom.settings(), {}
    settings.set("use-world-coords", True)
    for wall in model.by_type("IfcWall"):
        try:
            shape = ifcopenshell.geom.create_shape(settings, wall)
            points = ifcopenshell.util.shape.get_vertices(shape.geometry).copy()
        except RuntimeError as error:
            wrong.append(f"{wall.Name}: no geometry ({error})")
            continue
        if len(points) == 0:
            wrong.append(f"{wall.Name}: its geometry is empty")
            continue
        storey = ifcopenshell.util.element.get_container(wall)
        boxes.setdefault(storey.Name if storey else "no storey", []).append((points.min(axis=0), points.max(axis=0)))
    if len(boxes) != expected["storeys"]:
        wrong.append(f"walls stand on {len(boxes)} storeys, expected {expected['storeys']}: {sorted(boxes)}")
    for name, walls in sorted(boxes.items()):
        lengths = sorted(float(max(high[0] - low[0], high[1] - low[1])) for low, high in walls)
        if len(lengths) != len(expected["wallLengths"]) or any(abs(found - drawn) > TOLERANCE for found, drawn in zip(lengths, expected["wallLengths"])):
            wrong.append(f"{name}: wall lengths {[round(length, 2) for length in lengths]}, drawn {expected['wallLengths']}")
        size = [float(max(high[axis] for _, high in walls) - min(low[axis] for low, _ in walls)) for axis in (0, 1)]
        if abs(size[0] * size[1] - expected["footprint"]) > expected["footprint"] * 0.12:
            wrong.append(f"{name}: outline {size[0]:.2f} by {size[1]:.2f} m, drawn {expected['footprint']} m2")
    return wrong


def main(path):
    """🧾️ Prints the findings and fails when there are any."""
    beside = os.path.dirname(path)
    notes = next((name for name in (os.path.join(beside, "small-house.json"), os.path.join(beside, "small-house", "small-house.json")) if os.path.exists(name)), None)
    if notes is None:
        print("small-house.json is missing: the scenario did not reach its export")
        return 1
    with open(notes, encoding="utf-8") as stream:
        expected = json.load(stream)["ifc"]
    wrong = findings(ifcopenshell.open(path), expected)
    again = os.path.join(os.path.dirname(notes), "Small-House-Again.ifc")
    wrong += [f"read back: {line}" for line in findings(ifcopenshell.open(again), expected)] if os.path.exists(again) else ["read back: there is no second file, the import or its export failed"]
    print("\n".join(wrong) if wrong else "IFC matches the drawn house, also after it was read back")
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
