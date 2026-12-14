from pathlib import Path
import hashlib, json
import ifcopenshell
import ifcopenshell.util.element

root = Path(__file__).resolve().parent
vectors = json.loads((root / "space-history.vectors.json").read_text())
results = []
for capture in vectors["captures"]:
    path = root / capture["path"]
    assert hashlib.sha256(path.read_bytes()).hexdigest() == capture["sha256"]
    model = ifcopenshell.open(str(path))
    spaces = model.by_type("IfcSpace")
    assert len(spaces) == len(vectors["spaces"])
    rows = []
    for space, (expected_id, number, name, finish) in zip(spaces, vectors["spaces"]):
        assert (space.id(), space.Name, space.LongName) == (expected_id, number, name)
        psets = ifcopenshell.util.element.get_psets(space)
        authoring = psets["Semio_Authoring"]
        keys = ["FloorFinish", "WallFinish", "CeilingFinish"]
        actual = [authoring.get(key) for key in keys]
        assert actual == ([None] * 3 if finish is None else finish)
        covering = psets.get("Pset_SpaceCoveringRequirements")
        assert (covering is None) == (finish is None)
        if covering is not None:
            assert set(("FloorCovering", "WallCovering", "CeilingCovering")) <= set(covering)
            assert space.id() < covering["id"]
        quantities = psets["Qto_SpaceBaseQuantities"]
        rows.append((space.id(), number, name, finish,
            {k: v for k, v in quantities.items() if k != "id"}))
    results.append(rows)
assert results[0] == results[1]
print("Both pinned IFC captures: 12 ordered Spaces, 3 without finishes, 9 with finishes; all base quantities match.")
