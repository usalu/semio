from pathlib import Path
import sys
import ifcopenshell

def observed(path):
    model = ifcopenshell.open(str(path))
    host_by_placement = {storey.ObjectPlacement.id(): storey.id() for storey in model.by_type("IfcBuildingStorey")}
    containment = {child.id(): relation.RelatingStructure.id()
                   for relation in model.by_type("IfcRelContainedInSpatialStructure")
                   for child in relation.RelatedElements}
    relations = sorted(model.by_type("IfcRelFillsElement"), key=lambda rel: rel.id())
    fills = []
    for relation in relations:
        product, opening = relation.RelatedBuildingElement, relation.RelatingOpeningElement
        assert product.is_a() in {"IfcDoor", "IfcWindow"}
        assert product.ObjectPlacement.PlacementRelTo == opening.ObjectPlacement
        wall_placement = opening.ObjectPlacement.PlacementRelTo
        host = host_by_placement[wall_placement.PlacementRelTo.id()]
        assert containment[product.id()] == host
        fills.append((product.id(), product.is_a(), host))
    assert len(fills) == 34
    assert sum(kind == "IfcDoor" for _, kind, _ in fills) == 9
    assert [sum(host == floor for _, _, host in fills) for floor in (483, 487, 489, 493)] == [0, 6, 14, 14]
    assert all(left[0] < right[0] for left, right in zip(fills, fills[1:]))
    assert fills[0] == (961, "IfcDoor", 487)
    return fills

if __name__ == "__main__":
    roots = [Path(arg) for arg in sys.argv[1:]]
    assert len(roots) == 2
    assert observed(roots[0]) == observed(roots[1])
    print("Both IFC4 captures verify all 34 fills and their exact spatial hosts.")
