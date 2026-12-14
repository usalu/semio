"""🔎 Independently verify the captured House IFC type assignment inventory."""
import sys
from pathlib import Path
import ifcopenshell

ROOT = Path(__file__).parent / "🗑️generated"
DEFAULTS = [
    ROOT / "acceptance-1796802184244-64b136ad" / "previous-Family-House.ifc",
    ROOT / "acceptance-1796803866284-2d4b3063" / "Family-House.ifc",
]
# IFC class, type row, source tag, ordered related-object rows and object class.
EXPECTED = [
    ("IfcWallType",248,"wt-attic-34",[503,529,553,572],"IfcWall"),
    ("IfcWallType",256,"wt-base-25",[675],"IfcWall"),
    ("IfcWallType",261,"wt-base-37",[611,623,635,647,659,685],"IfcWall"),
    ("IfcWallType",272,"wt-ext-37",[706,732,742,752,762,802,847,873,883,893,903,923],"IfcWall"),
    ("IfcWallType",280,"wt-int-145",[792,816,826,863],"IfcWall"),
    ("IfcWallType",287,"wt-int-205",[722,776,913],"IfcWall"),
    ("IfcSlabType",294,"st-floor-30",[1930,1956],"IfcSlab"),
    ("IfcSlabType",301,"st-found-49",[1904],"IfcSlab"),
    ("IfcSlabType",308,"st-timber-30",[1881],"IfcSlab"),
    ("IfcCoveringType",315,"cet-acoustic-62",[2022,2046],"IfcCovering"),
    ("IfcCoveringType",321,"cet-board-125",[2036,2053],"IfcCovering"),
    ("IfcRoofType",326,"rt-flat",[1959],"IfcRoof"),
    ("IfcRoofType",333,"rt-pitched",[1979],"IfcRoof"),
    ("IfcColumnType",343,"ct-chs-168",[1864],"IfcColumn"),
    ("IfcBeamType",350,"bt-ipe-240",[1872],"IfcBeam"),
    ("IfcWindowType",363,"wn-bay",[1103,1124,1145,1504,1522,1540],"IfcWindow"),
    ("IfcWindowType",376,"wn-casement",[1257,1285,1313,1578,1596,1616,1640,1660,1680],"IfcWindow"),
    ("IfcWindowType",389,"wn-cellar",[996,1016,1036,1056,1076],"IfcWindow"),
    ("IfcWindowType",402,"wn-picture",[1354,1700],"IfcWindow"),
    ("IfcWindowType",415,"wn-wc",[1201,1448,1486],"IfcWindow"),
    ("IfcDoorType",425,"dr-cellar",[961],"IfcDoor"),
    ("IfcDoorType",435,"dr-entry",[1231],"IfcDoor"),
    ("IfcDoorType",445,"dr-int-80",[1428,1468],"IfcDoor"),
    ("IfcDoorType",455,"dr-int-90",[1171,1374,1560,1720],"IfcDoor"),
    ("IfcDoorType",465,"dr-patio",[1404],"IfcDoor"),
    ("IfcSanitaryTerminalType",2161,"fam-basin",[2169],"IfcSanitaryTerminal"),
    ("IfcFurnitureType",2174,"fam-bed",[2182,2194],"IfcFurniture"),
    ("IfcFurnitureType",2199,"fam-chair",[2207,2218,2226,2237],"IfcFurniture"),
    ("IfcBuildingElementProxyType",2242,"fam-kitchen",[2250],"IfcBuildingElementProxy"),
    ("IfcLightFixtureType",2258,"fam-lamp",[2266,2274],"IfcLightFixture"),
    ("IfcFurnitureType",2282,"fam-table",[2290],"IfcFurniture"),
    ("IfcSanitaryTerminalType",2299,"fam-wc",[2307],"IfcSanitaryTerminal"),
    ("IfcCableCarrierSegmentType",2318,"mep-type:tray:100x50",[2315],"IfcCableCarrierSegment"),
]
TRAY_RELATION_GUID = "2cE7P4d2elS9HDL39lkFNX"


def verify(path, exact_ids):
    model = ifcopenshell.open(str(path))
    relations = sorted(model.by_type("IfcRelDefinesByType"), key=lambda row: row.id())
    assert len(relations) == len(EXPECTED), (path, "relation count", len(relations))
    base = relations[0].id()
    assert [row.id() for row in relations] == list(range(base, base + len(EXPECTED))), (path, "relation order")
    if exact_ids:
        assert base == 4136, (path, "first relation id", base)
    semantic = []
    actual_ids = []
    for index, (row, (type_class, type_id, tag, product_ids, product_class)) in enumerate(zip(relations, EXPECTED)):
        kind = row.RelatingType
        products = list(row.RelatedObjects)
        assert kind.is_a() == type_class, (path, index, "type class", kind.is_a())
        assert kind.Tag == tag, (path, index, "type tag", kind.Tag)
        assert all(item.is_a() == product_class for item in products), (path, index, "product class")
        assert len(products) == len(product_ids), (path, index, "product count")
        assert len({item.id() for item in products}) == len(products), (path, index, "duplicate product")
        if exact_ids:
            assert kind.id() == type_id, (path, index, "type id", kind.id(), type_id)
            assert [item.id() for item in products] == product_ids, (path, index, "product ids")
            assert row.id() == 4136 + index, (path, index, "relation id")
        semantic.append((row.GlobalId, kind.is_a(), kind.Tag, kind.GlobalId,
                         tuple((item.is_a(), item.GlobalId, getattr(item, "Tag", None)) for item in products)))
        actual_ids.append((row.id(), kind.id(), tuple(item.id() for item in products)))
    assert relations[-1].GlobalId == TRAY_RELATION_GUID, (path, "tray relation GUID")
    print(f"{path}: {len(relations)} ordered relationships #{base}–#{base + len(relations) - 1}; tray type tag and GUID matched")
    return semantic, actual_ids


def main():
    paths = [Path(arg) for arg in sys.argv[1:]] or DEFAULTS
    assert len(paths) >= 2, "provide at least two captures"
    reference, reference_ids = verify(paths[0], exact_ids=True)
    for path in paths[1:]:
        semantic, ids = verify(path, exact_ids=False)
        assert semantic == reference, (path, "semantic cohorts or member order differ")
        shifted = sum(current != original for current, original in zip(ids, reference_ids))
        print(f"  Semantic identity and member order match reference; {shifted} rows have differing IFC IDs")
    print("PASS: House type-assignment inventory")


if __name__ == "__main__":
    main()
