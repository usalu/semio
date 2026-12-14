"""🏠️ Check every authored opening graph in the two pinned House IFC captures."""
import hashlib
import json
from pathlib import Path

import ifcopenshell

root = Path(__file__).parent
fixture = json.loads((root / "ifc-house-opening-dispatch-vectors.json").read_text())

def check(model):
    openings = sorted(
        model.by_type("IfcOpeningElement"), key=lambda opening: opening.id()
    )
    assert len(openings) == len(fixture["rows"]) == 35
    for ordinal, (opening, row) in enumerate(zip(openings, fixture["rows"])):
        assert ordinal == row["ordinal"]
        assert opening.id() == row["opening"] and opening.Tag == row["key"]
        assert opening.ObjectPlacement and opening.Representation
        void, = opening.VoidsElements
        assert void.id() == row["void"]
        assert void.RelatingBuildingElement.id() == row["host"]
        assert void.RelatedOpeningElement.id() == row["opening"]
        if row["kind"] == "Void":
            assert not opening.HasFillings
        else:
            assert len(opening.HasFillings) == 1
            fill, = opening.HasFillings
            product = fill.RelatedBuildingElement
            assert fill.id() == row["fill"]
            assert fill.RelatingOpeningElement.id() == row["opening"]
            assert product.id() == row["product"] and product.is_a("Ifc" + row["kind"])
            assert product.Tag == row["key"] and product.ObjectPlacement
            body, = product.Representation.Representations
            assert body.RepresentationIdentifier == "Body" and len(body.Items) == 2

for capture in fixture["captures"]:
    path = root / capture["path"]
    assert hashlib.sha256(path.read_bytes()).hexdigest() == capture["sha256"]
    model = ifcopenshell.open(str(path))
    check(model)
    row = fixture["rows"][15]
    door_row = fixture["rows"][9]
    void = model.by_id(row["opening"])
    door_fill = model.by_id(door_row["fill"])
    old = door_fill.RelatingOpeningElement
    door_fill.RelatingOpeningElement = void
    try:
        try:
            check(model)
        except AssertionError:
            pass
        else:
            raise AssertionError("an authored unfilled void accepted a door fill")
    finally:
        door_fill.RelatingOpeningElement = old
    check(model)
    print(capture["path"], "35 opening graphs and wrong void fill rejected")
