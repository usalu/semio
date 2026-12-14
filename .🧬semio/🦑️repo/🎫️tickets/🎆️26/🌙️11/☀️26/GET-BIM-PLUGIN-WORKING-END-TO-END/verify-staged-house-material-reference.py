from collections import Counter
import re
import sys
from pathlib import Path

import ifcopenshell
from ifcopenshell import guid

MASK = (1 << 64) - 1
PREFIX = {
    "IfcWallType": "wall-type:",
    "IfcSlabType": "slab-type:",
    "IfcCoveringType": "ceiling-type:",
    "IfcRoofType": "roof-type:",
    "IfcColumnType": "column-type:",
    "IfcBeamType": "beam-type:",
}


def fnv(key, seed):
    for byte in key:
        seed = ((seed ^ byte) * 0x100000001B3) & MASK
    return seed


def mix(value):
    value = ((value ^ (value >> 30)) * 0xBF58476D1CE4E5B9) & MASK
    value = ((value ^ (value >> 27)) * 0x94D049BB133111EB) & MASK
    return value ^ (value >> 31)


def relationship_guid(related):
    kind = related.is_a()
    if kind in PREFIX:
        key = PREFIX[kind] + related.Tag
    elif (kind == "IfcSlab" and related.PredefinedType == "ROOF"
          or kind in {"IfcMember", "IfcPlate"} and related.ObjectType != "WallSweep"):
        key = f"#{related.id()}"
    else:
        key = related.Tag
    encoded = ("IFCRELASSOCIATESMATERIAL:" + key).encode()
    high = mix(fnv(encoded, 0xCBF29CE484222325))
    low = mix(fnv(encoded, 0x84222325CBF29CE4) ^ (((high << 17) | (high >> 47)) & MASK))
    return guid.compress(f"{high:016x}{low:016x}")


def read_capture(path):
    model = ifcopenshell.open(str(path))
    relations = sorted(model.by_type("IfcRelAssociatesMaterial"), key=lambda row: row.id())
    assert len(relations) == 58
    out = []
    for row in relations:
        material = row.RelatingMaterial
        assert material.is_a() in {"IfcMaterial", "IfcMaterialLayerSet", "IfcMaterialLayerSetUsage"}
        related = row.RelatedObjects
        assert related and len({product.id() for product in related}) == len(related)
        assert relationship_guid(related[0]) == row.GlobalId, (row.id(), related[0])
        out.append((row.id(), row.GlobalId, material.id(), tuple(part.id() for part in related)))
    assert [row[0] for row in out] == list(range(4169, 4227))
    assert [row[2] for row in out] == sorted({row[2] for row in out})
    counts = Counter(part for row in out for part in row[3])
    assert len(counts) == 77 and set(counts.values()) == {1}
    return out


def read_fixture(path):
    text = path.read_text()
    fixture = text.split("let expected_materials:", 1)[1].split("];", 1)[0]
    rows = re.findall(r'\(\s*(\d+)\s*,\s*"([0-9A-Za-z_$]{22})"\s*,\s*(\d+)\s*,\s*&\[\s*([0-9,\s]+?)\s*\]\s*\)', fixture)
    return [
        (int(row), token, int(material), tuple(map(int, filter(str.strip, members.split(",")))))
        for row, token, material, members in rows
    ]


def main():
    first, second, fixture = map(Path, sys.argv[1:])
    canonical = read_capture(first)
    assert canonical == read_capture(second), "Historical material relationship captures differ"
    assert canonical == read_fixture(fixture), "Staged fixture expected rows differ from independent IFC parser"
    print("58 material GlobalIds and ordered cohorts verified against both captures; 77 unique bindings")


if __name__ == "__main__":
    main()
