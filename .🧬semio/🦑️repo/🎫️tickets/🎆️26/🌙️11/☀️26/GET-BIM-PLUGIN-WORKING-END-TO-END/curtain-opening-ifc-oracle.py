import json
import sys
import ifcopenshell


def check(model, fixture):
    curtains = [entity for entity in model.by_type("IfcCurtainWall") if entity.Tag == "cw-1"]
    assert len(curtains) == 1, "expected one authored curtain"
    curtain = curtains[0]
    for key, row in fixture.items():
        openings = [entity for entity in model.by_type("IfcOpeningElement") if entity.Tag == key]
        assert len(openings) == 1, (key, "opening count", len(openings))
        opening = openings[0]
        voids = [rel for rel in model.by_type("IfcRelVoidsElement") if rel.RelatedOpeningElement == opening]
        assert len(voids) == 1 and voids[0].RelatingBuildingElement == curtain, (key, "void host")
        fills = [rel.RelatedBuildingElement for rel in model.by_type("IfcRelFillsElement") if rel.RelatingOpeningElement == opening]
        kind = next(iter(row["kind"]))
        expected = {"Void": None, "Window": "IfcWindow", "Door": "IfcDoor"}[kind]
        assert len(fills) == (expected is not None), (key, "fill count")
        if expected:
            assert fills[0].is_a(expected) and fills[0].Tag == key, (key, "fill identity")
            assert fills[0].GlobalId != opening.GlobalId, (key, "distinct roots")


if __name__ == "__main__":
    with open(sys.argv[2], encoding="utf-8") as source:
        fixture = json.load(source)
    check(ifcopenshell.open(sys.argv[1]), fixture)
    print("curtain opening relations verified")
