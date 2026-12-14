from pathlib import Path
import hashlib, json
import ifcopenshell

root = Path(__file__).parent
fixture = json.loads((root / "ifc-house-body-order-vectors.json").read_text())
for capture in fixture["captures"]:
    path = root / capture["path"]
    assert hashlib.sha256(path.read_bytes()).hexdigest() == capture["sha256"]
    model = ifcopenshell.open(str(path))
    for case in fixture["cases"]:
        solid, shape, definition, slab = (model.by_id(i) for i in case["ids"])
        assert [x.is_a() for x in (solid, shape, definition, slab)] == fixture["types"]
        assert solid.SweptArea.id() == case["profile"] and solid.Position.id() == fixture["origin"]
        assert solid.ExtrudedDirection.id() == fixture["direction"] and solid.Depth == fixture["depth"]
        assert shape.ContextOfItems.id() == fixture["context"] and shape.RepresentationIdentifier == "Body" and shape.RepresentationType == "SweptSolid"
        assert [x.id() for x in shape.Items] == [solid.id()]
        assert [x.id() for x in definition.Representations] == [shape.id()]
        assert slab.ObjectPlacement.id() == case["placement"] and slab.Representation.id() == definition.id()
        assert slab.Name == case["name"] and slab.Tag == case["slab"]
print("historical House body order: 2 captures, 4 slabs")
