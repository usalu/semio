from pathlib import Path
import sys
import ifcopenshell

EXPECTED = (
    (4131, 483, "st-attic", (503, 529, 553, 572, 1881, 1959, 1979)),
    (4132, 487, "st-basement", (611, 623, 635, 647, 659, 675, 685, 961, 996, 1016, 1036, 1056, 1076, 1864, 1872, 1904, 2056)),
    (4133, 489, "st-ground", (706, 722, 732, 742, 752, 762, 776, 792, 802, 1103, 1124, 1145, 1171, 1201, 1231, 1257, 1285, 1313, 1354, 1374, 1404, 1428, 1448, 1733, 1752, 1771, 1790, 1809, 1828, 1847, 1930, 2022, 2036, 2070, 2094, 2118, 2124, 2126, 2169, 2207, 2218, 2226, 2237, 2250, 2266, 2274, 2290, 2307, 2315, 3434, 3457, 3498, 3522, 3545, 3553, 3561, 3569, 3577, 3585, 3598)),
    (4134, 493, "st-upper", (816, 826, 847, 863, 873, 883, 893, 903, 913, 923, 1468, 1486, 1504, 1522, 1540, 1560, 1578, 1596, 1616, 1640, 1660, 1680, 1700, 1720, 1956, 2046, 2053, 2106, 2182, 2194)),
    (4135, 479, "bldg-1", (3400,)),
)

def check(path):
    model = ifcopenshell.open(str(path))
    assert model.schema == "IFC4"
    found = sorted(model.by_type("IfcRelContainedInSpatialStructure"), key=lambda row: row.id())
    assert len(found) == len(EXPECTED)
    occurrences = set()
    for relation, (row, host, authored_host, children) in zip(found, EXPECTED):
        structure = relation.RelatingStructure
        assert (relation.id(), structure.id(), structure.ObjectType) == (row, host, authored_host)
        actual = tuple(element.id() for element in relation.RelatedElements)
        assert actual == children, (path, row, actual)
        assert not occurrences.intersection(actual)
        occurrences.update(actual)
    assert len(occurrences) == 115
    assert 1322 not in occurrences
    assert model.by_id(4136).is_a("IfcRelDefinesByType")
    return tuple(relation.GlobalId for relation in found)

if __name__ == "__main__":
    assert len(sys.argv) == 3
    assert check(Path(sys.argv[1])) == check(Path(sys.argv[2]))
    print("Both IFC4 captures verify all five ordered relations and 115 unique containment entries.")
